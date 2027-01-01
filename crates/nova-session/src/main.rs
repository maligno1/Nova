//! Minimal session launcher; the compositor is a separate process.
use std::process::{Command, ExitCode};

fn main() -> ExitCode {
    let compositor = std::env::var_os("NOVA_COMPOSITOR").unwrap_or_else(|| "nova-compositor".into());
    eprintln!("NOVA session: starting {}", compositor.to_string_lossy());
    match Command::new(&compositor).status() {
        Ok(status) => status.code().map_or(ExitCode::FAILURE, |code| ExitCode::from(code as u8)),
        Err(error) => {
            eprintln!("NOVA session: could not start compositor: {error}");
            ExitCode::FAILURE
        }
    }
}
