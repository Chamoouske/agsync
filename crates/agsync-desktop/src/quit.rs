//! Whether an apply is writing now, for "Sair": quitting in the middle of one would leave the
//! configuration half written. Closing the window only hides it in the tray, so it never stops
//! an apply; quitting does, and asks first.

use std::sync::{Mutex, MutexGuard, PoisonError};

/// The applies (and rollbacks) of this process that are running, for "Sair".
pub static APPLYING: Applying = Applying::new();

/// What "Sair" does now.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Quit {
    /// No apply is running: the app exits.
    Now,
    /// An apply is running: the window asks first, waiting being the default.
    Ask,
    /// The user confirmed during an apply: the app exits when the last one ends.
    AfterApply,
}

#[derive(Default)]
struct State {
    running: u32,
    quit_when_done: bool,
}

/// Counts the applies running and remembers a "Sair" confirmed during one.
pub struct Applying(Mutex<State>);

impl Applying {
    /// No apply running and no "Sair" confirmed.
    pub const fn new() -> Self {
        Self(Mutex::new(State {
            running: 0,
            quit_when_done: false,
        }))
    }

    /// An apply begins: it counts as running until the guard ends, even by a panic.
    pub fn start(&self) -> Running<'_> {
        self.state().running += 1;
        Running {
            applying: self,
            ended: false,
        }
    }

    /// "Sair" was chosen: exit now, or ask while an apply is running.
    pub fn on_quit(&self) -> Quit {
        if self.state().running == 0 {
            Quit::Now
        } else {
            Quit::Ask
        }
    }

    /// The user confirmed "Sair": exit now when nothing runs any more, else when the last apply ends.
    pub fn confirm_quit(&self) -> Quit {
        let mut state = self.state();
        if state.running == 0 {
            return Quit::Now;
        }
        state.quit_when_done = true;
        Quit::AfterApply
    }

    fn end(&self) -> bool {
        let mut state = self.state();
        state.running -= 1;
        let due = state.quit_when_done && state.running == 0;
        if due {
            state.quit_when_done = false;
        }
        due
    }

    fn state(&self) -> MutexGuard<'_, State> {
        self.0.lock().unwrap_or_else(PoisonError::into_inner)
    }
}

/// One apply running; see [`Applying::start`].
pub struct Running<'a> {
    applying: &'a Applying,
    ended: bool,
}

impl Running<'_> {
    /// The apply ended, its last write done. True when a "Sair" confirmed during it is due now.
    #[must_use]
    pub fn finish(mut self) -> bool {
        self.ended = true;
        self.applying.end()
    }
}

impl Drop for Running<'_> {
    fn drop(&mut self) {
        if !self.ended {
            self.applying.end();
        }
    }
}

#[cfg(test)]
mod tests;
