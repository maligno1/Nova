//! Read-only hardware and graphics diagnostics for NOVA OS.

use std::{env, fs, path::Path, process::Command};

fn main() {
    println!("NOVA Doctor {}", env!("CARGO_PKG_VERSION"));
    println!("==============================");
    print_os_information();
    print_gpu_information();
    print_drm_connectors();
    print_vulkan_information();
    println!();
    println!(
        "HDR10 / VRR: not certified by this diagnostic. End-to-end support requires compositor and monitor testing."
    );
}

fn print_os_information() {
    println!("\nSystem");
    let kernel = read_trimmed("/proc/sys/kernel/osrelease").unwrap_or_else(|| "unknown".into());
    println!("  Kernel: {kernel}");
    let pretty_name = fs::read_to_string("/etc/os-release")
        .ok()
        .and_then(|contents| {
            contents.lines().find_map(|line| {
                line.strip_prefix("PRETTY_NAME=")
                    .map(|value| value.trim_matches('"').to_owned())
            })
        })
        .unwrap_or_else(|| "unknown".into());
    println!("  OS: {pretty_name}");
}

fn print_gpu_information() {
    println!("\nGraphics devices");
    let drm_root = Path::new("/sys/class/drm");
    let Ok(entries) = fs::read_dir(drm_root) else {
        println!("  /sys/class/drm is unavailable");
        return;
    };

    let mut found = false;
    for entry in entries.flatten() {
        let name = entry.file_name().to_string_lossy().into_owned();
        if !is_card_device(&name) {
            continue;
        }
        let device = entry.path().join("device");
        let Some(vendor) = read_trimmed(device.join("vendor")) else {
            continue;
        };
        found = true;
        let device_id = read_trimmed(device.join("device")).unwrap_or_else(|| "unknown".into());
        let driver = fs::read_link(device.join("driver"))
            .ok()
            .and_then(|path| {
                path.file_name()
                    .map(|value| value.to_string_lossy().into_owned())
            })
            .unwrap_or_else(|| "unknown".into());
        let vendor_name = if vendor.eq_ignore_ascii_case("0x1002") {
            "AMD"
        } else {
            "other/unknown"
        };
        println!("  {name}: {vendor_name} vendor={vendor} device={device_id} driver={driver}");
    }
    if !found {
        println!("  No DRM graphics device could be identified.");
    }
}

fn print_drm_connectors() {
    println!("\nDRM connectors");
    let Ok(entries) = fs::read_dir("/sys/class/drm") else {
        println!("  No DRM connector information available.");
        return;
    };
    let mut found = false;
    for entry in entries.flatten() {
        let name = entry.file_name().to_string_lossy().into_owned();
        if !name.contains('-') || !name.starts_with("card") {
            continue;
        }
        let Some(status) = read_trimmed(entry.path().join("status")) else {
            continue;
        };
        found = true;
        let modes = read_trimmed(entry.path().join("modes")).unwrap_or_default();
        let mode_count = modes.lines().count();
        println!("  {name}: {status} ({mode_count} reported modes)");
    }
    if !found {
        println!("  No connector status files found.");
    }
}

fn print_vulkan_information() {
    println!("\nVulkan");
    if !command_exists("vulkaninfo") {
        println!("  vulkaninfo is not installed.");
        return;
    }
    match Command::new("vulkaninfo").arg("--summary").output() {
        Ok(output) if output.status.success() => {
            let summary = String::from_utf8_lossy(&output.stdout);
            for line in summary.lines().take(12) {
                println!("  {line}");
            }
        }
        Ok(output) => println!("  vulkaninfo exited with status {}", output.status),
        Err(error) => println!("  Could not run vulkaninfo: {error}"),
    }
}

fn command_exists(command: &str) -> bool {
    env::var_os("PATH")
        .as_deref()
        .is_some_and(|paths| env::split_paths(paths).any(|path| path.join(command).is_file()))
}

fn read_trimmed(path: impl AsRef<Path>) -> Option<String> {
    fs::read_to_string(path)
        .ok()
        .map(|value| value.trim().to_owned())
}

fn is_card_device(name: &str) -> bool {
    name.strip_prefix("card").is_some_and(|suffix| {
        !suffix.is_empty() && suffix.chars().all(|character| character.is_ascii_digit())
    })
}

#[cfg(test)]
mod tests {
    use super::is_card_device;

    #[test]
    fn recognizes_only_primary_drm_card_nodes() {
        assert!(is_card_device("card0"));
        assert!(is_card_device("card12"));
        assert!(!is_card_device("card0-DP-1"));
        assert!(!is_card_device("renderD128"));
        assert!(!is_card_device("card"));
    }
}
