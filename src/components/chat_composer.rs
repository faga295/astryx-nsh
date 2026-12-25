use super::chat::{ChatDensity, chat_children, slot, words};
use super::chat_composer_input::chat_composer_input;
use crate::{CallbackProp, NodeContent, icon, theme};
use nsh_core::{
    BoxShadow, Color, Cursor, LineHeight, LiveRegion,
    element::{dark, input_modality},
    platform::InputModality,
    prelude::*,
};

pub type ChatComposerDensity = ChatDensity;
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PropEnum)]
pub enum ChatComposerElevation {
    None,
    #[default]
    Low,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq, PropEnum)]
pub enum ChatComposerStatusType {
    Error,
    Warning,
}
#[derive(Debug, Clone, PartialEq, JsObject)]
pub struct ChatComposerStatus {
    pub r#type: ChatComposerStatusType,
    pub message: Option<SharedString>,
}
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PropEnum)]
pub enum ChatStatusPosition {
    Top,
    #[default]
    Bottom,
}

#[derive(Clone, Debug, PartialEq, Props)]
pub struct ChatComposerProps {
    /// Receive the trimmed message before the composer clears the draft.
    #[prop(rename = "onSubmit")]
    pub submit_handler: Prop<crate::ChatRequiredHandler<SharedString>>,
    /// Serialized draft. Omit to use the local draft or the surrounding composer.
    pub value: Prop<Option<SharedString>>,
    /// Hint displayed while the input is empty.
    pub placeholder: Prop<Option<SharedString>>,
    /// Prevent edits and sending. The stop action is still available.
    #[prop(default)]
    pub is_disabled: Prop<bool>,
    /// Replace Send with Stop while a response is in progress.
    #[prop(default)]
    pub is_stop_shown: Prop<bool>,
    /// Spacing scale for this component. The default is balanced.
    #[prop(default)]
    pub density: Prop<ChatDensity>,
    /// Resting shadow for the composer surface. Defaults to low.
    #[prop(default)]
    pub elevation: Prop<ChatComposerElevation>,
    /// Content above the editor, usually a ChatComposerDrawer.
    pub drawer: Prop<Option<NodeContent>>,
    /// Controls on the leading side of the header.
    pub header_actions: Prop<Option<NodeContent>>,
    /// Context on the trailing side of the header.
    pub header_context: Prop<Option<NodeContent>>,
    /// Custom editor. Defaults to ChatComposerInput.
    pub input: Prop<Option<NodeContent>>,
    /// Actions at the start of the footer.
    pub footer_actions: Prop<Option<NodeContent>>,
    /// Additional controls immediately before Send.
    pub send_actions: Prop<Option<NodeContent>>,
    /// Replacement for the built-in ChatSendButton.
    pub send_button: Prop<Option<NodeContent>>,
    /// Current status to display. Omit to hide the status.
    pub status: Prop<Option<ChatComposerStatus>>,
    /// Where to place the composer status. Defaults to bottom.
    #[prop(default)]
    pub status_position: Prop<ChatStatusPosition>,
}
#[derive(Clone, Debug, PartialEq, Event)]
pub enum ChatComposerEvent {
    /// The requested draft value.
    #[args(event)]
    Change(SharedString),
    /// Interrupt the current response.
    Stop,
}

#[derive(Clone, Copy)]
pub(crate) struct ComposerContext {
    pub value: Memo<SharedString>,
    internal: Signal<SharedString>,
    controlled: Prop<Option<SharedString>>,
    submit_handler: Prop<crate::ChatRequiredHandler<SharedString>>,
    pub disabled: Prop<bool>,
    pub stop_shown: Prop<bool>,
    pub placeholder: Prop<Option<SharedString>>,
    pub editor: ElementRef,
    cx: Scope<ChatComposerEvent>,
}
impl ComposerContext {
    pub(crate) fn change(self, value: SharedString) {
        if self.controlled.get_untracked().is_none() {
            self.internal.set(value.clone());
        }
        self.cx.emit(ChatComposerEvent::Change(value));
    }
    pub(crate) fn submit(self, value: &str) {
        let message = value.trim();
        if self.disabled.get_untracked() || message.is_empty() {
            return;
        }
        self.submit_handler.get_untracked().call(
            message.to_owned().into(),
            move || {
                self.editor.commit_composition();
                self.change("".into());
            },
        );
    }
}

/// Compose, submit and interrupt messages with a controlled or local draft.
#[component]
pub fn ChatComposer(props: ChatComposerProps, cx: Scope<ChatComposerEvent>) -> impl IntoElement {
    let host = cx.__host();
    let internal = signal(SharedString::default());
    let ctx = ComposerContext {
        value: computed(move || props.value.get().unwrap_or_else(|| internal.get())),
        internal,
        controlled: props.value,
        submit_handler: props.submit_handler,
        disabled: props.is_disabled,
        stop_shown: props.is_stop_shown,
        placeholder: props.placeholder,
        editor: element_ref(),
        cx,
    };
    provide_context(ctx);
    let status_bar = move |position| {
        dynamic(move || {
            props
                .status
                .get()
                .filter(|_| props.status_position.get() == position)
                .map(|status| {
                    let error = status.r#type == ChatComposerStatusType::Error;
                    let radius = theme::radius_chat();
                    let bar = view()
                        .relative()
                        .z_index(0)
                        .flex_row()
                        .items_center()
                        .gap(px(8.))
                        .px(px(16.))
                        .text_size(px(12.))
                        .line_height(LineHeight::Points(px(20.)))
                        .bg(if error {
                            theme::danger_muted()
                        } else {
                            theme::warning_muted()
                        })
                        .text_color(if error {
                            theme::on_danger_muted()
                        } else {
                            theme::on_warning_muted()
                        })
                        .accessibility_live_region(move || {
                            if error {
                                LiveRegion::Assertive
                            } else {
                                LiveRegion::Polite
                            }
                        });
                    let bar = match position {
                        ChatStatusPosition::Top => bar
                            .pt(px(12.))
                            .pb(px(40.))
                            .mb(px(-radius.0))
                            .rounded_t(radius)
                            .rounded_b(px(0.)),
                        ChatStatusPosition::Bottom => bar
                            .pt(px(40.))
                            .pb(px(12.))
                            .mt(px(-radius.0))
                            .rounded_b(radius)
                            .rounded_t(px(0.)),
                    };
                    bar.child(
                            icon(if error { "error" } else { "warning" })
                                .color(crate::IconColor::Inherit),
                        )
                        .child(text(status.message.unwrap_or_default()))
                })
        })
    };
    let focus_editor = move || {
        if !props.is_disabled.get_untracked() {
            if let Some(focus) = props.input.get_untracked().and_then(|c| c.focus_callback()) {
                spawn(async move {
                    let _ = focus.call(()).await;
                });
            } else {
                ctx.editor.focus();
                let end = ctx.value.get_untracked().encode_utf16().count() as u32;
                ctx.editor.set_selection(end, end);
            }
        }
    };
    let body_ref = element_ref();
    let keyboard_focused = signal(false);
    body_ref.on_focus_in(move || {
        keyboard_focused.set(input_modality() == Some(InputModality::Keyboard));
    });
    body_ref.on_focus_out(move || keyboard_focused.set(false));
    let shadow_layers = move |med: bool| -> Vec<BoxShadow> {
        let dark = dark();
        let layer = |offset: f32, blur: f32, light_alpha: u8, dark_alpha: u8| BoxShadow {
            offset_x: px(0.),
            offset_y: px(offset),
            blur: px(blur),
            spread: px(0.),
            color: Color::rgba(0, 0, 0, if dark { dark_alpha } else { light_alpha }),
            inset: false,
        };
        if med {
            vec![layer(2., 4., 13, 89), layer(4., 12., 26, 128)]
        } else {
            vec![layer(2., 4., 13, 64), layer(4., 8., 26, 102)]
        }
    };
    let body = view()
        .element_ref(&body_ref)
        .min_w(px(0.))
        .p(move || props.density.get().spacing(8., 12., 12.))
        .gap(move || props.density.get().spacing(4., 8., 8.))
        .rounded(theme::radius_chat())
        .bg(theme::background_popover())
        .text_color(theme::foreground)
        .cursor(move || {
            if props.is_disabled.get() {
                Cursor::Default
            } else {
                Cursor::Text
            }
        })
        .style_with(move |s| {
            let s = theme::transition_surface(s, theme::MotionSpec::FAST)
                .rounded(theme::radius_chat())
                .bg(theme::background_popover())
                .text_color(theme::foreground);
            if props.elevation.get() == ChatComposerElevation::Low {
                s.shadow(shadow_layers(false))
            } else {
                s.border_1()
                    .border_color(super::field::control_border())
                    .blur(px(0.))
            }
        })
        .hover(move |s| {
            if props.elevation.get() == ChatComposerElevation::Low {
                s.shadow(shadow_layers(true))
            } else {
                s.inset_ring(px(2.))
                    .inset_ring_color(super::field::hover_inset_ring_color(None))
            }
        })
        .focus_within(move |s| {
            let s = if props.elevation.get() == ChatComposerElevation::Low {
                s.shadow(shadow_layers(true))
            } else if keyboard_focused.get() {
                s.border_color(theme::accent())
            } else {
                s.border_color(theme::accent())
                    .inset_ring(px(2.))
                    .inset_ring_color(super::field::accent_muted())
            };
            if keyboard_focused.get() {
                s.outline(px(2.))
                    .outline_offset(px(3.))
                    .outline_color(theme::focus())
            } else {
                s
            }
        })
        .child(when(
            move || props.header_context.get().is_some() || props.header_actions.get().is_some(),
            move || {
                view()
                    .min_h(px(28.))
                    .flex_row()
                    .justify_between()
                    .items_center()
                    .gap(px(8.))
                    .child(
                        view()
                            .flex_row()
                            .items_center()
                            .gap(px(4.))
                            .child(slot(props.header_actions, host, "headerActions")),
                    )
                    .child(
                        view()
                            .flex_row()
                            .items_center()
                            .gap(px(8.))
                            .ms(Length::Auto)
                            .text_size(px(12.))
                            .line_height(LineHeight::Points(px(20.)))
                            .text_color(theme::secondary_foreground())
                            .child(slot(props.header_context, host, "headerContext")),
                    )
            },
        ))
        .child(dynamic(move || {
            props.input.get().map_or_else(
                || chat_composer_input().into_element(),
                |c| c.render(host, "input"),
            )
        }))
        .child(
            view()
                .min_h(px(32.))
                .flex_row()
                .items_center()
                .justify_between()
                .gap(px(8.))
                .child(
                    view()
                        .flex_row()
                        .flex_wrap()
                        .flex_1()
                        .min_w(px(0.))
                        .items_center()
                        .gap(px(4.))
                        .child(slot(props.footer_actions, host, "footerActions")),
                )
                .child(
                    view()
                        .flex_row()
                        .flex_shrink_0()
                        .items_center()
                        .gap(px(4.))
                        .pointer_events(move || {
                            if props.is_disabled.get() && !props.is_stop_shown.get() {
                                PointerEvents::None
                            } else {
                                PointerEvents::Auto
                            }
                        })
                        .child(
                            view()
                                .relative()
                                .flex_row()
                                .items_center()
                                .gap(px(4.))
                                .child(slot(props.send_actions, host, "sendActions"))
                                .child(when(
                                    move || props.is_disabled.get() && !props.is_stop_shown.get(),
                                    move || {
                                        super::interaction::non_button_pointer_activate(
                                            view()
                                                .absolute()
                                                .inset_0()
                                                .pointer_events(PointerEvents::Auto)
                                                .accessibility_elements_hidden(true),
                                            || false,
                                            move |_: &PressEvent| {},
                                        )
                                    },
                                )),
                        )
                        .child(dynamic(move || {
                            props.send_button.get().map_or_else(
                                || chat_send_button().into_element(),
                                |c| c.render(host, "sendButton"),
                            )
                        })),
                ),
        );
    let body = super::interaction::non_button_pointer_activate(body, move || props.is_disabled.get(), move |_: &PressEvent| {
        focus_editor()
    });
    view()
        .relative()
        .z_index(0)
        .min_w(px(0.))
        .text_color(theme::foreground)
        .style_with(move |s| {
            if props.is_disabled.get() {
                s.opacity(0.6).pointer_events(PointerEvents::None)
            } else {
                s
            }
        })
        .child(status_bar(ChatStatusPosition::Top))
        .child(slot(props.drawer, host, "drawer"))
        .child(body)
        .child(status_bar(ChatStatusPosition::Bottom))
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PropEnum)]
pub enum ChatSendButtonSize {
    Sm,
    #[default]
    Md,
}
#[derive(Clone, Debug, PartialEq, Props)]
pub struct ChatSendButtonProps {
    /// Replace Send with Stop while a response is in progress.
    pub is_stop_shown: Prop<Option<bool>>,
    /// Prevent edits and sending. The stop action is still available.
    pub is_disabled: Prop<Option<bool>>,
    /// Run when Send is activated. Overrides the composer handler.
    pub on_send: Prop<Option<CallbackProp>>,
    /// Run when Stop is activated. Overrides the composer handler.
    pub on_stop: Prop<Option<CallbackProp>>,
    /// Custom Send icon.
    pub send_icon: Prop<Option<NodeContent>>,
    /// Custom Stop icon.
    pub stop_icon: Prop<Option<NodeContent>>,
    /// Button height, sm or md. Defaults to md.
    #[prop(default)]
    pub size: Prop<ChatSendButtonSize>,
}
#[derive(Clone, Debug, PartialEq, Event)]
pub enum ChatSendButtonEvent {
    /// The button was activated.
    Click,
}
/// Send or stop a response, using the surrounding composer unless overridden.
#[component]
pub fn ChatSendButton(
    props: ChatSendButtonProps,
    cx: Scope<ChatSendButtonEvent>,
) -> impl IntoElement {
    let ctx = use_context::<ComposerContext>();
    let stop = move || {
        props
            .is_stop_shown
            .get()
            .unwrap_or_else(|| ctx.is_some_and(|c| c.stop_shown.get()))
    };
    let disabled = move || {
        !stop()
            && props.is_disabled.get().unwrap_or_else(|| {
                ctx.is_none_or(|c| c.disabled.get() || c.value.get().trim().is_empty())
            })
    };
    let label = move || -> SharedString {
        if stop() {
            words("Stop", "停止")
        } else {
            words("Send", "发送")
        }
        .into()
    };
    let fill = move || {
        if stop() {
            theme::neutral()
        } else {
            theme::accent()
        }
    };
    let fg = move || {
        if stop() {
            theme::foreground()
        } else {
            theme::on_accent()
        }
    };
    let side = move || {
        px(match props.size.get() {
            ChatSendButtonSize::Sm => 28.0,
            ChatSendButtonSize::Md => 32.0,
        })
    };
    let host = cx.__host();
    theme::enable_icon_foreground_inheritance();
    view()
        .role(AccessibilityRole::Button)
        .focusable(true)
        .optional_label(move || Some(label()))
        .size(side)
        .min_w(move || side())
        .min_h(move || side())
        .flex_shrink_0()
        .items_center()
        .justify_center()
        .rounded(theme::radius_full())
        .bg(fill)
        .text_color(fg)
        .line_height(LineHeight::Points(px(20.)))
        .style_with(move |s| {
            let s = theme::transition_surface(s, theme::MotionSpec::FAST)
                .rounded(theme::radius_full());
            if disabled() {
                s.opacity(0.5)
            } else {
                s
            }
        })
        .style_when(disabled, |s| s.opacity(0.5))
        .cursor(move || {
            if disabled() {
                Cursor::Default
            } else {
                Cursor::Pointer
            }
        })
        .hover(move |s| {
            s.bg(move || {
                if disabled() {
                    fill()
                } else {
                    theme::button_hover(fill())
                }
            })
        })
        .active(move |s| {
            s.bg(move || {
                if disabled() {
                    fill()
                } else {
                    theme::button_pressed(fill())
                }
            })
            .scale(move || {
                if !disabled() && !reduce_motion() {
                    super::interaction::PRESS_SCALE_FACTOR
                } else {
                    1.0
                }
            })
        })
        .focus_visible(|s| {
            super::interaction::focus_ring_style(s, super::interaction::FocusRingTone::Accent)
        })
        .disabled(disabled)
        .capture_keys(move || {
            if disabled() {
                KeyCapture::keys(
                    ["space", "shift+space", "enter", "shift+enter"]
                        .map(|key| nsh_core::keymap::Keystroke::parse_with(key, false).expect("key")),
                )
            } else {
                KeyCapture::None
            }
        })
        .on_press(move |_: &PressEvent| {
            if disabled() {
                return;
            }
            let stop = stop();
            let callback = if stop {
                props.on_stop.get_untracked()
            } else {
                props.on_send.get_untracked()
            };
            if let Some(callback) = callback {
                spawn(async move {
                    let _ = callback.call(()).await;
                });
            } else if let Some(ctx) = ctx {
                if stop {
                    ctx.cx.emit(ChatComposerEvent::Stop);
                } else {
                    ctx.submit(&ctx.value.get_untracked());
                }
            }
            cx.emit(ChatSendButtonEvent::Click);
        })
        .child(dynamic(move || {
            let custom = if stop() {
                props.stop_icon.get()
            } else {
                props.send_icon.get()
            };
            let icon_size = if props.size.get() == ChatSendButtonSize::Sm {
                crate::IconSize::Sm
            } else {
                crate::IconSize::Sm
            };
            custom.map_or_else(
                || {
                    let name = if stop() { "stop" } else { "arrowUp" };
                    icon(name).size(icon_size).into_element()
                },
                |content| content.render(host, "icon"),
            )
        }))
}

#[derive(Clone, Debug, PartialEq, Props)]
pub struct ChatComposerDrawerProps {
    /// Item count. Supplying a count enables the drawer disclosure.
    pub count: Prop<Option<u32>>,
    /// Accessible name or visible label of the control.
    pub label: Prop<Option<SharedString>>,
    /// Content displayed by the collapsed toggle in place of the count and label.
    pub collapsed_summary: Prop<Option<NodeContent>>,
    /// Controlled disclosure state.
    pub is_collapsed: Prop<Option<bool>>,
    /// Initial state when isCollapsed is absent. Defaults to expanded.
    #[prop(default)]
    pub default_is_collapsed: Prop<bool>,
    /// Native content in reading order.
    pub children: Prop<NodeContent>,
}
#[derive(Clone, Debug, PartialEq, Event)]
pub enum ChatComposerDrawerEvent {
    /// The requested drawer disclosure state.
    #[args(event)]
    CollapsedChange(bool),
}
/// Attachment or context drawer with an optional disclosure.
#[component]
pub fn ChatComposerDrawer(
    props: ChatComposerDrawerProps,
    cx: Scope<ChatComposerDrawerEvent>,
) -> impl IntoElement {
    let internal = signal(props.default_is_collapsed.get_untracked());
    let collapsed = move || {
        props.count.get().is_some() && props.is_collapsed.get().unwrap_or_else(|| internal.get())
    };
    let label = move || {
        props
            .label
            .get()
            .unwrap_or_else(|| words("Items", "项目").into())
    };
    let region = element_ref();
    let settled_hidden = signal(collapsed());
    let prev_collapsed = stored(collapsed());
    effect(move || {
        let now = collapsed();
        if prev_collapsed.replace(now) != now && !nsh_core::element::reduce_motion() {
            region.animate_layout(nsh_core::element::LayoutTransition::new(
                nsh_core::element::LayoutCurve::EaseInEaseOut,
                theme::DURATION_MEDIUM,
            ));
        }
        if !now {
            settled_hidden.set(false);
        } else if nsh_core::element::reduce_motion() {
            settled_hidden.set(true);
        } else {
            let task = nsh_core::element::set_timeout(
                std::time::Duration::from_millis(theme::DURATION_MEDIUM as u64),
                move || {
                    if collapsed() {
                        settled_hidden.set(true);
                    }
                },
            );
            cleanup(move || task.cancel());
        }
    });
    view()
        .rounded_t(theme::radius_chat())
        .bg(theme::neutral)
        .text_color(theme::foreground)
        .child(when(
            move || props.count.get().is_some(),
            move || {
                view()
                    .focusable(true)
                    .role(AccessibilityRole::Button)
                    .cursor_pointer()
                    .min_h(px(28.))
                    .items_center()
                    .justify_center()
                    .focus_visible(|s| s.outline(px(2.)).outline_color(theme::focus))
                    .accessibility_controls(move || Some(region))
                    .accessibility_state(move || AccessibilityState {
                        expanded: Some(!collapsed()),
                        ..Default::default()
                    })
                    .label(move || {
                        format!(
                            "{} {}",
                            if collapsed() {
                                words("Expand", "展开")
                            } else {
                                words("Collapse", "收起")
                            },
                            label()
                        )
                    })
                    .on_press(move || {
                        let next = !collapsed();
                        if props.is_collapsed.get_untracked().is_none() {
                            internal.set(next);
                        }
                        cx.emit(ChatComposerDrawerEvent::CollapsedChange(next));
                    })
                    .child(dynamic(move || {
                        if collapsed() {
                            props.collapsed_summary.get().map_or_else(
                                || {
                                    text(format!(
                                        "{} {}",
                                        props.count.get().unwrap_or_default(),
                                        label()
                                    ))
                                    .into_element()
                                },
                                |c| c.render(cx.__host(), "collapsedSummary"),
                            )
                        } else {
                            view()
                                .w(px(28.))
                                .h(px(4.))
                                .rounded_full()
                                .bg(theme::border)
                                .into_element()
                        }
                    }))
            },
        ))
        .child(
            view()
                .element_ref(&region)
                .style_with(move |s| {
                    let s = theme::transition_surface(s, theme::MotionSpec::MEDIUM)
                        .p(px(8.))
                        .opacity(if collapsed() { 0.0_f32 } else { 1.0 });
                    if settled_hidden.get() { s.hidden() } else { s }
                })
                .accessibility_elements_hidden(collapsed)
                .child(dynamic(move || {
                    props.children.get().render(cx.__host(), "children")
                })),
        )
}
chat_children!(ChatComposerDrawerElement);

impl ChatComposerElement {
    /// Set the handler for a successfully submitted draft.
    pub fn on_submit(self, handler: impl Fn(&SharedString) + 'static) -> Self {
        self.submit_handler(crate::ChatRequiredHandler::new(move |value| {
            handler(&value)
        }))
    }
}
