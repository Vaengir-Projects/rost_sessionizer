# Q3: Two Session Creators and Three Ways to Run Tmux

## Where:

`src/commands/startup.rs` (`startup`, `create_default_session`); `src/utils/tmux.rs` (`tmux_command_without_output`,
`tmux_command_with_output`, `tmux_session_exists`, `switch_or_attach`, `create_tmux_session`)

- **a)** `startup` builds its own `attach-session -t =<name>:^` instead of calling `switch_or_attach`, which does the
  same. Inside tmux it checks twice whether the default session exists, once in `startup` and again in
  `create_default_session`.
- **b)** `create_default_session` creates a session with its own `new-session` and `new-window` calls next to
  `create_tmux_session`. It reads the home directory from `$HOME`, while `open` and the config use `dirs::home_dir()`.
- **c)** tmux runs in three ways: `tmux_command_without_output`, `tmux_command_with_output` and a `Command` built by
  hand in `tmux_session_exists`, each with its own debug message. `tmux_command_without_output` is `pub(crate)` only
  because `startup` builds tmux arguments itself.
- **d)** Most functions repeat the module name: `tmux::tmux_switch_client`, `tmux::tmux_kill_session`,
  `tmux::create_tmux_session`.

## Failure:

A change to how sessions are created or attached has to be made twice. The size fix from #20260911-231520 only reached
`create_tmux_session`, so a default session that `startup` creates inside tmux still starts with tmux's default size.
A failing tmux command prints its message to the terminal with `tmux_command_without_output`, but puts it into the
error with `tmux_command_with_output`.
