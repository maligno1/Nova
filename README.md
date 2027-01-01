# NOVA OS

NOVA OS is an AMD x86-64 Linux distribution built around an original desktop environment written in Rust.

The long-term goal is a Wayland-native desktop with a first-party compositor and shell, HDR and VRR support, and a complete installable ISO based on Arch Linux.

> **Status:** Early foundation. This repository does not yet contain a bootable ISO or a production-ready desktop.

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
- Compositor foundation: Smithay
- Audio: PipeWire
- Boot: UEFI with systemd-boot
- Installer direction: Calamares, subject to integration and maintenance review

## Repository map

- `docs/architecture.md` — system architecture and component boundaries
- `docs/roadmap.md` — phased implementation plan
- `docs/graphics.md` — AMD, Wayland, HDR, and VRR strategy
- `LICENSE` — project license (to be selected)

## Development status

The first milestone is a minimal, testable Wayland compositor prototype that can start on AMD hardware, enumerate outputs, accept input, and manage a basic surface. HDR and VRR must be validated end-to-end; exposing a settings toggle alone does not count as support.

## Contributing

Design proposals and implementation changes should include their rationale, test evidence, hardware assumptions, and known limitations. Do not describe features as supported until they have been tested on real hardware.
