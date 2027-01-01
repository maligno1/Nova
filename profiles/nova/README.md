# NOVA Archiso profile

This is the initial AMD x86_64 live-image profile. It provides an Arch Linux base with Mesa/RADV, firmware, PipeWire and common system utilities. It is **not yet the finished NOVA desktop or installer**: compositor and shell development remain in progress.

Build on an Arch Linux host with archiso installed:

```bash
sudo mkarchiso -v -w /var/tmp/nova-work -o ./out ./profiles/nova
```

The resulting ISO is an engineering image for hardware bring-up, not a stable release. Test it in a VM first and retain backups before installing to hardware.
