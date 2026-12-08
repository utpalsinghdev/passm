use std::thread::JoinHandle;
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

use wl_clipboard_rs::copy::{self, MimeSource, MimeType, Options, Source};
use wl_clipboard_rs::paste::{get_mime_types, ClipboardType, Seat};

use super::Unavailable;

const CONFIRM_DEADLINE: Duration = Duration::from_secs(2);
const CONFIRM_INTERVAL: Duration = Duration::from_millis(10);

pub fn hold(text: &str, acknowledge: fn() -> bool) -> Result<(), Unavailable> {
    let marker = marker_type();
    let mut options = Options::new();
    options.foreground(true).sensitive(true);
    let sources = vec![
        MimeSource {
            source: Source::Bytes(text.as_bytes().into()),
            mime_type: MimeType::Text,
        },
        MimeSource {
            source: Source::Bytes(Box::default()),
            mime_type: MimeType::Specific(marker.clone()),
        },
    ];
    let prepared = options
        .prepare_copy_multi(sources)
        .map_err(|_| Unavailable)?;
    let server = std::thread::spawn(move || prepared.serve());
    if confirmed(&marker, &server) && acknowledge() {
        let _ = server.join();
    }
    Ok(())
}

fn marker_type() -> String {
    let nanos = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |elapsed| elapsed.as_nanos());
    format!("application/x-passm-holder-{}-{nanos}", std::process::id())
}

fn confirmed(marker: &str, server: &JoinHandle<Result<(), copy::Error>>) -> bool {
    let deadline = Instant::now() + CONFIRM_DEADLINE;
    while Instant::now() < deadline && !server.is_finished() {
        let offered = get_mime_types(ClipboardType::Regular, Seat::Unspecified);
        if offered.is_ok_and(|types| types.contains(marker)) {
            return true;
        }
        std::thread::sleep(CONFIRM_INTERVAL);
    }
    false
}
