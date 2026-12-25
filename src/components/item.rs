//! Universal row layout primitive with start/label/description/end slots,
//! inline or stacked text layout, interactive semantics, and swipe actions.
use super::{
    button::{ButtonClickEvent, ButtonClickHandler},
    callback::CallbackProp,
    chat::visible,
    interaction::{self, DisabledTabStop},
    list_swipe::{ItemSwipeActions, ItemSwipeBehavior, ListItemKey, Swipe},
    node_content::{NodeContent, RetainedJsValue, retain_js_value},
};
use crate::{ListDensity, ListItemAlign, theme};
use nsh_core::{
    AccessibilityCurrent, LineHeight, WebElement,
    element::{JsHost, JsIn, JsKind, JsOwned, JsValue, NodeRef, PropError, TsTypes},
    open_url::check_url,
    prelude::*,
};

/// Density scale shared with List.
pub type ItemDensity = ListDensity;
/// Slot alignment shared with ListItem.
pub type ItemAlign = ListItemAlign;

/// How label and description are arranged inside an Item.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum ItemLayout {
    #[default]
    Stacked,
    Inline,
}

impl JsValue for ItemLayout {
    fn ts_type(types: &mut TsTypes) -> String {
        types.declare("ItemDensity", |_| {
            "export type ItemDensity = ListDensity;".into()
        });
        types.declare("ItemAlign", |_| {
            "export type ItemAlign = ListItemAlign;".into()
        });
        types.declare("ItemLayout", |_| {
            "export type ItemLayout = 'stacked' | 'inline';".into()
        })
    }

    fn from_js(value: JsIn<'_>) -> Result<Self, PropError> {
        match String::from_js(value)?.as_str() {
            "stacked" => Ok(Self::Stacked),
            "inline" => Ok(Self::Inline),
            _ => Err(value.expected("'stacked' or 'inline'")),
        }
    }

    fn to_js<'a>(&self, host: &'a dyn JsHost) -> Result<JsOwned<'a>, PropError> {
        let s = match self {
            Self::Stacked => "stacked",
            Self::Inline => "inline",
        };
        SharedString::new_static(s).to_js(host)
    }
}

/// Root element tag for Item on web targets.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum ItemAs {
    #[default]
    Div,
    Li,
    Span,
}

type ResolvedItemSlot = std::rc::Rc<std::cell::RefCell<Option<NodeRef>>>;

struct ItemRefResolve {
    source: RetainedJsValue,
    slot: ResolvedItemSlot,
}

impl JsValue for ItemRefResolve {
    fn ts_type(_: &mut TsTypes) -> String {
        "void".into()
    }
    fn from_js(v: JsIn<'_>) -> Result<Self, PropError> {
        Err(v.expected("an item target resolution"))
    }
    fn to_js<'a>(&self, host: &'a dyn JsHost) -> Result<JsOwned<'a>, PropError> {
        if let Ok(root) = self.source.to_js(host) {
            let target = if let Ok(current) = root.get().field("current")
                && !matches!(current.get().kind(), JsKind::Undefined | JsKind::Null)
            {
                current
            } else {
                root
            };
            *self.slot.borrow_mut() = NodeRef::from_js(target.get()).ok();
        }
        Ok(JsOwned::new(host, host.undefined()))
    }
}

#[derive(Clone)]
struct DeferredItemRef {
    source: RetainedJsValue,
    trigger: CallbackProp<ItemRefResolve>,
}

impl PartialEq for DeferredItemRef {
    fn eq(&self, other: &Self) -> bool {
        self.source == other.source
    }
}

impl std::fmt::Debug for DeferredItemRef {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("DeferredItemRef")
            .field("source", &self.source)
            .finish()
    }
}

/// A caller ref pointing at the nested control that owns the row action.
#[derive(Clone, Debug, PartialEq)]
pub struct ItemInteractiveRef {
    node: Option<NodeRef>,
    deferred: Option<DeferredItemRef>,
}

impl ItemInteractiveRef {
    fn from_target(value: JsIn<'_>, target: JsIn<'_>) -> Option<NodeRef> {
        let _ = value;
        if matches!(target.kind(), JsKind::Undefined | JsKind::Null) {
            None
        } else {
            NodeRef::from_js(target).ok()
        }
    }

    fn resolve_later(&self, out: Signal<Option<NodeRef>>) {
        if let Some(deferred) = self.deferred.clone() {
            spawn(async move {
                let slot: ResolvedItemSlot = std::rc::Rc::new(std::cell::RefCell::new(None));
                let _ = deferred
                    .trigger
                    .call(ItemRefResolve {
                        source: deferred.source,
                        slot: slot.clone(),
                    })
                    .await;
                let resolved = slot.borrow_mut().take();
                let _ = out.try_set(resolved);
            });
        }
    }
}

impl JsValue for ItemInteractiveRef {
    fn ts_type(_: &mut TsTypes) -> String {
        "{ current: ViewRef | null } | ViewRef".into()
    }
    fn from_js(value: JsIn<'_>) -> Result<Self, PropError> {
        let is_ref_box = value.field("current").is_ok();
        let deferred = if is_ref_box {
            let source = retain_js_value(value)?;
            let dispatch = JsOwned::new(value.host(), value.host().new_function(Box::new(|| {}))?);
            let trigger = CallbackProp::from_js(dispatch.get())?;
            Some(DeferredItemRef { source, trigger })
        } else {
            None
        };
        let node = if is_ref_box {
            value
                .field("current")
                .ok()
                .and_then(|current| Self::from_target(value, current.get()))
        } else {
            Self::from_target(value, value)
        };
        Ok(Self { node, deferred })
    }
    fn to_js<'a>(&self, host: &'a dyn JsHost) -> Result<JsOwned<'a>, PropError> {
        match self.node {
            Some(node) => node.to_js(host),
            None => Option::<NodeRef>::None.to_js(host),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Props)]
pub struct ItemProps {
    /// HTML root tag on web targets. Defaults to div.
    #[prop(default, rename = "as")]
    pub as_tag: Prop<ItemAs>,
    /// Optional leading marker rendered before startContent.
    pub marker: Prop<Option<NodeContent>>,
    /// Leading content before the label area (icon, avatar, indicator).
    pub start_content: Prop<Option<NodeContent>>,
    /// Primary content identifying this item.
    #[prop(default)]
    pub label: Prop<NodeContent>,
    /// Secondary supporting text or content.
    pub description: Prop<Option<NodeContent>>,
    /// Trailing content after the label area (badge, timestamp, action).
    pub end_content: Prop<Option<NodeContent>>,
    /// Vertical alignment of start/end slots against the label.
    #[prop(default)]
    pub align: Prop<ItemAlign>,
    /// Vertical and inline padding density. Defaults to balanced.
    #[prop(default)]
    pub density: Prop<ItemDensity>,
    /// Maximum lines before label truncates.
    pub label_lines: Prop<Option<u32>>,
    /// Maximum lines before description truncates.
    pub description_lines: Prop<Option<u32>>,
    /// Stacked (label above description) or inline (single shared row).
    #[prop(default)]
    pub layout: Prop<ItemLayout>,
    /// Click handler giving the row button semantics.
    #[prop(rename = "onClick")]
    pub click_handler: Prop<Option<ButtonClickHandler>>,
    /// Ref to a nested control that owns the action; row surface clicks delegate to it.
    #[prop(rename = "interactiveRef")]
    pub interactive_ref: Prop<Option<ItemInteractiveRef>>,
    /// Destination URL giving the row link semantics.
    pub href: Prop<Option<SharedString>>,
    /// Browsing-context target hint for href.
    pub target: Prop<Option<SharedString>>,
    /// Relationship hint for href.
    pub rel: Prop<Option<SharedString>>,
    /// Visual highlighted appearance (hover/active keyboard focus).
    #[prop(default)]
    pub is_highlighted: Prop<bool>,
    /// Selected visual and ARIA state.
    #[prop(default)]
    pub is_selected: Prop<bool>,
    /// Disabled state: dims content and prevents activation.
    #[prop(default)]
    pub is_disabled: Prop<bool>,
    /// Reusable swipe definition from createSwipe; takes precedence over swipeActions.
    pub swipe: Prop<Option<Swipe>>,
    /// Legacy swipe action configuration.
    pub swipe_actions: Prop<Option<ItemSwipeActions>>,
    /// Legacy swipe behavior when using swipeActions.
    #[prop(default)]
    pub swipe_behavior: Prop<ItemSwipeBehavior>,
    /// Optional explicit ARIA role (e.g., option, tab, row, treeitem).
    pub role: Prop<Option<AccessibilityRole>>,
    /// Identity passed to shared swipe action handlers.
    pub item_key: Prop<Option<ListItemKey>>,
}

fn allows_aria_selected(role: Option<AccessibilityRole>) -> bool {
    matches!(
        role,
        Some(
            AccessibilityRole::Option
                | AccessibilityRole::Tab
                | AccessibilityRole::Row
                | AccessibilityRole::TreeItem
                | AccessibilityRole::ColumnHeader
                | AccessibilityRole::Cell
        )
    )
}

fn item_padding(density: ItemDensity) -> (Points, Points) {
    match density {
        ListDensity::Compact => (px(4.), px(8.)),
        ListDensity::Balanced => (px(8.), px(8.)),
        ListDensity::Spacious => (px(12.), px(12.)),
    }
}

fn render_text_slot(
    content: NodeContent,
    lines: Option<u32>,
    size: f32,
    leading: f32,
    host: nsh_core::NodeId,
    key: &str,
) -> AnyElement {
    match content {
        NodeContent::Text(value) => {
            let max_lines = lines.unwrap_or(1);
            super::text::text()
                .content(value)
                .max_lines(max_lines)
                .text_type(super::text::TextType::Inherit)
                .style_with(move |s| {
                    s.text_size(px(size))
                        .line_height(LineHeight::Points(px(leading)))
                })
                .into_element()
        }
        other => other.render(host, key),
    }
}

/// Universal layout primitive for rows with start content, label, description, and end content.
#[component]
pub fn Item(props: ItemProps, cx: Scope<NoEvent>) -> impl IntoElement {
    let host = cx.__host();
    let href = computed(move || {
        props
            .href
            .get()
            .filter(|href| super::valid_destination(href))
    });
    let disabled = move || props.is_disabled.get();
    let selected = move || props.is_selected.get();
    let highlighted = move || props.is_highlighted.get();
    let delegate = move || props.interactive_ref.get().is_some();
    let target_ref = signal(props.interactive_ref.get_untracked().and_then(|r| r.node));
    effect(move || {
        if let Some(resolved) = props.interactive_ref.get() {
            if let Some(node) = resolved.node {
                target_ref.try_set(Some(node));
            } else {
                after_answer(move || resolved.resolve_later(target_ref));
            }
        } else {
            target_ref.try_set(None);
        }
    });
    let interactive = move || props.click_handler.get().is_some() || href.get().is_some() || delegate();

    let label_ref = element_ref();
    let description_ref = element_ref();
    let accessible_label = signal(SharedString::default());
    let accessible_description = signal(None::<SharedString>);
    let refresh_label = move || {
        spawn(async move {
            accessible_label.set(label_ref.text_content().await.into());
            let value = description_ref.text_content().await;
            accessible_description.set((!value.is_empty()).then(|| value.into()));
        });
    };
    after_answer(refresh_label);

    let fill = move || {
        if selected() {
            theme::accent_muted()
        } else if highlighted() {
            theme::button_hover(AdaptiveColor::TRANSPARENT)
        } else {
            AdaptiveColor::TRANSPARENT
        }
    };
    let is_choice_row = move || {
        matches!(
            props.role.get(),
            Some(
                AccessibilityRole::Checkbox
                    | AccessibilityRole::Radio
                    | AccessibilityRole::MenuItemCheckbox
                    | AccessibilityRole::MenuItemRadio
            )
        )
    };
    let space_held = signal(false);
    let desc_color = move || {
        if selected() {
            theme::secondary_foreground_elevated()
        } else {
            theme::secondary_foreground()
        }
    };

    let has_swipe = computed(move || {
        (props.swipe.get().is_some() || props.swipe_actions.get().is_some())
            && matches!(props.role.get(), None | Some(AccessibilityRole::None))
    });

    dynamic(move || {
        let action = interactive();
        let inline = props.layout.get() == ItemLayout::Inline;
        let explicit_role = props.role.get();
        let selectable_role = allows_aria_selected(explicit_role);
        let is_link_item = href.get().is_some();

        let effective_role = move || {
            if let Some(role) = props.role.get() {
                role
            } else if delegate() {
                AccessibilityRole::Group
            } else if href.get().is_some() {
                AccessibilityRole::Link
            } else if props.click_handler.get().is_some() {
                AccessibilityRole::Button
            } else {
                AccessibilityRole::None
            }
        };

        let mut row = view()
            .flex_row()
            .items_center()
            .style_when(
                move || props.align.get() == ListItemAlign::Start,
                |s| s.items_start(),
            )
            .style_when(
                move || props.align.get() == ListItemAlign::FirstLine,
                |s| s.items_baseline(),
            )
            .gap(px(8.))
            .py(move || item_padding(props.density.get()).0)
            .px(move || item_padding(props.density.get()).1)
            .rounded(theme::radius_element())
            .text_color(theme::foreground)
            .bg(fill)
            .role(effective_role)
            .optional_label(move || {
                if !action && explicit_role.is_none() {
                    return None;
                }
                let plain = props.label.get().plain_text();
                if plain.is_empty() {
                    let measured = accessible_label.get();
                    (!measured.is_empty()).then_some(measured)
                } else {
                    Some(plain.into())
                }
            })
            .optional_accessibility_description(move || {
                if !action && explicit_role.is_none() {
                    return None;
                }
                let plain = props
                    .description
                    .get()
                    .map(|d| d.plain_text())
                    .unwrap_or_default();
                let base = if plain.is_empty() {
                    accessible_description.get()
                } else {
                    Some(plain.into())
                };
                if is_link_item && !delegate() {
                    interaction::disabled_accessibility_description(disabled(), None, base)
                } else {
                    base
                }
            })
            .accessibility_state(move || AccessibilityState {
                disabled: disabled() && !(is_link_item && !delegate()),
                selected: selected() && selectable_role,
                current: (selected() && !selectable_role).then_some(AccessibilityCurrent::True),
                ..AccessibilityState::default()
            })
            .style_when(disabled, |s| s.opacity(0.5))
            .when(action, |v| {
                if delegate() {
                    return v
                        .focusable(false)
                        .disabled(disabled)
                        .style_with(|s| {
                            theme::transition_colors(
                                s,
                                theme::MotionSpec::new(
                                    theme::DURATION_FAST_MIN,
                                    theme::EASE_STANDARD,
                                ),
                            )
                        })
                        .style_when(move || !disabled(), |s| s.cursor_pointer())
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
                        })
                        .on_press(move |_: &PressEvent| {});
                }
                let row_press = move |press: &PressEvent| {
                    if disabled() {
                        return;
                    }
                    let href = href.get_untracked();
                    let navigate = move || {
                        if let Some(url) = href
                            && check_url(&url).is_ok()
                        {
                            drop(open_url(url.to_string()));
                        }
                    };
                    if let Some(handler) = props.click_handler.get_untracked() {
                        let event = ButtonClickEvent::new(*press);
                        let handled = event.dispatch_to(&handler);
                        spawn(async move {
                            if let Err(error) = handled.await {
                                eprintln!("Item onClick: {error}");
                            }
                            if !event.action_prevented() {
                                navigate();
                            }
                        });
                    } else {
                        navigate();
                    }
                };
                let base = v
                    .on_focus(refresh_label)
                    .on_blur(move || space_held.set(false))
                    .__link_href(move || (!disabled()).then(|| href.get()).flatten())
                    .style_with(|s| {
                        theme::transition_colors(
                            s,
                            theme::MotionSpec::new(
                                theme::DURATION_FAST_MIN,
                                theme::EASE_STANDARD,
                            ),
                        )
                    })
                    .style_when(
                        move || !disabled() && space_held.get(),
                        move |s| s.bg(move || theme::button_pressed(fill())),
                    )
                    .style_when(move || !disabled(), |s| s.cursor_pointer())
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
                    })
                    .focus_visible(|s| {
                        s.outline(px(2.))
                            .outline_offset(px(-2.))
                            .outline_color(theme::focus)
                    });
                let with_disabled = if is_link_item {
                    interaction::apply_disabled_contract(base, disabled, DisabledTabStop::Focusable)
                } else {
                    base.focusable(true).disabled(disabled)
                };
                interaction::guarded_key_down(
                    interaction::guarded_press(with_disabled, disabled, row_press).on_key_up(
                        move |event: &KeyEvent| {
                            if event.key == " " {
                                space_held.set(false);
                            }
                        },
                    ),
                    disabled,
                    move |event: &KeyEvent| {
                        if event.key == " "
                            && !event.repeat
                            && !event.modifiers.ctrl
                            && !event.modifiers.alt
                            && !event.modifiers.cmd
                        {
                            space_held.set(true);
                        }
                    },
                )
            })
            .child(when(delegate, move || {
                view()
                    .size(px(0.))
                    .invisible()
                    .pointer_events(PointerEvents::None)
                    .accessibility_elements_hidden(true)
                    .test_id("astryx-item-delegate")
                    .child(dynamic(move || {
                        let target = target_ref.get().map_or(0, |node| node.0);
                        let disabled_flag = if disabled() { 1 } else { 0 };
                        view()
                            .size(px(0.))
                            .test_id(&format!(
                                "astryx-item-delegate-target:{target}:{disabled_flag}"
                            ))
                    }))
            }))
            .child(when(
                move || props.marker.get().as_ref().is_some_and(visible),
                move || {
                    NodeContent::place(props.marker, host, "marker", |slot| slot.flex_shrink_0())
                },
            ))
            .child(when(
                move || props.start_content.get().as_ref().is_some_and(visible),
                move || {
                    view()
                        .flex_row()
                        .items_center()
                        .flex_shrink_0()
                        .child(when(
                            move || props.align.get() == ListItemAlign::FirstLine,
                            || {
                                text("\u{200b}")
                                    .w(px(0.))
                                    .text_size(px(14.))
                                    .accessibility_elements_hidden(true)
                            },
                        ))
                        .child(NodeContent::place(
                            props.start_content,
                            host,
                            "start",
                            |slot| slot.flex_shrink_0(),
                        ))
                },
            ))
            .child(
                view()
                    .flex_1()
                    .min_w(px(0.))
                    .style_when(
                        move || inline,
                        |s| s.flex_row().items_center().gap(px(4.)),
                    )
                    .child(
                        view()
                            .element_ref(&label_ref)
                            .text_size(px(14.))
                            .line_height(LineHeight::Points(px(20.)))
                            .style_with(move |s| {
                                s.font_weight(if selected() {
                                    FontWeight::SEMIBOLD
                                } else {
                                    FontWeight::NORMAL
                                })
                            })
                            .style_when(move || inline, |s| s.flex_shrink_0())
                            .on_layout(move |_: &Bounds<Points>| refresh_label())
                            .child(dynamic(move || {
                                render_text_slot(
                                    props.label.get(),
                                    props.label_lines.get(),
                                    14.,
                                    20.,
                                    host,
                                    "label",
                                )
                            })),
                    )
                    .child(when(
                        move || props.description.get().as_ref().is_some_and(visible),
                        move || {
                            view()
                                .element_ref(&description_ref)
                                .text_size(px(12.))
                                .line_height(LineHeight::Points(px(20.)))
                                .style_with(move |s| {
                                    s.font_weight(if selected() && !is_choice_row() {
                                        FontWeight::SEMIBOLD
                                    } else {
                                        FontWeight::NORMAL
                                    })
                                })
                                .text_color(desc_color)
                                .style_when(move || inline, |s| s.flex_shrink(1_f32).min_w(px(0.)))
                                .on_layout(move |_: &Bounds<Points>| refresh_label())
                                .child(dynamic(move || {
                                    props.description.get().map(|desc| {
                                        render_text_slot(
                                            desc,
                                            props.description_lines.get(),
                                            12.,
                                            20.,
                                            host,
                                            "description",
                                        )
                                    })
                                }))
                        },
                    )),
            )
            .child(when(
                move || props.end_content.get().as_ref().is_some_and(visible),
                move || {
                    view()
                        .flex_row()
                        .items_center()
                        .flex_shrink_0()
                        .child(when(
                            move || props.align.get() == ListItemAlign::FirstLine,
                            || {
                                text("\u{200b}")
                                    .w(px(0.))
                                    .text_size(px(14.))
                                    .accessibility_elements_hidden(true)
                            },
                        ))
                        .child(NodeContent::place(
                            props.end_content,
                            host,
                            "end",
                            |slot| slot.flex_shrink_0(),
                        ))
                },
            ));

        if props.as_tag.get() == ItemAs::Li {
            row = row.web_element(WebElement::Li);
        }

        if has_swipe.get() {
            super::list_swipe::wrap_swipe(
                row,
                props.swipe,
                props.swipe_actions,
                props.swipe_behavior,
                props.item_key,
                disabled,
                move || href.get().is_some(),
                host,
            )
            .into_element()
        } else {
            row.into_element()
        }
    })
}

impl ItemElement {
    /// Convenience for a Rust argument-free click callback.
    pub fn on_click<M>(
        self,
        handler: impl nsh_core::element::IntoProp<Option<CallbackProp>, M>,
    ) -> Self {
        self.click_handler(handler.into_prop().map(|handler| {
            handler.map(|handler| {
                ButtonClickHandler::new(move |_| {
                    let pending = handler.call(());
                    spawn(async move {
                        if let Err(error) = pending.await {
                            eprintln!("Item onClick: {error}");
                        }
                    });
                })
            })
        }))
    }

    /// Receives the same cancellable press snapshot as the TSX onClick handler.
    pub fn on_click_event(self, handler: impl Fn(ButtonClickEvent) + 'static) -> Self {
        self.click_handler(ButtonClickHandler::new(handler))
    }
}
