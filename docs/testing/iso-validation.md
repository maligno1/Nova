# ISO validation checklist

The CI image is an engineering live image, not an installer release. Do not install it over a real disk until the installer, disk safety checks and recovery path exist.

## Build

On Arch Linux, install `archiso` and Rust/Cargo, then run:

```bash
sudo bash scripts/build-iso.sh
```

The output is written to `out/`. The GitHub Actions workflow can also be started manually and retains its ISO and checksum artifacts for 30 days.

## First-pass UEFI test

Use a disposable VM with UEFI firmware (OVMF), at least 4 GiB RAM and 2 CPU cores. Attach the ISO as a virtual optical drive. Confirm:

- UEFI systemd-boot menu appears and the NOVA entry is selectable.
- The live kernel and initramfs load without errors.
- The system reaches the live TTY and the configured Spanish keyboard layout is active.
- AMDGPU initializes on an AMD GPU; Mesa and RADV packages are present.
- NetworkManager can bring up networking.
- PipeWire packages are installed; audio routing still requires runtime validation.
- Reboot and shutdown work.

## Physical AMD validation

Record GPU PCI ID, kernel version, Mesa version, monitor model, connector, EDID, refresh rates and logs. Validate HDMI/DisplayPort output, multi-monitor behavior, suspend/resume, audio, Vulkan and game workloads. HDR and VRR are not considered supported until the full display path has been verified with suitable hardware and test patterns.

Run `nova-doctor` from the live TTY to collect a read-only summary of the kernel, AMD DRM devices, connector states and Vulkan information. Capture logs with `journalctl -b`, `dmesg`, `vulkaninfo --summary` and `modetest -c` where applicable. Keep test results with the exact ISO SHA-256 and Git commit.
