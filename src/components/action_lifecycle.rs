use nsh_core::prelude::*;
use std::cell::Cell;

#[derive(Debug, Default)]
pub(crate) struct Cancellation {
    prevented: Cell<bool>,
    sealed: Cell<Option<bool>>,
}

impl Cancellation {
    pub(crate) fn with_initial(prevented: bool) -> Self {
        Self {
            prevented: Cell::new(prevented),
            sealed: Cell::new(None),
        }
    }

    pub(crate) fn prevent(&self) {
        self.prevented.set(true);
    }

    pub(crate) fn is_prevented(&self) -> bool {
        self.prevented.get()
    }

    pub(crate) fn seal(&self) {
        self.sealed.set(Some(self.prevented.get()));
    }

    pub(crate) fn is_action_prevented(&self) -> bool {
        self.sealed.get().unwrap_or_else(|| self.prevented.get())
    }
}

#[derive(Clone, Debug, PartialEq)]
struct ActionState<T> {
    optimistic: Option<T>,
    pending: u32,
    dispatching: u32,
}

impl<T> Default for ActionState<T> {
    fn default() -> Self {
        Self {
            optimistic: None,
            pending: 0,
            dispatching: 0,
        }
    }
}

pub(crate) struct OptimisticAction<T: Clone + PartialEq + 'static> {
    state: Signal<ActionState<T>>,
}

impl<T: Clone + PartialEq + 'static> Clone for OptimisticAction<T> {
    fn clone(&self) -> Self {
        *self
    }
}

impl<T: Clone + PartialEq + 'static> Copy for OptimisticAction<T> {}

impl<T: Clone + PartialEq + 'static> OptimisticAction<T> {
    pub(crate) fn new() -> Self {
        Self {
            state: signal(ActionState::default()),
        }
    }

    pub(crate) fn value(self, controlled: impl FnOnce() -> T) -> T {
        self.state
            .with(|s| s.optimistic.clone())
            .unwrap_or_else(controlled)
    }

    pub(crate) fn is_pending(self) -> bool {
        self.state.with(|s| s.pending > 0)
    }

    pub(crate) fn is_dispatching_untracked(self) -> bool {
        self.state.with_untracked(|s| s.dispatching > 0)
    }

    pub(crate) fn is_active(self) -> bool {
        self.state.with(|s| s.dispatching > 0 || s.pending > 0)
    }

    pub(crate) fn begin_dispatch(self) {
        self.state.update(|s| s.dispatching += 1);
    }

    pub(crate) fn end_dispatch(self) {
        self.state
            .update(|s| s.dispatching = s.dispatching.saturating_sub(1));
    }

    pub(crate) fn begin_action(self, optimistic: T) {
        self.state.update(|s| {
            s.optimistic = Some(optimistic);
            s.pending += 1;
        });
    }

    pub(crate) fn end_action(self) {
        self.state.update(|s| {
            s.pending = s.pending.saturating_sub(1);
            if s.pending == 0 {
                s.optimistic = None;
            }
        });
    }

    pub(crate) async fn run_action<R>(
        self,
        optimistic: T,
        future: impl std::future::Future<Output = R>,
    ) -> R {
        self.begin_action(optimistic);
        let result = future.await;
        self.end_action();
        result
    }
}
