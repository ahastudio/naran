# Implementation Plan: File Menu

## Summary

The feature is built Outside-In with stubs: the acceptance tests that drive the window are written first and fail, the file rows are built with the menu below them stubbed, and the next step replaces the stub with the real menu target and the real reveal.
The menu is the one of the groups and the repositories; a file is one more thing it can be opened on.

## Requirements

1. Open a menu on a file row of the Staged and Unstaged lists (FR-1)
2. Reveal the file in Finder from it, with nothing asked (FR-2, FR-4)
3. Close it after the choice and on a press outside (FR-3)
4. Report a Finder that cannot start (FR-5)
5. The same menu on the files of a past commit (FR-1)

## Critical Files

### New Files

none

### Modified Files

- `app/src/workspace/menu.rs`: a menu target for a file and its one item
- `app/src/workspace/detail/file_lists.rs`: the right-button press on a file row
- `app/src/workspace/detail/commit_view.rs`: the same press on the file rows of a past commit
- `app/src/workspace/tests/file_menu_acceptance.rs`: the acceptance tests

### Reference Files

- `app/src/workspace/membership.rs`: showing a path in Finder and reporting a failure
- `app/src/finder.rs`: `open -R` in another process, with a stand-in program for tests
- `app/src/workspace/tests/staging_acceptance.rs`: opening a repository with files and finding a row

## Architecture

### User Flow

```text
Right-click a file row → menu at the pointer → Reveal in Finder → file shown, menu closed
Right-click a file row → press outside → menu closed
```

### Event Flow

```text
Right button on a row → menu target = selected repository folder + file path → menu drawn
Click on the item → close the menu → show the path in Finder → report if it fails
```

### Domain Model

- A menu target is a group, a repository or a file; the file is the full path.

## Implementation Steps

The work starts with the acceptance tests, then goes from the outside in: the screen, then the workspace.
Every test is named in exactly one step.

### Step 0: Acceptance Tests

**Red:** Write the tests that open a repository with changed files, press the right button on a file row and click in the menu.
They are written first and fail until the last step.
`right_clicking_a_file_offers_reveal_in_finder`, `a_press_outside_the_file_menu_closes_it_and_reveals_nothing`, `a_finder_that_cannot_start_shows_a_failure_for_the_file` and `right_clicking_a_file_of_a_past_commit_offers_reveal_in_finder` in `app/src/workspace/tests/file_menu_acceptance.rs`.

**Green:** They keep failing until the last step and pass when it is done; no code is written for them directly.

**Refactoring:** The tests share a helper that opens the menu of the file with the Finder program they give, and one that clicks the first item.

### Step 1: Screen - the file row

**Red:** The Step 0 tests show that a right click on a file row does nothing.

**Green:** The file rows of the Staged and Unstaged lists and of a past commit open the menu on the right button, with the menu below stubbed to a fixed target (`app/src/workspace/detail/file_lists.rs`).

**Refactoring:** The press is added in one place, so both lists get it.

### Step 2: Workspace - the menu target

This step replaces the stub of Step 1 with the real target and the real reveal.

**Red:** The Step 0 tests show that the menu has no item and reveals nothing.

**Green:** The menu has a target for a file, which is the folder of the selected repository joined with the path of the file, and its one item shows that path in Finder, closes the menu and reports a failure (`app/src/workspace/menu.rs`).

**Refactoring:** The item uses the same close, reveal and Finder as the repository menu.

## Verification

### Build

```bash
mise run check
```

### Test

```bash
cargo test --workspace
```

### Manual Test

1. Open the app with `cargo run -p naran-app`, select a repository with changed files and right-click one.
2. Check that Reveal in Finder shows the file and the menu closes.
3. Press the right button outside an open menu and check that it closes.

## Considerations

### Reusing Existing Code

- The menu panel, the cover that closes it, the item look and the reveal are those of the repository menu.

### Compatibility

- Finder is started in another process, like for a repository, so Naran never waits for it.
