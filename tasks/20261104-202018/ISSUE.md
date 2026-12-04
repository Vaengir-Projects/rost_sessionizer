# TODOs

- [x] Publish crate
- [x] Add back semver action in check.yml
- [x] Add the crates.io and docs.rs badges to the README

# Changes

- 0.1.0 is published on crates.io, `cargo install --locked rost_sessionizer` installs it.
- The package only contains `src/`, the README and the license.
- The library's only public API is `run()`. `main.rs` calls it, everything else is `pub(crate)`.
- The README has crates.io and docs.rs badges.
- The semver job in `check.yml` runs again and compares against the published version.
