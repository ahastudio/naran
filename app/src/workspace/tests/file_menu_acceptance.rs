//! The right-button menu of a file row, in the Staged and Unstaged lists
//! and in the files of a past commit.

use super::*;

/// Right-clicks the unstaged file `draft.txt` of the selected repository
/// and returns the menu that opens.
fn open_file_menu(
    workspace: &Entity<Workspace>,
    cx: &mut VisualTestContext,
    finder: &str,
) -> ContextMenu {
    workspace.update(cx, |workspace, _| {
        workspace.services.finder = crate::finder::Finder::new(finder);
    });
    let at = staging_acceptance::center(cx, "file-unstaged-draft.txt");
    right_click(cx, f32::from(at.x), f32::from(at.y));
    let menu = workspace.read_with(cx, |workspace, _| workspace.interaction.menu.clone());
    menu.expect("a right click on a file opens its menu")
}

fn click_first_item(cx: &mut VisualTestContext, menu: &ContextMenu) {
    cx.simulate_click(
        gpui::point(menu.position.x + px(20.), menu.position.y + px(18.)),
        gpui::Modifiers::default(),
    );
    cx.run_until_parked();
}

#[gpui::test]
fn right_clicking_a_file_offers_reveal_in_finder(cx: &mut TestAppContext) {
    let fixture = fixture(&[]);
    let (workspace, cx) = staging_acceptance::open_beta(&fixture, cx);

    let menu = open_file_menu(&workspace, cx, "true");
    assert!(matches!(&menu.target, MenuTarget::File(path) if path.ends_with("draft.txt")));

    click_first_item(cx, &menu);
    workspace.read_with(cx, |workspace, _| {
        assert!(workspace.interaction.menu.is_none(), "the menu closes");
        let revealed = workspace.services.revealed.clone();
        assert!(revealed.is_some_and(|path| path.ends_with("draft.txt")));
    });
    assert!(!cx.has_pending_prompt(), "revealing needs no confirmation");
}

#[gpui::test]
fn a_press_outside_the_file_menu_closes_it_and_reveals_nothing(cx: &mut TestAppContext) {
    let fixture = fixture(&[]);
    let (workspace, cx) = staging_acceptance::open_beta(&fixture, cx);
    open_file_menu(&workspace, cx, "true");

    right_click(cx, 900., 900.);
    workspace.read_with(cx, |workspace, _| {
        assert!(workspace.interaction.menu.is_none(), "the menu closes");
        assert!(workspace.services.revealed.is_none(), "nothing is revealed");
    });
}

#[gpui::test]
fn a_finder_that_cannot_start_shows_a_failure_for_the_file(cx: &mut TestAppContext) {
    let fixture = fixture(&[]);
    let (workspace, cx) = staging_acceptance::open_beta(&fixture, cx);
    let menu = open_file_menu(&workspace, cx, "/no/such/finder");

    click_first_item(cx, &menu);
    workspace.read_with(cx, |workspace, _| {
        let message = workspace.feedback.message.clone();
        let (text, outcome) = message.expect("the failure is reported");
        assert!(
            text.starts_with("Could not show the folder in Finder"),
            "{text}"
        );
        assert!(matches!(outcome, Outcome::Failed));
    });
}

#[gpui::test]
fn right_clicking_a_file_of_a_past_commit_offers_reveal_in_finder(cx: &mut TestAppContext) {
    let fixture = fixture(&[]);
    let (workspace, cx) = staging_acceptance::open_beta(&fixture, cx);
    staging_acceptance::click_row(cx, "commit-row-0", gpui::Modifiers::none());
    workspace.update(cx, |workspace, _| {
        workspace.services.finder = crate::finder::Finder::new("true");
    });

    let at = staging_acceptance::center(cx, "commit-file-README.md");
    right_click(cx, f32::from(at.x), f32::from(at.y));
    let menu = workspace.read_with(cx, |workspace, _| workspace.interaction.menu.clone());
    let menu = menu.expect("a right click on a commit file opens its menu");
    assert!(matches!(&menu.target, MenuTarget::File(path) if path.ends_with("README.md")));

    click_first_item(cx, &menu);
    workspace.read_with(cx, |workspace, _| {
        let revealed = workspace.services.revealed.clone();
        assert!(revealed.is_some_and(|path| path.ends_with("README.md")));
    });
}
