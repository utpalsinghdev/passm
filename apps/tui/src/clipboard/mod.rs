mod read;

pub use read::read_totp_uri;

#[cfg(target_os = "linux")]
mod holder;
#[cfg(target_os = "linux")]
mod wayland;
#[cfg(target_os = "linux")]
mod x11;

#[cfg(target_os = "linux")]
pub use holder::{copy, hold_from_stdin, is_holder_process};

#[cfg(not(target_os = "linux"))]
pub fn is_holder_process() -> bool {
    false
}

#[cfg(not(target_os = "linux"))]
pub fn copy(text: &str) -> Result<(), String> {
    arboard::Clipboard::new()
        .and_then(|mut clipboard| clipboard.set_text(text))
        .map_err(|error| format!("The system clipboard is not available: {error}"))
}

#[cfg(not(target_os = "linux"))]
pub fn hold_from_stdin() -> std::process::ExitCode {
    std::process::ExitCode::FAILURE
}

#[cfg(target_os = "linux")]
pub struct Unavailable;
