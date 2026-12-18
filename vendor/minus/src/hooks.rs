//! Pager lifecycle hooks. Callbacks run synchronously and block rendering and input.

use std::collections::HashMap;

use crate::{ExitStrategy, PagerState};

/// Events that can have callbacks registered
#[derive(Debug, Eq, PartialEq, Hash, Clone, Copy)]
pub enum Hook {
    /// Fired just before the terminal UI is drawn (before switching to the alternate screen).
    PrePagerStart,
    /// Fired after the terminal UI is drawn with text.
    PostPagerStart,
    /// Fired when the user hits the end of the page
    EofReached,
    /// Fired just before the pager exits due to [`InputEvent::Exit`](crate::input::InputEvent::Exit).
    PrePagerExit,
    /// Fired after restoring the main screen; callback ID 1 is reserved for [`ExitStrategy`].
    PostPagerExit,
}

/// A callback that can be executed on a hook
pub type HookCallback = Box<dyn FnMut(&PagerState) + Send + Sync + 'static>;

#[derive(Default)]
pub(crate) struct Hooks {
    hooks: HashMap<Hook, Vec<(u64, HookCallback)>>,
    next_id: u64,
}

impl Hooks {
    #[must_use]
    pub(crate) fn new() -> Self {
        Self::default()
    }

    pub(crate) fn set_exit_strategy(&mut self, strategy: &ExitStrategy) {
        const EXIT_STRATEGY_ID: u64 = 1;
        let callback: HookCallback = match strategy {
            ExitStrategy::ProcessQuit => Box::new(|_| std::process::exit(0)),
            ExitStrategy::PagerQuit => Box::new(|_| {}),
        };
        self.remove_callback(Hook::PostPagerExit, EXIT_STRATEGY_ID);
        self.add_callback(Hook::PostPagerExit, EXIT_STRATEGY_ID, callback);
    }

    pub(crate) fn add_callback(&mut self, hook: Hook, mut id: u64, cb: HookCallback) {
        if id == 0 {
            id = self.next_id;
            self.next_id += 1;
        }

        let callbacks = self.hooks.entry(hook).or_default();
        assert!(
            !callbacks.iter().any(|(cb_id, _)| *cb_id == id),
            "Callback ID {id} already exists for hook {hook:?}"
        );
        callbacks.push((id, cb));
    }

    pub(crate) fn remove_callback(&mut self, hook: Hook, id: u64) -> bool {
        if let Some(cbs) = self.hooks.get_mut(&hook)
            && let Some(pos) = cbs.iter().position(|(cb_id, _)| *cb_id == id)
        {
            _ = cbs.remove(pos);
            return true;
        }
        false
    }

    pub(crate) fn run_hooks(&mut self, hook: Hook, pager_state: &PagerState) {
        if let Some(cbs) = self.hooks.get_mut(&hook) {
            for (_, cb) in cbs {
                cb(pager_state);
            }
        }
    }
}
