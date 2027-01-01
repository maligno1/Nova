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
}

/// Intended partition sizes for a first UEFI installation.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct InstallPlan {
    pub target: InstallTarget,
    pub efi_bytes: u64,
    pub root_bytes: u64,
}

/// Reasons an installation plan is rejected before any disk operation.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PlanError {
    InvalidDevicePath,
    UnknownDiskCapacity,
    EfiPartitionTooSmall,
    RootPartitionTooSmall,
    SizeOverflow,
    PartitionsExceedDisk,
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
        };
        f.write_str(message)
    }
}

impl std::error::Error for PlanError {}

impl InstallPlan {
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
        plan.target.size_bytes = MIN_EFI_BYTES + MIN_ROOT_BYTES - 1;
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
