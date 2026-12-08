# Search and ranking

The `search` module decides which entries are visible and in what order. It takes the entry names, the query, the sort mode, the usage records and the current time as arguments, and returns the visible entries in order. It doesn't read files or know about the UI.

## Matching

`search::matcher::match_scores` uses the [`frizbee`](https://crates.io/crates/frizbee) crate with:

- `CaseMatching::Ignore`, so `GH` and `gh` match the same entries.
- `max_typos(Some(0))`, so every query letter must appear in the name, in order. The letters don't need to be next to each other: `gh` matches `work/github`.

The query is matched against the full entry path, not only the last segment. Folder names count too: `wrk/gh` matches `work/github`. Entries that don't match are hidden.

frizbee scores each match with a Smith-Waterman alignment. Matched letters add to the score, gaps between them cost points, and matches at the start of the name or after a delimiter like `/` or `-` get a bonus. Usually this means a contiguous match such as `git` in `mail/legit` scores higher than the scattered `g…i…t` in `mail/gaming-site`, and an exact match scores highest.

The bonuses can make a scattered match tie with a contiguous one. `git` scores 52 on both `go/indigo-tracker`, where `g` starts the name, and `work/git`. Frecency breaks ties, so history alone could put the scattered entry first. To prevent that, `match_scores` also records whether the query appears as one contiguous piece of the name, ignoring case. A contiguous match always ranks above a scattered one, and the frizbee score orders entries within each group.

## Frecency

"Frecency" combines how often and how recently an entry was picked. For an entry with a history record:

```text
frecency = count × 0.5 ^ (age / 7 days)
```

`count` is the number of successful copies and `age` is the time since the last one. The pick count loses half its weight for every week since the last pick.

The formula meets the two rules the picker needs:

- **Recency wins when counts are equal.** With the same `count`, a smaller age gives a larger result.
- **Repeated recent use beats an old favourite.** An entry picked 20 times, last a month ago, scores about `20 × 0.5^4.3 ≈ 1.0`. An entry picked 3 times today scores 3, so it moves above the old favourite. One pick today (score 1) isn't quite enough, which stops a single stray copy from reshuffling the list.

A week is long enough that an entry used every few days keeps its place, and short enough that an entry dropped a month ago stops dominating.

Entries without a history record have no frecency. They always come after every entry that has one, even an entry whose score has decayed close to zero. Records for names that are no longer in the store are never looked up, so deleted entries have no effect.

## Order

In **smart** mode, which is the default:

- With an empty query, every entry is shown. Entries with history come first, by frecency from high to low. Entries without history follow in alphabetical order.
- With a query, only matching entries are shown. Contiguous matches come before scattered ones. Within each group, entries are ordered by frizbee score from high to low, then frecency, then name.

The query is matched exactly as typed. passm doesn't trim it, so a space at either end is part of the query: `work/team ` matches `work/team email` but not `work/team-note`. Only a query with no characters at all counts as empty, and a query of spaces matches only names that contain a space. This applies in both sort modes.

The picker selects the first row after every change, so `Enter` with an empty query copies the most-used entry.

## Alphabetical mode

`Ctrl+S` switches between smart and alphabetical mode. Alphabetical mode orders the visible entries by name in ascending order, with or without a query. Non-matching entries are still hidden. The header always shows `Sort: smart` or `Sort: A–Z`.

passm always starts in smart mode. The mode isn't saved, because the default should be the ranking that makes `Enter` most useful.
