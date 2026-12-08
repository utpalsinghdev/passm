# Architecture

passm is one binary, `passm`, in the `apps/tui` member of the Cargo workspace. The code is split by responsibility so each area can change without touching the others.

| Module | File | Responsibility |
| --- | --- | --- |
| `main` | `src/main.rs` | Startup only: hand off to the clipboard holder when passm runs as one, discover the store, load history, start the UI. |
| `store` | `src/store/` | Find the store (`discovery.rs`), list entry names (`listing.rs`), turn native file names into text names and back (`name.rs`), and decrypt through `pass` (`pass.rs`). |
| `search` | `src/search/` | Score names with `frizbee` (`matcher.rs`), compute frecency (`frecency.rs`), and order results (`ranking.rs`). |
| `history` | `src/history.rs` | Load, update and save usage history. It has no matcher code. |
| `clipboard` | `src/clipboard/` | Put text on the system clipboard: arboard on macOS and Windows, and on Linux a holder process (`holder.rs`) that serves the clipboard through Wayland (`wayland.rs`) or X11 (`x11.rs`). It does not import Cursive, the store or search. |
| `ui` | `src/ui/` | The Cursive picker (`picker.rs`), its header (`header.rs`) and entry list (`entry_list.rs`), row labels (`labels.rs`), selected name (`selected.rs`), key hints (`hints.rs`), name shortening (`shorten.rs`), copy flow (`copy.rs`), error and full-name dialog (`dialog.rs`), and picker state (`state.rs`). |

Dependencies point one way. `ui` uses `store`, `search`, `history` and `clipboard`. `search` reads the `Usage` data type from `history`, but it gets the records as an argument and never reads files. `store`, `history` and `clipboard` don't depend on each other.

## Startup → pick → copy

1. `main` resolves the store with `Store::discover`, passing `PASSWORD_STORE_DIR` and the home directory in. If the store is missing or has no `.gpg-id`, it prints the reason to stderr and exits with status 1 before Cursive starts. See [store.md](store.md).
2. `main` loads `history.json` with `History::load`. A missing or broken file is empty history. See [history.md](history.md).
3. `ui::run` lists the entry names once. If a folder can't be read, it prints the folder and the reason to stderr and exits with status 1. Otherwise it opens the picker. Each keystroke and each `Ctrl+S` calls `search::rank` with the names, the query, the sort mode and the history records, then fills the list and selects the first row. See [search-and-ranking.md](search-and-ranking.md).
4. `Enter` runs `ui::copy::copy_entry`. It asks the store to decrypt the entry, passes the password to `clipboard::copy`, records and saves the pick with `History::record_pick`, and quits Cursive. Any failure opens an error dialog and leaves history alone. See [clipboard.md](clipboard.md).
5. After Cursive exits, `ui::run` prints which entry was copied (never the password) and returns status 0.

## Picker layout

From top to bottom, the picker shows a one-line header, the Search input, the entry list, the `Selected` name and the key hints. It uses the terminal's own colours, with bold for labels and reverse video for the selected row.

The layout keeps working in narrow terminals:

- `ui::header::Header` always draws on one line. The count and sort mode (`3 of 3  Sort: smart`) are right-aligned and never shortened. The store path takes the remaining space and is shortened from the start, and the path and the `passm` title are dropped when there is no room for them.
- `ui::entry_list::EntryList` relabels every row each time the list is laid out, using `ui::labels::row_labels`. A name that fits is shown whole. A longer name is shown by path segment: the last segment always stays, folders are added from the end while they fit, and skipped folders become `…` (`…/identity-provider/admin-eu`). The end of a path is usually what tells similar entries apart.
- When two rows would still look the same, `row_labels` finds the segment nearest the end where those entries differ, keeps it in both labels and lays them out again. It repeats this until every label differs or there is nothing left to add. `personal/production/services/team-shared/github` and `work/production/services/team-shared/github` become `personal/…/services/team-shared/github` and `work/…/services/team-shared/github` at 38 cells, and two deep paths that differ only in an `eu` or `us` folder keep that folder (`…/eu/…/…rovider-admin-password`). If the kept segments alone are still too wide, the last segment is shortened from its start. If two rows still look the same after that, the difference is inside a long last segment, so `row_labels` shows each of those names from the first place it differs from the others: `…production-administrator-cre…` and `…staging-administrator-creden…`. Only the rows currently in the list are compared, so filtering can make labels longer again.
- Shortening measures terminal cells, not characters, and cuts only between grapheme clusters (`ui::shorten`, using `unicode-width` and `unicode-segmentation`, the same crates Cursive lays text out with). A CJK character such as `系` takes two cells, so counting characters would let the terminal clip the end of a name that was meant to stay visible. Cutting inside a cluster would split an accent from its letter.
- `ui::selected::SelectedName` shows the full name of the selected entry on at most two lines, so a very long path can't push the list or the key hints off the screen. When the name needs more room, part of it is replaced with `…`. If the name shares its start with another row in the list, the text from the first place it differs from the most similar row stays visible, and the gap goes before it (`work/customer…staging-administrator-credential-password`). Otherwise the middle is replaced and both ends stay (`department/account-mana` … `ity-provider-admin-password`).
- `Ctrl+O` opens a dialog with the selected entry's full name, which wraps and scrolls like the error dialog, so the exact path is always available before copying. `Esc` or `Enter` closes it. It shows the name only, never the entry's contents.
- `ui::hints::Hints` draws the key hints and wraps only between hints, never inside one, so `Ctrl+S sort` can't break across two lines. `Enter copy` and `Esc quit` come first, so the two most-used keys stay on the first line.
- The error dialog shows its title inside the scrollable text rather than in the frame, so a narrow window can't hide it, and the arrow keys scroll to any part of the message that doesn't fit.

## Where later features plug in

The requirement lists features 3 to 7, which aren't built yet. This layout leaves a place for each:

- **Folder tree (feature 3).** A new `ui` view opened with `Ctrl+T` from the picker's `OnEventView`. It can reuse `Store::entry_names` and split names on `/`. Coloured folders belong in the row labels that `ui::entry_list` builds.
- **Managing entries (feature 4).** Write operations (`pass insert`, `pass mv`, `pass generate`) go in `store/pass.rs` next to `show_password`, each called with separate arguments. The editor session gets its own module, so the UI only asks for "edit this entry".
- **Git history (feature 5).** A `store` function that detects `.git` in the store, and a `ui` action that suspends Cursive to run LazyGit in the store directory.
- **TOTP (feature 6).** A module that turns the decrypted entry into what should be copied. `ui::copy` would call it between decryption and `clipboard::copy`. Today the first line is always copied.
- **File entries (feature 7).** `ui::copy` would branch to an export dialog instead of the clipboard for file entries.
