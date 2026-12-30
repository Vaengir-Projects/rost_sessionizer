# Q7: `Dir` Is Built from Tuples

## Where:

`src/utils/types/dir.rs` (`Dir`, `From`, `TryFrom`, `PartialEq`); `src/commands/frecency.rs` (`new`, `add`);
`src/db.rs` (`scores_at`)

- **a)** Outside the tests, `Dir` is created with `Dir::from((name, path, None))` in five places and with
  `Dir::try_from((name, path))` in one. The tuple says nothing about what its parts mean, and the third one is a bare
  `None` almost everywhere.
- **b)** The field `rank` holds the frecency *score* (`scores_at` passes `row.score`), while the database has a column
  `rank` with a different value. `frecency list` shows both next to each other.
- **c)** `PartialEq` compares only the names, so two entries with different paths are equal. No code outside the tests
  compares entries.
- **d)** `frecency new` checks its path with `usable_path` (canonical and a readable directory) through `TryFrom`.
  `frecency add` only canonicalizes the current directory. Both then end with the same lines that open the database,
  log and call `db::new`.

## Failure:

`Dir::from((name, path, Some(row.score)))` and `Dir::from((name, path, Some(row.rank)))` both compile and look equally
right, but the second one sorts fzf by the raw rank. A test that compares two entries with `assert_eq!` passes even
though their paths differ.
