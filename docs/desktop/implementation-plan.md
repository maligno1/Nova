# NOVA Desktop — first graphical prototype

Status: experimental nested compositor prototype exists; a complete graphical desktop is not yet available.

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
3. Add xdg-shell toplevel lifecycle, focus and keyboard/pointer input. Basic nested toplevel registration/unmapping on destroy and pointer motion/click forwarding, keyboard input forwarding and pointer-axis scroll forwarding are implemented. CI uses a real C Wayland client to create an xdg toplevel, receive configure, attach a wl_shm buffer, then confirms an injected pointer click and keyboard key reach the focused client. CI validates input and window lifecycle; the renderer now obtains positioned/z-ordered elements from Smithay Space, but visible presentation and multi-window behavior still need a dedicated visual test.
4. Add NOVA shell surfaces and application launching.
5. Add DRM/udev backend and session management.
6. Package the compositor, shell and session into Archiso.
7. Test in a VM, then on AMD hardware; record logs and exact versions.

## Acceptance criteria

Current verified baseline: CI builds the compositor, starts it under Xvfb/software rendering, checks required globals, then runs a real C Wayland client through xdg-shell configure, wl_shm buffer attach/commit and disconnect. The Xvfb test sets NOVA_TEST_SKIP_SWAP=1 because this runner's EGL/X11 swap path returns EGL_BAD_SURFACE; the renderer still binds and renders, but CI does not verify presentation to the host window. Pointer click and keyboard key delivery are verified with xdotool; scroll-axis forwarding is implemented but does not yet have a dedicated integration assertion. Real hardware output remains unverified.\n\nA prototype is only called functionally interactive when:
- It starts without panic and reports the selected backend.
- A Wayland client can connect, create a toplevel and display a window.
- Keyboard and pointer input reach the correctly focused client.
- The compositor exits cleanly and releases its session resources.
- The live ISO starts the intended NOVA session without requiring a pre-existing desktop.

HDR10, VRR/FreeSync, color management, XWayland and an installer remain out of scope until individually implemented and tested.

## Upstream reference

Smithay 0.7.1 Anvil source: https://github.com/Smithay/smithay/tree/v0.7.1/anvil

Anvil is an engineering reference, not a substitute for NOVA's own shell, branding, integration or validation.
