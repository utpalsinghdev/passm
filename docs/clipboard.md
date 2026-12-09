# Clipboard

passm closes as soon as it copies a password, so the password has to stay on the clipboard after the process exits. How that works depends on the platform. The `clipboard` module hides the difference behind one function, `clipboard::copy`. On macOS and Windows it uses the [`arboard`](https://crates.io/crates/arboard) crate. On Linux it talks to the display server directly, through [`wl-clipboard-rs`](https://crates.io/crates/wl-clipboard-rs) on Wayland and [`x11rb`](https://crates.io/crates/x11rb) on X11, because arboard can't report when the clipboard has really been taken over or lost (see below).

## macOS and Windows

The system keeps clipboard contents after the program that set them exits. `clipboard::copy` calls `arboard::Clipboard::set_text` and returns.

## Linux (X11 and Wayland)

On Linux the clipboard is owned by a running program. When another program pastes, it asks the owner for the data. If the owner exits, the clipboard is empty. Tools like `wl-copy` and `xclip` solve this by forking a small process that stays alive and serves the data.

passm does the same with itself:

1. `clipboard::copy` starts a second copy of the passm executable with `PASSM_CLIPBOARD_HOLDER=1` in its environment. The child gets its own process group, so the terminal closing or `Ctrl+C` doesn't stop it. Its stdout is a pipe back to the parent, and its stderr is discarded.
2. The password goes to the child through a stdin pipe, never through arguments or the environment, where other users could read it with `ps` or `/proc`.
3. `main` checks for `PASSM_CLIPBOARD_HOLDER=1` first and runs `clipboard::hold_from_stdin` instead of the picker. Any other value is ignored. The holder takes over the clipboard (next section) and writes `owned` to its stdout only once the display server confirms that the holder's own data is the clipboard.
4. The parent waits up to three seconds for that line. If the line doesn't arrive in time, or the holder exits without it, the parent kills the holder, waits for it to exit, and returns an error. The picker then shows a dialog and leaves history unchanged.
5. After acknowledging, the holder serves paste requests until the display server tells it that another program now owns the clipboard, and then it exits. It never sets the clipboard again, so it can't overwrite something copied later, and it never reads the clipboard, so it can't use up another program's data.

The code is in `src/clipboard/holder.rs` (both sides of the handover), `wayland.rs` and `x11.rs`.

### Confirming ownership

Reading the clipboard back and comparing the text doesn't prove anything. If the same password is already on the clipboard from an earlier copy, the read could reach the older owner before the new data is active, and passm would report success too early. So the holder asks the display server about its own data instead.

- **Wayland.** The holder uses the data-control protocol (`ext-data-control-v1` or `wlr-data-control-unstable-v1`, both through `wl-clipboard-rs`). Alongside the text, it offers an extra, empty MIME type that no other process uses: `application/x-passm-holder-<pid>-<nanoseconds>`. Then, every 10 milliseconds for up to two seconds, it asks the compositor which MIME types the current selection offers. Listing the types doesn't transfer any data. When the list contains the holder's own type, the compositor has made the holder's data the clipboard, and the holder acknowledges.
- **X11.** The holder creates a hidden window, calls `SetSelectionOwner` for `CLIPBOARD`, and then asks the X server for the owner with `GetSelectionOwner`. The X server handles a client's requests in order, so the answer already reflects the holder's request. The holder acknowledges only when the owner is its own window.

### Noticing that the clipboard was replaced

The holder doesn't poll. It waits for the display server's notice:

- **Wayland:** the compositor sends `cancelled` to the holder's data source when another program sets the clipboard. `wl-clipboard-rs` then stops serving, and the holder exits.
- **X11:** the X server sends `SelectionClear` to the old owner. The holder exits when it receives one for `CLIPBOARD`.

This matters for programs that offer data only once, such as `wl-copy --paste-once`. A holder that read the clipboard to check whether it changed would use up that single paste before the user could make it.

If the same password is copied twice, the second holder takes over the clipboard, the first one gets the notice and exits, and only one holder is left.

### X11 targets

The X11 holder offers the password as `UTF8_STRING`, `TEXT` and `text/plain;charset=utf-8`, and labels each reply with its UTF-8 type: `UTF8_STRING` for the first two and `text/plain;charset=utf-8` for the third. It doesn't offer `STRING` or plain `text/plain`. X11 clients read `STRING` as Latin-1, so a password such as `café` sent as UTF-8 under that label would paste as different characters while passm reports success. A client that asks for `STRING` anyway gets a refusal instead of the wrong text.

### Clipboard managers

On Wayland, `wl-clipboard-rs` adds the `x-kde-passwordManagerHint` type with the value `secret`, and the X11 holder offers the same target. KDE's Klipper and other clipboard managers that respect the hint don't keep the password in their history. Managers that ignore the hint still see the password like any other copied text.

### Which display server

If `WAYLAND_DISPLAY` is set, the holder tries Wayland first. If the compositor doesn't support data-control, so the holder can't take over the clipboard at all, it falls back to X11, which also covers XWayland. Without `WAYLAND_DISPLAY`, it uses X11 directly. If neither works, the holder exits without acknowledging and passm shows "The system clipboard is not available."

## Explicit authenticator import

Opening the Add menu makes a bounded attempt to read a TOTP setup URI from the clipboard. It uses native Wayland or X11 access on Linux and arboard on macOS/Windows; no `xclip` or `wl-paste` executable is needed. Only an `otpauth://totp/` value up to 4096 bytes is offered for import, and the URI field stays masked. The Add menu's suggested name comes from the URI label.

Normal search and selection never read the clipboard. The Add attempt can consume a one-shot clipboard offer. If reading fails or takes too long, Add remains usable and the URI can be pasted manually. At most one import read may remain in flight, so an unresponsive clipboard owner cannot accumulate new reader threads on repeated Add requests.

## The clipboard isn't cleared

passm doesn't clear the clipboard. On every platform the password stays there until something else is copied. This differs from `pass -c`, which clears it after 45 seconds. Clearing after a delay is planned but not built yet.
