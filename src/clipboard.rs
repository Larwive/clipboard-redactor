use arboard::Clipboard;
use clipboard_master::{CallbackResult, ClipboardHandler, Master};
use std::io;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, RwLock};
use std::{thread, time::Duration};

use crate::redact::{self, CompiledRule};

const MAX_BYTES: usize = 1024 * 1024; // Skip clipboards over 1 MiB for now.

pub type SharedRules = Arc<RwLock<Vec<CompiledRule>>>;

struct Handler {
    cb: Clipboard,
    rules: SharedRules,
    active: Arc<AtomicBool>,
    last_written: Option<String>,
    on_redacted: Box<dyn Fn() + Send>,
}

impl Handler {
    /// The app that just copied may still hold the clipboard (common on Windows),
    /// so retry briefly before giving up.
    fn read_text(&mut self) -> Option<String> {
        for _ in 0..5 {
            if let Ok(t) = self.cb.get_text() {
                return Some(t);
            }
            thread::sleep(Duration::from_millis(20));
        }
        None // Image, files, empty, or still locked.
    }
}

impl ClipboardHandler for Handler {
    fn on_clipboard_change(&mut self) -> CallbackResult {
        if !self.active.load(Ordering::Relaxed) {
            return CallbackResult::Next;
        }
        let Some(text) = self.read_text() else {
            return CallbackResult::Next;
        };

        // Our own set_text() below triggers another change event: ignore it.
        if self.last_written.as_deref() == Some(text.as_str()) || text.len() > MAX_BYTES {
            return CallbackResult::Next;
        }

        let redacted = {
            let rules = self.rules.read().unwrap();
            redact::redact(&text, &rules)
        };

        if redacted != text {
            match self.cb.set_text(redacted.clone()) {
                Ok(()) => {
                    self.last_written = Some(redacted);
                    (self.on_redacted)();
                }
                Err(e) => tracing::error!("cannot write clipboard: {e}"),
            }
        }
        CallbackResult::Next
    }

    fn on_clipboard_error(&mut self, error: io::Error) -> CallbackResult {
        // The default implementation stops the watcher on the first error.
        tracing::error!("clipboard watcher error: {error}");
        CallbackResult::Next
    }
}

pub fn spawn_watcher(
    rules: SharedRules,
    active: Arc<AtomicBool>,
    on_redacted: impl Fn() + Send + 'static,
) {
    thread::spawn(move || {
        // Built inside the thread; on X11 this object serves the clipboard
        // content, so it must live as long as the watcher.
        let cb = match Clipboard::new() {
            Ok(cb) => cb,
            Err(e) => {
                tracing::error!("cannot access clipboard: {e}");
                return;
            }
        };
        let handler = Handler {
            cb,
            rules,
            active,
            last_written: None,
            on_redacted: Box::new(on_redacted),
        };
        let mut master = match Master::new(handler) {
            Ok(m) => m,
            Err(e) => {
                tracing::error!("cannot start clipboard watcher: {e}");
                return;
            }
        };
        if let Err(e) = master.run() {
            tracing::error!("clipboard watcher stopped: {e}");
        }
    });
}