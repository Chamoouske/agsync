use super::*;

#[test]
fn without_an_apply_quit_exits_at_once() {
    let applying = Applying::new();
    assert_eq!(applying.on_quit(), Quit::Now);
}

#[test]
fn during_an_apply_quit_asks_first() {
    let applying = Applying::new();
    let _running = applying.start();
    assert_eq!(applying.on_quit(), Quit::Ask);
}

#[test]
fn after_the_apply_ends_quit_exits_at_once_again() {
    let applying = Applying::new();
    assert!(!applying.start().finish());
    assert_eq!(applying.on_quit(), Quit::Now);
}

#[test]
fn an_apply_that_panicked_no_longer_holds_quit() {
    let applying = Applying::new();
    drop(applying.start());
    assert_eq!(applying.on_quit(), Quit::Now);
}

#[test]
fn confirming_during_an_apply_waits_for_it_to_end() {
    let applying = Applying::new();
    let running = applying.start();
    assert_eq!(applying.confirm_quit(), Quit::AfterApply);
    assert!(running.finish(), "the app exits when the apply ends");
}

#[test]
fn an_apply_that_ends_without_a_confirmed_quit_keeps_the_app_open() {
    let applying = Applying::new();
    assert!(!applying.start().finish());
}

#[test]
fn confirming_after_the_apply_ended_exits_at_once() {
    let applying = Applying::new();
    assert!(!applying.start().finish());
    assert_eq!(applying.confirm_quit(), Quit::Now);
}

#[test]
fn with_two_applies_the_app_exits_only_after_the_last() {
    let applying = Applying::new();
    let first = applying.start();
    let second = applying.start();
    assert_eq!(applying.confirm_quit(), Quit::AfterApply);
    assert!(!first.finish(), "the second apply is still writing");
    assert!(second.finish());
}
