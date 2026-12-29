//! Work of a computer player, away from the user interface.

use gpui_kit::{AppContext, Context, Task};
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};

/// Stops when it is dropped.
pub struct Search {
    stop: Arc<AtomicBool>,
    _task: Task<()>,
}

impl Search {
    /// `done` gets the result, unless the search was dropped before.
    pub fn start<P: 'static, T: Send + 'static>(cx: &mut Context<P>, work: impl FnOnce(&AtomicBool) -> T + Send + 'static, done: impl FnOnce(&mut P, T, &mut Context<P>) + 'static) -> Self {
        let stop = Arc::new(AtomicBool::new(false));
        let flag = stop.clone();
        let work = cx.background_spawn(async move { work(&flag) });
        let task = cx.spawn(async move |this, cx| {
            let result = work.await;
            let _ = this.update(cx, |this, cx| {
                done(this, result, cx);
                cx.notify();
            });
        });
        Self { stop, _task: task }
    }

    #[cfg(test)]
    pub fn flag(&self) -> Arc<AtomicBool> {
        self.stop.clone()
    }
}

impl Drop for Search {
    fn drop(&mut self) {
        self.stop.store(true, Ordering::Relaxed);
    }
}
