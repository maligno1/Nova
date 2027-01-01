//! Read-only block-device inventory and safe planning for the NOVA installer.

pub mod plan;
pub use plan::{
    GPT_ALIGNMENT_BYTES, GptLayout, InstallPlan, InstallTarget, MIN_EFI_BYTES, MIN_ROOT_BYTES,
    PartitionRange, PlanError,
};

// This module deliberately does not open block devices for writing and does
// not execute partitioning, formatting, or mount commands.

use std::{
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
        if sysfs.join("partition").exists() {
            continue;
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

        devices.push(BlockDevice {
            device_path: PathBuf::from("/dev").join(&name),
            name,
            size_bytes,
            logical_sector_size,
            model,
            removable,
        });
    }

    devices.sort_by(|left, right| left.name.cmp(&right.name));
    Ok(devices)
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
    use super::{enumerate_from, sectors_to_bytes};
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
