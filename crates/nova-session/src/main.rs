//! Minimal session launcher; the compositor is a separate process.

use std::process::{Command, ExitCode};

use nova_core::SessionConfig;

fn main() -> ExitCode {
    let config = SessionConfig::default();
    eprintln!("NOVA session configuration: {config:?}");

    let compositor = std::env::var_os("NOVA_COMPOSITOR")
        .unwrap_or_else(|| "nova-compositor".into());
    eprintln!("NOVA session: starting {}", compositor.to_string_lossy());

    match Command::new(&compositor).status() {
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
