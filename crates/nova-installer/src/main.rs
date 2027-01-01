//! Safe disk discovery and installation-plan preview for NOVA.

use std::{env, process::ExitCode};

use nova_installer::{InstallPlan, InstallTarget, MIN_EFI_BYTES, enumerate_block_devices};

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
        return preview_plan(&devices, args.get(1).map(std::path::PathBuf::from));
    }
    if !args.is_empty() {
        eprintln!("Usage: nova-installer [--plan /dev/DEVICE]");
        return ExitCode::from(2);
    }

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
        println!(
            "{}  {gib}.{tenths} GiB  {}  {}  {}",
            device.device_path.display(),
            model,
            removable,
            device.name
        );
    }
    println!();
    println!("Preview a proposed UEFI layout with: nova-installer --plan /dev/DEVICE");
    println!("Safety: discovery only. No disks were opened for writing or changed.");
    ExitCode::SUCCESS
}

fn preview_plan(
    devices: &[nova_installer::BlockDevice],
    requested: Option<std::path::PathBuf>,
) -> ExitCode {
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
    let Some(root_bytes) = device.size_bytes.checked_sub(MIN_EFI_BYTES) else {
        eprintln!("Selected disk is too small for the minimum EFI partition.");
        return ExitCode::FAILURE;
    };

    let plan = InstallPlan {
        target: InstallTarget {
            device_path: device.device_path.clone(),
            size_bytes: device.size_bytes,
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
    println!("NOVA root partition: {} bytes", plan.root_bytes);
    println!();
    println!("PREVIEW ONLY: no partition table or filesystem has been changed.");
    println!("A future installer stage must show this summary and obtain explicit confirmation.");
    ExitCode::SUCCESS
}
