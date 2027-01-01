# NOVA OS — Architecture

## 1. Product definition

NOVA OS is an Arch Linux-based distribution with an original desktop environment. The desktop's user-facing components and compositor are intended to be implemented in Rust. The Linux kernel, Mesa, firmware, system services, and established low-level libraries remain their upstream projects; NOVA integrates rather than rewrites them.

## 2. System layers

1. **Base system** — Arch Linux packages, systemd, pacman, initramfs, UEFI boot.
2. **Hardware enablement** — AMDGPU kernel driver, linux-firmware, Mesa, RADV, Vulkan, libinput, udev.
3. **Display server** — Wayland compositor built on Smithay, DRM/KMS, GBM/EGL or Vulkan where supported.
4. **Desktop shell** — panel, dock, overview, notifications, launcher, session management.
5. **First-party applications** — settings, file manager, terminal, display control center, software center.
6. **Distribution tooling** — Archiso profiles, installer integration, update and recovery documentation.

## 3. Rust workspace direction

Proposed workspace crates (to be created as implementation begins):

- `nova-compositor` — Smithay-based Wayland compositor and session.
- `nova-shell` — desktop shell and workspace UI.
- `nova-panel` — panel, status area, and quick settings.
- `nova-dock` — application launcher and task management.
- `nova-settings` — settings application and configuration service.
- `nova-display` — display discovery and display configuration UI.
- `nova-files` — file manager.
- `nova-terminal` — terminal emulator.
- `nova-store` — application discovery and installation frontend.
- `nova-ipc` — versioned internal IPC types and interfaces.
- `nova-session` — login session startup and lifecycle.

Crates should remain independently testable. Shared APIs should be versioned and documented rather than relying on hidden cross-process assumptions.

## 4. Compositor responsibilities

The compositor owns:

- DRM/KMS device and output lifecycle.
- Wayland protocol globals and client surfaces.
- Input routing and seat management.
- Window placement, focus, workspaces, and rendering.
- Frame scheduling and presentation feedback.
- Output color capabilities and presentation modes where the stack supports them.
- Secure handling of privileged display and session operations.

The shell is a Wayland client, not a privileged part of the compositor. This separation allows shell restarts without terminating the display server.

## 5. Graphics and display strategy

Initial target: AMDGPU on x86_64 with Mesa/RADV. Use upstream kernel and Mesa interfaces. HDR requires a complete color-management and output pipeline, including transfer functions, metadata where applicable, and correct application/compositor behavior. VRR requires compatible monitor, GPU, connector, kernel/driver, compositor scheduling, and fullscreen/window policy. Both features need test matrices and real hardware validation.

## 6. Configuration and IPC

- Store user configuration under XDG-compliant paths.
- Use typed, versioned IPC.
- Avoid running desktop components as root.
- Keep privileged system operations behind narrowly scoped system services or existing system APIs.
- Provide safe defaults and recovery to a known-good session.

## 7. Quality gates

A feature is not complete merely because it compiles. Each milestone must include formatting, linting, unit/integration tests, startup logs, and hardware validation where required. HDR and VRR claims must identify the tested GPU, kernel, Mesa version, monitor, connection, and mode.
