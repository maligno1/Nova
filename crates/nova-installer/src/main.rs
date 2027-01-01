//! Safe discovery command for the NOVA installer.

use nova_installer::enumerate_block_devices;

fn main() {
    println!("NOVA Installer — disk discovery (read-only)");
    println!("============================================");
    match enumerate_block_devices() {
        Ok(devices) if devices.is_empty() => println!("No block devices detected."),
        Ok(devices) => {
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
        }
        Err(error) => {
            eprintln!("Could not enumerate /sys/class/block: {error}");
            std::process::exit(1);
        }
    }
    println!();
    println!("Safety: inventory only. No disks were opened for writing or changed.");
}
