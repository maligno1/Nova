# NOVA OS 0.1 Preview — AMD x86_64

This profile builds an experimental Arch Linux live image for AMD-focused x86_64 systems.

## What this preview contains

- UEFI live boot using systemd-boot.
- Arch Linux base, Linux kernel, AMD firmware and AMD microcode.
- Mesa, RADV/Vulkan utilities and VA-API Mesa driver.
- PipeWire audio stack and NetworkManager packages.
- Spanish (Mexico) console locale.
- Read-only `nova-doctor` hardware diagnostics.

## Important limitations

This preview is an engineering/live-boot image, **not a finished NOVA desktop**. The NOVA Wayland compositor and shell are still under development and are not started by this image. It currently provides a live console environment for early hardware bring-up.

HDR10, VRR/FreeSync, a graphical installer and persistent installation are not claimed as supported. Package presence is not proof of end-to-end functionality. Do not install to or repartition a disk using this preview.

## Build

On an Arch Linux host with `archiso` and Rust/Cargo installed:

```bash
sudo bash scripts/build-iso.sh
```

GitHub Actions builds the image when the ISO workflow or profile inputs change, and also supports manual dispatch. The resulting artifact includes the ISO and its SHA-256 checksum. A successful build does not prove physical-hardware boot; test in a disposable UEFI VM first and then on non-critical hardware.

See [ISO validation](../../docs/testing/iso-validation.md).
