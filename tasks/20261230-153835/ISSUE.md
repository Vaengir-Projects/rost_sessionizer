# Q9: The Nonempty `windows` and `panes` Rule Isn't Part of the Type

## Where:

`src/config/mod.rs` (`Window`, `resolve`); `src/utils/tmux.rs` (`create_tmux_session`)

`resolve` rejects an empty `windows` list and a window without panes. Both are plain `Vec`s, so `create_tmux_session`
can't rely on that. It splits the panes with `let Some((first, rest)) = window.panes.split_first() else { continue; }`,
a branch that can't run, and if it ever did, the window would be skipped without a message. An empty `windows` list
makes the loop create nothing and return `Ok`.

## Failure:

A test or a future caller that builds a `Window` without going through `resolve`, e.g. with `panes: vec![]`, gets a
session without that window and no error. With an empty `windows` list no session is created at all, and `open` only
fails later, when switching to it.
