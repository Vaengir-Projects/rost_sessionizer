# Q5: Config Reading and Path Checks Are Written Twice

## Where:

`src/config/mod.rs` (`init`); `src/config/validate.rs` (`validate`); `src/commands/open.rs` (`open`)

- **a)** `init` and `validate` both read the config file with the same three cases: parse the text, use the defaults
  when the file doesn't exist, fail otherwise.
- **b)** `open` and `validate` both run every configured path through `Dir::configured` and collect the errors as
  warnings. They word the case without paths differently, "Configuration needed: set SESSIONIZER_PATHS or paths in
  …" in `open` and "no paths configured" in `validate`.
- **c)** `validate` prints the configuration with `{config:#?}`, so its output is the `Debug` derive of internal
  types, e.g. `SessionName("Default")` and `Window { name: None, layout: None, panes: [""] }`.

## Failure:

A new check for the configured paths, or a change to how the file is read, has to be made in both places. If one is
forgotten, `open` and `config validate` disagree. Renaming a field of `Config` or `Window` changes what
`config validate` prints.
