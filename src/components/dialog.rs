use crate::{ButtonElevation, ButtonVariant, button, theme};
use nsh_core::{
    LineHeight,
    element::{JsHost, JsIn, JsOwned, PropError, StyleRefinement, TsTypes},
    prelude::*,
};

const DEFAULT_WIDTH: f32 = 400.0;
const DEFAULT_PADDING: f32 = 16.0;
const END_BLEED: f32 = 8.0;
const TITLE_BLEED: f32 = 6.0;

/// Determines which automatic close gestures request a change.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum DialogPurpose {
    /// Escape and a press on the backdrop.
    #[default]
    Info,
    /// Escape only.
    Form,
    /// Only explicit actions provided by the application.
    Required,
}

/// The surface's presentation.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum DialogVariant {
    #[default]
    Standard,
    Fullscreen,
}

/// Offsets from the edge of the available area. Insets are logical on the inline axis.
#[derive(Debug, Clone, Copy, Default, PartialEq, JsObject)]
pub struct DialogPosition {
    /// Distance from the top edge.
    pub top: Option<DefiniteLength>,
    /// Distance from the bottom edge.
    pub bottom: Option<DefiniteLength>,
    /// Distance from the logical leading edge.
    pub start: Option<DefiniteLength>,
    /// Distance from the logical trailing edge.
    pub end: Option<DefiniteLength>,
}

/// Astryx's spacing scale for dialog padding. One step is four points.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
#[repr(u8)]
pub enum DialogPadding {
    Zero = 0,
    Half = 1,
    One = 2,
    OneAndHalf = 3,
    Two = 4,
    Three = 6,
    #[default]
    Four = 8,
    Five = 10,
    Six = 12,
    Eight = 16,
    Ten = 20,
}

impl DialogPadding {
    const ALL: [Self; 11] = [
        Self::Zero,
        Self::Half,
        Self::One,
        Self::OneAndHalf,
        Self::Two,
        Self::Three,
        Self::Four,
        Self::Five,
        Self::Six,
        Self::Eight,
        Self::Ten,
    ];

    fn step(self) -> f64 {
        f64::from(self as u8) / 2.0
    }

    fn points(self) -> Points {
        px(f32::from(self as u8) * 2.0)
    }
}

impl JsValue for DialogPadding {
    fn ts_type(types: &mut TsTypes) -> String {
        types.declare("DialogPadding", |_| {
            let steps = Self::ALL.map(|step| step.step().to_string()).join(" | ");
            format!("export type DialogPadding = {steps};")
        })
    }

    fn from_js(value: JsIn<'_>) -> Result<Self, PropError> {
        let number = value.as_number();
        Self::ALL
            .into_iter()
            .find(|step| Some(step.step()) == number)
            .ok_or_else(|| {
                value.expected("a dialog padding step (0, 0.5, 1, 1.5, 2, 3, 4, 5, 6, 8, 10)")
            })
    }

    fn to_js<'a>(&self, host: &'a dyn JsHost) -> Result<JsOwned<'a>, PropError> {
        self.step().to_js(host)
    }
}

/// End-slot edges that can extend into the header's padding.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PropEnum)]
pub enum DialogEndContentEdgeCompensation {
    /// Compensate at the logical trailing edge.
    Inline,
    /// Compensate at the top and bottom.
    Block,
    /// Compensate on both axes.
    All,
}

#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct DialogProps {
    /// Mount the dialog while true.
    pub is_open: Prop<bool>,
    /// Render in the normal layout flow without modal behavior.
    #[prop(default)]
    pub is_inline: Prop<bool>,
    /// Controls which host close requests are forwarded to the owner.
    #[prop(default)]
    pub purpose: Prop<DialogPurpose>,
    /// Standard or fullscreen.
    #[prop(default)]
    pub variant: Prop<DialogVariant>,
    /// Overrides the name supplied by DialogHeader.
    pub accessibility_label: Prop<Option<SharedString>>,
    /// The preferred standard width in points or a percentage. Defaults to 400.
    pub width: Prop<Option<DefiniteLength>>,
    /// The maximum standard height in points or a percentage of the available host area. Defaults to 75%.
    pub max_height: Prop<Option<DefiniteLength>>,
    /// Offsets for a standard modal. Unspecified axes are centered.
    pub position: Prop<Option<DialogPosition>>,
    /// The internal spacing step. Defaults to 4 (16 points).
    #[prop(default)]
    pub padding: Prop<DialogPadding>,
    /// An optional header that stays visible as the body scrolls.
    pub header: Prop<Option<Slot>>,
    /// Dialog body, created while the dialog is open.
    #[prop(lazy)]
    pub children: Prop<Children>,
}

#[derive(Debug, Clone, PartialEq, Event)]
pub enum DialogEvent {
    /// A close request. The owner decides whether to set isOpen to false.
    #[args(event)]
    OpenChange(bool),
}

#[derive(Clone, Copy)]
struct DialogContext {
    title: Signal<SharedString>,
    padding: Prop<DialogPadding>,
}

/// A controlled standard, fullscreen or inline dialog.
#[component]
pub fn Dialog(props: DialogProps, cx: Scope<DialogEvent>) -> impl IntoElement {
    let title = signal(SharedString::default());
    provide_context(DialogContext {
        title,
        padding: props.padding,
    });
    let label = move || {
        props
            .accessibility_label
            .get()
            .unwrap_or_else(|| title.get())
    };

    when(props.is_open, move || {
        when(props.is_inline, move || dialog_surface(props)).otherwise(move || {
            nsh_base::dialog()
                .label(label)
                .animation(move || {
                    if nsh_core::element::reduce_motion() {
                        ModalAnimation::None
                    } else {
                        ModalAnimation::Fade
                    }
                })
                .close_on_escape(false)
                .close_on_backdrop_press(false)
                .close_on_swipe(false)
                .on_cancel(move || {
                    if props.purpose.get_untracked() != DialogPurpose::Required {
                        cx.emit(DialogEvent::OpenChange(false));
                    }
                })
                .flex_1()
                .items_center()
                .justify_center()
                .style_with(move |style| modal_layout(style, props))
                .child(when(
                    move || props.variant.get() == DialogVariant::Standard,
                    move || {
                        view()
                            .test_id("astryx-dialog-backdrop")
                            .absolute()
                            .inset_0()
                            .bg(theme::dialog_overlay)
                            .accessible(false)
                            .focusable(false)
                            .on_press(move || {
                                if props.purpose.get_untracked() == DialogPurpose::Info {
                                    cx.emit(DialogEvent::OpenChange(false));
                                }
                            })
                    },
                ))
                .child(dialog_surface(props))
        })
    })
}

fn modal_layout(style: StyleRefinement, props: DialogProps) -> StyleRefinement {
    if props.variant.get() == DialogVariant::Fullscreen {
        return style;
    }

    let position = props.position.get().unwrap_or_default();
    let side_margin = DefiniteLength::from(px(DEFAULT_PADDING));
    let style = style
        .ps(position.start.unwrap_or(side_margin))
        .pe(position.end.unwrap_or(side_margin))
        .pt(position.top.unwrap_or_else(|| px(0.0).into()))
        .pb(position.bottom.unwrap_or_else(|| px(0.0).into()));
    let style = match (position.start, position.end) {
        (Some(_), None) => style.items_start(),
        (None, Some(_)) => style.items_end(),
        _ => style,
    };
    match (position.top, position.bottom) {
        (Some(_), None) => style.justify_start(),
        (None, Some(_)) => style.justify_end(),
        _ => style,
    }
}

fn dialog_surface(props: DialogProps) -> impl IntoElement {
    view()
        .bg(theme::surface)
        .text_color(theme::foreground)
        .overflow_hidden()
        .min_h(px(0.0))
        .p(move || props.padding.get().points())
        .gap(px(16.0))
        .style_with(move |style| match props.variant.get() {
            DialogVariant::Fullscreen => style.size_full(),
            DialogVariant::Standard => ButtonElevation::High.style(
                style
                    .w(props
                        .width
                        .get()
                        .unwrap_or_else(|| px(DEFAULT_WIDTH).into()))
                    .max_w(relative(1.0))
                    .max_h(props.max_height.get().unwrap_or_else(|| relative(0.75)))
                    .rounded(px(12.0)),
            ),
        })
        .child(when(
            move || props.header.get().is_some(),
            move || {
                props
                    .header
                    .get()
                    .map(|slot| slot.element().flex_shrink_0())
            },
        ))
        .child(
            scroll()
                .min_h(px(0.0))
                .flex_shrink(1.0_f32)
                .child(view().gap(px(16.0)).child(props.children)),
        )
}

#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct DialogHeaderProps {
    /// Visible heading and default name for the containing dialog.
    pub title: Prop<SharedString>,
    /// Secondary text shown below the title when nonempty.
    pub subtitle: Prop<Option<SharedString>>,
    /// Content at the logical start of the row.
    pub start_content: Prop<Option<Slot>>,
    /// Content after the title and before the close button.
    pub end_content: Prop<Option<Slot>>,
    /// Show the close button when a close handler is attached.
    #[prop(default)]
    pub show_close_button: Prop<bool>,
    /// Accessible label for the close action. Defaults to “Close”.
    pub close_label: Prop<Option<SharedString>>,
    /// Draw a divider below the header.
    #[prop(default)]
    pub has_divider: Prop<bool>,
    /// Select compensated end-slot axes. With a close action, defaults to all.
    pub end_content_edge_compensation: Prop<Option<DialogEndContentEdgeCompensation>>,
}

#[derive(Debug, Clone, PartialEq, Event)]
pub enum DialogHeaderEvent {
    /// The close action requested false.
    #[args(event)]
    CloseRequested(bool),
}

impl DialogHeaderElement {
    /// Shows the close button and listens for its request to close.
    pub fn on_open_change<M>(self, listener: impl IntoListener<bool, M>) -> Self {
        self.show_close_button(true).on_close_requested(listener)
    }
}

/// An optional leading and trailing slot around a dialog heading.
#[component]
pub fn DialogHeader(props: DialogHeaderProps, cx: Scope<DialogHeaderEvent>) -> impl IntoElement {
    let dialog = use_context::<DialogContext>();
    if let Some(dialog) = dialog {
        // A slot can outlive a single presentation. Keep the name on the Dialog owner.
        effect(move || {
            dialog.title.try_set(props.title.get());
        });
    }
    let divider_bleed = move || dialog.map_or(px(0.0), |dialog| -dialog.padding.get().points());

    let has_end = move || props.end_content.get().is_some() || props.show_close_button.get();
    let compensate = move || {
        props.end_content_edge_compensation.get().or_else(|| {
            props
                .show_close_button
                .get()
                .then_some(DialogEndContentEdgeCompensation::All)
        })
    };
    let block_bleed = move || {
        if has_end()
            && matches!(
                compensate(),
                Some(
                    DialogEndContentEdgeCompensation::Block | DialogEndContentEdgeCompensation::All
                )
            )
        {
            END_BLEED
        } else {
            0.0
        }
    };
    let row_bleed = move || block_bleed().max(TITLE_BLEED);

    view()
        .child(
            view()
                .flex_row()
                .items_start()
                .gap(px(12.0))
                .my(move || px(-row_bleed()))
                .bg(theme::dialog_header)
                .child(when(
                    move || props.start_content.get().is_some(),
                    move || {
                        props.start_content.get().map(|slot| {
                            slot.element()
                                .flex_row()
                                .items_center()
                                .gap(px(8.0))
                                .flex_shrink_0()
                                .my(move || px(row_bleed()))
                                .bg(theme::dialog_header_start_content)
                        })
                    },
                ))
                .child(
                    view()
                        .flex_1()
                        .min_w(px(0.0))
                        .my(move || px(row_bleed() - TITLE_BLEED))
                        .bg(theme::dialog_header_title_block)
                        .child(
                            text(props.title)
                                .role(AccessibilityRole::Header)
                                .accessibility_level(2)
                                .text_size(px(20.0))
                                .line_height(LineHeight::Points(px(28.0)))
                                .font_weight(FontWeight::SEMIBOLD),
                        )
                        .child(when(
                            move || props.subtitle.get().is_some_and(|value| !value.is_empty()),
                            move || {
                                text(move || props.subtitle.get().unwrap_or_default())
                                    .text_color(theme::dialog_header_subtitle)
                                    .text_size(px(12.0))
                                    .line_height(LineHeight::Points(px(16.0)))
                            },
                        )),
                )
                .child(when(has_end, move || {
                    view()
                        .flex_row()
                        .items_center()
                        .gap(px(8.0))
                        .flex_shrink_0()
                        .my(move || px(row_bleed() - block_bleed()))
                        .me(move || {
                            px(
                                if matches!(
                                    compensate(),
                                    Some(
                                        DialogEndContentEdgeCompensation::Inline
                                            | DialogEndContentEdgeCompensation::All
                                    )
                                ) {
                                    -END_BLEED
                                } else {
                                    0.0
                                },
                            )
                        })
                        .bg(theme::dialog_header_end_content)
                        .child(when(
                            move || props.end_content.get().is_some(),
                            move || {
                                props.end_content.get().map(|slot| {
                                    slot.element().flex_row().items_center().gap(px(8.0))
                                })
                            },
                        ))
                        .child(when(props.show_close_button, move || {
                            button(move || {
                                props.close_label.get().unwrap_or_else(|| "Close".into())
                            })
                            .variant(ButtonVariant::Ghost)
                            .is_icon_only(true)
                            .icon(dialog_close_icon())
                            .on_click(move || cx.emit(DialogHeaderEvent::CloseRequested(false)))
                        }))
                })),
        )
        .child(when(props.has_divider, move || {
            view()
                .h(px(1.0))
                .mt(px(16.0))
                .mx(divider_bleed)
                .bg(theme::border)
        }))
}

fn dialog_close_icon() -> impl IntoElement {
    text("×")
        .accessible(false)
        .text_color(theme::dialog_header_close_icon)
        .text_size(px(21.0))
        .line_height(LineHeight::Points(px(16.0)))
}
