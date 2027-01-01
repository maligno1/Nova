//! Minimal session launcher; the compositor is a separate process.

use std::{
    ffi::OsStr,
    process::{Command, ExitCode},
};

use nova_core::SessionConfig;

fn compositor_command(program: &OsStr) -> Command {
    let mut command = Command::new(program);

    // Keep the host WAYLAND_DISPLAY intact: the current Winit backend is
    // nested and needs the parent display to create its development window.
    // The NOVA compositor creates its own client socket independently.
    command
        .env("XDG_SESSION_TYPE", "wayland")
        .env("XDG_CURRENT_DESKTOP", "NOVA")
        .env("DESKTOP_SESSION", "nova");

    command
}

fn main() -> ExitCode {
    let config = SessionConfig::default();
    eprintln!(
        "NOVA session: GPU={:?}, display={:?}, language={}",
        config.gpu_vendor, config.display_protocol, config.language
    );

    let compositor =
        std::env::var_os("NOVA_COMPOSITOR").unwrap_or_else(|| "nova-compositor".into());
    eprintln!("NOVA session: starting {}", compositor.to_string_lossy());

    match compositor_command(&compositor).status() {
        Ok(status) => match status.code() {
            Some(code) => ExitCode::from(u8::try_from(code).unwrap_or(1)),
            None => ExitCode::FAILURE,
        },
        Err(error) => {
            eprintln!("NOVA session: could not start compositor: {error}");
            ExitCode::FAILURE
        }
    }
}

#[cfg(test)]
mod tests {
    use super::compositor_command;
    use std::{
        collections::HashMap,
        ffi::OsStr,
    };

    #[test]
    fn exports_wayland_desktop_session_metadata_without_overriding_host_display() {
        let command = compositor_command(OsStr::new("nova-compositor"));
        let env: HashMap<_, _> = command.get_envs().collect();

        assert_eq!(
            env.get(OsStr::new("XDG_SESSION_TYPE")),
            Some(&Some(OsStr::new("wayland")))
        );
        assert_eq!(
            env.get(OsStr::new("XDG_CURRENT_DESKTOP")),
            Some(&Some(OsStr::new("NOVA")))
        );
        assert_eq!(
            env.get(OsStr::new("DESKTOP_SESSION")),
            Some(&Some(OsStr::new("nova")))
        );
        assert!(!env.contains_key(OsStr::new("WAYLAND_DISPLAY")));
    }
}
