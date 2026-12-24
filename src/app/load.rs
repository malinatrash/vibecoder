//! Everything slow happens on other threads; the window only collects the results.

use std::sync::mpsc::{Receiver, Sender, channel};
use std::thread;
use std::time::Duration;

use anyhow::Result;
use rust_glass::Waker;

use super::Space;
use crate::agents;
use crate::archive::Archive;
use crate::stats::{Filter, Snapshot};

const SYNC_EVERY: Duration = Duration::from_secs(60);

pub enum Loaded {
    /// The widgets' numbers and which request they answer.
    Snapshot(usize, Result<Box<Snapshot>>),
    /// New logs were read, with the problems on the way.
    Synced(Vec<String>),
}

pub struct Loader {
    space: Space,
    sender: Sender<Loaded>,
    results: Receiver<Loaded>,
    waker: Option<Waker>,
    generation: usize,
}

impl Loader {
    pub fn new(space: Space) -> Self {
        let (sender, results) = channel();
        Self { space, sender, results, waker: None, generation: 0 }
    }

    pub fn wake_with(&mut self, waker: Option<Waker>) {
        self.waker = waker;
    }

    /// Asks for the numbers behind `filter`. Answers to older requests are dropped.
    pub fn request(&mut self, filter: Filter) {
        self.generation += 1;
        let generation = self.generation;
        self.spawn(move |space, answer| {
            let loaded = open(space).and_then(|archive| Snapshot::load(archive.connection(), filter));
            answer(Loaded::Snapshot(generation, loaded.map(Box::new)));
        });
    }

    /// Reads new logs right away and then every minute.
    pub fn keep_syncing(&self) {
        self.spawn(|space, answer| {
            while answer(Loaded::Synced(sync(space).unwrap_or_else(|error| vec![format!("{error:#}")]))) {
                thread::sleep(SYNC_EVERY);
            }
        });
    }

    pub fn take(&self) -> Option<Loaded> {
        self.results.try_iter().find(|loaded| !matches!(loaded, Loaded::Snapshot(generation, _) if *generation != self.generation))
    }

    fn spawn(&self, work: impl FnOnce(&Space, &dyn Fn(Loaded) -> bool) + Send + 'static) {
        let (space, sender, waker) = (self.space.clone(), self.sender.clone(), self.waker.clone());
        thread::spawn(move || {
            work(&space, &|loaded| {
                let sent = sender.send(loaded).is_ok();
                if let Some(waker) = &waker {
                    waker.wake();
                }
                sent
            });
        });
    }
}

fn sync(space: &Space) -> Result<Vec<String>> {
    Ok(agents::sync(&dirs::home_dir().unwrap_or_default(), &mut open(space)?))
}

fn open(space: &Space) -> Result<Archive> {
    Archive::open(&space.folder.join("vibecoder.db"))
}
