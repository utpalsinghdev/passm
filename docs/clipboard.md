# Clipboard

passm closes as soon as it copies a password, so the password has to stay on the clipboard after the process exits. How that works depends on the platform. The `clipboard` module hides the difference behind one function, `clipboard::copy`, and uses the [`arboard`](https://crates.io/crates/arboard) crate on every platform.

## macOS and Windows

The system keeps clipboard contents after the program that set them exits. `clipboard::copy` calls `arboard::Clipboard::set_text` and returns.

## Linux (X11 and Wayland)

On Linux the clipboard is owned by a running program. When another program pastes, it asks the owner for the data. If the owner exits, the clipboard is empty. Tools like `wl-copy` and `xclip` solve this by forking a small process that stays alive and serves the data.

passm does the same with itself:

1. `clipboard::copy` starts a second copy of the passm executable with `PASSM_CLIPBOARD_HOLDER=1` in its environment. The child gets its own process group, so the terminal closing or `Ctrl+C` doesn't stop it. Its stdout is a pipe back to the parent, and its stderr is discarded.
2. The password goes to the child through a stdin pipe, never through arguments or the environment, where other users could read it with `ps` or `/proc`.
3. `main` checks for `PASSM_CLIPBOARD_HOLDER=1` first and runs `clipboard::hold_from_stdin` instead of the picker. Any other value is ignored. The holder sets the clipboard, reads it back to confirm that it now serves the password, and only then writes `owned` to its stdout.
4. The parent waits up to three seconds for that line. Only the holder's own acknowledgement counts, so a password already on the clipboard from an earlier copy can't make passm report success early. If the line doesn't arrive in time, or the holder exits without it, the parent kills the holder, waits for it to exit, and returns an error. The picker then shows a dialog and leaves history unchanged.
5. After acknowledging, the holder checks the clipboard once a second and exits as soon as it holds anything else. It never sets the clipboard again, so it can't overwrite something copied later. If the same password is copied twice, the clipboard still matches for the older holder too, so both keep running until something else is copied, and then both exit.

The holder sets arboard's `exclude_from_history` option. That adds the `x-kde-passwordManagerHint` marker, which tells KDE's Klipper and other clipboard managers that respect it not to keep the password in their history.

arboard is built with the `wayland-data-control` feature. On Wayland compositors that support the data-control protocol (wlroots-based compositors, KDE, Hyprland and others), it talks to Wayland directly. Otherwise it uses X11, which also covers XWayland.

## The clipboard isn't cleared

passm doesn't clear the clipboard. On every platform the password stays there until something else is copied. This differs from `pass -c`, which clears it after 45 seconds. Clearing after a delay is planned but not built yet.
