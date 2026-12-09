# Using passm

Run `passm` in an interactive terminal. Set `PASSWORD_STORE_DIR` before launching if your store is not `~/.password-store`.

## First run

An existing initialized store opens immediately. For a new store:

1. Start passm and choose an existing key in setup, or enter its full fingerprint.
2. If you need a key, choose **Create GPG key**. The terminal switches to GnuPG’s standard wizard for key type, expiry, identity, and passphrase. Choose a strong passphrase in GnuPG’s pinentry prompt. When the wizard finishes, passm returns to setup with the new key selected; no restart is needed.
3. Leave Git history enabled if you want local revision recovery.
4. Choose **Initialize store**.

Canceling or failing key creation returns to setup with the key list refreshed and your previous recipient and Git choice retained. Creating a key does not initialize the store; quitting setup leaves any created key in your GnuPG keyring. Back up your private key securely.

Your private key and passphrase remain managed by GnuPG. Store initialization is a separate choice from installing the application.

## Find and copy

The default view lists all entries across folders. Type any part of a name or path. Matching is fuzzy and case-insensitive. The best match is selected automatically. With no search, recent and frequently copied entries rank first.

Use Up/Down or Page Up/Page Down to move, then press Enter. Passwords copy their first line; authenticators copy the current TOTP code. Copy temporarily restores the terminal while decrypting, showing an unlock status and any GPG passphrase prompt. Press Ctrl+C to cancel a waiting copy and return to your shell. A successful copy exits passm. Failed decryption or clipboard access reopens the picker with your search query intact. Merely selecting an entry does not decrypt it or update usage history.

`Ctrl+S` switches between smart and alphabetical order. `Ctrl+O` opens the selected full name. `F1` shows keyboard help. Escape clears a nonempty query before leaving the current view.

The clipboard is not cleared after a timeout. Replace its contents when you no longer need the secret. Keeping a password and its authenticator in the same store is convenient, but a compromise of the unlocked store can expose both factors; keep high-value second factors on a separate device if that distinction matters.

## Browse and add

`Ctrl+T` switches between the flat picker and folders. Enter opens a folder; Escape moves to its parent. Folder mode stays inside the current folder while filtering. `Ctrl+A` opens the add menu and prefills the current folder in the new entry path. A slash in a new name creates nested paths, such as `work/example`.

The add menu offers:

- **Password:** enter a masked password.
- **Generate password:** choose a length and encrypt a random value immediately.
- **Authenticator:** paste an `otpauth://totp/` setup URI. The field is masked.
- **Encrypted file:** enter a source file path. The source remains unchanged.
- **Clipboard TOTP:** appears when opening Add detects a setup URI on the clipboard. It suggests an entry name from the URI label. Review the suggestion before saving.

Clipboard import is attempted only when opening Add, not during normal search. It can consume a one-shot clipboard offer, just like pasting. If clipboard access is unavailable or times out, paste into the authenticator form instead.

## Manage an entry

Select an entry and press `Ctrl+E`:

- **Copy:** copy and exit, as in the flat picker.
- **Edit:** review the editor controls, then leave the terminal UI for an isolated Nano session by default. Type normally, press Ctrl+O then Enter to save, and Ctrl+X to return and reload. To discard unsaved changes, press Ctrl+X and answer N. Explicit editor settings still select Vim/Neovim; their controls are shown before opening.
- **Rename:** change the leaf name without moving folders.
- **Move:** enter a destination folder. An empty destination means the store's top level.
- **Export:** choose a new local path for decrypted data. Existing files are not overwritten.
- **Rotate:** confirm replacement of the first password line with a generated password. Notes below it remain intact. You still have to change the password on the website yourself.
- **History:** select and confirm a committed revision to recover it.

Actions are type-aware. File entries export rather than copy, and rotation is offered for passwords only. Errors explain whether the operation failed; do not repeat a partially successful save blindly.

## History and Git

Git initialization is optional. History can only recover values that were committed before a change. Private keys needed for older encryption recipients must still be available. `Ctrl+G` opens the store in LazyGit if installed, then returns to passm when it exits. Standard `pass git init` enables a GPG textconv filter, so external Git diffs may display decrypted contents when your key is available. See [store safety](store.md#git-recovery) before opening sensitive diffs.

Git is local history, not a backup by itself. Back up both the encrypted store, including type sidecars, and your private keys through your normal secure backup process.

## Update passm

`Ctrl+U` leaves the picker, checks the latest stable release and installs it if newer, then exits. Restart passm afterward. Use `passm --check-update` from a shell for a check without installation, or `passm --update` to update directly. This never runs during startup or search. See [installation](installation.md#update-an-installed-release) for requirements and safety behavior.

## Terminal sizes

Wide terminals include a context pane with the selected type, name, and actions. At smaller widths it disappears so the search and list keep their space. The selected-name line and `Ctrl+O` remain available for long or similar names. No secret preview is shown in either layout.
