# AMD Graphics, HDR, and VRR Plan

## Initial hardware scope

NOVA's first graphics target is AMD x86_64 systems using the upstream AMDGPU kernel driver and Mesa userspace (including RADV for Vulkan). The exact GPU generation and monitor combinations must be recorded in test reports.

## Stack

- Linux kernel: AMDGPU DRM/KMS driver.
- Firmware: linux-firmware.
- OpenGL: Mesa.
- Vulkan: Mesa RADV.
- Display: DRM/KMS, GBM, Wayland protocols and compositor integration.
- Input: libinput.
- Diagnostics: kernel logs, DRM state, compositor logs, Vulkan/OpenGL capability tools.

## HDR

HDR is an end-to-end feature, not a desktop toggle. Work includes:

1. Discover connector, monitor, and plane capabilities.
2. Define an internal color representation and color-management policy.
3. Handle SDR-to-HDR composition and transfer functions correctly.
4. Handle output signaling and HDR metadata only where supported by the kernel/driver/monitor path.
5. Ensure screenshots, screen capture, color profiles, and SDR applications behave predictably.
6. Test mode changes, hotplug, suspend/resume, and multi-monitor configurations.

Do not advertise HDR support until output is measured/verified on physical displays and representative content.

## VRR / FreeSync

Work includes:

1. Detect monitor Adaptive-Sync capability and connector state.
2. Coordinate frame scheduling and presentation with the compositor.
3. Define when VRR is enabled (for example, fullscreen and eligible surfaces).
4. Avoid incompatible composition paths and account for multi-monitor refresh-rate constraints.
5. Validate frame pacing, tearing behavior, latency, and transitions.

Do not claim VRR support based only on the monitor reporting FreeSync or a configuration switch being visible.

## Required test record

For every successful test, record:

- GPU model and PCI ID.
- Kernel version and relevant configuration.
- Mesa version.
- Connector type and cable path.
- Monitor model and firmware.
- Resolution, refresh rate, color depth, and HDR mode.
- Compositor build/commit.
- Reproduction steps, logs, and observed result.

## Initial acceptance matrix

| Area | Minimum validation |
|---|---|
| Basic display | Modeset, hotplug, suspend/resume |
| Rendering | Correct accelerated rendering; no software fallback |
| Vulkan | RADV device detection and basic conformance/smoke tests |
| HDR | Correct output mode, color pipeline, and metadata behavior |
| VRR | Variable refresh confirmed with a suitable measurement method |
| Multi-monitor | Different refresh rates and mixed SDR/HDR behavior |
| Gaming | Frame pacing and input latency under representative workloads |
