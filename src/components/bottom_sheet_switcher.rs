//! Coordinates multiple `BottomSheet` children as one mutually exclusive flow.
use super::{
    announcements::Announcements,
    bottom_sheet::BottomSheetSwitcherContext,
    button::ButtonElevation,
    interaction,
};
use crate::{DialogPurpose, SyncCallbackProp, theme};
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
    cx: Scope<NoEvent>,
) -> impl IntoElement {
    let announcements = Announcements::provide_modal(move || {
        props.has_scrim.get() && props.active_sheet.get().is_some()
    });
    super::table::reset_table_context();
    provide_context(None::<super::form_layout::FormDefaults>);

    // Metadata registered by coordinated child sheets.
    let metadata: Signal<HashMap<SharedString, (DialogPurpose, SharedString)>> =
        signal(HashMap::new());
    // The sheet that is leaving while its exit animation plays.
    let retained = signal(None::<SharedString>);
    let exit_timer = stored(None::<Spawned<()>>);
    let was_active = stored(props.active_sheet.get_untracked());

    effect(move || {
        let next = props
            .active_sheet
            .get()
            .filter(|id| !id.is_empty());
        let previous = was_active.replace(next.clone());
        if let Some(timer) = exit_timer.replace(None) {
            timer.cancel();
        }
        if previous != next {
            match &previous {
                Some(prev) => {
                    // Keep the outgoing sheet mounted while it exits.
                    retained.set(Some(prev.clone()));
                    let hold = if reduce_motion() {
                        theme::DURATION_REDUCED_FADE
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

    let active = computed(move || {
        props
            .active_sheet
            .get()
            .filter(|id| !id.is_empty())
    });
    let visible = computed(move || active.get().is_some() || retained.get().is_some());
    let active_purpose = computed(move || {
        let Some(id) = active.get() else {
            return DialogPurpose::Info;
        };
        metadata.with(|map| {
            map.get(&id)
                .map(|(purpose, _)| *purpose)
                .unwrap_or(DialogPurpose::Info)
        })
    });
    let active_label = computed(move || {
        let Some(id) = active.get() else {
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
    let cancel = move || {
        if active.get_untracked().is_some() && active_purpose.get_untracked() != DialogPurpose::Required
        {
            emit_change(None);
        }
    };
    let light_dismiss = move || {
        if active.get_untracked().is_some() && active_purpose.get_untracked() == DialogPurpose::Info {
            emit_change(None);
        }
    };

    provide_context(BottomSheetSwitcherContext {
        active: Prop::bind(move || active.get()),
        metadata,
    });

    let label_prop = Prop::bind(move || active_label.get());
    let role_prop = move || {
        if props.has_scrim.get()
            && active.get().is_some()
            && active_purpose.get() == DialogPurpose::Required
        {
            AccessibilityRole::AlertDialog
        } else {
            AccessibilityRole::Dialog
        }
    };
    let content = move || {
        let has_scrim = props.has_scrim.get();
        let visible = visible.get();
        let is_open = active.get().is_some();
        if has_scrim {
            let scrim = interaction::non_button_pointer_activate(
                view()
                    .absolute()
                    .inset_0()
                    .accessibility_elements_hidden(true)
                    .pointer_events(move || {
                        if is_open {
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
                        let shown = is_open;
                        let spec = if reduce_motion() {
                            theme::MotionSpec::REDUCED_FADE
                        } else if shown {
                            theme::MotionSpec::MEDIUM
                        } else {
                            theme::MotionSpec::EXIT
                        };
                        theme::transition_opacity(s, spec)
                            .opacity(if shown { 1.0_f32 } else { 0.0_f32 })
                    }),
                move || !is_open,
                move |_: &PressEvent| {
                    if active.get_untracked().is_some()
                        && active_purpose.get_untracked() == DialogPurpose::Info
                    {
                        emit_change(None);
                    }
                },
            );
            nsh_base::dialog()
                .animation(ModalAnimation::None)
                .label(label_prop)
                .role(role_prop)
                .close_on_escape(false)
                .close_on_backdrop_press(false)
                .close_on_swipe(false)
                .on_cancel(cancel)
                .pointer_events(move || {
                    if is_open {
                        PointerEvents::Auto
                    } else {
                        PointerEvents::None
                    }
                })
                .accessibility_elements_hidden(move || !visible)
                .flex_1()
                .child(scrim)
                .child(
                    view()
                        .absolute()
                        .inset_0()
                        .pointer_events(PointerEvents::BoxNone)
                        .child(props.children),
                )
                .child(announcements.region())
                .into_element()
        } else {
            nsh_core::element::overlay()
                .absolute()
                .inset_0()
                .pointer_events(move || {
                    if is_open {
                        PointerEvents::Auto
                    } else {
                        PointerEvents::BoxNone
                    }
                })
                .accessibility_elements_hidden(move || !visible)
                .role(role_prop)
                .label(label_prop)
                .style_with(move |s| {
                    theme::transition_opacity(
                        s,
                        if reduce_motion() {
                            theme::MotionSpec::REDUCED_FADE
                        } else {
                            theme::MotionSpec::MEDIUM
                        },
                    )
                    .opacity(if visible { 1.0_f32 } else { 0.0_f32 })
                })
                .child(props.children)
                .into_element()
        }
    };

    let _ = cx;
    let _ = ButtonElevation::High;
    let _ = light_dismiss;
    when(visible, content)
}
