# File Menu

## Background

The groups and the repositories have a menu on the right button, and Reveal in Finder is the way from Naran to the folder.
A changed file had no such menu, so finding it on disk meant leaving Naran and walking the folders by hand.

## Goal

The right button on a file of the Staged or Unstaged list, or of a past commit, opens the same small menu as on a repository.
For now it has one item, Reveal in Finder.

## How it works

### Activation

- A press of the right button on a row of the Staged or Unstaged list, or of the files of a picked past commit, opens a menu where the pointer is.
- The menu has one item, Reveal in Finder, which shows the file in Finder and closes the menu without asking anything.
- The file is found under the folder of the selected repository, or of the selected worktree.

### Deactivation

- A press anywhere outside the menu closes it and reveals nothing.
- When Finder cannot be started, the status bar says so.
- A file that a commit deleted is not on disk, so Finder cannot show it and the status bar says so.

## Related Documents

- [spec.md](spec.md): requirements and detailed spec
- [plan.md](plan.md): technical implementation plan
- [tasks.md](tasks.md): task planning and tracking
- [findings.md](findings.md): technical findings and decisions
- [progress.md](progress.md): per-session work log
