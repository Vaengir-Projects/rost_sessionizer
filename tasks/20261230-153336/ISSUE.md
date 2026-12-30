# B2: Non-UTF-8 Paths Break the Frecency Database

## Where:

`src/db.rs` (`new`, `bump`)

Both functions bind `dir.path.to_str()`, which is `None` for a path that isn't valid UTF-8. rusqlite stores `None` as
NULL, and the STRICT `path TEXT NOT NULL` column rejects it as a constraint violation. `new` turns every constraint
violation into "already exists".

## Failure:

- You pick a folder in `open` whose name isn't valid UTF-8, e.g. `caf\xe9`. The session is created, then `bump` fails
  and `open` exits with an error before switching. The client stays where it was, and the next `open` lists the
  session as running.
- `frecency new cafe $'/srv/caf\xe9'` reports "Error: An entry named 'cafe' already exists", although no entry has
  that name.
