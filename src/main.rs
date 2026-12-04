//! Tmux Sessionizer rewritten in Rust.
//!
//! Originally inspired by `ThePrimeagen` and `saccorium`.
//! Rewritten because I wanted some more advanced features,
//! like working with *git worktrees*.

use anyhow::Result;

fn main() -> Result<()> {
    rost_sessionizer::run()
}
