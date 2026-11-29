# Plan

[deps.rs](https://deps.rs/repo/github/Vaengir-Projects/rost_sessionizer) reports rusqlite as outdated. The currently
used version is 0.40.2 but 0.43.0 is available.

# Changes

- `rusqlite` 0.43.0 (bundled SQLite 3.54) instead of 0.40.2. No code changes were needed.
- rusqlite 0.41 and newer need Rust 1.89, so the MSRV is now 1.89: `rust-version`, the `msrv` job in check.yml, the
  README and the required `ubuntu / 1.89` check in the ruleset.
