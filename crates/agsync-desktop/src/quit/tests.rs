use super::*;

#[test]
fn without_an_apply_quit_exits_at_once() {
    let applying = Applying::new();
    assert_eq!(applying.on_quit(), Quit::Now);
}

#[test]
fn during_an_apply_quit_asks_first() {
    let applying = Applying::new();
    let _running = applying.start().unwrap();
    assert_eq!(applying.on_quit(), Quit::Ask);
}

#[test]
fn after_the_apply_ends_quit_exits_at_once_again() {
    let applying = Applying::new();
    assert!(!applying.start().unwrap().finish());
    assert_eq!(applying.on_quit(), Quit::Now);
}

#[test]
fn an_apply_that_panicked_no_longer_holds_quit() {
    let applying = Applying::new();
    drop(applying.start().unwrap());
    assert_eq!(applying.on_quit(), Quit::Now);
}

#[test]
fn confirming_during_an_apply_waits_for_it_to_end() {
    let applying = Applying::new();
    let running = applying.start().unwrap();
    assert_eq!(applying.confirm_quit(), Quit::AfterApply);
    assert!(running.finish(), "the app exits when the apply ends");
}

#[test]
fn an_apply_that_ends_without_a_confirmed_quit_keeps_the_app_open() {
    let applying = Applying::new();
    assert!(!applying.start().unwrap().finish());
}

#[test]
fn confirming_after_the_apply_ended_exits_at_once() {
    let applying = Applying::new();
    assert!(!applying.start().unwrap().finish());
    assert_eq!(applying.confirm_quit(), Quit::Now);
}

#[test]
fn with_two_applies_the_app_exits_only_after_the_last() {
    let applying = Applying::new();
    let first = applying.start().unwrap();
    let second = applying.start().unwrap();
    assert_eq!(applying.confirm_quit(), Quit::AfterApply);
    assert!(!first.finish(), "the second apply is still writing");
    assert!(second.finish());
}

#[test]
fn confirming_twice_during_an_apply_still_exits_once() {
    let applying = Applying::new();
    let running = applying.start().unwrap();
    assert_eq!(applying.confirm_quit(), Quit::AfterApply);
    assert_eq!(applying.confirm_quit(), Quit::AfterApply);
    assert!(running.finish());
    assert_eq!(applying.on_quit(), Quit::Now);
}

#[test]
fn asking_does_not_confirm_the_quit() {
    let applying = Applying::new();
    let running = applying.start().unwrap();
    assert_eq!(applying.on_quit(), Quit::Ask);
    assert_eq!(applying.on_quit(), Quit::Ask);
    assert!(
        !running.finish(),
        "waiting is the default: the app stays open"
    );
}

#[test]
fn a_confirmed_quit_holds_until_a_rollback_that_overlaps_the_apply_ends() {
    let applying = Applying::new();
    let apply = applying.start().unwrap();
    assert_eq!(applying.confirm_quit(), Quit::AfterApply);
    let rollback = applying.start().unwrap();
    assert!(!apply.finish());
    assert_eq!(applying.on_quit(), Quit::Ask);
    assert!(rollback.finish());
}

#[test]
fn a_quit_waiting_does_not_leak_into_the_next_apply_once_it_exited() {
    let applying = Applying::new();
    let running = applying.start().unwrap();
    applying.confirm_quit();
    assert!(running.finish());
    assert!(
        !applying.start().unwrap().finish(),
        "the confirmation was spent"
    );
}

#[test]
fn confirming_while_the_apply_ends_exits_exactly_once() {
    use std::sync::atomic::{AtomicU32, Ordering};
    use std::thread;

    for _ in 0..200 {
        let applying = Applying::new();
        let exits = AtomicU32::new(0);
        let running = applying.start().unwrap();
        thread::scope(|scope| {
            scope.spawn(|| {
                if running.finish() {
                    exits.fetch_add(1, Ordering::SeqCst);
                }
            });
            scope.spawn(|| {
                if applying.confirm_quit() == Quit::Now {
                    exits.fetch_add(1, Ordering::SeqCst);
                }
            });
        });
        assert_eq!(exits.load(Ordering::SeqCst), 1, "never lost, never twice");
    }
}

#[test]
fn an_update_is_not_installed_while_an_apply_or_rollback_runs() {
    let applying = Applying::new();
    let apply = applying.start().unwrap();
    let rollback = applying.start().unwrap();
    assert!(applying.install().is_none());
    assert!(!apply.finish());
    assert!(
        applying.install().is_none(),
        "the rollback is still writing"
    );
    assert!(!rollback.finish());
    assert!(applying.install().is_some());
}

#[test]
fn no_apply_starts_while_an_update_installs() {
    let applying = Applying::new();
    let installing = applying.install().unwrap();
    assert!(applying.start().is_none());
    assert!(applying.install().is_none(), "one install at a time");
    assert_eq!(applying.on_quit(), Quit::Now);
    drop(installing);
    assert!(
        applying.start().is_some(),
        "a failed install lets applies go on"
    );
}

#[test]
fn an_apply_and_an_install_that_race_never_both_run() {
    use std::sync::Barrier;
    use std::thread;

    for _ in 0..200 {
        let applying = Applying::new();
        let gate = Barrier::new(2);
        let (apply, install) = thread::scope(|scope| {
            let apply = scope.spawn(|| {
                gate.wait();
                applying.start()
            });
            gate.wait();
            let install = applying.install();
            (apply.join().unwrap(), install)
        });
        assert_ne!(apply.is_some(), install.is_some(), "exactly one of the two");
    }
}
