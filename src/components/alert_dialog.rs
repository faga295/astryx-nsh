//! Confirmation dialog for destructive or irreversible actions.
use super::dialog::{DialogDescriptionTarget, DialogPurpose, DialogTouchMotion, dialog};
use super::field::local;
use super::popover::compact_touch_viewport;
use crate::{ButtonVariant, NodeContent, button, theme};
use nsh_core::{element::set_timeout, prelude::*};
use std::time::Duration;

const DESKTOP_WIDTH: f32 = 400.0;
const PHONE_WIDTH: f32 = 320.0;
const NARROW_BREAKPOINT: f32 = 640.0;

#[derive(Debug, Clone, PartialEq, Props)]
pub struct AlertDialogProps {
    /// Whether the alert dialog is open.
    pub is_open: Prop<bool>,
    /// Confirmation heading naming the dialog.
    pub title: Prop<SharedString>,
    /// Supporting consequence description.
    pub description: Prop<SharedString>,
    /// Label for the confirmation action button.
    pub action_label: Prop<SharedString>,
    /// Label for the cancel button. Defaults to localized `"Cancel"`.
    pub cancel_label: Prop<Option<SharedString>>,
    /// Button variant for the confirmation action. Defaults to `destructive`.
    #[prop(default = ButtonVariant::Destructive)]
    pub action_variant: Prop<ButtonVariant>,
    /// Show a loading indicator on the confirmation action button.
    #[prop(default)]
    pub is_action_loading: Prop<bool>,
    /// Render inline without modal chrome (`role="group"` instead of `role="alertdialog"`).
    #[prop(default)]
    pub is_inline: Prop<bool>,
    /// Width override. Defaults to 400pt (320pt on compact touch viewports).
    pub width: Prop<Option<DefiniteLength>>,
}

#[derive(Debug, Clone, PartialEq, Event)]
pub enum AlertDialogEvent {
    /// Emitted with `false` when Cancel is activated.
    #[args(event)]
    OpenChange(bool),
    /// Emitted when the confirmation action button is activated. Does not auto-close.
    Action,
}

/// Modal confirmation dialog following the WAI-ARIA Alert Dialog pattern.
#[component]
pub fn AlertDialog(props: AlertDialogProps, cx: Scope<AlertDialogEvent>) -> impl IntoElement {
    let cancel_ref = element_ref();
    let desc_ref = element_ref();
    provide_context(DialogDescriptionTarget(desc_ref));

    // Touch presentation drives scale-in (1.2 -> 1) and keeps the dialog mounted
    // while fading out over DURATION_EXIT.
    let touch_driving = !is_desktop();
    let presented = signal(props.is_open.get_untracked());
    let exit_timer = stored(None::<Spawned<()>>);
    effect(move || {
        let open = props.is_open.get();
        let inline = props.is_inline.get();
        if let Some(t) = exit_timer.replace(None) {
            t.cancel();
        }
        if open {
            presented.set(true);
        } else if touch_driving && !inline && presented.get_untracked() {
            let hold_ms = if reduce_motion() {
                theme::DURATION_REDUCED_FADE
            } else {
                theme::DURATION_EXIT
            };
            exit_timer.replace(Some(set_timeout(
                Duration::from_millis(hold_ms as u64),
                move || {
                    if !props.is_open.get_untracked() {
                        presented.set(false);
                    }
                },
            )));
        } else {
            presented.set(false);
        }
    });
    if touch_driving {
        let open_memo = computed(move || props.is_open.get());
        provide_context(DialogTouchMotion { is_open: open_memo });
    }

    effect(move || {
        if props.is_open.get() && !props.is_inline.get() {
            after_answer(move || {
                if props.is_open.get_untracked() && !props.is_inline.get_untracked() {
                    cancel_ref.focus();
                }
            });
        }
    });

    dialog()
        .is_open(move || Some(presented.get()))
        .is_inline(props.is_inline)
        .purpose(DialogPurpose::Required)
        .role(move || {
            Some(if props.is_inline.get() {
                AccessibilityRole::Group
            } else {
                AccessibilityRole::AlertDialog
            })
        })
        .label(move || Some(props.title.get()))
        .width(move || {
            Some(props.width.get().unwrap_or_else(|| {
                px(if compact_touch_viewport() {
                    PHONE_WIDTH
                } else {
                    DESKTOP_WIDTH
                })
                .into()
            }))
        })
        .on_open_change(move |next: &bool| {
            if props.is_open.get_untracked() {
                cx.emit(AlertDialogEvent::OpenChange(*next));
            }
        })
        .children(NodeContent::new(move || {
            let is_narrow = move || {
                let w = window().width.0;
                w > 0.0 && w < NARROW_BREAKPOINT
            };
            let cancel_button = move |full_width: bool| {
                button(move || {
                    props
                        .cancel_label
                        .get()
                        .unwrap_or_else(|| SharedString::from(local("Cancel", "取消")))
                })
                .variant(ButtonVariant::Ghost)
                .width(move || full_width.then(|| relative(1.0).into()))
                .element_ref(&cancel_ref)
                .on_click(move || {
                    if props.is_open.get_untracked() {
                        cx.emit(AlertDialogEvent::OpenChange(false));
                    }
                })
            };
            let action_button = move |full_width: bool| {
                button(props.action_label)
                    .variant(props.action_variant)
                    .is_loading(props.is_action_loading)
                    .width(move || full_width.then(|| relative(1.0).into()))
                    .on_click(move || {
                        if props.is_open.get_untracked() {
                            cx.emit(AlertDialogEvent::Action);
                        }
                    })
            };

            view()
                .gap(px(16.))
                .child(
                    view()
                        .gap(px(8.))
                        .child(
                            text(props.title)
                                .role(AccessibilityRole::Header)
                                .accessibility_level(2)
                                .text_size(px(20.))
                                .font_weight(FontWeight::SEMIBOLD)
                                .text_color(theme::foreground),
                        )
                        .child(
                            text(props.description)
                                .element_ref(&desc_ref)
                                .text_size(px(14.))
                                .text_color(theme::secondary_foreground),
                        ),
                )
                .child(dynamic(move || {
                    if is_narrow() {
                        view()
                            .flex_col()
                            .items_stretch()
                            .gap(px(8.))
                            .child(action_button(true))
                            .child(cancel_button(true))
                    } else {
                        view()
                            .flex_row()
                            .flex_wrap()
                            .justify_end()
                            .items_center()
                            .gap(px(8.))
                            .child(view().min_w(px(0.)).max_w(relative(1.0)).child(cancel_button(false)))
                            .child(view().min_w(px(0.)).max_w(relative(1.0)).child(action_button(false)))
                    }
                }))
        }))
}
