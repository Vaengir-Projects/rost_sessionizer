# Q1: `open` Builds Its List Through Machinery It Doesn't Need

## Where:

`src/commands/open.rs` (`open`, `get_directories`, `get_repos`, `get_worktrees`); `src/utils/types/dir.rs`
(`HashMapExtend`, `Dirs`); `src/db.rs` (`scores`, `scores_at`)

- **a)** `HashMapExtend` is a trait on the type alias `Dirs` with two ways to merge entries, `try_insert_dir` and
  `try_extend`. The difference never shows. Every batch built with `try_insert_dir` either has unique names (tmux
  sessions, rows of the frecency database) or only holds entries that have no score and aren't sessions, and for those
  `try_extend` also keeps the first one.
- **b)** Because `try_extend` takes a map, `get_directories`, `get_repos`, `get_worktrees` and `scores_at` each build
  a `HashMap` that only lives until it's merged. The database module returns the type of the fzf list.
- **c)** `open` goes through an array of four `&dyn Fn() -> Result<Dirs>`, a `OnceCell` and the `discovered_dirs`
  closure. All of that only makes sure the configured paths are walked once, and only when a mode other than
  `frecency` is asked for.
- **d)** `sort` clones every entry. It reads the default session from the config and lives with the shared types,
  although only `open` uses it.

## Failure:

Adding a search mode means a new closure in the array, a new map-building function and a choice between
`try_insert_dir` and `try_extend`, although both do the same for every caller. Reading `open` means following four
closures and a lazy cell to find out when the file system is walked.
