# Q4: `open` Can Stop Halfway

## Where:

`src/commands/open.rs` (`open`); `src/utils/tmux.rs` (`create_tmux_session`); `src/db.rs` (`bump`)

- **a)** `create_tmux_session` creates the windows and panes one tmux command at a time. When one of them fails, the
  session stays half built and `open` exits with an error.
- **b)** After the session exists, `open` runs `db::bump` and `db::age` and only then switches. Every database error
  returns before the switch, e.g. B2, a full disk or a database that is still locked after the busy timeout.
- **c)** The rule that the default session is never scored lives in `db::bump`. It's the only reason `db.rs` reads
  the config.

## Failure:

- A window has more panes than fit into the terminal. tmux refuses to split it further and `open` reports the error.
  The next `open` lists the half-built session as running and switches into it.
- You pick a folder whose name isn't valid UTF-8 (B2). The session is created, `bump` fails, and the client never
  switches to it.
