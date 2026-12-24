use std::rc::Rc;
use std::time::Duration;

use anyhow::Result;
use gpui_kit::*;

use super::{Dashboard, Space};
use crate::agents;
use crate::archive::Archive;
use crate::stats::{Filter, Snapshot};

const SYNC_EVERY: Duration = Duration::from_secs(60);

impl Dashboard {
    /// Recomputes the widgets for the current filter; the old ones stay up meanwhile.
    pub(super) fn reload(&mut self, cx: &mut Context<Self>) {
        self.generation += 1;
        let (generation, filter, space) = (self.generation, self.filter, self.space.clone());
        let load = cx.background_spawn(async move { load(&space, filter) });
        self._loading = Some(cx.spawn(async move |this, cx| {
            let loaded = load.await;
            this.update(cx, |this, cx| this.show(generation, loaded, cx)).ok();
        }));
        cx.notify();
    }

    fn show(&mut self, generation: usize, loaded: Result<Snapshot>, cx: &mut Context<Self>) {
        if generation != self.generation {
            return;
        }
        match loaded {
            // An empty archive during the first sync is not an empty life.
            Ok(snapshot) if snapshot.days.is_empty() && self.syncing => {}
            Ok(snapshot) => self.snapshot = Some(Rc::new(snapshot)),
            Err(error) => self.problems = vec![format!("{error:#}")],
        }
        cx.notify();
    }

    /// Reads new logs right away and then every minute.
    pub(super) fn keep_syncing(&mut self, cx: &mut Context<Self>) {
        if self.space.demo {
            return;
        }
        let space = self.space.clone();
        self.syncing = true;
        self._syncing = cx.spawn(async move |this, cx| {
            loop {
                let space = space.clone();
                let synced = cx.background_spawn(async move { sync(&space) }).await;
                let shown = this.update(cx, |this, cx| {
                    this.syncing = false;
                    this.problems = synced.unwrap_or_else(|error| vec![format!("{error:#}")]);
                    this.reload(cx);
                });
                if shown.is_err() {
                    return;
                }
                cx.background_executor().timer(SYNC_EVERY).await;
            }
        });
    }
}

fn load(space: &Space, filter: Filter) -> Result<Snapshot> {
    Snapshot::load(open(space)?.connection(), filter)
}

fn sync(space: &Space) -> Result<Vec<String>> {
    Ok(agents::sync(&dirs::home_dir().unwrap_or_default(), &mut open(space)?))
}

fn open(space: &Space) -> Result<Archive> {
    Archive::open(&space.folder.join("vibecoder.db"))
}
