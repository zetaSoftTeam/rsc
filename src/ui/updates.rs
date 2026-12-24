//! The check for updates of the window, shared by the sign at the left of zetaSoft's logo and by
//! "About": asked of GitHub once at start when the settings say so, and at each click on "Check
//! for updates". A check of the start says nothing when it fails.

use std::sync::mpsc::{self, Receiver, TryRecvError};

use eframe::egui;

use super::Check;
use crate::update::{Failure, Outcome};

/// A check asked of a thread, or what it found.
pub(super) enum Checking {
    Asked(Receiver<Outcome>),
    Found(Outcome),
}

/// What asks, the last check, and whether that check was asked at start.
pub(super) struct Updates {
    check: Check,
    state: Option<Checking>,
    /// The last check was asked at start, not at a click: it shows only once it has found a
    /// version, never its failure.
    at_start: bool,
}

impl Updates {
    pub(super) fn new(check: Check) -> Self {
        Self { check, state: None, at_start: false }
    }

    /// A check asked of a thread of its own, unless one is out: then a click makes the one out its
    /// own, its failure said, with no request more.
    pub(super) fn ask(&mut self, ctx: &egui::Context, at_start: bool) {
        if matches!(self.state, Some(Checking::Asked(_))) {
            self.at_start &= at_start;
            return;
        }
        self.at_start = at_start;
        let (give, answer) = mpsc::channel();
        let (check, ctx) = (std::sync::Arc::clone(&self.check), ctx.clone());
        let started = std::thread::Builder::new().name("update-check".into()).spawn(move || {
            #[expect(clippy::let_underscore_must_use, reason = "the window may be closed by then: nobody to tell")]
            let _ = give.send(check());
            ctx.request_repaint();
        });
        self.state = Some(match started {
            Ok(_) => Checking::Asked(answer),
            Err(error) => Checking::Found(Outcome::Failed(Failure::Unreachable(error.to_string()))),
        });
    }

    /// The answer of the check out, if it came.
    pub(super) fn poll(&mut self) {
        if let Some(Checking::Asked(answer)) = &self.state {
            match answer.try_recv() {
                Ok(found) => self.state = Some(Checking::Found(found)),
                Err(TryRecvError::Disconnected) => self.state = Some(Checking::Found(Outcome::Failed(Failure::Unreachable("the check stopped".into())))),
                Err(TryRecvError::Empty) => (),
            }
        }
    }

    /// The newer version the last check found, if it found one.
    pub(super) fn newer(&self) -> Option<&str> {
        match &self.state {
            Some(Checking::Found(Outcome::Newer { latest })) => Some(latest),
            _ => None,
        }
    }

    /// What "About" says of the last check: nothing of a check of the start until it has found a
    /// version, and nothing of its failure.
    pub(super) fn shown(&self) -> Option<&Checking> {
        match &self.state {
            Some(Checking::Asked(_) | Checking::Found(Outcome::Failed(_))) if self.at_start => None,
            state => state.as_ref(),
        }
    }

    /// Whether the last check has its answer.
    #[cfg(test)]
    pub(super) fn found(&self) -> bool {
        matches!(self.state, Some(Checking::Found(_)))
    }
}
