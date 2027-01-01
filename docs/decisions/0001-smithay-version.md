# Decision 0001: Smithay as the compositor foundation

- Status: accepted for the prototype
- Date: 2027-01-01

NOVA will build its Wayland compositor on Smithay rather than implementing the Wayland server protocol and DRM/input backends from scratch. The initial integration target is Smithay 0.7.1, subject to a pinned and reproducible Cargo lockfile once the backend is wired into the workspace.

Smithay supplies low-level Wayland protocol, session, DRM, input and renderer building blocks; it does not provide a complete window manager or desktop shell. NOVA remains responsible for window management, shell surfaces, policy, panels, settings and the user experience.

The Smithay 0.7.1 release requires Rust 1.88 or newer. The project therefore tracks stable Rust and will record the actual compiler version in CI build artifacts.

References:
- https://docs.rs/crate/smithay/0.7.1
- https://smithay.github.io/smithay/
