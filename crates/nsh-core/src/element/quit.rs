//! Requests to quit the app ([`super::desktop::on_quit_request`]; TS:
//! `Application.on("quitRequest", ...)`).
//!
//! The app owns quitting while it listens, as a GPUI app that handles its
//! own `Quit` action does: the root listens to [`crate::EventKind::QuitRequest`]
//! while a listener of either side exists, so the platform reports the Quit
//! item, the quit key and the Dock's Quit instead of quitting, and the app
//! quits when it calls `quit()`. With none the platform quits on the spot,
//! as before. The main thread never waits for the app: a request is
//! declined at once and the app answers later.

use std::{cell::RefCell, rc::Rc};

use crate::desktop::QuitReason;

/// A quit listener.
pub(crate) type QuitListener = Rc<dyn Fn(QuitReason)>;

/// The components' quit listeners, in the order they were added.
#[derive(Default)]
pub(crate) struct QuitListeners {
    next: u64,
    list: Vec<(u64, QuitListener)>,
    /// The list went from empty to not or back since the core last looked.
    pub(crate) changed: bool,
}

impl QuitListeners {
    pub(crate) fn add(&mut self, listener: QuitListener) -> u64 {
        self.next += 1;
        self.changed |= self.list.is_empty();
        self.list.push((self.next, listener));
        self.next
    }

    /// Removes listener `id`; returns it so it is dropped outside the
    /// borrow (it may own what removes others).
    fn remove(&mut self, id: u64) -> Option<QuitListener> {
        let i = self.list.iter().position(|(i, _)| *i == id)?;
        let (_, listener) = self.list.remove(i);
        self.changed |= self.list.is_empty();
        Some(listener)
    }

    pub(crate) fn is_empty(&self) -> bool {
        self.list.is_empty()
    }

    /// The listeners, oldest first: each hears every request.
    pub(crate) fn all(&self) -> Vec<QuitListener> {
        self.list.iter().map(|(_, l)| l.clone()).collect()
    }
}

/// A quit listener, removed when dropped (with the owner that added it).
pub(crate) struct QuitSubscription {
    listeners: std::rc::Weak<RefCell<QuitListeners>>,
    id: u64,
}

impl QuitSubscription {
    pub(crate) fn new(listeners: &Rc<RefCell<QuitListeners>>, id: u64) -> Self {
        Self {
            listeners: Rc::downgrade(listeners),
            id,
        }
    }
}

impl Drop for QuitSubscription {
    fn drop(&mut self) {
        if let Some(listeners) = self.listeners.upgrade() {
            let removed = listeners.borrow_mut().remove(self.id);
            drop(removed);
        }
    }
}
