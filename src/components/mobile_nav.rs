//! Full-height slide-out navigation drawer and responsive toggle button for mobile viewports.
use super::{
    app_shell::use_app_shell_mobile,
    button::ButtonExpandedContext,
    field::local,
    node_content::NodeContent,
};
use crate::{ButtonClickEvent, ButtonClickHandler, ButtonVariant, HeadingLevel, button, heading, icon, theme};
use nsh_core::{element::layout_rtl, prelude::*};

/// Edge from which MobileNav opens.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PropEnum)]
pub enum MobileNavSide {
    Start,
    End,
    #[default]
    Auto,
}

/// Props for MobileNav.
#[derive(Clone, Debug, PartialEq, Props)]
pub struct MobileNavProps {
    /// Navigation content rendered inside the scrollable drawer body.
    pub children: Prop<NodeContent>,
    /// Controlled open state; falls back to AppShell mobile context when omitted.
    pub is_open: Prop<Option<bool>>,
    /// Optional header rendered alongside the close button (strings render as level-2 Heading).
    pub header: Prop<Option<NodeContent>>,
    /// Drawer width in points, clamped to 85% of viewport width. Defaults to 320.
    #[prop(default = 320.0)]
    pub width: Prop<f32>,
    /// Edge from which the drawer enters (`start`, `end`, or `auto`). Defaults to `auto`.
    #[prop(default)]
    pub side: Prop<MobileNavSide>,
    /// Accessible name for the drawer and its navigation landmark.
    pub label: Prop<Option<SharedString>>,
}

/// Events emitted by MobileNav.
#[derive(Clone, Debug, PartialEq, Event)]
pub enum MobileNavEvent {
    /// Emitted when the drawer requests to close (close button, backdrop press, or Escape).
    #[args(event)]
    OpenChange(bool),
}

/// Full-height modal navigation drawer for narrow viewports.
#[component]
pub fn MobileNav(props: MobileNavProps, cx: Scope<MobileNavEvent>) -> impl IntoElement {
    let host = cx.__host();
    let shell = use_app_shell_mobile();
    let is_open = move || {
        props
            .is_open
            .get()
            .unwrap_or_else(|| shell.is_mobile_nav_open.get())
    };
    let close = move || {
        shell.close_mobile_nav();
        cx.emit(MobileNavEvent::OpenChange(false));
    };

    let nav_label = move || -> SharedString {
        if let Some(explicit) = props.label.get().filter(|s| !s.trim().is_empty()) {
            return explicit;
        }
        if let Some(NodeContent::Text(title)) = props.header.get()
            && !title.trim().is_empty()
        {
            return title;
        }
        local("Navigation", "导航").into()
    };

    let is_left = move || {
        let start = !matches!(props.side.get(), MobileNavSide::End);
        start != layout_rtl()
    };

    let drawer_width = move || {
        let requested = props.width.get().max(0.0);
        let vw = window().width.0;
        if vw > 0.0 {
            px(requested.min(vw * 0.85))
        } else {
            px(requested)
        }
    };

    let nav_id = shell.mobile_nav_id.get();

    when(is_open, move || {
        let nav_id = nav_id.clone();
        nsh_base::dialog()
            .animation(ModalAnimation::None)
            .label(nav_label)
            .role(AccessibilityRole::Dialog)
            .close_on_escape(false)
            .close_on_backdrop_press(false)
            .close_on_swipe(false)
            .on_cancel(close)
            .flex_1()
            .child(
                view()
                    .absolute()
                    .inset_0()
                    .bg(AdaptiveColor::rgb(0, 0).opacity(0.45))
                    .on_press(close)
                    .focusable(false),
            )
            .child(super::table::layer_content(move || {
                view()
                    .when(!nav_id.is_empty(), |v| v.native_id(&nav_id))
                    .absolute()
                    .top(px(0.0))
                    .bottom(px(0.0))
                    .style_with(move |s| {
                        if is_left() {
                            s.left(px(0.0)).border_r(px(1.0))
                        } else {
                            s.right(px(0.0)).border_l(px(1.0))
                        }
                    })
                    .w(drawer_width)
                    .border_color(theme::border)
                    .bg(theme::surface)
                    .text_color(theme::foreground)
                    .on_press(|| {})
                    .focusable(false)
                    .child(
                        view()
                            .flex_row()
                            .items_center()
                            .min_h(px(48.0))
                            .px(px(8.0))
                            .flex_shrink_0()
                            .border_b(px(1.0))
                            .border_color(theme::border)
                            .style_with(move |s| {
                                if props.header.get().is_some() {
                                    s.justify_between()
                                } else {
                                    s.justify_end()
                                }
                            })
                            .child(dynamic(move || {
                                props.header.get().map(|header| match header {
                                    NodeContent::Text(title) => {
                                        heading(HeadingLevel::from(2), NodeContent::Text(title))
                                            .into_element()
                                    }
                                    other => other.render(host, "header"),
                                })
                            }))
                            .child(
                                button(move || local("Close navigation", "关闭导航"))
                                    .variant(ButtonVariant::Ghost)
                                    .is_icon_only(true)
                                    .icon(Some(NodeContent::new(|| icon("close"))))
                                    .on_click(close),
                            ),
                    )
                    .child(
                        scroll()
                            .flex_1()
                            .min_h(px(0.0))
                            .role(AccessibilityRole::Navigation)
                            .label(nav_label.clone())
                            .child(view().p(px(8.0)).child(dynamic(move || {
                                props.children.get().render(host, "children")
                            }))),
                    )
            }))
    })
}

/// Props for MobileNavToggle.
#[derive(Clone, Debug, PartialEq, Props)]
pub struct MobileNavToggleProps {
    /// Custom icon content replacing the default menu icon.
    pub children: Prop<Option<NodeContent>>,
    /// Accessible label for the toggle button. Defaults to "Open navigation".
    pub label: Prop<Option<SharedString>>,
    /// Optional additional click handler run after toggling the mobile drawer.
    pub on_click: Prop<Option<ButtonClickHandler>>,
}

/// Responsive button that opens/closes the AppShell mobile navigation drawer.
#[component]
pub fn MobileNavToggle(props: MobileNavToggleProps, cx: Scope<NoEvent>) -> impl IntoElement {
    let host = cx.__host();
    let shell = use_app_shell_mobile();
    let toggle_label = move || -> SharedString {
        props
            .label
            .get()
            .filter(|s| !s.trim().is_empty())
            .unwrap_or_else(|| local("Open navigation", "打开导航").into())
    };

    when(
        move || shell.is_mobile.get() && shell.is_mobile_nav_enabled.get(),
        move || {
            provide_context(ButtonExpandedContext(shell.is_mobile_nav_open));
            button(toggle_label)
                .variant(ButtonVariant::Ghost)
                .is_icon_only(true)
                .icon(move || {
                    Some(match props.children.get() {
                        Some(custom) => NodeContent::new(move || custom.render(host, "children")),
                        None => NodeContent::new(|| icon("menu")),
                    })
                })
                .on_click_event(move |event: ButtonClickEvent| {
                    shell.toggle_mobile_nav();
                    if let Some(handler) = props.on_click.get_untracked() {
                        let fut = event.dispatch_to(&handler);
                        spawn(async move {
                            let _ = fut.await;
                        });
                    }
                })
        },
    )
}
