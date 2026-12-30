# Q8: Naming Rules Live in Four Places

## Where:

`src/commands/open.rs` (`discover`, `get_worktrees`); `src/utils/types/dir.rs` (`Dir::configured`);
`src/commands/frecency.rs` (`add`)

Entries are named after their folder, or `<parent>/<folder>`. Each of the four places builds these names by hand from
`file_name()` and `to_string_lossy()`, and each one handles a path without a name differently. `discover` uses an
empty name, `get_worktrees` an empty repo name, `Dir::configured` fails with "has no name", and `add` fails with "The
current directory has no name (is it '/'?), please pass one".

## Failure:

A change to the naming rule has to find all four places. If B1 only changes `get_worktrees`, `frecency add -w` in
`~/personal/api/main` still names the entry `api/main`, while `open -s worktrees` lists the same folder as
`personal/api/main`. fzf then shows it twice.
