# Architecture

passm is one Rust binary in the `apps/tui` Cargo workspace member. It uses Cursive with the crossterm backend, the standard `pass` store, and GPG encryption.

| Area | Responsibility |
| --- | --- |
| `main.rs` | Handle explicit update/help commands, detect the clipboard holder, resolve the store location, load history, start the terminal UI |
| `store/` | Discover and list entries, preserve native filename encoding, encrypt/decrypt, classify entry types, initialize recipients, inspect and restore Git history |
| `search/` | Fuzzy match with frizbee and rank by match quality, frequency, and recency |
| `history.rs` | Persist pick counts and timestamps, never secret contents |
| `clipboard/` | Native clipboard ownership and explicit authenticator URI import |
| `secrets/` | Generate random passwords and compute TOTP codes |
| `update.rs` | Check stable release versions and invoke the embedded checksum-verifying installer only on request |
| `editor.rs` | Run an isolated editor session or LazyGit outside the terminal backend |
| `ui/` | Search, folder browsing, contextual help, setup, entry forms, actions, and outcome feedback |

The UI depends on these areas; storage, search, and clipboard code do not depend on Cursive. Search accepts history records as data and does not perform file I/O.

## Startup and setup

`main` resolves `PASSWORD_STORE_DIR`, falling back to `~/.password-store`. A missing or uninitialized store opens guided setup rather than exiting with a shell command. Setup lists existing GPG secret keys, accepts a full recipient fingerprint, and offers Git initialization. An explicit **Create GPG key** action uses the external-task loop to drop Cursive, run GnuPG's interactive wizard with pinentry-controlled passphrase entry, then rebuild setup and select the new key. Setup retains the recipient and Git choices across cancellation or failure. On Unix, one process-wide conditional SIGINT handler lets Ctrl+C cancel the child wizard without terminating passm. It resumes the default SIGINT action as soon as the child returns, so later operations remain cancellable. Nothing creates a secret key automatically. Existing stores open without migration.

Listing walks names without decrypting entries. Listing failures are shown explicitly rather than passed off as an empty store. The picker reloads names and non-secret type sidecars together after a successful mutation. Search and selection use that in-memory snapshot rather than rereading type files on every keystroke.

## Search and selection

The flat picker ranks all names with frizbee and saved usage history. Typing or switching sorting refreshes the results and selects the highest-ranked row. Arrow keys and page keys move the selection while the search field remains usable. `Ctrl+T` switches to folder browsing, where Enter descends and Escape returns to the parent. `Ctrl+A` adds within the current folder.

Names use the existing reversible filename codec. Control bytes and non-UTF-8 bytes are escaped before display; the native name is decoded only at the storage boundary. Row shortening and full-name wrapping use terminal cells and grapheme boundaries rather than byte lengths. `Ctrl+O` exposes the full name without exposing a secret.

At wide terminal sizes a context pane explains the selected item and available actions. Narrow terminals omit that pane and retain the list, search, full selected name, and keyboard hints. The theme uses terminal-native colours with cyan focus and type distinctions. All input fields use light text on a dark background, with a cyan cursor instead of reverse-video across the entire focused field. This applies to search, setup and entry forms, including masked fields. No animations or periodic repaint loop are needed.

## Copy and management

Enter on a password decrypts and copies its first line. An authenticator copies its current code. A file opens a decrypted export form instead of copying its bytes. History changes only after a successful clipboard copy, and the picker then exits. A clipboard failure restores the picker with the search query intact and does not record a pick.

`Ctrl+E` opens entry actions. Add, rename, move, rotation, export, and recovery execute through the store boundary and display failures in the UI. Secret fields are masked. Rotation and recovery require confirmation. The context pane never decrypts an item just because it is selected.

Copy, editor, and LazyGit requests leave the Cursive loop and drop its backend before starting the external program. Copy displays an unlock status in the restored terminal before invoking GPG, so terminal pinentry does not compete with Cursive for raw mode. Ctrl+C cancels a waiting copy without leaving the terminal in raw mode. On Unix, startup associates GPG with the current terminal before any UI or clipboard threads start. On return, passm rebuilds the interface and reloads names. This avoids two applications simultaneously owning raw mode or the alternate screen.

Update requests also leave and drop Cursive, then check/install outside the UI and exit. The old process never reopens the picker after a replacement. Normal startup and search do not access the network. See [update behavior](installation.md#update-an-installed-release).

## Related documentation

- [Workflows and keyboard navigation](workflows.md)
- [Store format and safety boundaries](store.md)
- [Clipboard lifetime and import](clipboard.md)
- [Search and ranking](search-and-ranking.md)
- [Usage history](history.md)
- [Installation](../README.md#install)
- [Releases](release.md)
