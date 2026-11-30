# Plan

Go through all the existing doc comments and validate them. Also check for missing comments.

# Changes

- Every public item has a doc comment that matches its current behavior, including `# Errors`. Internal items only got
  one where the name doesn't tell what they do.
- Module docs live in the module files (`//!`) and start with a summary sentence instead of a heading. The duplicates
  on the `mod` declarations are gone.
- Removed the two code comments that only restated the code.
- `missing_docs` warns about undocumented public items, and the CI doc job fails on rustdoc warnings.
