use super::{callback::UiCommand, collection_focus, control_ref::ControlRef, field::local};
use crate::{ButtonSize, ButtonVariant, IconSize, NodeContent, SpacingStep, theme};
use nsh_core::{SnapAlignment, element::layout_rtl, prelude::*};
use std::sync::{
    Arc,
    atomic::{AtomicBool, Ordering},
};

const EDGE_FADE_WIDTH: f32 = 32.;

pub(crate) fn edge_fade_stops(
    enabled: bool,
    has_overflow: bool,
    viewport_width: f32,
    content_width: f32,
    scroll_offset: f32,
    rtl: bool,
) -> Vec<ColorStop> {
    if !enabled || !has_overflow || viewport_width <= 0. {
        return Vec::new();
    }
    let max_scroll = (content_width - viewport_width).max(0.);
    if max_scroll <= 1. {
        return Vec::new();
    }
    let show_start = scroll_offset > 1.;
    let show_end = scroll_offset < max_scroll - 1.;
    let fade_left = if rtl { show_end } else { show_start };
    let fade_right = if rtl { show_start } else { show_end };
    let fade = EDGE_FADE_WIDTH.min((viewport_width * 0.25).max(0.));
    let right_start = (viewport_width - fade).max(fade);

    match (fade_left, fade_right) {
        (true, true) => vec![
            ColorStop::from((transparent_black(), px(0.))),
            ColorStop::from((black(), px(fade))),
            ColorStop::from((black(), px(right_start))),
            ColorStop::from((transparent_black(), percentage(1.))),
        ],
        (false, true) => vec![
            ColorStop::from((black(), px(0.))),
            ColorStop::from((black(), px(right_start))),
            ColorStop::from((transparent_black(), percentage(1.))),
        ],
        (true, false) => vec![
            ColorStop::from((transparent_black(), px(0.))),
            ColorStop::from((black(), px(fade))),
            ColorStop::from((black(), percentage(1.))),
        ],
        (false, false) => Vec::new(),
    }
}

#[derive(Clone)]
struct CarouselController {
    scroller: ElementRef,
    viewport_width: Signal<f32>,
    content_width: Signal<f32>,
    scroll_offset: Signal<f32>,
    has_loop: Prop<bool>,
    has_snap: Prop<bool>,
    gap: Prop<SpacingStep>,
    padding: Prop<Option<SpacingStep>>,
}

impl CarouselController {
    fn max_scroll(&self) -> f32 {
        (self.content_width.get_untracked() - self.viewport_width.get_untracked()).max(0.)
    }

    fn scroll_to_offset(&self, target: f32) {
        let clamped = target.clamp(0., self.max_scroll());
        self.scroll_offset.set(clamped);
        self.scroller
            .scroll_to(Point::new(px(clamped), px(0.)), !reduce_motion());
    }

    fn scroll_by_page(&self, direction: i32) {
        let max = self.max_scroll();
        if max <= 1. {
            return;
        }
        let current = self.scroll_offset.get_untracked();
        if self.has_loop.get_untracked() {
            if direction > 0 && current >= max - 1. {
                self.scroll_to_offset(0.);
                return;
            }
            if direction < 0 && current <= 1. {
                self.scroll_to_offset(max);
                return;
            }
        }
        let viewport = self.viewport_width.get_untracked();
        let step = if self.has_snap.get_untracked() && viewport > 0. {
            viewport
        } else {
            (viewport * 0.8).max(120.)
        };
        self.scroll_to_offset(current + (direction as f32) * step);
    }

    fn scroll_to_index(&self, index: i32) {
        let max = self.max_scroll();
        if max <= 1. {
            return;
        }
        let clamped_index = index.max(0) as f32;
        let pad = self.padding.get_untracked().map_or(0., |s| s.points().0);
        let gap = self.gap.get_untracked().points().0;
        let est_item = (self.viewport_width.get_untracked() * 0.5).max(120.);
        let target = (clamped_index * (est_item + gap) - pad).max(0.);
        self.scroll_to_offset(target);
    }
}

#[derive(Clone, Copy)]
enum CarouselCommand {
    Next,
    Prev,
    ScrollTo(i32),
}

/// Imperative handle for controlling Carousel scrolling.
#[class(interface)]
pub struct CarouselHandle {
    sender: UiCommand<CarouselCommand>,
    can_next: Arc<AtomicBool>,
    can_prev: Arc<AtomicBool>,
}

#[class]
impl CarouselHandle {
    pub fn scroll_next(&self) {
        self.sender.send(CarouselCommand::Next);
    }

    pub fn scroll_prev(&self) {
        self.sender.send(CarouselCommand::Prev);
    }

    pub fn scroll_to(&self, index: i32) {
        self.sender.send(CarouselCommand::ScrollTo(index));
    }

    pub fn can_scroll_next(&self) -> bool {
        self.can_next.load(Ordering::Relaxed)
    }

    pub fn can_scroll_prev(&self) -> bool {
        self.can_prev.load(Ordering::Relaxed)
    }
}

#[derive(Clone, Debug, PartialEq, Props)]
pub struct CarouselProps {
    pub handle_ref: Prop<Option<ControlRef<CarouselHandle>>>,
    pub children: Prop<Children>,
    #[prop(default = SpacingStep::from(1.))]
    pub gap: Prop<SpacingStep>,
    #[prop(default = true)]
    pub has_buttons: Prop<bool>,
    #[prop(default = true)]
    pub has_edge_fade: Prop<bool>,
    #[prop(default)]
    pub has_loop: Prop<bool>,
    #[prop(default)]
    pub has_snap: Prop<bool>,
    pub padding: Prop<Option<SpacingStep>>,
    pub label: Prop<Option<SharedString>>,
}

/// Horizontal scrollable strip with optional navigation buttons, looping, and imperative handle.
#[component]
pub fn Carousel(props: CarouselProps) -> impl IntoElement {
    let scroller = element_ref();
    let host_width = signal(0.0f32);
    let viewport_width = signal(0.0f32);
    let content_width = signal(0.0f32);
    let scroll_offset = signal(0.0f32);
    let focused = signal(false);

    let ctrl = CarouselController {
        scroller,
        viewport_width,
        content_width,
        scroll_offset,
        has_loop: props.has_loop,
        has_snap: props.has_snap,
        gap: props.gap,
        padding: props.padding,
    };

    let has_overflow = computed(move || {
        let hw = host_width.get();
        hw > 0. && content_width.get() > hw + 1.
    });
    effect(move || {
        if !has_overflow.get() && scroll_offset.get_untracked() > 0. {
            scroll_offset.set(0.);
            scroller.scroll_to(point(px(0.), px(0.)), false);
        }
    });
    let can_prev = computed(move || {
        if !has_overflow.get() {
            false
        } else if props.has_loop.get() {
            true
        } else {
            scroll_offset.get() > 1.
        }
    });
    let can_next = computed(move || {
        if !has_overflow.get() {
            false
        } else if props.has_loop.get() {
            true
        } else {
            let max = (content_width.get() - viewport_width.get()).max(0.);
            scroll_offset.get() < max - 1.
        }
    });

    let can_next_flag = Arc::new(AtomicBool::new(false));
    let can_prev_flag = Arc::new(AtomicBool::new(false));
    {
        let nf = can_next_flag.clone();
        let pf = can_prev_flag.clone();
        effect(move || {
            nf.store(can_next.get(), Ordering::Relaxed);
            pf.store(can_prev.get(), Ordering::Relaxed);
        });
    }

    let cmd_ctrl = ctrl.clone();
    let sender = UiCommand::new(move |cmd| match cmd {
        CarouselCommand::Next => cmd_ctrl.scroll_by_page(1),
        CarouselCommand::Prev => cmd_ctrl.scroll_by_page(-1),
        CarouselCommand::ScrollTo(i) => cmd_ctrl.scroll_to_index(i),
    });

    let handle_next = can_next_flag.clone();
    let handle_prev = can_prev_flag.clone();
    ControlRef::install(props.handle_ref, move || CarouselHandle {
        sender: sender.clone(),
        can_next: handle_next.clone(),
        can_prev: handle_prev.clone(),
    });

    let key_ctrl = ctrl.clone();
    effect(move || {
        if !focused.get() {
            return;
        }
        let left_ctrl = key_ctrl.clone();
        let right_ctrl = key_ctrl.clone();
        collection_focus::bind("left", move || {
            left_ctrl.scroll_by_page(if layout_rtl() { 1 } else { -1 })
        });
        collection_focus::bind("right", move || {
            right_ctrl.scroll_by_page(if layout_rtl() { -1 } else { 1 })
        });
    });

    let carousel_label = move || -> SharedString {
        props
            .label
            .get()
            .filter(|s| !s.trim().is_empty())
            .unwrap_or_else(|| local("Carousel", "轮播").into())
    };
    let prev_ctrl = ctrl.clone();
    let next_ctrl = ctrl;

    const SLOTS_OVERHEAD: f32 = 76.;
    const MIN_VIEWPORT_WITH_SLOTS: f32 = 44.;
    let show_slots = computed(move || {
        props.has_buttons.get()
            && has_overflow.get()
            && host_width.get() >= SLOTS_OVERHEAD + MIN_VIEWPORT_WITH_SLOTS
    });

    view()
        .relative()
        .w_full()
        .min_w(px(0.))
        .flex_row()
        .items_center()
        .gap(px(8.))
        .overflow_hidden()
        .on_layout(move |bounds: &Bounds<Points>| {
            host_width.set(bounds.size.width.0);
        })
        .role(AccessibilityRole::Region)
        .label(carousel_label)
        .child(when(
            move || show_slots.get(),
            move || {
                let prev_ctrl = prev_ctrl.clone();
                view()
                    .w(px(30.))
                    .h(px(30.))
                    .flex_shrink_0()
                    .items_center()
                    .justify_center()
                    .child(when(
                        move || can_prev.get(),
                        move || {
                            let prev_ctrl = prev_ctrl.clone();
                            view()
                                .rounded_full()
                                .bg(theme::surface)
                                .border(px(1.))
                                .border_color(theme::border)
                                .child(
                                    crate::icon_button(
                                        local("Previous items", "上一组"),
                                        NodeContent::new(|| {
                                            crate::icon("chevronLeft").size(IconSize::Sm)
                                        }),
                                    )
                                    .variant(ButtonVariant::Ghost)
                                    .size(ButtonSize::Sm)
                                    .on_click(move || prev_ctrl.scroll_by_page(-1)),
                                )
                        },
                    ))
            },
        ))
        .child(
            scroll()
                .horizontal()
                .scrollbar(false)
                .paging(props.has_snap)
                .snap_alignment(SnapAlignment::Start)
                .element_ref(&scroller)
                .flex_1()
                .min_w(px(0.))
                .mask_linear(deg(90.), move || {
                    let vw = viewport_width.get();
                    let effective_vw = if vw > 0. { vw } else { host_width.get() };
                    edge_fade_stops(
                        props.has_edge_fade.get(),
                        has_overflow.get(),
                        effective_vw,
                        content_width.get(),
                        scroll_offset.get(),
                        layout_rtl(),
                    )
                })
                .role(AccessibilityRole::Group)
                .label(carousel_label)
                .focusable(move || focused.get() || has_overflow.get())
                .on_focus(move || focused.set(true))
                .on_blur(move || focused.set(false))
                .focus_visible(|s| {
                    s.outline(px(2.))
                        .outline_offset(px(-2.))
                        .outline_color(theme::focus)
                })
                .on_layout(move |bounds: &Bounds<Points>| {
                    viewport_width.set(bounds.size.width.0);
                })
                .on_scroll(move |event: &ScrollEvent| {
                    scroll_offset.set(event.offset.x.0.max(0.));
                    viewport_width.set(event.size.width.0);
                    content_width.set(event.content_size.width.0);
                })
                .child(
                    view()
                        .flex_row()
                        .items_center()
                        .flex_shrink_0()
                        .gap(move || props.gap.get().points())
                        .px(move || props.padding.get().map_or(px(0.), SpacingStep::points))
                        .on_layout(move |bounds: &Bounds<Points>| {
                            content_width.set(bounds.size.width.0);
                        })
                        .child(props.children),
                ),
        )
        .child(when(
            move || show_slots.get(),
            move || {
                let next_ctrl = next_ctrl.clone();
                view()
                    .w(px(30.))
                    .h(px(30.))
                    .flex_shrink_0()
                    .items_center()
                    .justify_center()
                    .child(when(
                        move || can_next.get(),
                        move || {
                            let next_ctrl = next_ctrl.clone();
                            view()
                                .rounded_full()
                                .bg(theme::surface)
                                .border(px(1.))
                                .border_color(theme::border)
                                .child(
                                    crate::icon_button(
                                        local("Next items", "下一组"),
                                        NodeContent::new(|| {
                                            crate::icon("chevronRight").size(IconSize::Sm)
                                        }),
                                    )
                                    .variant(ButtonVariant::Ghost)
                                    .size(ButtonSize::Sm)
                                    .on_click(move || next_ctrl.scroll_by_page(1)),
                                )
                        },
                    ))
            },
        ))
}

#[cfg(test)]
mod tests {
    use super::edge_fade_stops;
    use nsh_core::prelude::*;

    #[test]
    fn edge_fade_stops_reflect_enabled_overflow_scroll_and_rtl() {
        assert!(edge_fade_stops(false, true, 500., 1000., 0., false).is_empty());
        assert!(edge_fade_stops(true, false, 500., 400., 0., false).is_empty());
        assert!(edge_fade_stops(true, true, 500., 500., 0., false).is_empty());

        let start = edge_fade_stops(true, true, 500., 1000., 0., false);
        assert_eq!(start.len(), 3);
        assert_eq!(start[0].color, black().into());
        assert_eq!(start[2].color, transparent_black().into());

        let middle = edge_fade_stops(true, true, 500., 1000., 200., false);
        assert_eq!(middle.len(), 4);
        assert_eq!(middle[0].color, transparent_black().into());
        assert_eq!(middle[1].color, black().into());
        assert_eq!(middle[2].color, black().into());
        assert_eq!(middle[3].color, transparent_black().into());

        let end = edge_fade_stops(true, true, 500., 1000., 500., false);
        assert_eq!(end.len(), 3);
        assert_eq!(end[0].color, transparent_black().into());
        assert_eq!(end[2].color, black().into());

        // In RTL, initial overflowing trailing edge is on the physical left.
        let rtl_start = edge_fade_stops(true, true, 500., 1000., 0., true);
        assert_eq!(rtl_start.len(), 3);
        assert_eq!(rtl_start[0].color, transparent_black().into());
        assert_eq!(rtl_start[2].color, black().into());
    }
}
