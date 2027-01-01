# NOVA Archiso profile

This is the initial AMD x86_64 live-image profile. It provides an Arch Linux base with Mesa/RADV, firmware, PipeWire, a Spanish console layout, UEFI boot entries and a live TTY. It is **not yet the finished NOVA desktop or installer**: compositor and shell development remain in progress.

Build on an Arch Linux host with archiso installed:

```bash
sudo bash scripts/build-iso.sh
```

The resulting ISO is an engineering image for hardware bring-up, not a stable release. Test it in a disposable VM first and retain backups before installing to hardware. See [ISO validation](../../docs/testing/iso-validation.md).
