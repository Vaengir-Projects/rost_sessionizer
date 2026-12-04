# Plan

Add validate as option for config that validates the current config file and helps if there are issues.

# Changes

- `rost_sessionizer config validate` prints the effective configuration and lists every problem. Errors are an
  unreadable or invalid config file, invalid values and a missing tmux or fzf. Warnings are unusable paths, no paths,
  fzf older than 0.63 and programs from the layout that aren't in PATH.
- On errors the exit code is 1.
- `config example` and `config validate` run before the configuration is loaded, so both work with a broken config.
