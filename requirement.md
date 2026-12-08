# Project requirement

A terminal password manager for Linux, macOS, and Windows that works with the standard Unix `pass` store. Run `passm` to open the TUI. Find and copy a password without using the mouse. Use `pass` and GPG for storage and encryption.

## Language and framework

Use Rust and the Cursive framework. Name the executable `passm`.

## Folder structure

Use a Cargo workspace at the repository root. Put the terminal application in `apps/tui` and list it as a workspace member in the root `Cargo.toml`.

```text
.
├── Cargo.toml
├── docs/
└── apps/
    └── tui/
        ├── Cargo.toml
        └── src/
            └── main.rs
```

Define the `passm` executable in `apps/tui/Cargo.toml`. Add future apps as sibling folders under `apps/`, such as `apps/desktop` or `apps/browser-extension`. For this assignment, `tui` is the only app under `apps/`.

## Features

1. Set up the store. Open an existing `pass` store without migration. For a new store, guide the user through choosing a GPG key and offer to initialize Git.
2. Find and copy an entry. Open a flat list of entries when the user runs `passm`.
    - Use the `frizbee` crate to filter and score matches as the user types. Match against entry names and folder paths regardless of case. Match letters in order even if they aren't adjacent. For example, `gh` matches `work/github`, and `wrk/gh` matches the same entry by path. Prefer exact and contiguous matches over scattered matches.
    - With no query, rank entries by how recently and how often the user picked them. Preselect the highest-ranked entry so `Enter` works without typing. A recently used entry should move up, and repeated use should be able to push it above an older favorite.
    - With a query, rank by match quality first and use recent and frequent use to break ties. Let `Ctrl+S` switch between smart and alphabetical sorting.
    - Keep usage history separate from the fuzzy matcher. Save each entry's pick count and most recent pick time between launches. Update the history after a successful copy, not when the user only highlights an entry. Never store secret values in the history or include them in search results. Press `Enter` to copy the selected password to the system clipboard and close the picker.
3. Browse folders. Press `Ctrl+T` from the terminal picker to open the folder tree and manage nested entries. Distinguish folders by color in the flat list. Let users create entries in the current folder or enter a path such as `work/example` when adding an entry.
4. Manage entries. Let users add a password manually or generate one. Provide actions to edit, rename, move, export, and rotate an entry. Ask for confirmation before replacing a password. Open edits in a clean editor session with plugins, LSPs, and swap files disabled.
5. Inspect Git history. When Git is enabled, offer a shortcut to open the store in LazyGit. Show how to recover a previous entry after a local rotation. Rotating an entry changes the stored value, not the password on the website.
6. Handle two-factor codes. Detect a TOTP setup URI on the clipboard in the add menu and suggest its account name. Mark TOTP entries distinctly. Selecting one in the terminal picker must copy the current six-digit code to the clipboard, not the setup URI.
7. Store and export files. Add a file to the encrypted store. When a user selects a file entry, ask for an export path instead of copying its contents. Make clear that the exported file is decrypted.

## Rules to follow

1. Don't add comments or Rust doc comments to source files. Use clear names in the code. Keep documentation about how the app works and why decisions were made in Markdown files under the root `docs/` folder.

2. Keep source files small and focused. Use [Rust modules](https://doc.rust-lang.org/book/ch07-05-separating-modules-into-different-files.html) to separate the Cursive UI, password-store access, search and ranking, and clipboard handling. Keep `main.rs` focused on startup. If a file grows past a few hundred lines, look for a responsibility to split out. Reuse functions or views when two workflows need the same behavior, but don't split files just to hit a line count or create a shared crate for an app that doesn't exist yet.
