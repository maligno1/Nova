# NOVA OS

NOVA OS is an AMD x86-64 Linux distribution built around an original desktop environment written in Rust.

The long-term goal is a Wayland-native desktop with a first-party compositor and shell, HDR and VRR support, and a complete installable ISO based on Arch Linux.

> **Status:** Early foundation. The repository now contains a Rust workspace and an initial Archiso profile, but no finished desktop or installable release ISO.

## Project principles

- First-party desktop components written in Rust.
- Wayland-native architecture; no KDE Plasma or GNOME dependency.
- AMD graphics as the initial hardware target.
- HDR10, color management, and VRR/FreeSync treated as core engineering goals.
- Reproducible builds, documented decisions, and hardware-based validation.
- Spanish as the initial project language.

## Initial platform

- Base: Arch Linux / Archiso
- Architecture: x86_64 (AMD-focused)
- Graphics stack: Linux kernel, Mesa, AMDGPU, RADV, Vulkan
- Display protocol: Wayland
- Compositor foundation: Smithay (integration pending)
- Audio: PipeWire
- Boot: UEFI with systemd-boot
- Installer: not implemented yet; Calamares remains an option to evaluate

## Repository map

- `crates/nova-core` — shared platform and session types
- `crates/nova-compositor` — compositor bootstrap (Smithay backend pending)
- `crates/nova-session` — separate session launcher
- `profiles/nova` — initial Archiso AMD x86_64 profile
- `docs/architecture.md` — system architecture and component boundaries
- `docs/roadmap.md` — phased implementation plan
- `docs/graphics.md` — AMD, Wayland, HDR, and VRR strategy

## Build checks

The Rust workspace is checked in GitHub Actions for formatting, Clippy, tests, and release compilation. The Archiso profile is an engineering starting point and must be built and boot-tested before it can be called a working image.

## Contributing

Design proposals and implementation changes should include their rationale, test evidence, hardware assumptions, and known limitations. Do not describe features as supported until they have been tested on real hardware.
