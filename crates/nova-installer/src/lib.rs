//! Read-only block-device inventory and safe planning for the NOVA installer.

pub mod plan;
pub use plan::{
    GPT_ALIGNMENT_BYTES, GptLayout, InstallPlan, InstallTarget, MIN_EFI_BYTES, MIN_ROOT_BYTES,
    PartitionRange, PlanError,
};

// This module deliberately does not open block devices for writing and does
// not execute partitioning, formatting, or mount commands.

use std::{
    collections::HashSet,
    fs, io,
    path::{Path, PathBuf},
};

/// A physical or virtual block device discovered through Linux sysfs.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BlockDevice {
    /// Kernel block-device name (for example, `nvme0n1`).
    pub name: String,
    /// Device node path, if present.
    pub device_path: PathBuf,
    /// Capacity in bytes, derived from sysfs 512-byte sectors.
    pub size_bytes: u64,
    /// Logical sector size in bytes (512 or 4096); zero means unknown.
    pub logical_sector_size: u32,
    /// Human-readable model when the kernel exposes one.
    pub model: Option<String>,
    /// Whether the device reports itself as removable.
    pub removable: bool,
    /// Whether mounted filesystems or active swap are backed by this device.
    pub mounted: bool,
}

/// Enumerate whole block devices without modifying them.
///
/// # Errors
/// Returns an error when the sysfs block-device directory cannot be read.
pub fn enumerate_block_devices() -> io::Result<Vec<BlockDevice>> {
    enumerate_from(Path::new("/sys/class/block"))
}

fn enumerate_from(root: &Path) -> io::Result<Vec<BlockDevice>> {
    let mut devices = Vec::new();
    for entry in fs::read_dir(root)? {
        let entry = entry?;
        let name = entry.file_name().to_string_lossy().into_owned();
        let sysfs = entry.path();

        // Partitions have a "partition" attribute; only list whole devices.
        // If sysfs cannot tell us whether this entry is a partition, abort
        // discovery instead of accidentally offering a partition as a disk.
        match fs::symlink_metadata(sysfs.join("partition")) {
            Ok(_) => continue,
            Err(error) if error.kind() == io::ErrorKind::NotFound => {}
            Err(error) => return Err(error),
        }

        // sysfs reports 512-byte sectors. Treat malformed values and
        // multiplication overflow as unknown capacity instead of saturating
        // to a plausible-looking (but incorrect) disk size.
        let size_bytes = read_trimmed(sysfs.join("size"))
            .and_then(|value| value.parse::<u64>().ok())
            .and_then(sectors_to_bytes)
            .unwrap_or(0);
        let logical_sector_size = read_trimmed(sysfs.join("queue/logical_block_size"))
            .and_then(|value| value.parse::<u32>().ok())
            .unwrap_or(0);
        let removable = read_trimmed(sysfs.join("removable")).is_some_and(|value| value == "1");
        let model = read_trimmed(sysfs.join("device/model")).filter(|value| !value.is_empty());
        let mounted = device_has_mounted_filesystem(
            &sysfs,
            Path::new("/proc/self/mountinfo"),
            Path::new("/sys/dev/block"),
        ) || device_uses_active_swap(
            &sysfs,
            Path::new("/proc/swaps"),
            Path::new("/dev"),
            Path::new("/sys/class/block"),
        );

        devices.push(BlockDevice {
            device_path: PathBuf::from("/dev").join(&name),
            name,
            size_bytes,
            logical_sector_size,
            model,
            removable,
            mounted,
        });
    }

    devices.sort_by(|left, right| left.name.cmp(&right.name));
    Ok(devices)
}

fn device_has_mounted_filesystem(sysfs: &Path, mountinfo: &Path, dev_root: &Path) -> bool {
    let Ok(disk_path) = fs::canonicalize(sysfs) else {
        return true;
    };
    let Ok(contents) = fs::read_to_string(mountinfo) else {
        // If mount state cannot be established, callers must treat the disk
        // conservatively as unavailable for destructive installation.
        return true;
    };
    contents
        .lines()
        .filter_map(|line| line.split_whitespace().nth(2))
        .filter(|device| {
            let mut parts = device.split(':');
            matches!((parts.next(), parts.next(), parts.next()), (Some(major), Some(minor), None) if !major.is_empty() && !minor.is_empty())
        })
        .any(|device| {
            match fs::canonicalize(dev_root.join(device)) {
                Ok(mounted_path) => {
                    is_backed_by(&mounted_path, &disk_path, &mut HashSet::new(), 0)
                }
                Err(_) => device
                    .split_once(':')
                    .and_then(|(major, _)| major.parse::<u32>().ok())
                    .is_some_and(|major| major != 0),
            }
        })
}

fn device_uses_active_swap(
    disk_sysfs: &Path,
    swaps: &Path,
    dev_root: &Path,
    sys_class_block: &Path,
) -> bool {
    let Ok(disk_path) = fs::canonicalize(disk_sysfs) else {
        return true;
    };
    let Ok(contents) = fs::read_to_string(swaps) else {
        // An unreadable swap table is not safe to interpret as "unused".
        return true;
    };

    contents
        .lines()
        .skip(1)
        .filter_map(|line| line.split_whitespace().next())
        .any(|swap_path| {
            let Some(relative) = Path::new(swap_path).strip_prefix("/dev").ok() else {
                // Active swap files are protected by the mounted-filesystem
                // check; only block-device swap entries are resolved here.
                return false;
            };
            let Ok(device_node) = fs::canonicalize(dev_root.join(relative)) else {
                return true;
            };
            let Some(name) = device_node.file_name() else {
                return true;
            };
            let Ok(swap_sysfs) = fs::canonicalize(sys_class_block.join(name)) else {
                // A /dev entry that cannot be mapped to sysfs is ambiguous.
                return true;
            };
            is_backed_by(&swap_sysfs, &disk_path, &mut HashSet::new(), 0)
        })
}

fn is_backed_by(
    candidate: &Path,
    disk: &Path,
    visited: &mut HashSet<PathBuf>,
    depth: usize,
) -> bool {
    // A dependency chain beyond the traversal limit is ambiguous. Treat it
    // as protected rather than risking an unsafe false negative.
    if depth > 16 {
        return true;
    }
    if !visited.insert(candidate.to_path_buf()) {
        return false;
    }
    if candidate.starts_with(disk) {
        return true;
    }
    let slaves_path = candidate.join("slaves");
    let slaves = match fs::read_dir(&slaves_path) {
        Ok(slaves) => slaves,
        Err(error) if error.kind() == io::ErrorKind::NotFound => return false,
        Err(_) => return true,
    };
    for entry in slaves {
        let Ok(entry) = entry else {
            return true;
        };
        let Ok(path) = fs::canonicalize(entry.path()) else {
            // An unresolved dependency must not make a disk appear unused.
            return true;
        };
        if is_backed_by(&path, disk, visited, depth + 1) {
            return true;
        }
    }
    false
}

fn sectors_to_bytes(sectors: u64) -> Option<u64> {
    sectors.checked_mul(512)
}

fn read_trimmed(path: impl AsRef<Path>) -> Option<String> {
    fs::read_to_string(path)
        .ok()
        .map(|value| value.trim().to_owned())
}

#[cfg(test)]
mod tests {
    use super::{
        device_has_mounted_filesystem, device_uses_active_swap, enumerate_from, sectors_to_bytes,
    };
    use std::{
        fs,
        path::Path,
        sync::atomic::{AtomicUsize, Ordering},
    };

    static TEMP_COUNTER: AtomicUsize = AtomicUsize::new(0);

    fn tempfile_dir() -> std::path::PathBuf {
        let path = std::env::temp_dir().join(format!(
            "nova-installer-test-{}-{}",
            std::process::id(),
            TEMP_COUNTER.fetch_add(1, Ordering::Relaxed)
        ));
        fs::create_dir_all(&path).expect("create temporary directory");
        path
    }

    #[test]
    fn lists_whole_devices_and_omits_partitions() {
        let temp = tempfile_dir();
        let disk = temp.join("sda");
        let partition = temp.join("sda1");
        fs::create_dir_all(disk.join("device")).expect("create disk");
        fs::create_dir_all(disk.join("queue")).expect("create queue");
        fs::create_dir_all(&partition).expect("create partition");
        fs::write(disk.join("size"), "2097152").expect("write size");
        fs::write(disk.join("queue/logical_block_size"), "512").expect("write logical sector size");
        fs::write(disk.join("removable"), "0").expect("write removable");
        fs::write(disk.join("device/model"), "NOVA Test Disk\n").expect("write model");
        fs::write(partition.join("partition"), "1").expect("mark partition");
        fs::write(partition.join("size"), "1024").expect("write partition size");

        let devices = enumerate_from(Path::new(&temp)).expect("enumerate");
        assert_eq!(devices.len(), 1);
        assert_eq!(devices[0].name, "sda");
        assert_eq!(devices[0].size_bytes, 1_073_741_824);
        assert_eq!(devices[0].logical_sector_size, 512);
        assert_eq!(devices[0].model.as_deref(), Some("NOVA Test Disk"));
        assert!(!devices[0].removable);
        assert!(!devices[0].mounted);
        fs::remove_dir_all(temp).expect("remove temporary directory");
    }

    #[test]
    fn detects_a_mounted_partition_as_protecting_its_parent_disk() {
        let temp = tempfile_dir();
        let disk = temp.join("devices/sda");
        let partition = disk.join("sda1");
        let dev_root = temp.join("dev/block");
        fs::create_dir_all(&partition).expect("create partition");
        fs::create_dir_all(&dev_root).expect("create dev block");
        fs::write(disk.join("dev"), "8:0").expect("write disk device number");
        fs::write(partition.join("dev"), "8:1").expect("write partition device number");
        fs::write(partition.join("partition"), "1").expect("mark partition");
        std::os::unix::fs::symlink(&partition, dev_root.join("8:1"))
            .expect("link partition device");
        let mountinfo = temp.join("mountinfo");
        fs::write(&mountinfo, "36 25 8:1 / /mnt/live rw - ext4 /dev/sda1 rw\n")
            .expect("write mountinfo");
        assert!(device_has_mounted_filesystem(&disk, &mountinfo, &dev_root));
        fs::remove_dir_all(temp).expect("remove temporary directory");
    }

    #[test]
    fn detects_a_mounted_whole_disk() {
        let temp = tempfile_dir();
        let disk = temp.join("devices/vda");
        let dev_root = temp.join("dev/block");
        fs::create_dir_all(&disk).expect("create disk");
        fs::create_dir_all(&dev_root).expect("create dev block");
        std::os::unix::fs::symlink(&disk, dev_root.join("252:0")).expect("link whole disk device");
        let mountinfo = temp.join("mountinfo");
        fs::write(
            &mountinfo,
            "36 25 252:0 / /mnt/data rw - ext4 /dev/vda rw\n",
        )
        .expect("write mountinfo");
        assert!(device_has_mounted_filesystem(&disk, &mountinfo, &dev_root));
        fs::remove_dir_all(temp).expect("remove temporary directory");
    }

    #[test]
    fn detects_mounted_device_mapper_through_its_slaves() {
        let temp = tempfile_dir();
        let disk = temp.join("devices/sda");
        let partition = disk.join("sda2");
        let mapper = temp.join("devices/dm-0");
        let dev_root = temp.join("dev/block");
        fs::create_dir_all(&partition).expect("create partition");
        fs::create_dir_all(mapper.join("slaves")).expect("create mapper slaves");
        fs::create_dir_all(&dev_root).expect("create dev block");
        fs::write(partition.join("partition"), "2").expect("mark partition");
        std::os::unix::fs::symlink(&partition, mapper.join("slaves/sda2"))
            .expect("link mapper slave");
        std::os::unix::fs::symlink(&mapper, dev_root.join("253:0")).expect("link mapper device");
        let mountinfo = temp.join("mountinfo");
        fs::write(
            &mountinfo,
            "36 25 253:0 / / rw - ext4 /dev/mapper/root rw\n",
        )
        .expect("write mountinfo");
        assert!(device_has_mounted_filesystem(&disk, &mountinfo, &dev_root));
        fs::remove_dir_all(temp).expect("remove temporary directory");
    }

    #[test]
    fn detects_active_swap_partition_as_protecting_its_parent_disk() {
        let temp = tempfile_dir();
        let disk = temp.join("devices/sda");
        let partition = disk.join("sda3");
        let dev_root = temp.join("dev");
        let sys_class_block = temp.join("sys/class/block");
        fs::create_dir_all(&partition).expect("create partition");
        fs::create_dir_all(dev_root.join("disk/by-id")).expect("create dev links");
        fs::create_dir_all(&sys_class_block).expect("create sysfs links");
        fs::write(partition.join("partition"), "3").expect("mark partition");
        std::os::unix::fs::symlink(&partition, sys_class_block.join("sda3"))
            .expect("link sysfs partition");
        std::os::unix::fs::symlink(dev_root.join("sda3"), dev_root.join("disk/by-id/swap"))
            .expect("link swap alias");
        fs::write(dev_root.join("sda3"), "test device node").expect("create fake device node");
        let swaps = temp.join("swaps");
        fs::write(
            &swaps,
            "Filename Type Size Used Priority\n/dev/disk/by-id/swap partition 1024 0 -2\n",
        )
        .expect("write swaps");
        assert!(device_uses_active_swap(
            &disk,
            &swaps,
            &dev_root,
            &sys_class_block
        ));
        fs::remove_dir_all(temp).expect("remove temporary directory");
    }

    #[test]
    fn conservatively_protects_disk_when_a_block_dependency_cannot_be_resolved() {
        let temp = tempfile_dir();
        let candidate = temp.join("dm-0");
        let disk = temp.join("sda");
        fs::create_dir_all(candidate.join("slaves")).expect("create slaves");
        fs::create_dir_all(&disk).expect("create disk");
        std::os::unix::fs::symlink(
            temp.join("missing-device"),
            candidate.join("slaves/missing"),
        )
        .expect("create unresolved slave");
        assert!(super::is_backed_by(
            &candidate,
            &disk,
            &mut std::collections::HashSet::new(),
            0
        ));
        fs::remove_dir_all(temp).expect("remove temporary directory");
    }

    #[test]
    fn conservatively_protects_disk_when_block_dependency_chain_exceeds_limit() {
        let temp = tempfile_dir();
        let candidate = temp.join("dm-17");
        let disk = temp.join("sda");
        fs::create_dir_all(&candidate).expect("create candidate");
        fs::create_dir_all(&disk).expect("create disk");
        assert!(super::is_backed_by(
            &candidate,
            &disk,
            &mut std::collections::HashSet::new(),
            17
        ));
        fs::remove_dir_all(temp).expect("remove temporary directory");
    }

    #[test]
    fn conservatively_protects_disk_when_swaps_is_unreadable() {
        let temp = tempfile_dir();
        let disk = temp.join("sda");
        fs::create_dir_all(&disk).expect("create disk");
        assert!(device_uses_active_swap(
            &disk,
            &temp.join("missing-swaps"),
            &temp.join("dev"),
            &temp.join("sys/class/block")
        ));
        fs::remove_dir_all(temp).expect("remove temporary directory");
    }

    #[test]
    fn conservatively_protects_disk_when_mountinfo_is_unreadable() {
        let temp = tempfile_dir();
        let disk = temp.join("sda");
        fs::create_dir_all(&disk).expect("create disk");
        assert!(device_has_mounted_filesystem(
            &disk,
            &temp.join("missing-mountinfo"),
            &temp.join("missing-dev-root")
        ));
        fs::remove_dir_all(temp).expect("remove temporary directory");
    }

    #[test]
    fn sector_conversion_rejects_overflow() {
        assert_eq!(sectors_to_bytes(2), Some(1024));
        assert_eq!(sectors_to_bytes(u64::MAX), None);
    }

    #[test]
    fn discovers_4kn_logical_sector_size() {
        let temp = tempfile_dir();
        let disk = temp.join("vda");
        fs::create_dir_all(disk.join("queue")).expect("create disk and queue");
        fs::write(disk.join("size"), "2097152").expect("write size");
        fs::write(disk.join("queue/logical_block_size"), "4096")
            .expect("write logical sector size");
        let devices = enumerate_from(Path::new(&temp)).expect("enumerate");
        assert_eq!(devices[0].size_bytes, 1_073_741_824);
        assert_eq!(devices[0].logical_sector_size, 4096);
        fs::remove_dir_all(temp).expect("remove temporary directory");
    }

    #[test]
    fn reports_missing_capacity_and_sector_size_as_unknown() {
        let temp = tempfile_dir();
        let disk = temp.join("vda");
        fs::create_dir_all(&disk).expect("create disk");
        let devices = enumerate_from(Path::new(&temp)).expect("enumerate");
        assert_eq!(devices.len(), 1);
        assert_eq!(devices[0].size_bytes, 0);
        assert_eq!(devices[0].logical_sector_size, 0);
        fs::remove_dir_all(temp).expect("remove temporary directory");
    }

    #[test]
    fn reports_overflowing_sysfs_capacity_as_unknown() {
        let temp = tempfile_dir();
        let disk = temp.join("vda");
        fs::create_dir_all(&disk).expect("create disk");
        fs::write(disk.join("size"), u64::MAX.to_string()).expect("write overflowing size");

        let devices = enumerate_from(Path::new(&temp)).expect("enumerate");
        assert_eq!(devices.len(), 1);
        assert_eq!(devices[0].size_bytes, 0);
        fs::remove_dir_all(temp).expect("remove temporary directory");
    }
}
