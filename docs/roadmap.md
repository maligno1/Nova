# NOVA OS — Roadmap

This roadmap is staged to reduce risk. Dates are intentionally omitted until the build and hardware test infrastructure exists.

## Phase 0 — Repository and engineering foundation

- [x] Establish project definition and architecture.
- [x] Record AMD-first platform decisions.
- [ ] Select and publish project license.
- [ ] Add contribution guide and code of conduct.
- [ ] Add CI for Rust formatting, clippy, tests, and documentation.
- [ ] Add reproducible Archiso build environment.

**Exit criteria:** clean repository, documented decisions, and automated checks.

## Phase 1 — Bootable base image

- [ ] Create Archiso profile for x86_64.
- [ ] Include AMDGPU/Mesa/RADV/Vulkan userspace and required firmware.
- [ ] Configure UEFI boot with systemd-boot.
- [ ] Boot to a diagnostic TTY on target AMD hardware.
- [ ] Verify networking, storage, audio, and GPU detection.
- [ ] Publish checksums and build instructions.

**Exit criteria:** repeatably buildable and bootable live ISO. No claim of a complete desktop yet.

## Phase 2 — Wayland compositor prototype

- [ ] Create Rust workspace and Smithay compositor crate.
- [ ] Start a Wayland session on DRM/KMS.
- [ ] Enumerate outputs and input devices.
- [ ] Display and manage basic client surfaces.
- [ ] Implement focus, close, move, resize, and basic workspace behavior.
- [ ] Add crash-safe logging and session restart behavior.

**Exit criteria:** stable basic session on supported AMD hardware.

## Phase 3 — NOVA Shell

- [ ] Panel and status area.
- [ ] Dock and application launcher.
- [ ] Overview and workspace switcher.
- [ ] Notifications and quick settings.
- [ ] Session and power controls.
- [ ] Accessibility, keyboard navigation, and HiDPI support.

**Exit criteria:** daily-usable desktop shell.

## Phase 4 — First-party applications

- [ ] Settings and control center.
- [ ] Display configuration frontend.
- [ ] File manager.
- [ ] Terminal.
- [ ] Software center.
- [ ] System update frontend.

**Exit criteria:** core desktop workflows available without requiring another desktop environment.

## Phase 5 — Advanced display and gaming

- [ ] Color-management architecture and tests.
- [ ] HDR output pipeline and metadata validation.
- [ ] VRR/FreeSync scheduling and presentation validation.
- [ ] Multi-monitor, mixed refresh rate, and HiDPI testing.
- [ ] Vulkan, Steam, Proton, and Gamescope integration testing.

**Exit criteria:** publish a hardware compatibility matrix; mark HDR/VRR supported only for tested combinations.

## Phase 6 — Installer and release

- [ ] Integrate and brand installer.
- [ ] Partitioning, encryption, bootloader, user creation, and recovery tests.
- [ ] Secure defaults and update strategy.
- [ ] End-to-end installation tests on UEFI systems.
- [ ] Release notes, checksums, signatures, and upgrade documentation.

**Exit criteria:** installable full ISO with documented hardware support and recovery path.
