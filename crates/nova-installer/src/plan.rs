//! Validated, non-destructive installation planning.
//!
//! A plan describes the intended UEFI partition layout. It does not create,
//! format, mount, or otherwise modify any block device.

use std::path::{Component, Path, PathBuf};

/// Minimum size reserved for the EFI System Partition (512 MiB).
pub const MIN_EFI_BYTES: u64 = 512 * 1024 * 1024;
/// Minimum size reserved for the NOVA root filesystem (8 GiB).
pub const MIN_ROOT_BYTES: u64 = 8 * 1024 * 1024 * 1024;

/// A disk explicitly selected by the user from the read-only inventory.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct InstallTarget {
    /// Device node, for example `/dev/nvme0n1`.
    pub device_path: PathBuf,
    /// Capacity observed during discovery, in bytes.
    pub size_bytes: u64,
    /// Logical sector size reported by the device (512 or 4096 bytes).
    pub logical_sector_size: u32,
}

/// Intended partition sizes for a first UEFI installation.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct InstallPlan {
    pub target: InstallTarget,
    pub efi_bytes: u64,
    pub root_bytes: u64,
}

/// GPT partition geometry, expressed as half-open logical-sector LBA ranges.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct PartitionRange {
    /// First LBA included in the partition.
    pub start_lba: u64,
    /// First LBA after the partition (exclusive).
    pub end_lba: u64,
}

impl PartitionRange {
    /// Number of logical sectors in this partition.
    #[must_use]
    pub fn sectors(self) -> Option<u64> {
        self.end_lba.checked_sub(self.start_lba)
    }

    /// Partition capacity in bytes.
    #[must_use]
    pub fn size_bytes(self, logical_sector_size: u32) -> Option<u64> {
        self.sectors()?.checked_mul(u64::from(logical_sector_size))
    }
}

/// Proposed EFI and root partitions with GPT metadata kept outside the ranges.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct GptLayout {
    pub efi: PartitionRange,
    pub root: PartitionRange,
}

/// GPT partitions are aligned to 1 MiB, regardless of logical sector size.
pub const GPT_ALIGNMENT_BYTES: u64 = 1024 * 1024;
const GPT_ENTRY_ARRAY_BYTES: u64 = 128 * 128;

/// Reasons an installation plan is rejected before any disk operation.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PlanError {
    InvalidDevicePath,
    UnknownDiskCapacity,
    EfiPartitionTooSmall,
    RootPartitionTooSmall,
    SizeOverflow,
    PartitionsExceedDisk,
    DiskTooSmallForGpt,
    UnsupportedLogicalSectorSize,
    DiskCapacityNotSectorAligned,
}

impl std::fmt::Display for PlanError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let message = match self {
            Self::InvalidDevicePath => "device path must identify a direct child of /dev",
            Self::UnknownDiskCapacity => "disk capacity is unknown or zero",
            Self::EfiPartitionTooSmall => "EFI System Partition must be at least 512 MiB",
            Self::RootPartitionTooSmall => "root partition must be at least 8 GiB",
            Self::SizeOverflow => "partition size calculation overflowed",
            Self::PartitionsExceedDisk => "requested partitions exceed the selected disk capacity",
            Self::DiskTooSmallForGpt => "disk is too small for GPT metadata and aligned partitions",
            Self::UnsupportedLogicalSectorSize => "logical sector size must be 512 or 4096 bytes",
            Self::DiskCapacityNotSectorAligned => {
                "disk capacity is not a multiple of its logical sector size"
            }
        };
        f.write_str(message)
    }
}

impl std::error::Error for PlanError {}

impl InstallPlan {
    /// Calculate aligned GPT ranges without opening or changing the device.
    ///
    /// The first partition begins at the 1 MiB boundary. GPT backup metadata
    /// remains reserved according to the logical sector size.
    ///
    /// # Errors
    /// Returns a `PlanError` if the disk geometry or requested layout is invalid.
    pub fn gpt_layout(&self) -> Result<GptLayout, PlanError> {
        self.validate()?;
        let sector = u64::from(self.target.logical_sector_size);
        if !matches!(sector, 512 | 4096) {
            return Err(PlanError::UnsupportedLogicalSectorSize);
        }
        let disk_lbas = self.target.size_bytes / sector;
        let backup_reserved = 1 + GPT_ENTRY_ARRAY_BYTES.div_ceil(sector);
        let last_usable_exclusive = disk_lbas
            .checked_sub(backup_reserved)
            .ok_or(PlanError::DiskTooSmallForGpt)?;
        let alignment_lbas = GPT_ALIGNMENT_BYTES / sector;
        let first_usable = 2 + GPT_ENTRY_ARRAY_BYTES.div_ceil(sector);
        let efi_start = align_up(first_usable, alignment_lbas).ok_or(PlanError::SizeOverflow)?;
        let efi_lbas = align_up(self.efi_bytes.div_ceil(sector), alignment_lbas)
            .ok_or(PlanError::SizeOverflow)?;
        let efi_end = efi_start
            .checked_add(efi_lbas)
            .ok_or(PlanError::SizeOverflow)?;
        if efi_end >= last_usable_exclusive {
            return Err(PlanError::DiskTooSmallForGpt);
        }
        let root_lbas = self.root_bytes.div_ceil(sector);
        let root_end = efi_end
            .checked_add(root_lbas)
            .ok_or(PlanError::SizeOverflow)?;
        if root_end > last_usable_exclusive {
            return Err(PlanError::DiskTooSmallForGpt);
        }
        let root = PartitionRange {
            start_lba: efi_end,
            end_lba: root_end,
        };
        let root_size_bytes = root
            .size_bytes(self.target.logical_sector_size)
            .ok_or(PlanError::SizeOverflow)?;
        if root_size_bytes < MIN_ROOT_BYTES {
            return Err(PlanError::DiskTooSmallForGpt);
        }
        Ok(GptLayout {
            efi: PartitionRange {
                start_lba: efi_start,
                end_lba: efi_end,
            },
            root,
        })
    }

    /// Validate the proposed layout without opening or changing the device.
    ///
    /// # Errors
    /// Returns a [`PlanError`] when the device path, capacity, or partition sizes are invalid.
    pub fn validate(&self) -> Result<(), PlanError> {
        if !is_direct_dev_node(&self.target.device_path) {
            return Err(PlanError::InvalidDevicePath);
        }
        if self.target.size_bytes == 0 {
            return Err(PlanError::UnknownDiskCapacity);
        }
        let sector = u64::from(self.target.logical_sector_size);
        if !matches!(sector, 512 | 4096) {
            return Err(PlanError::UnsupportedLogicalSectorSize);
        }
        if !self.target.size_bytes.is_multiple_of(sector) {
            return Err(PlanError::DiskCapacityNotSectorAligned);
        }

        // Check arithmetic before minimum sizes so overflow is never masked by
        // a secondary validation error on either partition.
        let required = self
            .efi_bytes
            .checked_add(self.root_bytes)
            .ok_or(PlanError::SizeOverflow)?;

        if self.efi_bytes < MIN_EFI_BYTES {
            return Err(PlanError::EfiPartitionTooSmall);
        }
        if self.root_bytes < MIN_ROOT_BYTES {
            return Err(PlanError::RootPartitionTooSmall);
        }
        if required > self.target.size_bytes {
            return Err(PlanError::PartitionsExceedDisk);
        }
        Ok(())
    }
}

fn align_up(value: u64, alignment: u64) -> Option<u64> {
    if alignment == 0 {
        return None;
    }
    let remainder = value % alignment;
    if remainder == 0 {
        Some(value)
    } else {
        value.checked_add(alignment - remainder)
    }
}

fn is_direct_dev_node(path: &Path) -> bool {
    let mut components = path.components();
    matches!(components.next(), Some(Component::RootDir))
        && matches!(components.next(), Some(Component::Normal(name)) if name == "dev")
        && matches!(components.next(), Some(Component::Normal(_)))
        && components.next().is_none()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn valid_plan() -> InstallPlan {
        InstallPlan {
            target: InstallTarget {
                device_path: PathBuf::from("/dev/nvme0n1"),
                size_bytes: 64 * 1024 * 1024 * 1024,
                logical_sector_size: 512,
            },
            efi_bytes: MIN_EFI_BYTES,
            root_bytes: 32 * 1024 * 1024 * 1024,
        }
    }

    #[test]
    fn accepts_valid_uefi_layout() {
        assert_eq!(valid_plan().validate(), Ok(()));
    }

    #[test]
    fn creates_aligned_gpt_ranges_and_reserves_backup_metadata() {
        let plan = valid_plan();
        let layout = plan.gpt_layout().expect("valid GPT layout");
        assert_eq!(layout.efi.start_lba * 512 % GPT_ALIGNMENT_BYTES, 0);
        assert_eq!(layout.root.start_lba * 512 % GPT_ALIGNMENT_BYTES, 0);
        assert_eq!(layout.efi.size_bytes(512), Some(MIN_EFI_BYTES));
        assert_eq!(layout.efi.end_lba, layout.root.start_lba);
        assert_eq!(layout.root.size_bytes(512), Some(plan.root_bytes));
        assert!(
            layout
                .root
                .size_bytes(512)
                .is_some_and(|size| size >= MIN_ROOT_BYTES)
        );
    }

    #[test]
    fn creates_correct_geometry_for_4kn_disks() {
        let mut plan = valid_plan();
        plan.target.logical_sector_size = 4096;
        let layout = plan.gpt_layout().expect("4Kn GPT layout");
        assert_eq!(layout.efi.start_lba * 4096 % GPT_ALIGNMENT_BYTES, 0);
        assert_eq!(layout.root.start_lba * 4096 % GPT_ALIGNMENT_BYTES, 0);
        assert_eq!(layout.efi.size_bytes(4096), Some(MIN_EFI_BYTES));
        assert_eq!(layout.root.size_bytes(4096), Some(plan.root_bytes));
        assert!(
            layout
                .root
                .size_bytes(4096)
                .is_some_and(|size| size >= MIN_ROOT_BYTES)
        );
    }

    #[test]
    fn rejects_unsupported_logical_sector_size() {
        let mut plan = valid_plan();
        plan.target.logical_sector_size = 1024;
        assert_eq!(
            plan.gpt_layout(),
            Err(PlanError::UnsupportedLogicalSectorSize)
        );
    }

    #[test]
    fn rejects_disk_capacity_not_aligned_to_logical_sector_size() {
        let mut plan = valid_plan();
        plan.target.logical_sector_size = 4096;
        plan.target.size_bytes -= 512;
        assert_eq!(
            plan.validate(),
            Err(PlanError::DiskCapacityNotSectorAligned)
        );
    }

    #[test]
    fn rejects_disk_that_cannot_fit_gpt_metadata_and_partitions() {
        let mut plan = valid_plan();
        plan.target.size_bytes = MIN_EFI_BYTES + MIN_ROOT_BYTES + GPT_ALIGNMENT_BYTES;
        plan.efi_bytes = MIN_EFI_BYTES;
        plan.root_bytes = MIN_ROOT_BYTES;
        assert_eq!(plan.gpt_layout(), Err(PlanError::DiskTooSmallForGpt));
    }

    #[test]
    fn root_partition_uses_requested_size_instead_of_all_remaining_disk_space() {
        let mut plan = valid_plan();
        plan.root_bytes = 16 * 1024 * 1024 * 1024;
        let layout = plan.gpt_layout().expect("valid GPT layout");
        assert_eq!(layout.root.size_bytes(512), Some(plan.root_bytes));
        assert!(layout.root.end_lba < plan.target.size_bytes / 512 - 33);
    }

    #[test]
    fn rejects_layout_when_requested_root_does_not_fit_before_backup_gpt() {
        let mut plan = valid_plan();
        plan.target.size_bytes = MIN_EFI_BYTES + MIN_ROOT_BYTES + GPT_ALIGNMENT_BYTES;
        plan.efi_bytes = MIN_EFI_BYTES;
        plan.root_bytes = MIN_ROOT_BYTES;
        assert_eq!(plan.gpt_layout(), Err(PlanError::DiskTooSmallForGpt));
    }

    #[test]
    fn partition_range_size_rejects_reversed_ranges_and_overflow() {
        let reversed = PartitionRange {
            start_lba: 10,
            end_lba: 9,
        };
        assert_eq!(reversed.sectors(), None);
        assert_eq!(reversed.size_bytes(512), None);

        let overflowing = PartitionRange {
            start_lba: 0,
            end_lba: u64::MAX,
        };
        assert_eq!(overflowing.size_bytes(u32::MAX), None);
    }

    #[test]
    fn align_up_checks_overflow() {
        assert_eq!(align_up(2049, 2048), Some(4096));
        assert_eq!(align_up(u64::MAX, 2048), None);
    }

    #[test]
    fn rejects_paths_that_are_not_direct_dev_nodes() {
        for path in [
            "/dev/../sda",
            "/dev/disk/by-id/example",
            "/etc/sda",
            "/dev/",
        ] {
            let mut plan = valid_plan();
            plan.target.device_path = PathBuf::from(path);
            assert_eq!(plan.validate(), Err(PlanError::InvalidDevicePath), "{path}");
        }
    }

    #[test]
    fn rejects_unknown_capacity_and_small_partitions() {
        let mut plan = valid_plan();
        plan.target.size_bytes = 0;
        assert_eq!(plan.validate(), Err(PlanError::UnknownDiskCapacity));

        let mut plan = valid_plan();
        plan.efi_bytes = MIN_EFI_BYTES - 1;
        assert_eq!(plan.validate(), Err(PlanError::EfiPartitionTooSmall));

        let mut plan = valid_plan();
        plan.root_bytes = MIN_ROOT_BYTES - 1;
        assert_eq!(plan.validate(), Err(PlanError::RootPartitionTooSmall));
    }

    #[test]
    fn rejects_partition_sizes_larger_than_disk() {
        let mut plan = valid_plan();
        plan.target.size_bytes = MIN_EFI_BYTES + MIN_ROOT_BYTES - 512;
        plan.efi_bytes = MIN_EFI_BYTES;
        plan.root_bytes = MIN_ROOT_BYTES;
        assert_eq!(plan.validate(), Err(PlanError::PartitionsExceedDisk));
    }

    #[test]
    fn detects_size_overflow() {
        let mut plan = valid_plan();
        plan.efi_bytes = u64::MAX;
        plan.root_bytes = 1;
        assert_eq!(plan.validate(), Err(PlanError::SizeOverflow));
    }
}
