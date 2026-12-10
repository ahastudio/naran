# Findings & Decisions

> **Update this file immediately whenever there is a technical finding or an important decision.**

## Requirements

- A right click on a file of the Staged or Unstaged list, or of a past commit, opens a menu like the one of a repository.
- The menu has one item for now, Reveal in Finder.

## Research Findings

### Codebase Structure

- `app/src/workspace/menu.rs` draws the menu of a group or a repository and closes it on a press outside.
- The file rows are drawn in `app/src/workspace/detail/file_lists.rs` and `file_rows.rs`.
- `app/src/workspace/membership.rs` shows a path in Finder and puts a failure in the status bar.

### Existing Patterns

- A menu target says what the press landed on, and each target lists its own items.
- Tests swap the Finder program, so no Finder window opens.

## Resources

### Documents

- `README.md`: screen, features and folder layout
- `AGENTS.md`: commands and enforced rules

### Code References

- `app/src/workspace/menu.rs`, `app/src/workspace/detail/file_lists.rs`, `app/src/workspace/membership.rs`, `app/src/finder.rs`

### API Endpoints

none

## Technical Decisions

| Decision | Rationale |
| -------- | --------- |
| A new feature folder, not the groups and repositories one | The file lists belong to staging and diff viewing; groups and repositories are columns of their own |
| One more menu target for a file | The panel, the cover and the reveal are shared with the repository menu |
| The path is the selected repository folder joined with the file path | A worktree is selected like a repository, so its files are revealed in its own folder |
| The rows of a past commit get the same menu | Every file row of a list is meant to have it; the helper that adds the press is shared (`with_file_menu`) |

## Issues Encountered

none

## Learnings

### The tests drive the Unstaged list (2026-12-10)

The staged and the unstaged rows are built by the same code, so the window tests press only an unstaged row.

### A deleted file cannot be shown (2026-12-10)

`open -R` fails for a path that is not on disk, so a file that a commit deleted ends in the Finder failure message of the status bar.
