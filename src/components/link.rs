use crate::{
    ButtonClickEvent, ButtonClickHandler, ContentRenderer, IconSize, NodeContent, TextColor,
    TextDisplay, TextSize, TextType, TextWeight, ThemedTextColor, theme,
};
use nsh_core::{
    element::{JsHost, JsIn, JsOwned, PropError, TsTypes, locale, open_url},
    open_url::check_url,
    prelude::*,
};

/// Built-in typography or a size and leading supplied by the native theme.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum LinkTextType {
    Builtin(TextType),
    Custom(SharedString),
}
impl Default for LinkTextType {
    fn default() -> Self {
        Self::Builtin(TextType::Body)
    }
}
impl JsValue for LinkTextType {
    fn ts_type(types: &mut TsTypes) -> String {
        types.declare("CustomTextTypes", |_| {
            "export interface CustomTextTypes {}".into()
        });
        format!(
            "{} | (keyof CustomTextTypes & string)",
            TextType::ts_type(types)
        )
    }
    fn from_js(value: JsIn<'_>) -> Result<Self, PropError> {
        TextType::from_js(value)
            .map(Self::Builtin)
            .or_else(|_| SharedString::from_js(value).map(Self::Custom))
    }
    fn to_js<'a>(&self, host: &'a dyn JsHost) -> Result<JsOwned<'a>, PropError> {
        match self {
            Self::Builtin(value) => value.to_js(host),
            Self::Custom(key) => key.to_js(host),
        }
    }
}

/// A download hint supplied to custom routers. The native URL opener takes only a URL.
#[derive(Clone, Debug, PartialEq)]
pub enum LinkDownload {
    Enabled(bool),
    Filename(SharedString),
}

impl JsValue for LinkDownload {
    fn ts_type(_: &mut TsTypes) -> String {
        "string | boolean".into()
    }
    fn from_js(value: JsIn<'_>) -> Result<Self, PropError> {
        if let Some(enabled) = value.as_bool() {
            return Ok(Self::Enabled(enabled));
        }
        SharedString::from_js(value).map(Self::Filename)
    }
    fn to_js<'a>(&self, host: &'a dyn JsHost) -> Result<JsOwned<'a>, PropError> {
        match self {
            Self::Enabled(b) => b.to_js(host),
            Self::Filename(s) => s.to_js(host),
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, PropEnum)]
pub enum LinkReferrerPolicy {
    #[prop(rename = "")]
    Default,
    #[prop(rename = "no-referrer")]
    NoReferrer,
    #[prop(rename = "no-referrer-when-downgrade")]
    NoReferrerWhenDowngrade,
    Origin,
    #[prop(rename = "origin-when-cross-origin")]
    OriginWhenCrossOrigin,
    #[prop(rename = "same-origin")]
    SameOrigin,
    #[prop(rename = "strict-origin")]
    StrictOrigin,
    #[prop(rename = "strict-origin-when-cross-origin")]
    StrictOriginWhenCrossOrigin,
    #[prop(rename = "unsafe-url")]
    UnsafeUrl,
}

/// A router forwards its activation to the control that owns its click lifecycle.
#[derive(Clone, Debug)]
pub enum LinkClick {
    Caller(ButtonClickHandler),
    #[doc(hidden)]
    Button {
        sender: tokio::sync::mpsc::UnboundedSender<RoutedButtonClick>,
        handler: Option<ButtonClickHandler>,
    },
}

#[derive(Debug)]
#[doc(hidden)]
pub struct RoutedButtonClick {
    pub(crate) event: ButtonClickEvent,
    pub(crate) handled: Option<Result<(), String>>,
}

impl PartialEq for LinkClick {
    fn eq(&self, other: &Self) -> bool {
        match (self, other) {
            (Self::Caller(a), Self::Caller(b)) => a == b,
            (
                Self::Button {
                    sender: a,
                    handler: ah,
                },
                Self::Button {
                    sender: b,
                    handler: bh,
                },
            ) => a.same_channel(b) && ah == bh,
            _ => false,
        }
    }
}
impl LinkClick {
    pub fn call(&self, event: ButtonClickEvent) {
        match self {
            Self::Caller(f) => {
                let reply = f.call(event);
                spawn(async move {
                    let _ = reply.await;
                });
            }
            Self::Button { sender, .. } => {
                let _ = sender.send(RoutedButtonClick {
                    event,
                    handled: None,
                });
            }
        }
    }

    fn activate(&self, event: Option<ButtonClickEvent>) {
        let event = event.unwrap_or_else(|| ButtonClickEvent::new(PressEvent::default()));
        if let Self::Button { sender, handler } = self {
            if sender.is_closed() {
                return;
            }
            let handled = handler
                .as_ref()
                .and_then(|f| f.call_script_now(event.clone()));
            if handled.is_some() {
                event.seal_action();
            }
            let _ = sender.send(RoutedButtonClick { event, handled });
        } else {
            self.call(event);
        }
    }
}

impl JsValue for LinkClick {
    fn ts_type(types: &mut TsTypes) -> String {
        ButtonClickHandler::ts_type(types)
    }
    fn from_js(value: JsIn<'_>) -> Result<Self, PropError> {
        ButtonClickHandler::from_js(value).map(Self::Caller)
    }
    fn to_js<'a>(&self, host: &'a dyn JsHost) -> Result<JsOwned<'a>, PropError> {
        if let Self::Caller(f) = self {
            return f.to_js(host);
        }
        let click = self.clone();
        super::callback::export_unary_function(host, move |event: Option<ButtonClickEvent>| {
            click.activate(event);
        })
    }
}

/// The destination and content given to a router's replacement component.
#[derive(Clone, Debug, PartialEq, JsObject)]
pub struct LinkRenderProps {
    pub href: Option<crate::LinkDestination>,
    pub to: Option<crate::LinkDestination>,
    pub children: NodeContent,
    pub label: Option<SharedString>,
    pub target: Option<SharedString>,
    pub rel: Option<SharedString>,
    pub download: Option<LinkDownload>,
    pub referrer_policy: Option<LinkReferrerPolicy>,
    pub on_click: Option<LinkClick>,
    pub is_loading: bool,
    pub is_disabled: bool,
    pub is_external_link: bool,
    pub new_tab_label: Option<SharedString>,
    pub has_underline: bool,
    pub is_standalone: bool,
    pub tooltip: Option<SharedString>,
    #[prop(rename = "type")]
    pub text_type: LinkTextType,
    pub display: TextDisplay,
    pub max_lines: u32,
    pub color: Option<ThemedTextColor>,
    pub size: Option<TextSize>,
    pub weight: Option<TextWeight>,
}

#[derive(Clone, Debug, PartialEq, Default)]
pub enum LinkComponentType {
    #[default]
    Anchor,
    Custom(ContentRenderer<LinkRenderProps>),
}

impl JsValue for LinkComponentType {
    fn ts_type(types: &mut TsTypes) -> String {
        types.declare("LinkComponentType", |types| {
            format!(
                "export type LinkComponentType = 'a' | {};",
                ContentRenderer::<LinkRenderProps>::ts_type(types)
            )
        })
    }
    fn from_js(value: JsIn<'_>) -> Result<Self, PropError> {
        if value.as_string().as_deref() == Some("a") {
            return Ok(Self::Anchor);
        }
        ContentRenderer::from_js(value).map(Self::Custom)
    }
    fn to_js<'a>(&self, host: &'a dyn JsHost) -> Result<JsOwned<'a>, PropError> {
        match self {
            Self::Anchor => "a".to_owned().to_js(host),
            Self::Custom(renderer) => renderer.to_js(host),
        }
    }
}

#[derive(Clone, Debug, PartialEq, Props)]
pub struct LinkProviderProps {
    /// Default renderer for links in this subtree.
    pub component: Prop<LinkComponentType>,
    /// Content rendered under this router.
    pub children: Prop<Children>,
}
#[derive(Clone, Copy)]
pub(crate) struct LinkRenderHost(pub(crate) nsh_core::NodeId);

pub(crate) fn provide_link_render_host(host: nsh_core::NodeId) {
    if use_context::<LinkRenderHost>().is_none() {
        provide_context(LinkRenderHost(host));
    }
}

/// Supply a default navigation renderer to descendants.
#[component]
pub fn LinkProvider(props: LinkProviderProps, cx: Scope<NoEvent>) -> impl IntoElement {
    provide_context(props.component);
    provide_link_render_host(cx.__host());
    Children::from(props.children)
}
/// Select an explicit renderer, the nearest provider, or the native anchor.
pub fn use_link_component(component: Option<LinkComponentType>) -> LinkComponentType {
    component
        .or_else(|| use_context::<Prop<LinkComponentType>>().map(|prop| prop.get()))
        .unwrap_or_default()
}

#[derive(Clone, Debug, PartialEq, Props)]
pub struct LinkProps {
    /// Override the nearest LinkProvider. Use a to select the native anchor.
    #[prop(rename = "as")]
    pub link_as: Prop<Option<LinkComponentType>>,
    /// Accessible name override. By default, the visible content names the control.
    pub label: Prop<Option<SharedString>>,
    /// Destination for navigation. Omit to render an action.
    pub href: Prop<Option<crate::LinkDestination>>,
    /// An explicit route for a custom renderer; defaults to href.
    pub to: Prop<Option<crate::LinkDestination>>,
    /// Underline the label at rest.
    #[prop(default)]
    pub has_underline: Prop<bool>,
    /// Suppress activation and navigation.
    #[prop(default)]
    pub is_disabled: Prop<bool>,
    /// Request an external destination and show its icon and screen-reader suffix.
    #[prop(default)]
    pub is_external_link: Prop<bool>,
    /// Screen-reader suffix for an external link.
    pub new_tab_label: Prop<Option<SharedString>>,
    /// Browsing-context hint forwarded to custom routers.
    pub target: Prop<Option<SharedString>>,
    /// Relationship tokens forwarded to custom routers.
    pub rel: Prop<Option<SharedString>>,
    /// Download hint forwarded to custom routers.
    pub download: Prop<Option<LinkDownload>>,
    /// Referrer policy forwarded to custom routers.
    pub referrer_policy: Prop<Option<LinkReferrerPolicy>>,
    /// Called before opening a URL. Synchronous preventDefault cancels the system opener.
    #[prop(rename = "onClick")]
    pub click_handler: Prop<Option<ButtonClickHandler>>,
    /// Hint shown on pointer hover or keyboard focus.
    pub tooltip: Prop<Option<SharedString>>,
    /// Use the body text metrics on the containing control.
    #[prop(default)]
    pub is_standalone: Prop<bool>,
    /// Semantic Text typography. Defaults to body.
    #[prop(default, rename = "type")]
    pub text_type: Prop<LinkTextType>,
    /// Explicit Text size.
    pub size: Prop<Option<TextSize>>,
    /// Explicit Text weight.
    pub weight: Prop<Option<TextWeight>>,
    /// Foreground color. Defaults to accent.
    pub color: Prop<Option<ThemedTextColor>>,
    /// Text layout. Defaults to inline.
    #[prop(default)]
    pub display: Prop<TextDisplay>,
    /// Maximum visible label lines. Zero permits all lines.
    #[prop(default)]
    pub max_lines: Prop<u32>,
    /// Visible label, including text or native elements.
    pub children: Prop<NodeContent>,
}

/// A text link, or an inline action when href is omitted.
#[component]
pub fn Link(props: LinkProps, cx: Scope<NoEvent>) -> impl IntoElement {
    render_link(props, cx, false)
}

/// Anchor projection used by useLinkComponent, including destination-less anchors.
#[component]
pub(crate) fn NativeRouterLink(props: LinkProps, cx: Scope<NoEvent>) -> impl IntoElement {
    render_link(props, cx, true)
}

/// In-page navigation controls that follow a destination on unmodified Space.
#[derive(Clone, Copy)]
pub(super) struct FollowLinkOnSpace;

fn render_link(props: LinkProps, cx: Scope<NoEvent>, anchor_only: bool) -> impl IntoElement {
    super::typeahead_menu::warn_if_outside_custom_listbox();
    let breadcrumb = use_context::<super::breadcrumbs::BreadcrumbCurrent>();
    let follow_on_space = use_context::<FollowLinkOnSpace>().is_some();
    let provider = use_context::<Prop<LinkComponentType>>();
    let safe = computed(move || {
        props.href.get().is_none_or(|dest| dest.safe())
            && props.to.get().is_none_or(|dest| dest.safe())
    });
    let href = computed(move || match props.href.get() {
        Some(crate::LinkDestination::Path(path)) if safe.get() => Some(path),
        _ => None,
    });
    let router = computed(move || {
        if props.is_disabled.get()
            || !safe.get()
            || (!anchor_only && props.href.get().is_none() && props.to.get().is_none())
        {
            return None;
        }
        match props
            .link_as
            .get()
            .or_else(|| provider.map(|p| p.get()))
            .unwrap_or_default()
        {
            LinkComponentType::Custom(renderer) => Some(renderer),
            LinkComponentType::Anchor => None,
        }
    });
    let outer_icon = theme::icon_foreground_inheritance();
    theme::provide_icon_foreground_inheritance(computed(move || {
        outer_icon.is_some_and(|flag| flag.get())
            || (router.get().is_none()
                && props
                    .color
                    .get()
                    .unwrap_or(ThemedTextColor::Builtin(TextColor::Accent))
                    .resolve()
                    .is_some())
    }));
    let default_view = move || {
        let handle = element_ref();
        let popover = use_context::<Option<super::popover::PopoverButtonContext>>()
            .flatten()
            .filter(|context| (context.claim)(cx.__host(), handle));
        let popover = stored(popover);
        provide_context(None::<super::popover::PopoverButtonContext>);
        let anchor = move || {
            (anchor_only || props.href.get().is_some())
                && !(props.is_disabled.get()
                    && (props.click_handler.get().is_some() || popover.get().is_some()))
        };
        let external = move || anchor() && props.is_external_link.get();
        let external_notice = move || {
            props
                .new_tab_label
                .get()
                .unwrap_or_else(|| match locale().language() {
                    "zh" => "（在新标签页中打开）".into(),
                    _ => "(opens in new tab)".into(),
                })
        };
        let name = move || {
            let explicit = props.label.get().filter(|s| !s.is_empty());
            if explicit.is_some() {
                return explicit;
            }
            let mut name = props.children.get().plain_text();
            if external() && !name.is_empty() {
                name.push(' ');
                name.push_str(&external_notice());
            }
            (!name.is_empty()).then(|| name.into())
        };
        let focused = signal(false);
        effect(move || {
            if focused.get() && anchor() {
                for &key in if follow_on_space {
                    &["shift+space"][..]
                } else {
                    &["space", "shift+space"][..]
                } {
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
        let color = move || props.color.get().unwrap_or(ThemedTextColor::Builtin(TextColor::Accent));
        let active = move || !props.is_disabled.get() && (!anchor() || href.get().is_some());
        let interactive = move || {
            props.is_disabled.get()
                || props.click_handler.get().is_some()
                || popover.get().is_some()
                || !anchor()
                || href.get().is_some()
        };
        let tooltip_text = move || props.tooltip.get().filter(|s| !s.is_empty());
        let show_tip = signal(false);
        let link_view = view()
            .flex_row()
            .items_center()
            .max_w(relative(1.))
            .min_w(px(0.))
            .gap(px(2.))
            .role(move || {
                if !anchor() {
                    AccessibilityRole::Button
                } else if href.get().is_some() || props.is_disabled.get() {
                    AccessibilityRole::Link
                } else {
                    AccessibilityRole::None
                }
            })
            .element_ref(&handle)
            .when_some(breadcrumb, |view, current| {
                view.accessibility_state(move || AccessibilityState {
                    current: current.0.get(),
                    ..Default::default()
                })
            })
            .when_some(popover.get(), |view, context| {
                let disclosure = context.disclosure;
                view.accessibility_controls(move || {
                    disclosure.available.get().then_some(disclosure.target)
                })
                .accessibility_state(move || AccessibilityState {
                    expanded: Some(context.open.get() && disclosure.available.get()),
                    has_popup: disclosure.available.get(),
                    busy: disclosure.busy.get(),
                    ..Default::default()
                })
            })
            .optional_label(name)
            .optional_hint(move || {
                let hint = tooltip_text();
                if external() && name().is_none() {
                    let notice = external_notice();
                    Some(
                        hint.map_or_else(
                            || notice.clone(),
                            |hint| format!("{hint} {notice}").into(),
                        ),
                    )
                } else {
                    hint
                }
            })
            .optional_accessibility_description(move || {
                super::interaction::disabled_accessibility_description(
                    props.is_disabled.get(),
                    None,
                    None,
                )
            })
            .focusable(move || {
                props.is_disabled.get() || !anchor() || href.get().is_some()
            })
            .__link_href(move || active().then(|| href.get()).flatten())
            .style_with(|s| theme::transition_colors(s, theme::MotionSpec::FAST))
            .on_focus(move || focused.set(true))
            .on_blur(move || focused.set(false))
            .style_when(active, |s| s.cursor_pointer())
            .style_when(move || props.has_underline.get(), |s| s.underline())
            .style_when(
                move || props.is_standalone.get(),
                |s| {
                    s.text_size(px(14.))
                        .line_height(nsh_core::LineHeight::Points(px(20.)))
                },
            )
            .style_with(move |s| match color().resolve() {
                Some(c) => s.text_color(c),
                None => s,
            })
            .hover(|s| {
                s.style_when(active, |s| s.underline())
                    .style_with(move |s| match color().resolve().filter(|_| active()) {
                        Some(c) => {
                            s.text_color(theme::button_overlay(c, "astryx-link-hover-tint", 0.15))
                        }
                        None => s,
                    })
            })
            .active(|s| {
                s.style_when(active, |s| {
                    s.bg(theme::button_pressed(AdaptiveColor::TRANSPARENT))
                })
            })
            .style_when(props.is_disabled, |s| s.opacity(0.5))
            .focus_visible(|s| {
                s.outline(px(2.))
                    .outline_offset(px(2.))
                    .outline_color(theme::focus)
            })
            .tooltip(
                nsh_base::tooltip()
                    .open(move || Some(show_tip.get() && tooltip_text().is_some()))
                    .on_open_change(move |event: &nsh_base::TooltipEvent| {
                        if let nsh_base::TooltipEvent::OpenChange(open, _) = event {
                            show_tip.set(*open);
                        }
                    })
                    .bg(theme::inverse_surface)
                    .text_color(theme::surface)
                    .rounded(px(8.))
                    .px(px(8.))
                    .py(px(4.))
                    .child(
                        text(move || tooltip_text().unwrap_or_default())
                            .text_size(px(12.))
                            .line_height(nsh_core::LineHeight::Points(px(20.))),
                    ),
            )
            .child(
                crate::text("")
                    .children(move || {
                        let children = props.children.get();
                        match children {
                            NodeContent::Text(_)
                            | NodeContent::Number(_)
                            | NodeContent::Empty
                            | NodeContent::Bool(_) => children,
                            _ => NodeContent::new(move || {
                                children.render(cx.__host(), "linkContent")
                            }),
                        }
                    })
                    .color(TextColor::Inherit)
                    .text_type(move || match props.text_type.get() {
                        LinkTextType::Builtin(role) => role,
                        LinkTextType::Custom(_) => TextType::Body,
                    })
                    .style_with(move |mut style| {
                        if let LinkTextType::Custom(role) = props.text_type.get() {
                            let tokens = nsh_core::element::tokens();
                            if props.size.get().is_none()
                                && let Some(size) = tokens.number(&format!("text-{role}-size"))
                            {
                                style = style.text_size(px(size));
                            }
                            if let Some(leading) = tokens.number(&format!("text-{role}-leading")) {
                                style = style.line_height(nsh_core::LineHeight::Multiple(leading));
                            }
                        }
                        style
                    })
                    .display(props.display)
                    .size(props.size)
                    .weight(props.weight)
                    .max_lines(props.max_lines),
            )
            .child(when(external, || {
                crate::icon("externalLink")
                    .size(IconSize::Xsm)
                    .color(crate::IconColor::Inherit)
            }))
            .child(dynamic(move || {
                let target = if props.is_external_link.get() {
                    Some("_blank".to_owned())
                } else {
                    props.target.get().map(|s| s.to_string())
                };
                let rel = anchor_rel(
                    target.as_deref(),
                    props.rel.get(),
                );
                view()
                    .size(px(0.))
                    .invisible()
                    .pointer_events(PointerEvents::None)
                    .accessibility_elements_hidden(true)
                    .child(
                        view()
                            .size(px(0.))
                            .test_id(&format!(
                                "astryx-link-target:{}",
                                target.unwrap_or_default()
                            )),
                    )
                    .child(
                        view()
                            .size(px(0.))
                            .test_id(&format!(
                                "astryx-link-rel:{}",
                                rel.map(|s| s.to_string()).unwrap_or_default()
                            )),
                    )
                    .child(
                        view()
                            .size(px(0.))
                            .test_id(&format!(
                                "astryx-link-disabled:{}",
                                props.is_disabled.get()
                            )),
                    )
            }));
        if interactive() {
            let link_view = link_view.on_press(move |p: &PressEvent| {
                if props.is_disabled.get_untracked() {
                    return;
                }
                let event = ButtonClickEvent::new(*p);
                let handler = props
                    .click_handler
                    .get_untracked()
                    .map(|handler| event.dispatch_to(&handler));
                let destination = href.get_untracked();
                spawn(async move {
                    if let Some(handler) = handler
                        && handler.await.is_err()
                    {
                        return;
                    }
                    if event.action_prevented() {
                        return;
                    }
                    if let Some(activate) = popover.get().and_then(|context| context.activate) {
                        activate();
                    }
                    if let Some(url) = destination
                        && check_url(&url).is_ok()
                    {
                        drop(open_url(url.to_string()));
                    }
                });
            });
            super::interaction::apply_disabled_contract(
                link_view,
                move || props.is_disabled.get(),
                super::interaction::DisabledTabStop::Focusable,
            )
        } else {
            link_view
        }
    };
    dynamic(move || {
        let Some(renderer) = router.get() else {
            return default_view().into_element();
        };
        let href = props.href.get();
        let target = if props.is_external_link.get() {
            Some("_blank".into())
        } else {
            props.target.get()
        };
        let rel = anchor_rel(target.as_deref(), props.rel.get());
        let render_host = use_context::<LinkRenderHost>().map_or(cx.__host(), |h| h.0);
        let render_key = if render_host == cx.__host() {
            "link".into()
        } else {
            format!("link:{:?}", cx.__host())
        };
        renderer.render(
            render_host,
            render_key,
            LinkRenderProps {
                to: props.to.get().or_else(|| href.clone()),
                href,
                target,
                rel,
                download: props.download.get(),
                referrer_policy: props.referrer_policy.get(),
                label: props.label.get(),
                children: props.children.get(),
                on_click: props.click_handler.get().map(LinkClick::Caller),
                is_disabled: false,
                is_loading: false,
                is_external_link: props.is_external_link.get(),
                has_underline: props.has_underline.get(),
                new_tab_label: props.new_tab_label.get(),
                is_standalone: props.is_standalone.get(),
                tooltip: props.tooltip.get(),
                text_type: props.text_type.get(),
                display: props.display.get(),
                max_lines: props.max_lines.get(),
                color: props.color.get(),
                size: props.size.get(),
                weight: props.weight.get(),
            },
        )
    })
}

impl LinkElement {
    pub fn on_click(self, handler: impl Fn(ButtonClickEvent) + 'static) -> Self {
        self.click_handler(ButtonClickHandler::new(handler))
    }
}

pub(super) fn anchor_rel(target: Option<&str>, rel: Option<SharedString>) -> Option<SharedString> {
    if target != Some("_blank") {
        return rel;
    }
    let mut tokens: Vec<_> = rel.as_deref().unwrap_or("").split_whitespace().collect();
    for token in ["noopener", "noreferrer"] {
        if !tokens.contains(&token) {
            tokens.push(token);
        }
    }
    Some(tokens.join(" ").into())
}
