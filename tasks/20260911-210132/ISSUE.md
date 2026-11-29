# Plan

Make layout on session creation configurable. For now a global config that applies to all sessions is good enough.
Configuration should happen in the config file.

# Changes

- `[[windows]]` in the config file describes the windows of the new sessions: an optional `name`, `panes` with one
  command per pane (`""` for just a shell) and an optional tmux `layout` preset.
- Every pane falls back to a shell when its command exits.
- Without `windows`, a new session gets a single shell. The previous fixed layout (Neovim and Bash) is the example in
  `rost_sessionizer config example`.
- `startup` creates the default session as before.
