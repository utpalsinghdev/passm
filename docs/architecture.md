# Architecture

passm is one binary, `passm`, in the `apps/tui` member of the Cargo workspace. The code is split by responsibility so each area can change without touching the others.

| Module | File | Responsibility |
| --- | --- | --- |
| `main` | `src/main.rs` | Startup only: hand off to the clipboard holder when passm runs as one, discover the store, load history, start the UI. |
| `store` | `src/store/` | Find the store (`discovery.rs`), list entry names (`listing.rs`), and decrypt through `pass` (`pass.rs`). |
| `search` | `src/search/` | Score names with `frizbee` (`matcher.rs`), compute frecency (`frecency.rs`), and order results (`ranking.rs`). |
| `history` | `src/history.rs` | Load, update and save usage history. It has no matcher code. |
| `clipboard` | `src/clipboard.rs` | Put text on the system clipboard. It does not import Cursive, the store or search. |
| `ui` | `src/ui/` | The Cursive picker (`picker.rs`), copy flow (`copy.rs`), error dialog (`dialog.rs`), and picker state (`state.rs`). |

Dependencies point one way. `ui` uses `store`, `search`, `history` and `clipboard`. `search` reads the `Usage` data type from `history`, but it gets the records as an argument and never reads files. `store`, `history` and `clipboard` don't depend on each other.

## Startup → pick → copy

1. `main` resolves the store with `Store::discover`, passing `PASSWORD_STORE_DIR` and the home directory in. If the store is missing or has no `.gpg-id`, it prints the reason to stderr and exits with status 1 before Cursive starts. See [store.md](store.md).
2. `main` loads `history.json` with `History::load`. A missing or broken file is empty history. See [history.md](history.md).
3. `ui::run` lists the entry names once. If a folder can't be read, it prints the folder and the reason to stderr and exits with status 1. Otherwise it opens the picker. Each keystroke and each `Ctrl+S` calls `search::rank` with the names, the query, the sort mode and the history records, then fills the list and selects the first row. See [search-and-ranking.md](search-and-ranking.md).
4. `Enter` runs `ui::copy::copy_entry`. It asks the store to decrypt the entry, passes the password to `clipboard::copy`, records and saves the pick with `History::record_pick`, and quits Cursive. Any failure opens an error dialog and leaves history alone. See [clipboard.md](clipboard.md).
5. After Cursive exits, `ui::run` prints which entry was copied (never the password) and returns status 0.

## Where later features plug in

The requirement lists features 3 to 7, which aren't built yet. This layout leaves a place for each:

- **Folder tree (feature 3).** A new `ui` view opened with `Ctrl+T` from the picker's `OnEventView`. It can reuse `Store::entry_names` and split names on `/`. Coloured folders belong in the label built in `ui::picker::refresh`.
- **Managing entries (feature 4).** Write operations (`pass insert`, `pass mv`, `pass generate`) go in `store/pass.rs` next to `show_password`, each called with separate arguments. The editor session gets its own module, so the UI only asks for "edit this entry".
- **Git history (feature 5).** A `store` function that detects `.git` in the store, and a `ui` action that suspends Cursive to run LazyGit in the store directory.
- **TOTP (feature 6).** A module that turns the decrypted entry into what should be copied. `ui::copy` would call it between decryption and `clipboard::copy`. Today the first line is always copied.
- **File entries (feature 7).** `ui::copy` would branch to an export dialog instead of the clipboard for file entries.
