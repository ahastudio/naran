# Tasks: File Menu

## Goal

A right click on a file of the Staged or Unstaged list or of a past commit opens a menu with Reveal in Finder.

## Current Phase

✅ Phase 4: Testing

## Phases

### Phase 1: Requirements & Discovery ✅

- [x] Define requirements
- [x] Analyze existing code
- [x] Write the spec (spec.md)

### Phase 2: Planning & Structure ✅

- [x] Write the implementation plan (plan.md)
- [x] Analyze existing code in detail
- [x] Confirm that the related files and tests exist

### Phase 3: Implementation ✅

- [x] Step 0: Acceptance Tests - four window tests on the menu of a file
- [x] Step 1: Screen - the file rows of the lists and of a past commit open the menu
- [x] Step 2: Workspace - the menu target and the reveal

### Phase 4: Testing ✅

- [x] Confirm the full build
- [x] Confirm all tests pass
- [x] Acceptance tests: automated, driven through the window by gpui tests

## Notes

- Update the phase status as you go: ⏸️ waiting → 🔄 in progress → ✅ done.
- Record decisions in Technical Decisions of findings.md.
- Record errors in Issues Encountered of findings.md.
- The window tests of this feature are in `app/src/workspace/tests/file_menu_acceptance.rs`.
