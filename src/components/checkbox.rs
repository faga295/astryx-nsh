mod change;

use super::{checkbox_types::*, icon::render_icon, node_content::NodeContent};
use crate::theme;
use change::ChangeLifecycle;
use nsh_core::prelude::*;

/// Compatibility name for the upstream checkbox size.
pub type CheckboxSize = CheckboxInputSize;

#[derive(Debug, Clone, PartialEq, Props)]
pub struct CheckboxProps {
    /// Visible and accessible name of the option.
    pub label: Prop<SharedString>,
    /// The current value owned by the application.
    pub checked: Prop<bool>,
    /// Show a mixed selection. Activation requests a checked value.
    #[prop(default)]
    pub indeterminate: Prop<bool>,
    /// The indicator and row size. Defaults to md.
    #[prop(default)]
    pub size: Prop<CheckboxSize>,
    /// Prevents changes.
    #[prop(default)]
    pub disabled: Prop<bool>,
}

#[derive(Debug, Clone, PartialEq, Event)]
pub enum CheckboxEvent {
    /// Requests the next checked value.
    #[args(checked)]
    Change(bool),
}

/// A labeled, controlled checkbox for checked, unchecked, and mixed choices.
#[component]
pub fn Checkbox(props: CheckboxProps, cx: Scope<CheckboxEvent>) -> impl IntoElement {
    checkbox_input()
        .label(props.label)
        .value(move || {
            if props.indeterminate.get() {
                CheckboxValue::Indeterminate
            } else {
                props.checked.get().into()
            }
        })
        .size(props.size)
        .is_disabled(props.disabled)
        .on_change(Some(CheckboxChangeHandler::new(move |next, _| {
            cx.emit(CheckboxEvent::Change(next))
        })))
}

/// A controlled Astryx checkbox, including its field label and validation message.
#[derive(Debug, Clone, PartialEq, Props)]
pub struct CheckboxInputProps {
    /// Accessible label, also visible unless isLabelHidden.
    pub label: Prop<SharedString>,
    /// Controlled value: true, false, or indeterminate.
    pub value: Prop<CheckboxValue>,
    #[prop(default)]
    /// Hide the entire label group visually; keep its accessible name and description.
    pub is_label_hidden: Prop<bool>,
    /// Supporting text below the label.
    pub description: Prop<Option<SharedString>>,
    /// Runs first with (checked, event); preventDefault cancels changeAction.
    pub on_change: Prop<Option<CheckboxChangeHandler>>,
    /// Runs after onChange; waits for completion while rendering the optimistic value.
    pub change_action: Prop<Option<CheckboxChangeAction>>,
    #[prop(default)]
    /// Explicit busy state. Defaults to false.
    pub is_loading: Prop<bool>,
    #[prop(default)]
    /// Block activation and expose disabled semantics. NSH skips disabled nodes in Tab order.
    pub is_disabled: Prop<bool>,
    /// Name in event snapshots. NSH custom views cannot participate in HTML forms.
    pub html_name: Prop<Option<SharedString>>,
    /// Reason shown on hover and exposed to assistive technology while disabled.
    pub disabled_message: Prop<Option<SharedString>>,
    #[prop(default)]
    /// Prevent changes without dimming the control. Defaults to false.
    pub is_read_only: Prop<bool>,
    #[prop(default)]
    /// Show the optional marker, taking precedence over the required marker.
    pub is_optional: Prop<bool>,
    #[prop(default)]
    /// Announce a required answer, independently of the optional marker.
    /// NSH custom views cannot enforce HTML form constraint validation.
    pub is_required: Prop<bool>,
    /// Field width in points or a percentage. Omit to follow the parent's layout.
    pub width: Prop<Option<DefiniteLength>>,
    #[prop(default)]
    /// Indicator size: sm (20 points) or md (24 points, default).
    pub size: Prop<CheckboxInputSize>,
    /// Receives a native input snapshot when the platform gives the control focus.
    pub on_focus: Prop<Option<CheckboxFocusHandler>>,
    /// Receives a native input snapshot when the platform removes the control's focus.
    pub on_blur: Prop<Option<CheckboxFocusHandler>>,
    /// A semantic icon name or decorative native content before the label.
    pub label_icon: Prop<Option<NodeContent>>,
    /// Validation type and optional message; only error marks the control invalid.
    pub status: Prop<Option<InputStatus>>,
}

/// Native ref operations corresponding to focusing and inspecting the input.
pub struct CheckboxInputApi {
    input: nsh_core::element::ElementRef,
    value: Memo<CheckboxValue>,
}

#[methods]
impl CheckboxInputApi {
    /// Request focus. The pinned NSH runtime rejects focus for disabled inputs.
    pub fn focus(&self) {
        self.input.focus();
    }
    /// Release the input's focus.
    pub fn blur(&self) {
        self.input.blur();
    }
    /// Read the displayed value, including optimism (JS receives a Promise).
    pub fn get_value(&self) -> CheckboxValue {
        self.value.get_untracked()
    }
}

/// An Astryx controlled checkbox with cancellable changes and optimistic actions.
#[component(methods = CheckboxInputApi)]
pub fn CheckboxInput(props: CheckboxInputProps, cx: Scope<NoEvent>) -> impl IntoElement {
    super::typeahead_menu::warn_if_outside_custom_listbox();
    render_binary_input(props, cx, None, move |input, value| {
        cx.methods(CheckboxInputApi { input, value })
    })
}

pub(super) fn checkmark(size: impl Fn() -> Points + 'static) -> impl IntoElement {
    svg(nsh_core::element::ImageSrc::svg_markup(r#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 10 10"><path d="M8.5 2.5L4 7.5L1.5 5" stroke="currentColor" stroke-width="1.5" fill="none" stroke-linecap="round" stroke-linejoin="round"/></svg>"#))
        .size(size)
        .text_color(theme::on_accent)
}

pub(super) fn render_binary_input(
    props: CheckboxInputProps,
    cx: Scope<NoEvent>,
    switch: Option<super::switch::SwitchLayout>,
    register: impl FnOnce(ElementRef, Memo<CheckboxValue>),
) -> impl IntoElement {
    use nsh_core::{
        AccessibilityState, Checked, KeyCapture, KeyEvent, LineHeight,
        element::{announce_for_accessibility, locale, spawn},
        keymap::Keystroke,
    };
    let change = ChangeLifecycle::new(&props);
    let value = move || change.value();
    let busy = move || change.busy();
    let focused = signal(false);
    effect(move || {
        if focused.get() {
            // Desktop hosts can translate Return directly into a semantic
            // press. A checkbox only toggles from Space.
            for key in ["return", "shift+return"] {
                on_key_with(
                    key,
                    KeyOptions {
                        for_focus: true,
                        ..Default::default()
                    },
                    |_| {},
                );
            }
        }
    });
    let hovered = signal(false);
    let pressed = signal(false);
    let armed = signal(false);
    let row_height = signal(px(24.));
    let handle = element_ref();
    register(handle, computed(value));
    let indicator_size = move || {
        px(if props.size.get() == CheckboxInputSize::Sm {
            20.
        } else {
            24.
        })
    };
    let form = super::form_layout::defaults();
    let optionality =
        move || super::field::marker(props.is_optional.get(), props.is_required.get(), form);
    let description = move || {
        let mut parts = Vec::new();
        if let Some(s) = props.description.get().filter(|s| !s.is_empty()) {
            parts.push(s.to_string());
        }
        if let Some(status) = props.status.get() {
            if let Some(s) = status.message.filter(|s| !s.is_empty()) {
                parts.push(s.to_string());
            }
        }
        if props.is_disabled.get() {
            if let Some(s) = props.disabled_message.get().filter(|s| !s.is_empty()) {
                parts.push(s.to_string());
            }
        }
        if props.is_read_only.get() {
            parts.push(
                if locale().language() == "zh" {
                    "只读"
                } else {
                    "Read only"
                }
                .into(),
            );
        }
        if props.is_required.get() && props.is_optional.get() {
            parts.push(
                if locale().language() == "zh" {
                    "必填"
                } else {
                    "Required"
                }
                .into(),
            );
        }
        if parts.is_empty() {
            None
        } else {
            Some(SharedString::from(parts.join(". ")))
        }
    };
    let announced_busy = computed(busy);
    effect(move || {
        if announced_busy.get() {
            announce_for_accessibility(if locale().language() == "zh" {
                "正在加载"
            } else {
                "Loading"
            });
        }
    });
    // Keep an empty live region mounted before inserting its message. A
    // region mounted together with its text is not reliably announced on web.
    let announced_status = computed(move || props.status.get());
    let status_announcement = signal(SharedString::default());
    effect(move || {
        let status = announced_status.get();
        status_announcement.set(SharedString::default());
        if let Some(message) = status.and_then(|s| s.message).filter(|s| !s.is_empty()) {
            let task =
                nsh_core::element::set_timeout(std::time::Duration::from_millis(50), move || {
                    status_announcement.set(message)
                });
            cleanup(move || task.cancel());
        }
    });
    let activate = move || change.activate();
    let marked = move || value() != CheckboxValue::Unchecked;
    let fill = move || {
        if marked() {
            theme::accent()
        } else if props.is_disabled.get() {
            theme::adaptive(
                "astryx-background-muted",
                AdaptiveColor::rgb(0xf1f1f1, 0x1b1b1b),
            )
        } else {
            theme::surface()
        }
    };
    let indicator = if switch.is_some() {
        super::switch::track(
            props.size,
            props.is_disabled,
            marked,
            busy,
            focused,
            move || {
                handle.focus();
                activate();
            },
        )
    } else {
        view()
            .relative()
            .size(indicator_size)
            .flex_shrink_0()
            .rounded(px(6.))
            .items_center()
            .justify_center()
            .border_1()
            .bg(move || {
                if pressed.get() && !props.is_disabled.get() {
                    theme::button_pressed(fill())
                } else {
                    fill()
                }
            })
            .project_hovered(hovered)
            .hover(|s| {
                s.bg(move || {
                    if props.is_disabled.get() {
                        fill()
                    } else {
                        theme::button_overlay(
                            fill(),
                            "astryx-checkbox-hover",
                            if pressed.get() {
                                0.1
                            } else if marked() {
                                0.15
                            } else {
                                0.05
                            },
                        )
                    }
                })
            })
            .border_color(move || {
                if props.is_disabled.get() {
                    theme::adaptive(
                        "astryx-checkbox-disabled-border",
                        AdaptiveColor::new(
                            rgb(0).opacity(20. / 255.),
                            rgb(0xffffff).opacity(26. / 255.),
                        ),
                    )
                } else {
                    let border = if marked() {
                        theme::accent()
                    } else {
                        theme::adaptive(
                            "astryx-border-emphasized",
                            AdaptiveColor::rgb(0xd4d4d4, 0x525252),
                        )
                    };
                    if hovered.get() {
                        theme::button_overlay(
                            border,
                            "astryx-checkbox-border-hover",
                            if marked() { 0.15 } else { 0.20 },
                        )
                    } else {
                        border
                    }
                }
            })
            .opacity(move || if props.is_disabled.get() { 0.5_f32 } else { 1. })
            .project_focused(focused)
            .focus_visible(|s| {
                s.outline(px(2.))
                    .outline_offset(px(2.))
                    .outline_color(theme::focus)
            })
            .accessibility_elements_hidden(true)
            .child(when(busy, move || {
                super::button::spinner_sized(px(10.), move || {
                    if marked() {
                        theme::on_accent()
                    } else {
                        theme::accent()
                    }
                })
            }))
            .child(when(
                move || !busy() && value() == CheckboxValue::Indeterminate,
                move || {
                    view()
                        .w(move || indicator_size() / 2.)
                        .h(px(2.))
                        .rounded_full()
                        .bg(theme::on_accent)
                },
            ))
            .child(when(
                move || !busy() && value() == CheckboxValue::Checked,
                move || {
                    checkmark(move || {
                        px(if props.size.get() == CheckboxInputSize::Sm {
                            12.
                        } else {
                            14.
                        })
                    })
                },
            ))
    };
    let tooltip = move || {
        if props.is_disabled.get()
            && let Some(reason) = props.disabled_message.get().filter(|s| !s.is_empty())
        {
            return reason;
        }
        switch
            .and_then(|layout| layout.tooltip.get())
            .unwrap_or_default()
    };
    let row = view()
        .element_ref(&handle)
        .role(if switch.is_some() {
            AccessibilityRole::Switch
        } else {
            AccessibilityRole::Checkbox
        })
        .label(move || {
            if optionality().is_empty() {
                props.label.get()
            } else {
                format!("{} {}", props.label.get(), optionality()).into()
            }
        })
        .optional_accessibility_description(description)
        .accessibility_state(move || AccessibilityState {
            checked: Some(match value() {
                CheckboxValue::Checked => Checked::True,
                CheckboxValue::Unchecked => Checked::False,
                CheckboxValue::Indeterminate => Checked::Mixed,
            }),
            busy: busy(),
            invalid: props
                .status
                .get()
                .is_some_and(|status| status.r#type == InputStatusType::Error),
            ..AccessibilityState::default()
        })
        .focusable(true)
        .disabled(props.is_disabled)
        .self_start()
        .max_w(relative(1.))
        .flex_row()
        .style_with(move |mut s| {
            if let Some(layout) = switch {
                if layout.position.get() == super::switch::SwitchLabelPosition::Start {
                    s = s.flex_row_reverse();
                }
                if layout.spacing.get() == super::switch::SwitchLabelSpacing::Spread {
                    s = s.self_stretch().justify_between();
                }
            }
            s
        })
        .items_start()
        .gap(move || px(if props.is_label_hidden.get() { 0. } else { 8. }))
        .min_w(px(0.))
        .on_layout(move |bounds: &Bounds<Points>| row_height.set(bounds.size.height))
        .hit_slop(move || {
            use nsh_core::{EdgeInsets, element::idiom, platform::Idiom};
            if props.is_disabled.get()
                || props.is_read_only.get()
                || !matches!(idiom(), Idiom::Phone | Idiom::Pad)
            {
                EdgeInsets::all(px(0.))
            } else if props.is_label_hidden.get() {
                EdgeInsets::all(px(((24. - indicator_size().0) / 2.).max(0.)))
            } else {
                EdgeInsets {
                    top: px(((44. - row_height.get().0) / 2.).max(0.)),
                    bottom: px(((44. - row_height.get().0) / 2.).max(0.)),
                    left: px(0.),
                    right: px(0.),
                }
            }
        })
        .capture_keys(KeyCapture::keys(
            ["space", "shift+space", "enter", "shift+enter"]
                .map(|key| Keystroke::parse_with(key, false).expect("valid checkbox key")),
        ))
        .on_key_down(move |event: &KeyEvent| {
            if event.key == " "
                && !event.repeat
                && !event.modifiers.ctrl
                && !event.modifiers.alt
                && !event.modifiers.cmd
            {
                armed.set(true);
            }
        })
        .on_key_up(move |event: &KeyEvent| {
            if event.key == " " && armed.get_untracked() {
                armed.set(false);
                activate();
            }
        })
        .on_press_down(move || pressed.set(true))
        .on_press_up(move || pressed.set(false))
        .on_mouse_enter(move |_: &nsh_core::MouseEvent| hovered.set(true))
        .on_mouse_leave(move |_: &nsh_core::MouseEvent| hovered.set(false))
        .on_press(move || {
            handle.focus();
            activate();
        })
        .on_focus(move || {
            focused.set(true);
            if let Some(callback) = props.on_focus.get_untracked() {
                let event = CheckboxFocusEvent::new(
                    value(),
                    if props.is_disabled.get_untracked() {
                        None
                    } else {
                        props.html_name.get_untracked()
                    },
                );
                spawn(async move {
                    if let Err(error) = callback.call(event).await {
                        eprintln!("CheckboxInput onFocus: {error}");
                    }
                });
            }
        })
        .on_blur(move || {
            focused.set(false);
            armed.set(false);
            if let Some(callback) = props.on_blur.get_untracked() {
                let event = CheckboxFocusEvent::new(
                    value(),
                    if props.is_disabled.get_untracked() {
                        None
                    } else {
                        props.html_name.get_untracked()
                    },
                );
                spawn(async move {
                    if let Err(error) = callback.call(event).await {
                        eprintln!("CheckboxInput onBlur: {error}");
                    }
                });
            }
        })
        .tooltip(
            nsh_base::tooltip()
                .disabled(move || tooltip().is_empty())
                .rounded(px(8.))
                .bg(theme::inverse_surface)
                .text_color(theme::surface)
                .text_size(px(12.))
                .px(px(8.))
                .py(px(4.))
                .child(text(tooltip)),
        )
        .child(indicator)
        .child(when(
            move || !props.is_label_hidden.get(),
            move || {
                view()
                    .min_w(px(0.))
                    .flex_shrink(1_f32)
                    .accessibility_elements_hidden(true)
                    .child(
                        view()
                            .flex_row()
                            .items_start()
                            .min_h(indicator_size)
                            .gap(px(4.))
                            .child(when(
                                move || props.label_icon.get().is_some(),
                                move || {
                                    view()
                                        .h(indicator_size)
                                        .items_center()
                                        .justify_center()
                                        .flex_shrink_0()
                                        .child(dynamic(move || {
                                            props.label_icon.get().map(|icon| {
                                                render_icon(&icon, cx.__host(), "labelIcon", px(16.))
                                            })
                                        }))
                                },
                            ))
                            .child(
                                text(props.label)
                                    .min_w(px(0.))
                                    .flex_shrink(1_f32)
                                    .py(move || px((indicator_size().0 - 20.) / 2.))
                                    .text_size(px(14.))
                                    .line_height(LineHeight::Points(px(20.)))
                                    .font_weight(FontWeight::SEMIBOLD)
                                    .text_color(move || {
                                        if props.is_disabled.get() {
                                            theme::text_disabled()
                                        } else {
                                            theme::foreground()
                                        }
                                    }),
                            )
                            .child(when(
                                move || !optionality().is_empty(),
                                move || {
                                    view()
                                        .h(indicator_size)
                                        .items_center()
                                        .justify_center()
                                        .flex_shrink_0()
                                        .child(
                                            text(move || format!("∙ {}", optionality()))
                                                .text_size(px(12.))
                                                .line_height(LineHeight::Points(px(20.)))
                                                .text_color(theme::secondary_foreground),
                                        )
                                },
                            )),
                    )
                    .child(when(
                        move || props.description.get().is_some_and(|s| !s.is_empty()),
                        move || {
                            text(move || props.description.get().unwrap_or_default())
                                .text_size(px(12.))
                                .line_height(LineHeight::Points(px(20.)))
                                .text_color(theme::secondary_foreground)
                        },
                    ))
            },
        ));
    view()
        .w(move || props.width.get().map_or(Length::Auto, Length::from))
        .min_w(px(0.))
        .child(
            view()
                .absolute()
                .w(px(1.))
                .h(px(1.))
                .overflow_hidden()
                .accessibility_live_region(move || {
                    if props
                        .status
                        .get()
                        .is_some_and(|s| s.r#type == InputStatusType::Error)
                    {
                        nsh_core::LiveRegion::Assertive
                    } else {
                        nsh_core::LiveRegion::Polite
                    }
                })
                .child(text(status_announcement).text_color(AdaptiveColor::TRANSPARENT)),
        )
        .child(row)
        .child(when(
            move || {
                props
                    .status
                    .get()
                    .is_some_and(|s| s.message.is_some_and(|m| !m.is_empty()))
            },
            move || {
                view()
                    .mt(px(4.))
                    .p(px(8.))
                    .rounded(px(10.))
                    .flex_row()
                    .gap(px(4.))
                    .bg(move || {
                        theme::input_status_colors(
                            props
                                .status
                                .get()
                                .map_or(InputStatusType::Error, |s| s.r#type),
                        )
                        .0
                    })
                    .text_color(move || {
                        theme::input_status_colors(
                            props
                                .status
                                .get()
                                .map_or(InputStatusType::Error, |s| s.r#type),
                        )
                        .1
                    })
                    .text_size(px(12.))
                    .line_height(LineHeight::Points(px(20.)))
                    .child(
                        view()
                            .h(px(20.))
                            .justify_center()
                            .flex_shrink_0()
                            .child(
                                svg(move || {
                                    status_icon(
                                        props
                                            .status
                                            .get()
                                            .map_or(InputStatusType::Error, |s| s.r#type),
                                    )
                                })
                                .size(px(16.)),
                            )
                            .accessibility_elements_hidden(true),
                    )
                    .child(
                        text(move || {
                            props
                                .status
                                .get()
                                .and_then(|s| s.message)
                                .unwrap_or_default()
                        })
                        .flex_shrink(1_f32),
                    )
            },
        ))
}

// Default status glyphs from the pinned upstream Icon/defaultIcons.tsx.
fn status_icon(status: InputStatusType) -> nsh_core::element::ImageSrc {
    let path = match status {
        InputStatusType::Error => {
            "M12 3a9 9 0 100 18 9 9 0 000-18zm-2.47 5.47a.75.75 0 00-1.06 1.06L10.94 12l-2.47 2.47a.75.75 0 101.06 1.06L12 13.06l2.47 2.47a.75.75 0 101.06-1.06L13.06 12l2.47-2.47a.75.75 0 00-1.06-1.06L12 10.94l-2.47-2.47z"
        }
        InputStatusType::Warning => {
            "M10.29 3.86L2.07 19.05A2 2 0 003.78 22h16.44a2 2 0 001.71-2.95L13.71 3.86a2 2 0 00-3.42 0zM12 9a.75.75 0 01.75.75v4.5a.75.75 0 01-1.5 0v-4.5A.75.75 0 0112 9zm0 9a1 1 0 100-2 1 1 0 000 2z"
        }
        InputStatusType::Success => {
            "M12 3a9 9 0 100 18 9 9 0 000-18zm4.06 6.56a.75.75 0 00-1.12-1l-3.94 4.4-1.94-1.94a.75.75 0 00-1.06 1.06l2.5 2.5a.75.75 0 001.09-.03l4.47-5z"
        }
    };
    nsh_core::element::ImageSrc::svg_markup(&format!(
        r#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="currentColor"><path fill-rule="evenodd" clip-rule="evenodd" d="{path}"/></svg>"#
    ))
}
