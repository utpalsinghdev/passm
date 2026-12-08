# Password store

passm works with the store that the standard `pass` tool uses. It reads the directory structure itself and leaves encryption to `pass` and GPG.

## Finding the store

passm follows the same rule as `pass`:

1. If `PASSWORD_STORE_DIR` is set and not empty, that directory is the store.
2. Otherwise the store is `~/.password-store`.

A directory is a usable store only when it contains a `.gpg-id` file. That is how `pass` itself knows a store has been initialized, and it is the file `pass` needs to know which key to encrypt for.

`store::discovery::resolve_dir` and `find_initialized` take the environment value and the home directory as arguments instead of reading them. That keeps them pure enough to test without changing the process environment.

## When no store is found

If the directory doesn't exist, or exists without `.gpg-id`, passm prints one line to stderr and exits with status 1 before the terminal UI starts:

```text
passm: no password store found at /home/me/.password-store. Run `pass init <gpg-id>` to create one, then start passm again.
```

The message always includes the resolved path, so a mistyped `PASSWORD_STORE_DIR` is easy to spot. passm doesn't create the directory or any file: discovery only calls `is_dir` and `is_file`.

### Why passm doesn't set up new stores yet

The requirement asks for a guided setup that picks a GPG key and offers to initialize Git. That flow writes to the user's home directory and talks to GPG, so it needs its own design and review. Until it exists, the safe choice is to point at the command that does the job (`pass init <gpg-id>`) and touch nothing.

## Listing entries

`store::listing::entry_names` walks the store recursively and returns every `*.gpg` file as an entry name: the path relative to the store, joined with `/`, with `.gpg` removed. For example, `work/github.gpg` becomes `work/github`.

- Any file or directory whose name starts with `.` is skipped. That covers `.git/`, `.gpg-id`, and the hidden files other tools leave behind.
- Directories are followed only when they are real directories. Symbolic links to directories are skipped, so a link loop can't make the walk run forever.
- A `*.gpg` name counts as an entry only when it is a regular file or a symbolic link to one. Dangling links, links to directories, and special files such as named pipes are skipped, because `pass show` has nothing to decrypt for them.
- Every name is listed, including names that aren't valid UTF-8. See [Names that aren't UTF-8 or printable](#names-that-arent-utf-8-or-printable).
- Listing only reads directory entries. It never opens or decrypts a file and never writes to the store.

The names are sorted once after listing so the order is stable.

If any folder in the store can't be read, for example because of its permissions, listing fails. `ui::run` prints the folder and the reason to stderr and exits with status 1 before the picker opens:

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

The decrypted text stays in memory only until it's handed to the clipboard. It is never shown in the UI or written to disk.
