# L1: `open` Doesn't Check That It Runs Inside Tmux

## Where:

`src/commands/open.rs` (`open`)

Outside tmux, `open` doesn't fail with a clear message. Without a server it stops right away at `list-sessions`. With a
server running it only fails after the fzf selection: `display-message` has no client there, so `client_terminal_size`
(`src/utils/tmux.rs`) gets `x` and fails with "Error parsing cols". None of these errors say `open` has to run inside
tmux.

# L2: Database Busy Timeout

## Where:

`src/db.rs:36-39`

`busy_timeout` lowers rusqlite's default of 5 s to 0.5 s, and it's set only after the WAL pragma. Two `open` runs at
the same moment can fail with "database is locked".

# L3: Completion Output Is Wrong

## Where:

`src/main.rs:45`; `src/commands/cli.rs:130-144`

- `main.rs:45` always prints "Generated bash completion script", whichever shell was chosen.
- `print_completions` writes separator lines and an instruction to stdout around the script, so `rost_sessionizer -G
  zsh > _rost_sessionizer` produces a broken file.

# L4: `-s` Without a Value Searches Nothing

## Where:

`src/commands/cli.rs:33`

`num_args(0..=4)` accepts `open -s` with no value. The list then only contains `Default` and the open sessions.

# L5: `--verbose` Does Nothing

## Where:

`src/main.rs:26`

The flag is parsed into `_verbose` and never used.

# L6: Frecency Subcommands

## Where:

`src/db.rs:53-68`, `:240-245`; `src/commands/frecency.rs:34-37`

- `frecency rm` succeeds without any message when the name doesn't exist.
- ~~`frecency new` with a name that already exists shows the raw SQLite UNIQUE error. `modify` already maps that error
  to a readable message.~~ Fixed in #20261104-195341.
- `frecency new` accepts a path to a file.

# L7: Copy-Pasted or Wrong Text

- `frecency()` doc comment says "Kills the session the user is currently attached to." (`commands/frecency.rs:11`)
- `startup()` doc comment says "Allows user to select the session they want to open." (`commands/startup.rs:10`)
- ~~Worktree errors say "Error finding all repos" (`commands/open.rs:58`, `:72`).~~ Fixed in #20261104-194936.
- ~~`validate_name` says "use '_' or '_' instead" (`utils/mod.rs:51`).~~ Fixed in #20261104-192731.
- Typos:
  - ~~`tmux_session_exisits`~~ Fixed in #20261104-193256.
  - "conntection" (several places).
  - `now()` context "Error getting" (`db.rs:17`).
- ~~`tmux_command_without_output`'s error message has an unbalanced backtick and pretty-prints the args across several
  lines (`utils/tmux.rs:14`).~~ Fixed in #20261104-193256.

# L8: Duplicated or Wasted Work

- `get_directories` and `get_repos` are identical apart from the `.git` check (`commands/open.rs:102-150`).
- ~~In `all` mode, the configured paths are read and canonicalized three times per `open`.~~ Fixed in #20261104-195203.
- The score SQL `CASE` is written twice, in `list` and in `scores` (`db.rs:111-121`, `:291-300`).
- ~~`existing_session_names()` runs twice per `open` (`commands/open.rs:28`, `:242`).~~ Fixed in #20261104-193829.
- ~~`config::default_session()` runs in every sort comparison, reading an environment variable and allocating a string
  each time (`commands/open.rs:295`, `:298`).~~ Fixed in #20261104-192731.
- ~~`get_client_terminal_size` calls tmux directly instead of going through the wrappers in `tmux.rs`
  (`utils/mod.rs`, `get_client_terminal_size`).~~ Fixed in #20261104-193619.
- ~~`existing_session_names` does `.context(…).unwrap()`, so the context is pointless and an unexpected line panics
  (`utils/tmux.rs:83-84`).~~ Fixed in #20261104-193619.

# Fix

- L1: `open` also works outside tmux: without a running server it starts with no sessions, and after the selection
  it attaches instead of switching. The frecency update happens before switching or attaching.
- L2: The busy timeout is set before the WAL pragma and raised to 3s.
- L3: `-G <shell>` writes only the completion script to stdout. stderr names the shell and where the script has to go,
  `--help` explains the flag.
- L4: `--search` needs at least one value.
- L5: `-v`/`--verbose` works with every command: `-v` logs each step, `-vv` also every tmux command, the fzf call and
  database details. The output goes to stderr, `RUST_LOG` can override the level.
- L6: `frecency rm` reports a missing entry, `frecency new` only accepts readable directories.
- L7: Fixed the doc comments of `frecency()` and `startup()`, "conntection" and the context in `now()`.
- L8: The frecency scores come from a single query. `get_directories` and `get_repos` stay separate on purpose, as two
  short functions with clear names.
