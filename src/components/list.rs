use crate::theme;
use nsh_core::{AccessibilityCurrent, WebElement, open_url::check_url, prelude::*};

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PropEnum)]
pub enum ListDensity {
    Compact,
    #[default]
    Balanced,
    Spacious,
}

impl ListDensity {
    fn block_padding(self) -> f32 {
        match self {
            Self::Compact => 4.0,
            Self::Balanced => 8.0,
            Self::Spacious => 12.0,
        }
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PropEnum)]
pub enum ListEdge {
    #[default]
    Padded,
    Flush,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PropEnum)]
pub enum ListStyle {
    #[default]
    None,
    Disc,
    Decimal,
    Circle,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PropEnum)]
pub enum ListItemAlign {
    #[default]
    Center,
    Start,
}

#[derive(Debug, Clone, PartialEq, Props)]
pub struct ListProps {
    /// Optional visible heading and accessible name of the collection.
    pub header: Prop<Option<SharedString>>,
    /// Spacing of the rows. Defaults to balanced.
    #[prop(default)]
    pub density: Prop<ListDensity>,
    /// Inline row padding. Use flush to align row content with the header.
    #[prop(default)]
    pub edge: Prop<ListEdge>,
    /// Draw a separator between adjacent items.
    #[prop(default)]
    pub has_dividers: Prop<bool>,
    /// Marker shown before each row. Defaults to none.
    #[prop(default)]
    pub list_style: Prop<ListStyle>,
    /// First number for decimal markers.
    #[prop(default = 1)]
    pub start: Prop<i32>,
    /// The rows, in reading and keyboard order.
    pub children: Prop<Children>,
}

#[derive(Clone, Copy)]
struct ListSpacing {
    density: Prop<ListDensity>,
    edge: Prop<ListEdge>,
}

impl ListSpacing {
    fn inline_padding(self) -> f32 {
        match self.edge.get() {
            ListEdge::Flush => 0.0,
            ListEdge::Padded if self.density.get() == ListDensity::Spacious => 12.0,
            ListEdge::Padded => 8.0,
        }
    }
}

/// A named collection with optional separators and markers.
#[component]
pub fn List(props: ListProps) -> impl IntoElement {
    let spacing = ListSpacing {
        density: props.density,
        edge: props.edge,
    };
    provide_context(spacing);

    view()
        .child(dynamic(move || {
            props.header.get().map(|header| {
                text(header)
                    .role(AccessibilityRole::Header)
                    .pb(px(4.))
                    .text_size(px(14.))
                    .font_weight(FontWeight::SEMIBOLD)
                    .text_color(theme::foreground)
            })
        }))
        .child(
            view()
                .role(AccessibilityRole::List)
                .web_element(WebElement::Ul)
                .optional_label(props.header)
                .children_each(props.children, move |child, at| {
                    view()
                        .web_element(WebElement::Li)
                        .flex_row()
                        .items_start()
                        .gap(px(6.))
                        .border_b(move || {
                            px(if props.has_dividers.get() && !at.is_last() {
                                1.0
                            } else {
                                0.0
                            })
                        })
                        .border_b_color(theme::border)
                        .child(when(
                            move || props.list_style.get() != ListStyle::None,
                            move || {
                                text(move || match props.list_style.get() {
                                    ListStyle::Disc => "•".into(),
                                    ListStyle::Circle => "◦".into(),
                                    ListStyle::Decimal => format!(
                                        "{}.",
                                        i64::from(props.start.get()) + at.index() as i64
                                    )
                                    .into(),
                                    ListStyle::None => SharedString::default(),
                                })
                                .ps(move || px(spacing.inline_padding()))
                                .pt(move || px(spacing.density.get().block_padding()))
                                .flex_shrink_0()
                                .text_size(px(14.))
                                .text_color(theme::foreground)
                                .accessibility_elements_hidden(move || {
                                    props.list_style.get() != ListStyle::Decimal
                                })
                            },
                        ))
                        .child(view().flex_1().min_w(px(0.)).child(child))
                }),
        )
}

#[derive(Debug, Clone, PartialEq, Props)]
pub struct ListItemProps {
    /// Visible label and accessible name of an actionable row.
    pub label: Prop<SharedString>,
    /// Supporting text shown below the label.
    pub description: Prop<Option<SharedString>>,
    /// Content before the label, such as an avatar or icon.
    pub start_content: Prop<Option<Slot>>,
    /// Content after the label, such as a badge or shortcut.
    pub end_content: Prop<Option<Slot>>,
    /// Alignment of the leading and trailing content.
    #[prop(default)]
    pub align: Prop<ListItemAlign>,
    /// Make the row a button that emits onPress.
    #[prop(default)]
    pub interactive: Prop<bool>,
    /// A destination. Absolute URLs open through NSH; handle app paths in onPress.
    pub href: Prop<Option<SharedString>>,
    /// Keep an action visible while suppressing its activation.
    #[prop(default)]
    pub disabled: Prop<bool>,
    /// The current item, controlled by the application.
    #[prop(default)]
    pub selected: Prop<bool>,
}

#[derive(Debug, Clone, PartialEq, Event)]
pub enum ListItemEvent {
    /// An enabled action was activated by the pointer or keyboard.
    Press,
}

/// A static row, button or link inside a List.
#[component]
pub fn ListItem(props: ListItemProps, cx: Scope<ListItemEvent>) -> impl IntoElement {
    let spacing = use_context::<ListSpacing>().unwrap_or(ListSpacing {
        density: Prop::from(ListDensity::Balanced),
        edge: Prop::from(ListEdge::Padded),
    });
    let href = computed(move || {
        props
            .href
            .get()
            .filter(|href| super::valid_destination(href))
    });
    let actionable = move || props.interactive.get() || href.get().is_some();
    let native = platform_name() != "web";
    let fill = move || {
        if props.selected.get() {
            theme::neutral()
        } else {
            AdaptiveColor::TRANSPARENT
        }
    };

    dynamic(move || {
        let action = actionable();
        view()
            .flex_row()
            .items_center()
            .style_when(
                move || props.align.get() == ListItemAlign::Start,
                |s| s.items_start(),
            )
            .gap(px(8.))
            .px(move || px(spacing.inline_padding()))
            .py(move || px(spacing.density.get().block_padding()))
            .rounded(px(6.))
            .text_color(theme::foreground)
            .bg(fill)
            .accessibility_state(move || AccessibilityState {
                selected: native && props.selected.get(),
                current: props.selected.get().then_some(AccessibilityCurrent::True),
                ..AccessibilityState::default()
            })
            .when(action, |v| {
                v.role(move || {
                    if href.get().is_some() {
                        AccessibilityRole::Link
                    } else {
                        AccessibilityRole::Button
                    }
                })
                .label(props.label)
                .optional_accessibility_description(props.description)
                .focusable(true)
                .disabled(props.disabled)
                .__link_href(move || (!props.disabled.get()).then(|| href.get()).flatten())
                .style_when(move || !props.disabled.get(), |s| s.cursor_pointer())
                .hover(move |s| s.bg(move || theme::button_hover(fill())))
                .active(move |s| s.bg(move || theme::button_pressed(fill())))
                .focus_visible(|s| {
                    s.outline(px(2.))
                        .outline_offset(px(-2.))
                        .outline_color(theme::focus)
                })
                .disabled_style(|s| s.opacity(0.5))
                .on_press(move || {
                    if !props.disabled.get() {
                        if let Some(url) = href.get_untracked()
                            && check_url(&url).is_ok()
                        {
                            drop(open_url(url.to_string()));
                        }
                        cx.emit(ListItemEvent::Press);
                    }
                })
            })
            .child(props.start_content.place(|slot| slot.flex_shrink_0()))
            .child(
                view()
                    .flex_1()
                    .min_w(px(0.))
                    .child(text(props.label).text_size(px(14.)).truncate())
                    .child(dynamic(move || {
                        props.description.get().map(|description| {
                            text(description)
                                .text_size(px(12.))
                                .text_color(|| theme::foreground().opacity(0.7))
                                .truncate()
                        })
                    })),
            )
            .child(props.end_content.place(|slot| slot.flex_shrink_0()))
    })
}
