# Plan

`src/commands/cli.rs` defines the whole command line, not a subcommand, but sits next to the subcommand modules. Move
it to `src/cli.rs`, next to `src/run.rs`, which uses it.
Consider moving all parts of lib into its own subdirectory, so `src` only contains the files `main.rs` and `lib.rs`.
