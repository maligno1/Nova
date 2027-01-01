# NOVA OS

NOVA OS is an AMD x86-64 Linux distribution built around an original desktop environment written in Rust.

The long-term goal is a Wayland-native desktop with a first-party compositor and shell, HDR10 and VRR support, and a complete installable ISO based on Arch Linux.

> **Status:** Experimental engineering prototype. The Rust workspace includes a Smithay/Winit nested Wayland compositor. CI creates a real xdg-shell toplevel, attaches a shared-memory buffer, injects host pointer and keyboard events and checks client/toplevel teardown; the Xvfb test skips the final EGL host-window swap. It now renders mapped windows through Smithay Space (including their positions and stacking order), offsets newly opened windows and raises/focuses a window when clicked. It is not yet a complete desktop: full window lifecycle/stacking, the NOVA shell, native DRM/KMS session, and live-ISO integration remain in development; basic nested pointer motion and click forwarding are implemented. No HDR/VRR or complete installation support is claimed. The `nova-installer` crate currently provides a read-only inventory of whole block devices; it cannot partition, format, mount, or install the operating system.

## Principles

- First-party desktop components written in Rust.
- Wayland-native architecture; no KDE Plasma or GNOME dependency.
- AMD graphics as the initial hardware target.
- HDR10, color management and VRR/FreeSync as engineering goals, not advertised features until validated end-to-end.
- Reproducible builds, documented decisions and hardware-based validation.
- Spanish as the initial project language.

## Initial platform

- Base: Arch Linux / Archiso
- Architecture: x86_64, AMD-focused
- Graphics: Linux kernel, AMDGPU, Mesa, RADV and Vulkan
- Display protocol: Wayland
- Compositor foundation: Smithay 0.7.1 (nested prototype)
- Audio: PipeWire
- Boot: UEFI with systemd-boot
- Installer: early read-only disk inventory prototype; destructive installation workflow is not implemented

## Repository map

- `crates/nova-core` — shared platform and session types
- `crates/nova-compositor` — experimental Smithay/Winit nested Wayland compositor
- `crates/nova-session` — minimal separate compositor session launcher
- `crates/nova-doctor` — read-only AMD, DRM connector and Vulkan diagnostics
- `crates/nova-installer` — read-only whole-block-device inventory prototype
- `profiles/nova` — AMD x86_64 Archiso live profile
- `scripts/build-iso.sh` — local ISO build entry point
- `docs/desktop/implementation-plan.md` — first graphical prototype plan and acceptance criteria
- `docs/architecture.md` — component boundaries
- `docs/roadmap.md` — implementation phases
- `docs/graphics.md` — AMD, Wayland, HDR and VRR strategy
- `docs/decisions` — recorded technical decisions
- `docs/testing/iso-validation.md` — live-image validation procedure

## Build

On an Arch Linux build host with `archiso` and Rust/Cargo installed:

```bash
sudo bash scripts/build-iso.sh
```

Run `cargo run --release -p nova-doctor` on an Arch-based system for read-only hardware diagnostics. GitHub Actions checks Rust formatting, Clippy, tests and release compilation. The ISO workflow is manually dispatched and publishes a short-lived engineering artifact. Every ISO must be boot-tested before it is treated as usable.

## Development policy

Do not describe a feature as supported until its behavior has been tested. Record the exact commit, ISO SHA-256, kernel, Mesa version, GPU PCI ID, display model and test logs for hardware validation. Never run an installer against a real disk until destructive actions, partition review and recovery have been tested.
