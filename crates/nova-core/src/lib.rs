//! Shared types and configuration for NOVA OS.

pub mod desktop;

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

/// A display mode expressed in pixels and millihertz.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct DisplayMode {
    /// Horizontal pixel count.
    pub width: u32,
    /// Vertical pixel count.
    pub height: u32,
    /// Refresh rate in millihertz (for example, `144_000` = 144 Hz).
    pub refresh_millihz: u32,
}

impl DisplayMode {
    /// Validate that the mode has non-zero dimensions and refresh rate.
    ///
    /// # Errors
    /// Returns the first invalid field encountered.
    pub fn validate(&self) -> Result<(), DisplayModeError> {
        if self.width == 0 {
            return Err(DisplayModeError::ZeroWidth);
        }
        if self.height == 0 {
            return Err(DisplayModeError::ZeroHeight);
        }
        if self.refresh_millihz == 0 {
            return Err(DisplayModeError::ZeroRefreshRate);
        }
        Ok(())
    }
}

/// Validation errors for display modes.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DisplayModeError {
    /// Horizontal resolution is zero.
    ZeroWidth,
    /// Vertical resolution is zero.
    ZeroHeight,
    /// Refresh rate is zero.
    ZeroRefreshRate,
}

impl std::fmt::Display for DisplayModeError {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let message = match self {
            Self::ZeroWidth => "display width must be greater than zero",
            Self::ZeroHeight => "display height must be greater than zero",
            Self::ZeroRefreshRate => "display refresh rate must be greater than zero",
        };
        formatter.write_str(message)
    }
}

impl std::error::Error for DisplayModeError {}

/// Whether a display feature is known to be available on an output.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum FeatureSupport {
    /// The driver has not reported this capability yet.
    #[default]
    Unknown,
    /// The output or graphics stack does not support the feature.
    Unsupported,
    /// The output and graphics stack report support for the feature.
    Supported,
}

/// Display capabilities detected for one physical output.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct OutputCapabilities {
    /// HDR10 static metadata and signal path support.
    pub hdr10: FeatureSupport,
    /// Variable refresh rate support (FreeSync/Adaptive-Sync).
    pub vrr: FeatureSupport,
}

#[cfg(test)]
mod tests {
    use super::{
        DisplayMode, DisplayModeError, DisplayProtocol, FeatureSupport, GpuVendor,
        OutputCapabilities, SessionConfig,
    };

    #[test]
    fn defaults_match_initial_platform() {
        let config = SessionConfig::default();
        assert_eq!(config.gpu_vendor, GpuVendor::Amd);
        assert_eq!(config.display_protocol, DisplayProtocol::Wayland);
        assert_eq!(config.language, "es");
    }

    #[test]
    fn accepts_a_valid_display_mode() {
        let mode = DisplayMode {
            width: 3840,
            height: 2160,
            refresh_millihz: 144_000,
        };
        assert_eq!(mode.validate(), Ok(()));
    }

    #[test]
    fn rejects_zero_refresh_rate() {
        let mode = DisplayMode {
            width: 1920,
            height: 1080,
            refresh_millihz: 0,
        };
        assert_eq!(mode.validate(), Err(DisplayModeError::ZeroRefreshRate));
    }

    #[test]
    fn display_features_start_as_unknown() {
        let capabilities = OutputCapabilities::default();
        assert_eq!(capabilities.hdr10, FeatureSupport::Unknown);
        assert_eq!(capabilities.vrr, FeatureSupport::Unknown);
    }
}
