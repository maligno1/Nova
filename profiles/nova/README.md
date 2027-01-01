# NOVA Archiso profile

This is the initial AMD x86_64 live-image profile. It provides an Arch Linux base with Mesa/RADV, firmware, PipeWire, Spanish console defaults, UEFI boot entries, a live TTY and the Rust-based `nova-doctor` hardware diagnostic utility.

Build on an Arch Linux host with `archiso` and Rust/Cargo installed:

```bash
sudo bash scripts/build-iso.sh
```

The build script compiles `nova-doctor` and includes it in the live environment. The resulting ISO is an engineering image for hardware bring-up, not a stable release or installable NOVA desktop. Test it in a disposable VM first and retain backups before installing to hardware. See [ISO validation](../../docs/testing/iso-validation.md).
