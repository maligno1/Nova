# NOVA Desktop — first graphical prototype

Status: implementation plan; no graphical desktop is claimed to exist yet.

## Goal

Deliver the first real NOVA graphical session in two steps:

1. A nested development compositor that runs as a window inside an existing Linux desktop. This allows rapid iteration without replacing the host session.
2. A native DRM/udev session for the live ISO, enabled only after input, rendering, VT/session handling and recovery are validated.

## Compositor foundation

Use Smithay 0.7.1, pinned to the upstream release. The upstream Anvil compositor is the reference implementation for backend initialization, Wayland protocol delegation, input routing, output rendering and the event loop. NOVA must not present an unmodified Anvil build as its own finished desktop.

Initial backend: Winit (nested). Native backend: DRM/udev with libseat/logind when the nested prototype is stable.

## First NOVA-owned shell

The first visible NOVA shell should provide:
- NOVA-branded background and panel.
- Clock and session status.
- Application launcher.
- Window list and basic focus/close behavior.
- Terminal launch.
- NOVA Doctor integration.

Shell surfaces should use Wayland layer-shell where supported, with a documented fallback while the shell toolkit is being selected.

## Engineering sequence

1. Pin Smithay 0.7.1 and document enabled Cargo features.
2. Bring up a nested Wayland compositor and verify it creates a socket and accepts a test client.
3. Add xdg-shell toplevel lifecycle, focus and keyboard/pointer input.
4. Add NOVA shell surfaces and application launching.
5. Add DRM/udev backend and session management.
6. Package the compositor, shell and session into Archiso.
7. Test in a VM, then on AMD hardware; record logs and exact versions.

## Acceptance criteria

A prototype is only called functional when:
- It starts without panic and reports the selected backend.
- A Wayland client can connect and display a window.
- Keyboard and pointer input reach the client.
- The compositor exits cleanly and releases its session resources.
- The live ISO starts the intended NOVA session without requiring a pre-existing desktop.

HDR10, VRR/FreeSync, color management, XWayland and an installer remain out of scope until individually implemented and tested.

## Upstream reference

Smithay 0.7.1 Anvil source: https://github.com/Smithay/smithay/tree/v0.7.1/anvil

Anvil is an engineering reference, not a substitute for NOVA's own shell, branding, integration or validation.
