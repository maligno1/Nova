//! NOVA Wayland compositor bootstrap.
//! This intentionally fails closed until Smithay, renderer and session support exist.
fn main() {
    eprintln!(
        "NOVA compositor: bootstrap only; the Smithay Wayland backend is not implemented yet."
    );
    std::process::exit(78);
}
