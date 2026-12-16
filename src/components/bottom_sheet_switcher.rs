//! Coordinates multiple `BottomSheet` children as one mutually exclusive flow.
use super::{announcements::Announcements, bottom_sheet::BottomSheetSwitcherContext, interaction};
use crate::{DialogPurpose, SyncCallbackProp, UiAction, theme};
use nsh_core::{element::set_timeout, prelude::*};
use std::{
    collections::HashMap,
    time::Duration,
};

#[derive(Clone, Debug, PartialEq, Props)]
pub struct BottomSheetSwitcherProps {
    /// ID of the interactive BottomSheet, or null when the flow should close.
    pub active_sheet: Prop<Option<SharedString>>,
    /// Called with null when the active sheet dismisses or a step changes.
    pub on_active_sheet_change: Prop<Option<SyncCallbackProp<Option<SharedString>>>>,
    /// Whether the sheet dialogs open modally with one shared scrim. Defaults to true.
    #[prop(default = true)]
    pub has_scrim: Prop<bool>,
    /// BottomSheets identified by unique sheetId values.
    pub children: Prop<Children>,
}

/// Coordinates a set of BottomSheets so zero or one is active at a time.
#[component]
pub fn BottomSheetSwitcher(
    props: BottomSheetSwitcherProps,
    _cx: Scope<NoEvent>,
) -> impl IntoElement {
    let announcements = Announcements::provide_modal(move || {
        props.has_scrim.get() && props.active_sheet.get().is_some()
    });
    super::table::reset_table_context();
    provide_context(None::<super::form_layout::FormDefaults>);

    let metadata: Signal<HashMap<SharedString, (DialogPurpose, SharedString)>> =
        signal(HashMap::new());
    let retained = signal(None::<SharedString>);
    let exit_timer = stored(None::<Spawned<()>>);
    let was_active = stored(
        props
            .active_sheet
            .get_untracked()
            .filter(|id| !id.is_empty()),
    );

    effect(move || {
        let next = props.active_sheet.get().filter(|id| !id.is_empty());
        let previous = was_active.replace(next.clone());
        if let Some(timer) = exit_timer.replace(None) {
            timer.cancel();
        }
        if previous != next {
            match &previous {
                Some(prev) => {
                    retained.set(Some(prev.clone()));
                    let hold = if reduce_motion() {
                        if is_desktop() {
                            0.0
                        } else {
                            theme::DURATION_REDUCED_FADE
                        }
                    } else {
                        theme::DURATION_MEDIUM
                    };
                    if hold <= 0.0 {
                        retained.set(None);
                    } else {
                        exit_timer.replace(Some(set_timeout(
                            Duration::from_millis(hold as u64),
                            move || retained.set(None),
                        )));
                    }
                }
                None => retained.set(None),
            }
        } else if next.is_some() {
            retained.set(None);
        }
    });

    let active = computed(move || props.active_sheet.get().filter(|id| !id.is_empty()));
    let active_id = computed(move || {
        active
            .get()
            .filter(|id| metadata.with(|map| map.contains_key(id)))
    });
    let retained_id = computed(move || {
        retained.get().filter(|id| {
            active_id.get().as_ref() != Some(id) && metadata.with(|map| map.contains_key(id))
        })
    });
    let visible = computed(move || active_id.get().is_some() || retained_id.get().is_some());
    let active_purpose = computed(move || {
        let Some(id) = active_id.get() else {
            return DialogPurpose::Info;
        };
        metadata.with(|map| {
            map.get(&id)
                .map(|(purpose, _)| *purpose)
                .unwrap_or(DialogPurpose::Info)
        })
    });
    let active_label = computed(move || {
        let Some(id) = active_id.get().or_else(|| retained_id.get()) else {
            return SharedString::from("Bottom sheet");
        };
        metadata.with(|map| {
            map.get(&id)
                .map(|(_, label)| label.clone())
                .unwrap_or_else(|| SharedString::from("Bottom sheet"))
        })
    });
    let emit_change = move |next: Option<SharedString>| {
        if let Some(callback) = props.on_active_sheet_change.get_untracked() {
            let reply = callback.call(next);
            spawn(async move {
                let _ = reply.await;
            });
        }
    };
    let dismiss = UiAction::new(move || emit_change(None));
    let cancel_dismiss = dismiss.clone();
    let cancel = move || {
        if active_id.get_untracked().is_some()
            && active_purpose.get_untracked() != DialogPurpose::Required
        {
            cancel_dismiss.call();
        }
    };
    let light_dismiss = dismiss.clone();
    let light = move || {
        if active_id.get_untracked().is_some()
            && active_purpose.get_untracked() == DialogPurpose::Info
        {
            light_dismiss.call();
        }
    };

    provide_context(Some(BottomSheetSwitcherContext {
        active: Prop::bind(move || active.get()),
        metadata,
        dismiss,
    }));

    let label_prop = Prop::bind(move || active_label.get());
    let role_prop = move || {
        if props.has_scrim.get()
            && active_id.get().is_some()
            && active_purpose.get() == DialogPurpose::Required
        {
            AccessibilityRole::AlertDialog
        } else {
            AccessibilityRole::Dialog
        }
    };
    let scrim = when(
        move || props.has_scrim.get(),
        move || {
            let light = light.clone();
            interaction::non_button_pointer_activate(
                view()
                    .absolute()
                    .inset_0()
                    .accessibility_elements_hidden(true)
                    .pointer_events(move || {
                        if active_id.get().is_some() {
                            PointerEvents::Auto
                        } else {
                            PointerEvents::None
                        }
                    })
                    .bg(|| {
                        theme::adaptive(
                            "astryx-overlay",
                            AdaptiveColor::new(rgb(0).opacity(0.5), rgb(0).opacity(0.8)),
                        )
                    })
                    .style_with(move |s| {
                        let shown = active_id.get().is_some();
                        let opacity = if shown { 1.0_f32 } else { 0.0_f32 };
                        if reduce_motion() {
                            if is_desktop() {
                                s.transition_none().opacity(opacity)
                            } else {
                                let spec = theme::MotionSpec::REDUCED_FADE;
                                let [x1, y1, x2, y2] = spec.curve;
                                s.transition_opacity()
                                    .duration(spec.duration_ms)
                                    .ease_bezier(x1, y1, x2, y2)
                                    .opacity(opacity)
                            }
                        } else {
                            let spec = if shown {
                                theme::MotionSpec::MEDIUM
                            } else {
                                theme::MotionSpec::EXIT
                            };
                            theme::transition_opacity(s, spec).opacity(opacity)
                        }
                    }),
                move || active_id.get().is_none(),
                move |_: &PressEvent| light(),
            )
        },
    );
    let cancel_for_root = cancel.clone();
    nsh_core::element::overlay()
        .absolute()
        .inset_0()
        .z_index(1000)
        .pointer_events(PointerEvents::BoxNone)
        .accessibility_elements_hidden(move || !visible.get())
        .role(role_prop)
        .label(label_prop)
        .on_cancel(move || cancel_for_root())
        .style_with(move |s| {
            let visible = visible.get();
            let opacity = if visible { 1.0_f32 } else { 0.0_f32 };
            if reduce_motion() {
                if is_desktop() {
                    s.transition_none().opacity(opacity)
                } else {
                    let spec = theme::MotionSpec::REDUCED_FADE;
                    let [x1, y1, x2, y2] = spec.curve;
                    s.transition_opacity()
                        .duration(spec.duration_ms)
                        .ease_bezier(x1, y1, x2, y2)
                        .opacity(opacity)
                }
            } else {
                theme::transition_opacity(s, theme::MotionSpec::MEDIUM).opacity(opacity)
            }
        })
        .child(scrim)
        .child(props.children)
        .child(announcements.region())
}
