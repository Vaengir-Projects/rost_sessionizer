# Q2: The CLI Is Looked up by String

## Where:

`src/commands/cli.rs` (`build_cli`, `open_command`, `frecency_command`, `config_command`); `src/run.rs` (`run`);
`src/commands/frecency.rs` (`frecency`, `new`, `modify`, `remove`); `src/commands/open.rs` (`open`)

The command line is defined in one file and read back in three others, by matching on the names of the subcommands
and arguments as strings. The values come back as `Option` even when clap guarantees them:
- `frecency.rs` has five `.context("Error getting the … value from the input")` calls on required arguments, and
  `run` has "No search mode given" for an argument with a default value. None of them can fire.
- `run` and `frecency` need three `unreachable!` arms for subcommand names that clap already rejects.
- `open` takes clap's `ValuesRef<'_, SearchMode>`, so the parser's type reaches into the command.

Adding an argument means changing the definition, the string lookup and an error message that can't happen.
Related: #20261204-143905 (moving the CLI definition).

## Failure:

Renaming the argument `old_name` in `cli.rs` and forgetting `frecency.rs` compiles. `frecency modify` then fails or
panics when it runs, and only the cli tests catch it. The same goes for a typo in a subcommand name in `run.rs` or
`frecency.rs`, which ends in an `unreachable!` panic.
