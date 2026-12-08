# Usage history

passm remembers which entries were copied so smart ranking can put them first. The history lives in the `history` module, separate from the matcher.

## Location

```text
<data dir>/passm/history.json
```

`<data dir>` is the platform user-data directory from the `dirs` crate:

| Platform | Data directory |
| --- | --- |
| Linux | `$XDG_DATA_HOME`, or `~/.local/share` |
| macOS | `~/Library/Application Support` |
| Windows | `%APPDATA%` (`C:\Users\<name>\AppData\Roaming`) |

If passm can't determine the data directory at all, it says so on stderr and exits with status 1 before starting the UI.

## Format

The file is a JSON object keyed by entry name. Each value holds only the pick count and the last pick time in Unix seconds:

```json
{
  "work/github": {
    "count": 3,
    "last_picked": 1796749639
  }
}
```

There are no other fields. Plain JSON is easy to read, edit or delete by hand.

## Loading

`History::load` reads the file at startup. A missing, unreadable or malformed file, including one with unexpected fields, is treated as empty history. Losing ranking data is a small cost, while refusing to start would block the user from their passwords.

## When it is written

History is written only after a password reaches the clipboard. Moving the selection, typing, switching the sort mode and quitting with `Esc` never touch the file. If decryption or copying fails, the record isn't changed.

`History::record_pick` records and saves in one step:

1. It creates the `passm` directory if needed.
2. It takes an exclusive lock on `history.json.lock` in that directory, using the operating system's file lock (`File::lock`).
3. It reads `history.json` again, adds the pick, and writes the result.
4. The lock is released when the lock file is closed.

Reading the file again under the lock matters when two pickers are open at the same time. Each one loaded history at startup, so if both saved their startup copy, the second save would drop the first pick. Because each save starts from the file as it is now, both picks survive. The lock file stays in the directory, because deleting it would let two processes lock different files.

Writing is atomic. passm writes the JSON to a temporary file in the same directory, then renames it over `history.json`. A crash mid-write leaves either the old file or the new one, never half of each.

## Permissions

On Unix, the `passm` directory is set to mode `0700`, and `history.json` and the lock file are created with mode `0600`. The temporary file is created with `create_new`, so the write never follows a link someone left at that path. Entry names such as `bank` or `work/github` show which accounts the user has, and `pass` protects its own store the same way by running with `umask 077`. The `saved_history_is_private_to_the_user` test checks both modes.

If saving fails after a successful copy, the password is still on the clipboard. passm exits with status 0 and prints a warning about the history file to stderr.

## Why it holds no secrets

History stores entry names, which are already visible as file names in the store, plus counts and times. The decrypted password is never passed to the `history` module, so it can't end up in the file. The `saved_json_holds_only_names_counts_and_times` test checks that the saved JSON has no other keys.
