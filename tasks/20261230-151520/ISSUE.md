# B1: Worktree Names Ignore the Disambiguated Repo Name

## Where:

`src/commands/open.rs` (`get_worktrees`)

When a folder name occurs more than once, `discover` puts the parent directory in front of it (`work/api`,
`personal/api`). `get_worktrees` keeps that name for the repo itself (`repo.clone()`), but builds the names of the
repo's worktrees from `repo.path.file_name()` instead of `repo.name`. The worktrees of both repos then get the same
name, and `try_insert_dir` keeps only the first one. This differs from the collisions accepted in #20261104-194936.
Here `discover` had already made the two names distinct, and `get_worktrees` throws that away.

## Failure:

`paths = ["~/work", "~/personal"]`, and both contain a repo `api` with a worktree `main`. `open -s worktrees` lists
`work/api`, `personal/api` and a single `api/main`, which points to `~/work/api/main`. `~/personal/api/main` doesn't
show up in any search mode, because `dirs` and `repos` don't look inside repos. Only `frecency new` can reach it.

# Fix

`get_worktrees` now names worktrees after the entry name of their repo instead of the repo's folder. When `discover`
puts the parent directory in front of a repo name that occurs more than once, the worktrees keep it as well:
`work/api/main` and `personal/api/main` instead of a single `api/main`. Repos with a unique name keep their worktree
names. `frecency add -w` still builds the name from the two folders, see #20261230-153821.
