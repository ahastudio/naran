# Feature Specification: File Menu

## Overview

A file of the Staged or Unstaged list has a right-button menu like the one of a repository.
It has one item, Reveal in Finder, and more can be added to it later.
The files of a picked past commit have the same menu.

## User Scenarios & Testing (mandatory)

Acceptance tests live in `app/src/workspace/tests/file_menu_acceptance.rs`.

### User Story 1: Reveal a changed file in Finder

- As: a user reading the changes of a repository
- I: right-click a file of the list
- So: I can see where it is on disk without leaving Naran

#### Acceptance Scenarios

Scenario 1: **Reveal from the menu**

- Given: an unstaged file row of the selected repository
- When: the user right-clicks it and chooses Reveal in Finder
- Then: the file is shown in Finder, the menu closes and nothing is asked
- Test: `right_clicking_a_file_offers_reveal_in_finder`

Scenario 2: **Press outside**

- Given: the menu of a file is open
- When: the user presses the right button away from the menu
- Then: the menu closes and nothing is shown in Finder
- Test: `a_press_outside_the_file_menu_closes_it_and_reveals_nothing`

Scenario 3: **Finder cannot start**

- Given: the menu of a file is open and Finder cannot be started
- When: the user chooses Reveal in Finder
- Then: the status bar reports the failure and the menu closes
- Test: `a_finder_that_cannot_start_shows_a_failure_for_the_file`

Scenario 4: **A file of a past commit**

- Given: a past commit is picked and its files are listed
- When: the user right-clicks a file of it and chooses Reveal in Finder
- Then: the file is shown in Finder under the selected repository and the menu closes
- Test: `right_clicking_a_file_of_a_past_commit_offers_reveal_in_finder`

## Functional Requirements (mandatory)

- FR-1: MUST open a menu at the pointer when the right button is pressed on a file of the Staged or Unstaged list and on a file of a picked past commit (US1 S1, S4).
- FR-2: MUST offer Reveal in Finder in that menu and show the file, which is found under the folder of the selected repository (US1 S1).
- FR-3: MUST close the menu after the choice and when the pointer is pressed outside it (US1 S1-S2).
- FR-4: MUST ask nothing before revealing (US1 S1).
- FR-5: MUST report a Finder that cannot start in the status bar (US1 S3).
- FR-6: SHOULD report a file that is not on disk, such as one a commit deleted, in the status bar like any Finder failure (US1 S3).

## Constraints (mandatory)

- CON-1: MUST NOT change or delete the file.
- CON-2: MUST NOT wait for Finder; it runs in another process.

## Success Criteria (mandatory)

- SC-1: A right click on a file and one click on Reveal in Finder shows the file in Finder.
- SC-2: A press outside leaves the screen as it was before the menu.
