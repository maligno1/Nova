//! Shared types and configuration for NOVA OS.

/// GPU vendors supported by the initial NOVA release.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum GpuVendor {
    /// AMDGPU hardware using Mesa and RADV.
    Amd,
}

/// Display protocol used by the desktop session.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DisplayProtocol {
    /// Wayland display protocol.
    Wayland,
}

/// User-facing session configuration defaults.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SessionConfig {
    /// Initial graphics vendor.
    pub gpu_vendor: GpuVendor,
    /// Display protocol for the desktop session.
    pub display_protocol: DisplayProtocol,
    /// Initial UI language as a BCP-47 language tag.
    pub language: &'static str,
}

impl Default for SessionConfig {
    fn default() -> Self {
        Self {
            gpu_vendor: GpuVendor::Amd,
            display_protocol: DisplayProtocol::Wayland,
            language: "es",
        }
    }
}

#[cfg(test)]
mod tests {
    use super::{DisplayProtocol, GpuVendor, SessionConfig};

    #[test]
    fn defaults_match_initial_platform() {
        let config = SessionConfig::default();
        assert_eq!(config.gpu_vendor, GpuVendor::Amd);
        assert_eq!(config.display_protocol, DisplayProtocol::Wayland);
        assert_eq!(config.language, "es");
    }
}
