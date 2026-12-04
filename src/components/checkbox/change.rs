use super::{CheckboxInputProps, CheckboxValue};
use crate::components::{
    action_lifecycle::OptimisticAction,
    checkbox_types::{CheckboxChangeAction, CheckboxChangeEvent, CheckboxChangeHandler},
};
use nsh_core::{element::spawn, prelude::*};

#[derive(Clone, Copy)]
pub(super) struct ChangeLifecycle {
    controlled: Prop<CheckboxValue>,
    is_loading: Prop<bool>,
    is_disabled: Prop<bool>,
    is_read_only: Prop<bool>,
    html_name: Prop<Option<SharedString>>,
    on_change: Prop<Option<CheckboxChangeHandler>>,
    change_action: Prop<Option<CheckboxChangeAction>>,
    lifecycle: OptimisticAction<CheckboxValue>,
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
            lifecycle: OptimisticAction::new(),
        }
    }

    pub(super) fn value(self) -> CheckboxValue {
        self.lifecycle.value(|| self.controlled.get())
    }

    pub(super) fn busy(self) -> bool {
        self.is_loading.get() || self.value() != self.controlled.get()
    }

    pub(super) fn activate(self) {
        if self.is_disabled.get_untracked()
            || self.is_read_only.get_untracked()
            || self.busy()
            || self.lifecycle.is_dispatching_untracked()
        {
            return;
        }
        let checked = self.value().next_checked();
        let event = CheckboxChangeEvent::new(checked, self.html_name.get_untracked());
        self.lifecycle.begin_dispatch();
        let on_change = self.on_change.get_untracked();
        let action = self.change_action.get_untracked();
        spawn(async move {
            let result = if let Some(handler) = on_change {
                handler.call(checked, event.clone()).await
            } else {
                Ok(())
            };
            self.lifecycle.end_dispatch();
            if let Err(error) = result {
                eprintln!("CheckboxInput onChange: {error}");
                return;
            }
            if event.action_prevented() {
                return;
            }
            if let Some(action) = action {
                let result = self
                    .lifecycle
                    .run_action(checked.into(), action.call(checked, event))
                    .await;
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
