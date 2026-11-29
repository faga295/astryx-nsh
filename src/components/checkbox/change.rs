//! The complete change lifecycle, private to CheckboxInput.
//!
//! The view requests activation and observes value/busy. Dispatch reservation,
//! callback snapshots, cancellation and overlapping action lifetimes stay here.
//! JS turn mechanics remain behind the callback adapters in checkbox_types.

use super::{CheckboxInputProps, CheckboxValue};
use crate::components::checkbox_types::{
    CheckboxChangeAction, CheckboxChangeEvent, CheckboxChangeHandler,
};
use nsh_core::{element::spawn, prelude::*};

#[derive(Clone, Copy, Debug, Default, PartialEq)]
struct TransitionState {
    optimistic: Option<CheckboxValue>,
    pending: usize,
    dispatching: bool,
}

/// Created under the input's reactive owner; spawned work shares its lifetime.
#[derive(Clone, Copy)]
pub(super) struct ChangeLifecycle {
    controlled: Prop<CheckboxValue>,
    is_loading: Prop<bool>,
    is_disabled: Prop<bool>,
    is_read_only: Prop<bool>,
    html_name: Prop<Option<SharedString>>,
    on_change: Prop<Option<CheckboxChangeHandler>>,
    change_action: Prop<Option<CheckboxChangeAction>>,
    state: Signal<TransitionState>,
}

impl ChangeLifecycle {
    pub(super) fn new(props: &CheckboxInputProps) -> Self {
        Self {
            controlled: props.value,
            is_loading: props.is_loading,
            is_disabled: props.is_disabled,
            is_read_only: props.is_read_only,
            html_name: props.html_name,
            on_change: props.on_change,
            change_action: props.change_action,
            state: signal(TransitionState::default()),
        }
    }

    pub(super) fn value(self) -> CheckboxValue {
        let controlled = self.controlled.get();
        self.state.get().optimistic.unwrap_or(controlled)
    }

    pub(super) fn busy(self) -> bool {
        // Accepting the optimistic value permits another activation even while
        // an earlier action is pending. Pending count alone does not mean busy.
        self.is_loading.get() || self.value() != self.controlled.get()
    }

    pub(super) fn activate(self) {
        if self.is_disabled.get_untracked()
            || self.is_read_only.get_untracked()
            || self.busy()
            || self.state.get_untracked().dispatching
        {
            return;
        }
        let checked = self.value().next_checked();
        let event = CheckboxChangeEvent::new(checked, self.html_name.get_untracked());
        // Reserve before spawning: another native press must not request the
        // same value while the first onChange is waiting for its JS turn.
        self.state.update(|state| state.dispatching = true);
        let on_change = self.on_change.get_untracked();
        let action = self.change_action.get_untracked();
        spawn(async move {
            let result = if let Some(handler) = on_change {
                handler.call(checked, event.clone()).await
            } else {
                Ok(())
            };
            self.state.update(|state| state.dispatching = false);
            if let Err(error) = result {
                eprintln!("CheckboxInput onChange: {error}");
                return;
            }
            // The callback adapter seals this decision at synchronous return,
            // before JS microtasks can change the event's live prevented flag.
            if event.action_prevented() {
                return;
            }
            if let Some(action) = action {
                self.state.update(|state| {
                    state.optimistic = Some(checked.into());
                    state.pending += 1;
                });
                let result = action.call(checked, event).await;
                self.state.update(|state| {
                    state.pending -= 1;
                    // All overlapping actions share the latest optimistic
                    // value until the whole group settles, in any order.
                    if state.pending == 0 {
                        state.optimistic = None;
                    }
                });
                if let Err(error) = result {
                    eprintln!("CheckboxInput changeAction: {error}");
                }
            }
        });
    }
}

#[cfg(all(test, not(target_arch = "wasm32")))]
mod tests {
    use super::*;
    use nsh_engine::EngineConfig;
    use nsh_testing::{Headless, windowed_root};

    // Exercise the same lifecycle interface as the view. Two requests in one
    // event turn must reserve once, even before any callback has been polled.
    #[component]
    fn LifecycleProbe(props: CheckboxInputProps) -> impl IntoElement {
        let change = ChangeLifecycle::new(&props);
        view()
            .child(crate::button("Activate twice").on_click(move || {
                change.activate();
                change.activate();
            }))
            .child(text(move || {
                format!("Value: {:?}; busy: {}", change.value(), change.busy())
            }))
    }

    #[component]
    fn DispatchScene() -> impl IntoElement {
        let value = signal(CheckboxValue::Unchecked);
        let changes = signal(0);
        view()
            .child(
                lifecycle_probe()
                    .label("Probe")
                    .value(value)
                    .on_change(Some(CheckboxChangeHandler::new(move |checked, _| {
                        changes.update(|count| *count += 1);
                        value.set(checked.into());
                    }))),
            )
            .child(text(move || format!("Changes: {}", changes.get())))
    }

    #[test]
    fn reserves_activation_before_dispatch_and_releases_after_callback() -> Result<(), String> {
        let config = EngineConfig::new(windowed_root::<DispatchScene>());
        let mut app = Headless::start(config).map_err(|error| error.to_string())?;
        app.wait_for("Activate twice")?;
        app.press("Activate twice")?;
        app.wait_for("Value: Checked; busy: false")?;
        assert!(app.screen().shows("Changes: 1"));
        app.press("Activate twice")?;
        app.wait_for("Value: Unchecked; busy: false")?;
        assert!(app.screen().shows("Changes: 2"));
        Ok(())
    }
}
