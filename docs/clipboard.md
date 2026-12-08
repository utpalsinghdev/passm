# Clipboard

passm closes as soon as it copies a password, so the password has to stay on the clipboard after the process exits. How that works depends on the platform. The `clipboard` module hides the difference behind one function, `clipboard::copy`, and uses the [`arboard`](https://crates.io/crates/arboard) crate on every platform.

## macOS and Windows

The system keeps clipboard contents after the program that set them exits. `clipboard::copy` calls `arboard::Clipboard::set_text` and returns.

## Linux (X11 and Wayland)

On Linux the clipboard is owned by a running program. When another program pastes, it asks the owner for the data. If the owner exits, the clipboard is empty. Tools like `wl-copy` and `xclip` solve this by forking a small process that stays alive and serves the data.

passm does the same with itself:

1. `clipboard::copy` starts a second copy of the passm executable with `PASSM_CLIPBOARD_HOLDER=1` in its environment. The child gets its own process group, so the terminal closing or `Ctrl+C` doesn't stop it. Its stdout and stderr are discarded.
2. The password goes to the child through a stdin pipe, never through arguments or the environment, where other users could read it with `ps` or `/proc`.
3. `main` sees the environment variable first and runs `clipboard::hold_from_stdin` instead of the picker. It sets the clipboard with arboard's `set().wait()`, which keeps serving the text until another program takes over the clipboard. Then the child exits.
4. The parent reads the clipboard back until it contains the password, for up to three seconds. If the child exits with an error or the clipboard never changes, `copy` returns an error and the picker shows a dialog.

arboard is built with the `wayland-data-control` feature. On Wayland compositors that support the data-control protocol (wlroots-based compositors, KDE, Hyprland and others), it talks to Wayland directly. Otherwise it uses X11, which also covers XWayland.

The holder doesn't clear the clipboard. It exits as soon as anything else is copied. Clearing the clipboard after a delay is out of scope for now.
