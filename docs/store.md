# Password store

passm works with the store that the standard `pass` tool uses. It reads the directory structure itself and leaves encryption to `pass` and GPG.

## Finding the store

passm follows the same rule as `pass`:

1. If `PASSWORD_STORE_DIR` is set and not empty, that directory is the store.
2. Otherwise the store is `~/.password-store`.

A directory is a usable store only when it contains a `.gpg-id` file. That is how `pass` itself knows a store has been initialized, and it is the file `pass` needs to know which key to encrypt for.

`store::discovery::resolve_dir` and `find_initialized` take the environment value and the home directory as arguments instead of reading them. That keeps them pure enough to test without changing the process environment.

## When no store is found

If the directory does not exist or has no `.gpg-id`, passm opens guided setup. Choose an existing secret key, create one with **Create GPG key**, or enter a full GPG fingerprint, and choose whether to initialize Git history. Initialization uses `pass init`; it does not generate a key or replace an initialized store's recipients. Canceling setup does not create a store.

The **Create GPG key** action drops the terminal UI before running `gpg --no-batch --pinentry-mode ask --full-generate-key` with inherited terminal input and output. GnuPG collects identity and delegates passphrase entry to pinentry; passm never reads the passphrase or supplies it through arguments, environment, or logs. When available, the current terminal from `tty` is supplied as `GPG_TTY` for terminal pinentry. The wizard uses your GnuPG configuration and lets you choose key type, expiry, and protection; passm does not request an unprotected key.

On Unix, passm handles Ctrl+C while the wizard runs so GnuPG can cancel without terminating passm. After the wizard exits, setup reloads secret keys and selects the newly added primary fingerprint on success. Cancellation or failure shows a message and retains the prior setup choices. No existing keys or recipients are changed by this action, and store initialization remains explicit. A created key remains in the keyring even if you quit setup afterward. Keep a secure backup of that key.

`Store::discover` remains a read-only discovery API. Interactive startup resolves the location and constructs `Store::at` so it can present setup before a usable store exists.

## Listing entries

`store::listing::entry_names` walks the store recursively and returns every `*.gpg` file as an entry name: the path relative to the store, joined with `/`, with `.gpg` removed. For example, `work/github.gpg` becomes `work/github`.

- Any file or directory whose name starts with `.` is skipped. That covers `.git/`, `.gpg-id`, and the hidden files other tools leave behind.
- Directories are followed only when they are real directories. Symbolic links to directories are skipped, so a link loop can't make the walk run forever.
- A `*.gpg` name counts as an entry only when it is a regular file or a symbolic link to one. Dangling links, links to directories, and special files such as named pipes are skipped, because `pass show` has nothing to decrypt for them.
- Every name is listed, including names that aren't valid UTF-8. See [Names that aren't UTF-8 or printable](#names-that-arent-utf-8-or-printable).
- Listing only reads directory entries. It never opens or decrypts a file and never writes to the store.

The names are sorted once after listing so the order is stable.

If any folder in the store can't be read, for example because of its permissions, listing fails. The UI shows the folder and the reason rather than silently using a partial list:

```text
passm: could not read the password store at /home/me/.password-store/work: Permission denied (os error 13)
```

A partial list would hide entries without saying so, and the empty-store message would tell the user to add passwords when the real problem is access. So passm keeps the empty-store message for a store that was listed successfully and has no entries.

## Names that aren't UTF-8 or printable

On Unix a file name is any sequence of bytes, so a store can hold `.gpg` files or folders whose names aren't valid UTF-8, or whose names contain control characters such as escape or tab. The picker, the matcher and the history file all work with text, so `store::name::encode` turns the native name into a text name that can always be turned back:

- Valid UTF-8 text stays as it is, except that each `\` becomes `\\`.
- Each byte that isn't part of valid UTF-8 becomes `\x` and two lowercase hex digits. A folder named with the Latin-1 byte for `é` shows up as `caf\xe9/bank`.
- Each control character becomes the same `\x` escape for each of its UTF-8 bytes. A name with an escape character shows up as `work/\x1bbank`.

Escaping control characters keeps them from reaching the terminal raw. A name such as `\x1b]0;…` would otherwise be a terminal command, both in the picker and in the message passm prints after it copies the password, since both show the text name.

Filesystem paths that passm prints get the same escapes through `store::name::printable_path`. That covers the store path in the picker header, the missing or uninitialized store messages at startup, the folder named when listing fails, and the history file named when saving history fails. A folder named `lock\x1b[2J` therefore appears in a listing error as `lock\x1b[2J` text instead of clearing the screen.

Escaping the backslash is what makes the encoding reversible. Without it, the real name `caf\xe9` (with a literal backslash) and the byte name would both read `caf\xe9`. A `\` in the text name always starts an escape, so `store::name::decode` gives back exactly the original bytes. The text name is what the picker shows, what the matcher scores and what `history.json` records. When the user copies an entry, `Store::decrypt_password` decodes the text name and passes the native bytes to `pass show`.

On Windows, file names that aren't valid Unicode are still skipped. Windows names are UTF-16 rather than bytes, so the byte escape above doesn't apply to them.

## Decrypting an entry

passm decrypts only when the user presses `Enter` on an entry. `store::pass::show_password` runs:

```text
pass show -- <name>
```

with `std::process::Command`. The entry name is its own argument, in its native form (see above), never part of a shell string, so a name with spaces, quotes or `;` can't run anything. The `--` stops `pass` from reading a name that starts with `-` as an option. `PASSWORD_STORE_DIR` is set to the store passm discovered, so `pass` and passm always agree on which store is used.

The password is the first line of the output with its line ending removed. This is the same line `pass -c` copies. passm treats these as failures and shows an error dialog:

- `pass` can't be started (for example it isn't installed).
- `pass show` exits with a non-zero status. The dialog names the entry and the exit status, and tells the user to open the entry with `pass show` in a terminal to see why. The hint never builds a command out of the entry name: a name with spaces, a leading `-` or shell characters would turn a copied command into different arguments, or into something else entirely. The name is shown only as text. passm discards what `pass` and GPG write to stderr, because passm can't be sure that output never contains secret material.
- The first line is empty, or it isn't valid UTF-8.

The copy flow keeps decrypted text in memory and never previews it. Explicit editing and export are different: they intentionally create plaintext files, with the protections described below.

## Entry types and mutations

Passwords use standard encrypted `*.gpg` files. passm-created entries also have a non-secret `<entry>.gpg.passm-type` sidecar containing only `password`, `totp`, or `file`. Copy these sidecars with the store to preserve type information. In Git-enabled stores, passm commits sidecar updates separately from the encrypted-entry commit, without including unrelated staged files. History restore keeps the current sidecar type. They contain no password, URI, or file contents and are excluded from the entry list. The picker snapshots types when loading or reloading entries, so typing and selection do not wait on filesystem reads. Copy rechecks the selected entry's type after restoring the terminal.

Existing entries without a sidecar default to passwords. An authenticator added through passm stores its setup URI encrypted; the picker copies a freshly computed code instead of that URI. Imported files retain their bytes, including binary data, and open an export form instead of going to the clipboard.

Mutations validate entry names, reject traversal, hidden components, and symbolic links along store paths, and pass native names as individual command arguments. Insert and rename refuse an existing destination. These preflight checks are not a transactional lock against another program changing the same store concurrently; avoid simultaneous writes from multiple clients.

Writes use `pass insert --multiline`; binary reads use GPG directly so `pass show` formatting cannot alter file contents. Command stderr is not shown because arbitrary tool output may contain secret data. When a command fails, check your key availability, GPG agent, and store permissions outside passm. On interactive Unix launches, passm sets `GPG_TTY` to its current terminal automatically. Password and authenticator copying restore the terminal before decryption, so GPG can show a passphrase prompt instead of blocking the TUI behind it. Ctrl+C cancels the waiting copy; no pick is recorded.

## Editor and decrypted exports

The clean editor defaults to Nano. Explicit choices of `nano`, `vim`, `vi`, or `nvim` are selected through `PASSM_EDITOR`, then `VISUAL`, then `EDITOR`. The value must be an executable path without arguments. Nano ignores rcfiles and runs in restricted mode, without file browsing, shell commands, suspension, backups, or history files. It preserves existing line endings and does not add a final newline. Vim/Neovim disable plugins, user configuration, swap files, backups, persistent undo, modelines, and editor history. Plaintext is placed in a private temporary directory, using `/dev/shm` on Linux when available. The draft file is owner-only on Unix and removed when the session ends normally. It is not a guarantee against swap, filesystem snapshots, a hostile process running as your user, or abrupt power loss on disk-backed temporary storage.

Export is explicitly decrypted. It creates a new destination with owner-only permissions on Unix and refuses to overwrite an existing path. An imported source file is not removed or encrypted in place; remove it yourself if that is what you need.

## Git recovery

The History action lists commits affecting the selected encrypted entry. Restoring requires confirmation, validates that the selected commit belongs to that entry's history, decrypts its historical encrypted blob, and encrypts the recovered value for the store's current recipients. It does not check out the entire store or expose secret values in the revision list.

Rotation preserves lines after the first password line and changes the local stored value only. It cannot change a website's password. Recovery requires an earlier committed version and the private key capable of decrypting that version. `Ctrl+G` opens LazyGit if it is installed. Standard `pass git init` configures a GPG textconv filter automatically. LazyGit and Git diffs may therefore display plaintext when GPG can decrypt it, including through a cached agent session. passm does not disable your store's Git filters. If you do not want that exposure, remove the store's `diff.gpg.textconv` setting before using an external Git interface.
