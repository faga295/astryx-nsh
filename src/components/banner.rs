use super::{
    button::ButtonElevation,
    callback::CallbackProp,
    field::{local, tip},
    interaction::{self, FocusRingTone},
    node_content::NodeContent,
};
use crate::{IconSize, icon as named_icon, theme};
use nsh_core::element::{IntoProp, JsHost, JsIn, JsOwned, PropError, TsTypes};
use nsh_core::{AccessibilityState, LineHeight, prelude::*};

/// The visual severity of a Banner.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PropEnum)]
pub enum BannerStatus {
    /// An update or general information.
    #[default]
    Info,
    /// A condition that warrants attention.
    Warning,
    /// A problem the user can address.
    Error,
    /// Confirmation of a successful outcome.
    Success,
}

impl BannerStatus {
    fn background(self) -> AdaptiveColor {
        match self {
            Self::Info => theme::info_muted(),
            Self::Warning => theme::warning_muted(),
            Self::Error => theme::danger_muted(),
            Self::Success => theme::success_muted(),
        }
    }

    fn foreground(self) -> AdaptiveColor {
        match self {
            Self::Info => theme::on_info_muted(),
            Self::Warning => theme::on_warning_muted(),
            Self::Error => theme::on_danger_muted(),
            Self::Success => theme::on_success_muted(),
        }
    }

    fn icon_name(self) -> &'static str {
        match self {
            Self::Info => "info",
            Self::Warning => "warning",
            Self::Error => "error",
            Self::Success => "success",
        }
    }
}

/// The shape of the Banner frame.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PropEnum)]
pub enum BannerContainer {
    /// A standalone notice with rounded corners.
    #[default]
    Card,
    /// An edge-to-edge notice with square corners.
    Section,
}

/// Initial or controlled disclosure state, matching Astryx CollapsibleConfig.
#[derive(Debug, Clone, Default, PartialEq, JsObject)]
pub struct CollapsibleConfig {
    pub default_is_open: Option<bool>,
    pub is_open: Option<bool>,
    pub on_open_change: Option<CallbackProp<bool>>,
}

/// Whether details collapse, optionally with application-owned state.
#[derive(Debug, Clone, PartialEq)]
pub enum BannerCollapsible {
    Enabled(bool),
    Config(CollapsibleConfig),
}

impl Default for BannerCollapsible {
    fn default() -> Self {
        Self::Enabled(true)
    }
}

impl BannerCollapsible {
    fn enabled(&self) -> bool {
        !matches!(self, Self::Enabled(false))
    }
    fn config(&self) -> Option<&CollapsibleConfig> {
        match self {
            Self::Config(config) => Some(config),
            _ => None,
        }
    }
}

impl JsValue for BannerCollapsible {
    fn ts_type(types: &mut TsTypes) -> String {
        format!("boolean | {}", CollapsibleConfig::ts_type(types))
    }
    fn from_js(value: JsIn<'_>) -> Result<Self, PropError> {
        match value.as_bool() {
            Some(enabled) => Ok(Self::Enabled(enabled)),
            None => CollapsibleConfig::from_js(value).map(Self::Config),
        }
    }
    fn to_js<'a>(&self, host: &'a dyn JsHost) -> Result<JsOwned<'a>, PropError> {
        match self {
            Self::Enabled(value) => value.to_js(host),
            Self::Config(config) => config.to_js(host),
        }
    }
}

#[doc(hidden)]
pub struct CollapsibleBool;
impl IntoProp<BannerCollapsible, CollapsibleBool> for bool {
    fn into_prop(self) -> Reactive<BannerCollapsible> {
        Reactive::Static(BannerCollapsible::Enabled(self))
    }
}

#[doc(hidden)]
pub struct CollapsibleOptions;
impl IntoProp<BannerCollapsible, CollapsibleOptions> for CollapsibleConfig {
    fn into_prop(self) -> Reactive<BannerCollapsible> {
        Reactive::Static(BannerCollapsible::Config(self))
    }
}

/// Properties shared by Rust and TSX Banner instances.
#[derive(Debug, Clone, PartialEq, Props)]
pub struct BannerProps {
    /// Main message. Include the meaning of the status in the text.
    pub title: Prop<Option<NodeContent>>,
    /// Selects a color pair and a decorative icon.
    pub status: Prop<BannerStatus>,
    /// An optional second line under the title.
    pub description: Prop<Option<NodeContent>>,
    /// Replaces the decorative status glyph.
    pub icon: Prop<Option<NodeContent>>,
    /// Actions at the end of the header, before the built-in controls.
    pub end_content: Prop<Option<NodeContent>>,
    /// Card by default. Use section for a square, full-width strip.
    #[prop(default)]
    pub container: Prop<BannerContainer>,
    /// Shadow cast by the entire Banner. Defaults to none.
    #[prop(default)]
    pub elevation: Prop<ButtonElevation>,
    /// Adds a close button that hides this instance when activated.
    #[prop(default)]
    pub is_dismissable: Prop<bool>,
    /// Translated accessible name for the close button. Defaults to Dismiss plus the title.
    pub dismiss_label: Prop<Option<SharedString>>,
    /// Set false to keep children visible without a disclosure button. Defaults to true.
    #[prop(default)]
    pub collapsible: Prop<BannerCollapsible>,
    /// Starting disclosure state for an uncontrolled Banner. Defaults to closed.
    #[prop(default)]
    pub default_open: Prop<bool>,
    /// Controlled disclosure state. Handle onOpenChange to update it.
    pub open: Prop<Option<bool>>,
    /// Translated accessible name for opening the details.
    pub expand_label: Prop<Option<SharedString>>,
    /// Translated accessible name for closing the details.
    pub collapse_label: Prop<Option<SharedString>>,
    /// Marks the title and description as an alert for urgent messages (compatibility alias for `role="alert"`).
    #[prop(default)]
    pub urgent: Prop<bool>,
    /// Accessibility role applied to the inner message container (e.g. `"alert"` for urgent banners).
    pub role: Prop<Option<AccessibilityRole>>,
    /// Supplemental content below the header.
    pub children: Prop<Option<NodeContent>>,
}

/// Events emitted by a Banner.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum BannerEvent {
    /// The close button was activated. Use this to move focus to a surviving control.
    Dismiss,
    /// The disclosure button requested the next open state.
    #[args(event)]
    OpenChange(bool),
    /// A supplied disclosure callback threw an error.
    #[args(event)]
    CallbackError(SharedString),
}

/// A persistent status message with optional actions, disclosure and dismissal.
#[component]
pub fn Banner(props: BannerProps, cx: Scope<BannerEvent>) -> impl IntoElement {
    theme::enable_icon_foreground_inheritance();
    let dismissed = signal(false);
    let title_ref = element_ref();
    let title_text = signal(SharedString::default());
    let initial = props.collapsible.get_untracked();
    let local_open = signal(
        initial
            .config()
            .and_then(|config| config.default_is_open)
            .unwrap_or_else(|| props.default_open.get_untracked()),
    );
    let banner_ref = element_ref();
    let focus_origin = stored(super::search_handles::focused_opener());
    let has_description = move || props.description.get().is_some_and(is_renderable);
    let has_details = move || props.children.get().is_some_and(is_renderable);
    let has_end_content = move || props.end_content.get().is_some_and(is_renderable);
    let has_toggle = move || has_details() && props.collapsible.get().enabled();
    let controlled = move || {
        props
            .collapsible
            .get()
            .config()
            .and_then(|config| config.is_open)
            .or_else(|| props.open.get())
    };
    let expanded = move || controlled().unwrap_or_else(|| local_open.get());
    let show_details = move || has_details() && (!props.collapsible.get().enabled() || expanded());
    let foreground = move || props.status.get().foreground();
    let card = move || props.container.get() == BannerContainer::Card;
    let details = element_ref();
    let toggle = element_ref();
    let details_focused = stored(false);
    details.on_focus_in(move || {
        details_focused.replace(true);
    });
    details.on_focus_out(move || {
        details_focused.replace(false);
    });
    effect(move || {
        if !show_details() && details_focused.get() {
            toggle.focus_back(details);
        }
    });

    when(
        move || !dismissed.get(),
        move || {
            let message = view()
                .flex_1()
                .min_w(px(0.0))
                .role(move || {
                    props.role.get().unwrap_or_else(|| {
                        if props.urgent.get() {
                            AccessibilityRole::Alert
                        } else {
                            AccessibilityRole::None
                        }
                    })
                })
                .child(NodeContent::place(
                    props.title,
                    cx.__host(),
                    "title",
                    move |slot| {
                        slot.element_ref(&title_ref)
                            .text_size(px(14.0))
                            .line_height(LineHeight::Points(px(20.0)))
                            .font_weight(FontWeight::SEMIBOLD)
                            .on_layout(move |_: &Bounds<Points>| {
                                spawn(async move {
                                    title_text.set(title_ref.text_content().await.into());
                                });
                            })
                    },
                ))
                .child(NodeContent::place(
                    Prop::bind(move || {
                        props
                            .description
                            .get()
                            .filter(|content| is_renderable(content.clone()))
                    }),
                    cx.__host(),
                    "description",
                    |slot| {
                        slot.text_size(px(12.0))
                            .line_height(LineHeight::Points(px(20.0)))
                    },
                ));

            let icon = view()
                .size(px(20.0))
                .flex_shrink_0()
                .items_center()
                .justify_center()
                .accessibility_elements_hidden(true)
                .child(
                    when(
                        move || props.icon.get().is_some_and(is_renderable),
                        move || NodeContent::place(props.icon, cx.__host(), "icon", |icon| icon),
                    )
                    .otherwise(move || named_icon(move || props.status.get().icon_name())),
                );

            let has_actions = move || has_end_content() || has_toggle() || props.is_dismissable.get();
            let actions = when(
                has_actions,
                move || {
                    view()
                        .flex_row()
                        .flex_wrap()
                        .items_center()
                        .justify_end()
                        .ms(Length::Auto)
                        .my(px(-4.0))
                        .max_w(relative(1.0))
                        .gap(px(8.0))
                        .child(NodeContent::place(
                            Prop::bind(move || {
                                props
                                    .end_content
                                    .get()
                                    .filter(|content| is_renderable(content.clone()))
                            }),
                            cx.__host(),
                            "endContent",
                            |actions| {
                                actions
                                    .flex_row()
                                    .flex_wrap()
                                    .gap(px(8.0))
                                    .text_color(theme::foreground)
                            },
                        ))
                        .child(when(has_toggle, move || {
                            control()
                                .element_ref(&toggle)
                                .label(move || {
                                    let expanded = expanded();
                                    let label = if expanded {
                                        props.collapse_label
                                    } else {
                                        props.expand_label
                                    };
                                    label.get().unwrap_or_else(|| {
                                        default_details_label(&title_text.get(), expanded)
                                    })
                                })
                                .tooltip(tip(move || {
                                    if expanded() {
                                        props
                                            .collapse_label
                                            .get()
                                            .unwrap_or_else(|| local("Collapse", "收起").into())
                                    } else {
                                        props
                                            .expand_label
                                            .get()
                                            .unwrap_or_else(|| local("Expand", "展开").into())
                                    }
                                }))
                                .accessibility_state(move || AccessibilityState {
                                    expanded: Some(expanded()),
                                    ..AccessibilityState::default()
                                })
                                .accessibility_controls(move || show_details().then_some(details))
                                .text_color(foreground)
                                .child(
                                    view()
                                        .style_with(move |s| theme::chevron_rotation(s, expanded()))
                                        .child(named_icon("chevronDown").size(IconSize::Sm)),
                                )
                                .on_press({
                                    let activate_toggle = move || {
                                        let next = !expanded();
                                        if controlled().is_none() {
                                            local_open.set(next);
                                        }
                                        if let Some(callback) = props
                                            .collapsible
                                            .get_untracked()
                                            .config()
                                            .and_then(|config| config.on_open_change.clone())
                                        {
                                            spawn(async move {
                                                if let Err(error) = callback.call(next).await {
                                                    cx.emit(BannerEvent::CallbackError(
                                                        error.into(),
                                                    ));
                                                }
                                            });
                                        }
                                        cx.emit(BannerEvent::OpenChange(next));
                                    };
                                    activate_toggle
                                })
                                .on_key_down(move |event: &KeyEvent| {
                                    if !event.repeat
                                        && !event.default_prevented
                                        && matches!(event.key.as_ref(), "Enter" | " ")
                                    {
                                        let next = !expanded();
                                        if controlled().is_none() {
                                            local_open.set(next);
                                        }
                                        if let Some(callback) = props
                                            .collapsible
                                            .get_untracked()
                                            .config()
                                            .and_then(|config| config.on_open_change.clone())
                                        {
                                            spawn(async move {
                                                if let Err(error) = callback.call(next).await {
                                                    cx.emit(BannerEvent::CallbackError(
                                                        error.into(),
                                                    ));
                                                }
                                            });
                                        }
                                        cx.emit(BannerEvent::OpenChange(next));
                                    }
                                })
                        }))
                        .child(when(props.is_dismissable, move || {
                            let activate_dismiss = move || {
                                let origin = focus_origin.get();
                                if let Some(target) = origin.filter(|el| el.node().is_some()) {
                                    target.focus_back(banner_ref);
                                } else {
                                    banner_ref.focus_past(None, false);
                                }
                                cx.emit(BannerEvent::Dismiss);
                                after_answer(move || {
                                    dismissed.set(true);
                                });
                            };
                            control()
                                .label(move || {
                                    props.dismiss_label.get().unwrap_or_else(|| {
                                        let title = title_text.get();
                                        if locale().language() == "zh" {
                                            format!("关闭{title}").into()
                                        } else {
                                            format!("Dismiss {title}").into()
                                        }
                                    })
                                })
                                .tooltip(tip(move || {
                                    props.dismiss_label.get().unwrap_or_else(|| {
                                        let title = title_text.get();
                                        if locale().language() == "zh" {
                                            format!("关闭{title}").into()
                                        } else {
                                            format!("Dismiss {title}").into()
                                        }
                                    })
                                }))
                                .text_color(foreground)
                                .child(named_icon("close").size(IconSize::Sm))
                                .on_press(activate_dismiss)
                                .on_key_down(move |event: &KeyEvent| {
                                    if !event.repeat
                                        && !event.default_prevented
                                        && matches!(event.key.as_ref(), "Enter" | " ")
                                    {
                                        activate_dismiss();
                                    }
                                })
                        }))
                },
            );

            view()
                .element_ref(&banner_ref)
                .style_with(move |s| {
                    let elevation = props.elevation.get();
                    let radius = if card() && elevation != ButtonElevation::None {
                        theme::radius_container()
                    } else {
                        theme::radius_none()
                    };
                    elevation.style(s.rounded(radius))
                })
                .child(
                    view()
                        .flex_row()
                        .flex_wrap()
                        .style_with(move |s| {
                            let s = if !has_description() && has_actions() {
                                s.items_center()
                            } else {
                                s.items_start()
                            };
                            if card() {
                                s.rounded_t(theme::radius_container()).rounded_b(
                                    if show_details() {
                                        theme::radius_none()
                                    } else {
                                        theme::radius_container()
                                    },
                                )
                            } else {
                                s
                            }
                        })
                        .gap_x(px(8.0))
                        .gap_y(px(12.0))
                        .px(px(16.0))
                        .py(px(12.0))
                        .bg(move || props.status.get().background())
                        .text_color(foreground)
                        .child(
                            view()
                                .flex_row()
                                .flex_grow(1.0)
                                .min_w(px(0.0))
                                .gap(px(8.0))
                                .basis(move || px(if has_end_content() { 156.0 } else { 0.0 }))
                                .child(icon)
                                .child(message),
                        )
                        .child(actions),
                )
                .child(when(show_details, move || {
                    view()
                        .element_ref(&details)
                        .rounded_b(move || px(if card() { 12.0 } else { 0.0 }))
                        .border_x(px(1.0))
                        .border_b(px(1.0))
                        .border_color(theme::border)
                        .bg(theme::surface)
                        .text_color(theme::foreground)
                        .px(px(16.0))
                        .py(px(12.0))
                        .child(dynamic(move || {
                            props
                                .children
                                .get()
                                .map(|content| content.render(cx.__host(), "children"))
                        }))
                }))
        },
    )
}

fn is_renderable(content: NodeContent) -> bool {
    match content {
        NodeContent::Empty | NodeContent::Bool(_) => false,
        NodeContent::Text(value) => !value.is_empty(),
        _ => true,
    }
}

impl BannerElement {
    /// Append native supplemental content while preserving the ReactNode children prop.
    pub fn child(mut self, content: impl IntoElement) -> Self {
        let previous = self.0.__props_mut().children;
        let content = NodeContent::element(content);
        self.children(move || {
            Some(match previous.get() {
                Some(previous) => NodeContent::List(vec![previous, content.clone()]),
                None => content.clone(),
            })
        })
    }
}

fn control() -> View {
    view()
        .role(AccessibilityRole::Button)
        .focusable(true)
        .size(px(28.0))
        .flex_shrink_0()
        .items_center()
        .justify_center()
        .rounded(theme::radius_element)
        .cursor_pointer()
        .hover(|s| s.bg(theme::neutral))
        .focus_visible(|s| interaction::focus_ring_style(s, FocusRingTone::Accent))
}

fn default_details_label(title: &str, expanded: bool) -> SharedString {
    match (locale().language(), expanded) {
        ("zh", false) => format!("展开{title}的详情"),
        ("zh", true) => format!("收起{title}的详情"),
        (_, false) => format!("Show details for {title}"),
        (_, true) => format!("Hide details for {title}"),
    }
    .into()
}
