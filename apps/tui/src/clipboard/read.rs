use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc;
use std::time::Duration;

static IMPORT_ACTIVE: AtomicBool = AtomicBool::new(false);

pub fn read_totp_uri() -> Option<String> {
    IMPORT_ACTIVE
        .compare_exchange(false, true, Ordering::Acquire, Ordering::Relaxed)
        .ok()?;
    let (sender, receiver) = mpsc::sync_channel(1);
    std::thread::spawn(move || {
        let text = read_text();
        IMPORT_ACTIVE.store(false, Ordering::Release);
        let _ = sender.send(text);
    });
    let text = receiver.recv_timeout(Duration::from_millis(600)).ok()??;
    let uri = text.trim();
    (uri.len() <= 4096 && uri.starts_with("otpauth://totp/") && !uri.chars().any(char::is_control))
        .then(|| uri.to_string())
}

#[cfg(not(target_os = "linux"))]
fn read_text() -> Option<String> {
    arboard::Clipboard::new().ok()?.get_text().ok()
}

#[cfg(target_os = "linux")]
fn read_text() -> Option<String> {
    if std::env::var_os("WAYLAND_DISPLAY").is_some() {
        if let Some(text) = read_wayland() {
            return Some(text);
        }
    }
    read_x11()
}

#[cfg(target_os = "linux")]
fn read_wayland() -> Option<String> {
    use std::io::Read;
    use wl_clipboard_rs::paste::{get_contents, ClipboardType, MimeType, Seat};

    let (reader, _) =
        get_contents(ClipboardType::Regular, Seat::Unspecified, MimeType::Text).ok()?;
    let mut text = String::new();
    reader.take(4097).read_to_string(&mut text).ok()?;
    (text.len() <= 4096).then_some(text)
}

#[cfg(target_os = "linux")]
fn read_x11() -> Option<String> {
    use std::time::Instant;
    use x11rb::connection::Connection;
    use x11rb::protocol::xproto::{AtomEnum, ConnectionExt, CreateWindowAux, WindowClass};
    use x11rb::protocol::Event;
    use x11rb::{COPY_FROM_PARENT, CURRENT_TIME, NONE};

    let (connection, screen) = x11rb::connect(None).ok()?;
    let window = connection.generate_id().ok()?;
    connection
        .create_window(
            0,
            window,
            connection.setup().roots[screen].root,
            0,
            0,
            1,
            1,
            0,
            WindowClass::INPUT_ONLY,
            COPY_FROM_PARENT,
            &CreateWindowAux::new(),
        )
        .ok()?;
    let clipboard = connection
        .intern_atom(false, b"CLIPBOARD")
        .ok()?
        .reply()
        .ok()?
        .atom;
    let target = connection
        .intern_atom(false, b"UTF8_STRING")
        .ok()?
        .reply()
        .ok()?
        .atom;
    let property = connection
        .intern_atom(false, b"PASSM_TOTP_IMPORT")
        .ok()?
        .reply()
        .ok()?
        .atom;
    connection
        .convert_selection(window, clipboard, target, property, CURRENT_TIME)
        .ok()?;
    connection.flush().ok()?;
    let deadline = Instant::now() + Duration::from_millis(400);
    while Instant::now() < deadline {
        if let Some(Event::SelectionNotify(event)) = connection.poll_for_event().ok()? {
            if event.property == NONE {
                return None;
            }
            let reply = connection
                .get_property(true, window, property, AtomEnum::ANY, 0, 1025)
                .ok()?
                .reply()
                .ok()?;
            if reply.type_ != target
                || reply.format != 8
                || reply.bytes_after != 0
                || reply.value.len() > 4096
            {
                return None;
            }
            return String::from_utf8(reply.value).ok();
        }
        std::thread::sleep(Duration::from_millis(5));
    }
    None
}
