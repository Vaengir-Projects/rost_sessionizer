# Q6: `db.rs` Mixes Storage with the `frecency list` Table

## Where:

`src/db.rs` (`select_all`, `biggest_name`, `Time`, `tilde`, `new`, `modify`)

- **a)** `select_all` prints the table of `frecency list`. `biggest_name`, `Time` and `tilde` only exist for that
  table. Together with their tests that's about 180 lines of formatting in the database module.
- **b)** `Time` is an enum with four variants, `From<i64>` and `Display`, whose only job is turning seconds into
  "5m ago". Most of its tests check the variants, not the text.
- **c)** `biggest_name` returns a `Result` for an empty list, which its only caller has already ruled out, and
  `biggest_name_needs_rows` tests that path.
- **d)** `new` and `modify` each turn a constraint violation into "An entry named '…' already exists".

## Failure:

Changing a column of `frecency list` means editing the database module, and a reader of `db.rs` has to skip the
formatting code and its tests to find the SQL. A change to the "already exists" message has to be made twice.
