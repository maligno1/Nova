//! Shared types and configuration for NOVA OS.

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum GpuVendor { Amd }

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DisplayProtocol { Wayland }

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SessionConfig {
    pub gpu_vendor: GpuVendor,
    pub display_protocol: DisplayProtocol,
    pub language: &'static str,
}

impl Default for SessionConfig {
    fn default() -> Self {
        Self { gpu_vendor: GpuVendor::Amd, display_protocol: DisplayProtocol::Wayland, language: "es" }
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
