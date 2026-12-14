use crate::{
    CallbackProp, CodeBlockLength, DialogHeaderEdgeCompensation, DialogPurpose, NodeContent,
    SpacingStep, theme,
};
use nsh_core::{element::layout_rtl, prelude::*};

#[derive(Clone, Copy, Debug, Default, PartialEq, PropEnum)]
pub enum DrawerSide {
    Start,
    #[default]
    End,
}
#[derive(Clone, Copy, Debug, PartialEq, JsObject)]
pub struct DrawerExperimental {
    pub is_full_width_on_mobile: Option<bool>,
}

#[derive(Clone, Debug, PartialEq, Props)]
pub struct DrawerProps {
    pub is_open: Prop<bool>,
    pub label: Prop<SharedString>,
    pub children: Prop<Children>,
    #[prop(default)]
    pub side: Prop<DrawerSide>,
    pub width: Prop<Option<CodeBlockLength>>,
    pub experimental: Prop<Option<DrawerExperimental>>,
    #[prop(default = true)]
    pub has_scrim: Prop<bool>,
    #[prop(default)]
    pub purpose: Prop<DialogPurpose>,
    pub padding: Prop<Option<SpacingStep>>,
}
#[derive(Clone, Debug, PartialEq, Event)]
pub enum DrawerEvent {
    #[args(event)]
    OpenChange(bool),
}

/// A controlled side panel, modal with a scrim or non-modal above the page.
#[component]
pub fn Drawer(props: DrawerProps, cx: Scope<DrawerEvent>) -> impl IntoElement {
    let announcements = super::announcements::Announcements::provide_modal(move || {
        props.is_open.get() && props.has_scrim.get()
    });
    super::table::reset_table_context();
    super::scrollable_area::reset_container_padding();
    provide_context(None::<super::form_layout::FormDefaults>);
    let padding = move || {
        props
            .padding
            .get()
            .map(SpacingStep::points)
            .unwrap_or_else(|| {
                px(nsh_core::element::tokens()
                    .number("astryx-drawer-padding")
                    .unwrap_or(16.))
            })
    };
    super::list::provide_list_padding(padding, padding);
    let left = move || (props.side.get() == DrawerSide::Start) != layout_rtl();
    let full_mobile = move || {
        window().width.0 < 640.
            && props
                .experimental
                .get()
                .and_then(|e| e.is_full_width_on_mobile)
                == Some(true)
    };
    let cancel = move || {
        if props.purpose.get_untracked() != DialogPurpose::Required {
            cx.emit(DrawerEvent::OpenChange(false));
        }
    };
    let panel = move || {
        let width = move || {
            if full_mobile() {
                window().width.into()
            } else {
                props
                    .width
                    .get()
                    .and_then(|w| w.length())
                    .unwrap_or(px(400.).into())
            }
        };
        view()
            .absolute()
            .top(px(0.))
            .bottom(px(0.))
            .style_with(move |s| {
                if left() {
                    s.left(px(0.))
                } else {
                    s.right(px(0.))
                }
            })
            .w(width)
            .max_w(move || {
                px(if window().width.0 < 640. && !full_mobile() {
                    (window().width.0 - 56.).max(0.)
                } else {
                    window().width.0
                })
            })
            .bg(theme::surface)
            .text_color(theme::foreground)
            .on_press(|| {})
            .focusable(false)
            .child(
                scroll()
                    .flex_1()
                    .min_h(px(0.))
                    .child(view().p(padding).child(props.children)),
            )
    };
    when(
        move || props.is_open.get(),
        move || {
            dynamic(move || {
                let role = move || {
                    if props.has_scrim.get() && props.purpose.get() == DialogPurpose::Required {
                        AccessibilityRole::AlertDialog
                    } else {
                        AccessibilityRole::Dialog
                    }
                };
                if props.has_scrim.get() {
                    nsh_base::dialog()
                        .animation(ModalAnimation::None)
                        .label(props.label)
                        .role(role)
                        .close_on_escape(false)
                        .close_on_backdrop_press(false)
                        .close_on_swipe(false)
                        .on_cancel(cancel)
                        .flex_1()
                        .child(
                            view()
                                .absolute()
                                .inset_0()
                                .bg(AdaptiveColor::rgb(0, 0).opacity(0.4))
                                .on_press(move || {
                                    if props.purpose.get() == DialogPurpose::Info {
                                        cx.emit(DrawerEvent::OpenChange(false));
                                    }
                                })
                                .focusable(false),
                        )
                        .child(panel())
                        .child(announcements.region())
                        .into_element()
                } else {
                    nsh_core::element::overlay()
                        .absolute()
                        .inset_0()
                        .pointer_events(PointerEvents::BoxNone)
                        .label(props.label)
                        .role(role)
                        .on_cancel(cancel)
                        .child(panel())
                        .into_element()
                }
            })
        },
    )
}

#[derive(Clone, Debug, PartialEq, Props)]
pub struct DrawerHeaderProps {
    pub title: Prop<NodeContent>,
    pub subtitle: Prop<Option<NodeContent>>,
    pub start_content: Prop<Option<NodeContent>>,
    pub end_content: Prop<Option<NodeContent>>,
    pub end_content_edge_compensation: Prop<Option<DialogHeaderEdgeCompensation>>,
    #[prop(default)]
    pub has_divider: Prop<bool>,
    pub on_open_change: Prop<Option<CallbackProp<bool>>>,
}
/// Name a drawer section and optionally provide an explicit close action.
#[component]
pub fn DrawerHeader(props: DrawerHeaderProps, cx: Scope<NoEvent>) -> impl IntoElement {
    let host = cx.__host();
    crate::dialog_header()
        .title(move || Some(props.title.get().with_host(host)))
        .subtitle(NodeContent::forward_opt(props.subtitle, host))
        .start_content(NodeContent::forward_opt(props.start_content, host))
        .end_content(NodeContent::forward_opt(props.end_content, host))
        .end_content_edge_compensation(props.end_content_edge_compensation)
        .has_divider(props.has_divider)
        .on_open_change(props.on_open_change)
}
