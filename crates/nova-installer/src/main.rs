//! Safe disk discovery and installation-plan preview for NOVA.

use std::{
    env,
    io::{self, Write},
    process::ExitCode,
};

use nova_installer::{
    BlockDevice, GPT_ALIGNMENT_BYTES, InstallPlan, InstallTarget, MIN_EFI_BYTES,
    enumerate_block_devices,
};

fn main() -> ExitCode {
    let args: Vec<_> = env::args_os().skip(1).collect();
    let devices = match enumerate_block_devices() {
        Ok(devices) => devices,
        Err(error) => {
            eprintln!("NOVA Installer: could not enumerate /sys/class/block: {error}");
            return ExitCode::FAILURE;
        }
    };

    if args.first().is_some_and(|arg| arg == "--plan") {
        if args.len() != 2 {
            eprintln!("Usage: nova-installer --plan /dev/DEVICE");
            return ExitCode::from(2);
        }
        return preview_plan(&devices, args.get(1).map(std::path::PathBuf::from));
    }
    if args.first().is_some_and(|arg| arg == "--interactive") && args.len() == 1 {
        return interactive_preview(&devices);
    }
    if !args.is_empty() {
        eprintln!("Usage: nova-installer [--interactive | --plan /dev/DEVICE]");
        return ExitCode::from(2);
    }

    print_inventory(&devices);
    println!();
    println!("Preview a proposed UEFI layout with: nova-installer --plan /dev/DEVICE");
    println!("Start the guided, non-destructive preview with: nova-installer --interactive");
    println!("Safety: discovery only. No disks were opened for writing or changed.");
    ExitCode::SUCCESS
}

fn print_inventory(devices: &[BlockDevice]) {
    println!("NOVA Installer — disk discovery (read-only)");
    println!("============================================");
    if devices.is_empty() {
        println!("No block devices detected.");
    }
    for device in devices {
        let gib = device.size_bytes / 1_073_741_824;
        let tenths = (device.size_bytes % 1_073_741_824) * 10 / 1_073_741_824;
        let model = device.model.as_deref().unwrap_or("model unavailable");
        let removable = if device.removable {
            "removable"
        } else {
            "fixed/unknown"
        };
        let sector = if device.logical_sector_size == 0 {
            "unknown".to_owned()
        } else {
            format!("{} B", device.logical_sector_size)
        };
        let mount_status = if device.mounted {
            "IN USE — PROTECTED"
        } else {
            "not mounted"
        };
        println!(
            "{}  {gib}.{tenths} GiB  {}  {}  {}  logical sector: {sector}  {mount_status}",
            device.device_path.display(),
            model,
            removable,
            device.name
        );
    }
}

fn interactive_preview(devices: &[BlockDevice]) -> ExitCode {
    print_inventory(devices);
    if devices.is_empty() {
        eprintln!("No disk is available to preview.");
        return ExitCode::FAILURE;
    }

    println!();
    println!("Select a disk by its list number. This step does not modify any disk.");
    for (index, device) in devices.iter().enumerate() {
        println!("  {}. {}", index + 1, device.device_path.display());
    }
    print!("Disk number (or q to cancel): ");
    if io::stdout().flush().is_err() {
        return ExitCode::FAILURE;
    }

    let mut selection = String::new();
    if io::stdin().read_line(&mut selection).is_err() {
        eprintln!("Could not read disk selection.");
        return ExitCode::FAILURE;
    }
    let selection = selection.trim();
    if selection.eq_ignore_ascii_case("q") {
        println!("Cancelled. No disks were changed.");
        return ExitCode::SUCCESS;
    }
    let Some(index) = parse_selection(selection, devices.len()) else {
        eprintln!("Invalid selection. No disks were changed.");
        return ExitCode::from(2);
    };

    let device = &devices[index];
    println!();
    println!("Selected disk: {}", device.device_path.display());
    println!(
        "Model: {}",
        device.model.as_deref().unwrap_or("model unavailable")
    );
    println!("Capacity: {} bytes", device.size_bytes);
    println!("The following layout is only a preview; nothing will be written.");
    preview_plan(devices, Some(device.device_path.clone()))
}

fn preview_root_bytes(disk_size_bytes: u64) -> Option<u64> {
    // Reserve 3 MiB beyond the EFI partition for GPT headers, entry arrays,
    // and the 1 MiB alignment boundaries on both supported sector sizes.
    let reserved_bytes = MIN_EFI_BYTES.checked_add(3 * GPT_ALIGNMENT_BYTES)?;
    disk_size_bytes.checked_sub(reserved_bytes)
}

fn parse_selection(value: &str, device_count: usize) -> Option<usize> {
    let number = value.trim().parse::<usize>().ok()?;
    if number == 0 || number > device_count {
        return None;
    }
    Some(number - 1)
}

fn preview_plan(devices: &[BlockDevice], requested: Option<std::path::PathBuf>) -> ExitCode {
    let Some(path) = requested else {
        eprintln!("Missing device path. Usage: nova-installer --plan /dev/DEVICE");
        return ExitCode::from(2);
    };
    let Some(device) = devices.iter().find(|device| device.device_path == path) else {
        eprintln!(
            "Device is not present in the whole-disk inventory: {}",
            path.display()
        );
        return ExitCode::FAILURE;
    };
    if device.mounted {
        eprintln!(
            "Refusing to plan installation: {} backs a mounted filesystem or active swap and is protected.",
            device.device_path.display()
        );
        return ExitCode::FAILURE;
    }
    let Some(root_bytes) = preview_root_bytes(device.size_bytes) else {
        eprintln!(
            "Selected disk is too small for the EFI partition, GPT metadata and alignment reserve."
        );
        return ExitCode::FAILURE;
    };

    let plan = InstallPlan {
        target: InstallTarget {
            device_path: device.device_path.clone(),
            size_bytes: device.size_bytes,
            logical_sector_size: device.logical_sector_size,
        },
        efi_bytes: MIN_EFI_BYTES,
        root_bytes,
    };
    if let Err(error) = plan.validate() {
        eprintln!("Cannot create installation plan: {error}");
        return ExitCode::FAILURE;
    }

    println!("NOVA OS — proposed UEFI installation layout");
    println!("===========================================");
    println!("Target: {}", plan.target.device_path.display());
    println!("Disk capacity: {} bytes", plan.target.size_bytes);
    println!("EFI System Partition: {} bytes", plan.efi_bytes);
    let layout = match plan.gpt_layout() {
        Ok(layout) => layout,
        Err(error) => {
            eprintln!("Cannot calculate GPT partition geometry: {error}");
            return ExitCode::FAILURE;
        }
    };
    println!(
        "Logical sector size: {} bytes",
        plan.target.logical_sector_size
    );
    println!("GPT alignment: 1 MiB");
    let Some(efi_size_bytes) = layout.efi.size_bytes(plan.target.logical_sector_size) else {
        eprintln!("Cannot calculate EFI partition size without overflow.");
        return ExitCode::FAILURE;
    };
    let Some(root_size_bytes) = layout.root.size_bytes(plan.target.logical_sector_size) else {
        eprintln!("Cannot calculate root partition size without overflow.");
        return ExitCode::FAILURE;
    };
    println!(
        "EFI System Partition: LBA {}..{} ({} bytes)",
        layout.efi.start_lba, layout.efi.end_lba, efi_size_bytes
    );
    println!(
        "NOVA root partition: LBA {}..{} ({} bytes)",
        layout.root.start_lba, layout.root.end_lba, root_size_bytes
    );
    println!("Backup GPT metadata: reserved according to logical sector size");
    println!();
    println!("PREVIEW ONLY: no partition table or filesystem has been changed.");
    println!("A future installer stage must show this summary and obtain explicit confirmation.");
    ExitCode::SUCCESS
}

#[cfg(test)]
mod tests {
    use super::{parse_selection, preview_root_bytes};
    use nova_installer::{InstallPlan, InstallTarget, MIN_EFI_BYTES};
    use std::path::PathBuf;

    #[test]
    fn preview_root_size_leaves_room_for_gpt_metadata_on_512n_and_4kn() {
        let disk_size_bytes = 64 * 1024 * 1024 * 1024;
        let root_bytes = preview_root_bytes(disk_size_bytes).expect("sufficient disk capacity");

        for logical_sector_size in [512, 4096] {
            let plan = InstallPlan {
                target: InstallTarget {
                    device_path: PathBuf::from("/dev/nvme0n1"),
                    size_bytes: disk_size_bytes,
                    logical_sector_size,
                },
                efi_bytes: MIN_EFI_BYTES,
                root_bytes,
            };
            assert!(
                plan.gpt_layout().is_ok(),
                "preview must fit for {logical_sector_size}-byte sectors"
            );
        }
    }

    #[test]
    fn preview_root_size_rejects_disks_without_metadata_reserve() {
        assert_eq!(preview_root_bytes(MIN_EFI_BYTES), None);
    }

    #[test]
    fn accepts_only_one_based_selections_in_range() {
        assert_eq!(parse_selection("1", 3), Some(0));
        assert_eq!(parse_selection("3", 3), Some(2));
        assert_eq!(parse_selection("0", 3), None);
        assert_eq!(parse_selection("4", 3), None);
        assert_eq!(parse_selection("abc", 3), None);
        assert_eq!(parse_selection("-1", 3), None);
        assert_eq!(parse_selection("1 ", 3), Some(0));
    }
}
