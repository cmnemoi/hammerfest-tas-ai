# TDD / XP
- Work in small batches.
- Find the tiniest commit you can push in production ASAP.
- Commit atomically, with [Conventional Commits](https://www.conventionalcommits.org). On `main`, a `feat`, `perf` or `fix` that changes a libTAS movie releases the films: see `docs/release.md`.
- Rebase your branch onto `main`, never merge `main` into it: the notes of the release would forget your commits. A hook refuses these merges before a push.
- For new behaviour, write the failing test before production code.
- For refactoring, stay green and preserve behaviour.
- Run the relevant tests and static analysis before and after each batch, and fix anything you broke before continuing.

# Clean code
Whenever you write or refactor code, load the `micro-design` skill.

# Checks
- `mise run install` puts the git hooks of prek in the clone. Do it before your first commit.
- `mise run check` runs the checks of the CI. The CI also films the runs that changed.

# Films
Each time a run changes, run `mise run film` with its name: it writes the libTAS movie, then films it with its sound.

# Documentation
The pages of `docs/` follow [Diátaxis](https://diataxis.fr): a page teaches, guides, describes or explains, and does only one of them. Use short sentences and plain words.
