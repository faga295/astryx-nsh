use super::{
    callback::UiCommand,
    collection_focus,
    control_ref::ControlRef,
    field::{effective_rtl, inline_row, local},
    interaction,
    section::current_surface_background,
};
use crate::{ButtonElevation, IconSize, SpacingStep, theme};
use nsh_core::{PointerEvents, SnapAlignment, prelude::*};
use std::sync::{
    Arc,
    atomic::{AtomicBool, Ordering},
};

fn popover_surface() -> AdaptiveColor {
    theme::adaptive(
        "astryx-background-popover",
        AdaptiveColor::rgb(0xffffff, 0x1b1b1b),
    )
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum NavSide {
    Start,
    End,
}

#[derive(Clone)]
struct CarouselController {
    scroller: ElementRef,
    viewport_width: Signal<f32>,
    content_width: Signal<f32>,
    track_origin_x: Signal<f32>,
    scroll_offset: Signal<f32>,
    /// `(mount_id, current_index, screen_origin_x, width)`
    slide_rects: Signal<Vec<(u64, usize, f32, f32)>>,
    has_loop: Prop<bool>,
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
        let rtl = effective_rtl();
        let current = self.scroll_offset.get_untracked();
        let logical = if rtl { (max - current).max(0.) } else { current };
        if self.has_loop.get_untracked() {
            if direction > 0 && logical >= max - 1. {
                self.scroll_to_offset(if rtl { max } else { 0. });
                return;
            }
            if direction < 0 && logical <= 1. {
                self.scroll_to_offset(if rtl { 0. } else { max });
                return;
            }
        }
        let step = (self.viewport_width.get_untracked() * 0.8).max(120.);
        let phys_dir = if rtl { -direction } else { direction } as f32;
        self.scroll_to_offset(current + phys_dir * step);
    }

    fn scroll_to_index(&self, index: i32) {
        let max = self.max_scroll();
        if max <= 1. {
            return;
        }
        let rtl = effective_rtl();
        let pad = self.padding.get_untracked().map_or(0., |s| s.points().0);
        let vw = self.viewport_width.get_untracked();
        let track_x = self.track_origin_x.get_untracked();
        let rects = self.slide_rects.get_untracked();
        if !rects.is_empty() {
            let mut sorted = rects;
            sorted.sort_by_key(|(_, idx, _, _)| *idx);
            let clamped = (index.max(0) as usize).min(sorted.len() - 1);
            let (_, _, origin_x, width) = sorted[clamped];
            let local_x = (origin_x - track_x).max(0.);
            let target = if rtl {
                ((local_x + width + pad) - vw).clamp(0., max)
            } else {
                (local_x - pad).clamp(0., max)
            };
            self.scroll_to_offset(target);
            return;
        }
        let clamped_index = index.max(0) as f32;
        let gap = self.gap.get_untracked().points().0;
        let est_item = (vw * 0.5).max(120.);
        let logical = (clamped_index * (est_item + gap) - pad).clamp(0., max);
        let target = if rtl { max - logical } else { logical };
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

/// Horizontal scrollable strip with floating navigation buttons, edge fade, snap, looping, and imperative handle.
#[component]
pub fn Carousel(props: CarouselProps) -> impl IntoElement {
    let scroller = element_ref();
    let host_width = signal(0.0f32);
    let viewport_width = signal(0.0f32);
    let content_width = signal(0.0f32);
    let track_origin_x = signal(0.0f32);
    let scroll_offset = signal(0.0f32);
    let focused = signal(false);
    let handing_off_focus = signal(false);
    let focused_nav = signal(None::<NavSide>);
    let slide_rects = signal(Vec::<(u64, usize, f32, f32)>::new());
    let next_slide_id = stored(0_u64);
    let slide_count = signal(0usize);
    let rtl_aligned = stored(false);

    let ctrl = CarouselController {
        scroller,
        viewport_width,
        content_width,
        track_origin_x,
        scroll_offset,
        slide_rects,
        has_loop: props.has_loop,
        gap: props.gap,
        padding: props.padding,
    };

    let has_overflow = computed(move || {
        let vw = viewport_width.get().max(host_width.get());
        vw > 0. && content_width.get() > vw + 1.
    });
    let last_rtl_max = stored(0.0_f32);
    effect(move || {
        let rtl = effective_rtl();
        let overflowing = has_overflow.get();
        let max = (content_width.get() - viewport_width.get()).max(0.);
        if !overflowing {
            rtl_aligned.replace(false);
            last_rtl_max.replace(0.);
            if scroll_offset.get_untracked() > 0. {
                scroll_offset.set(0.);
                scroller.scroll_to(point(px(0.), px(0.)), false);
            }
        } else if rtl && max > 1. {
            if !rtl_aligned.get() {
                rtl_aligned.replace(true);
                last_rtl_max.replace(max);
                scroll_offset.set(max);
                scroller.scroll_to(point(px(max), px(0.)), false);
            } else {
                let prev_max = last_rtl_max.get();
                if (max - prev_max).abs() > 0.5 {
                    let prev_logical = (prev_max - scroll_offset.get_untracked()).clamp(0., prev_max);
                    let next_phys = (max - prev_logical).clamp(0., max);
                    last_rtl_max.replace(max);
                    scroll_offset.set(next_phys);
                    scroller.scroll_to(point(px(next_phys), px(0.)), false);
                }
            }
        } else if !rtl && rtl_aligned.get() {
            rtl_aligned.replace(false);
            last_rtl_max.replace(0.);
            scroll_offset.set(0.);
            scroller.scroll_to(point(px(0.), px(0.)), false);
        }
    });
    let logical_offset = computed(move || {
        let max = (content_width.get() - viewport_width.get()).max(0.);
        let raw = scroll_offset.get();
        if effective_rtl() {
            (max - raw).max(0.)
        } else {
            raw
        }
    });
    let overflow_start = computed(move || has_overflow.get() && logical_offset.get() > 1.);
    let overflow_end = computed(move || {
        if !has_overflow.get() {
            return false;
        }
        let max = (content_width.get() - viewport_width.get()).max(0.);
        logical_offset.get() < max - 1.
    });
    let can_prev = computed(move || {
        if !has_overflow.get() {
            false
        } else if props.has_loop.get() {
            true
        } else {
            overflow_start.get()
        }
    });
    let can_next = computed(move || {
        if !has_overflow.get() {
            false
        } else if props.has_loop.get() {
            true
        } else {
            overflow_end.get()
        }
    });

    // Clear stale nav focus state whenever floating buttons are hidden/unmounted.
    effect(move || {
        if !props.has_buttons.get() {
            focused_nav.set(None);
        }
    });

    // Hand focus back to the scroller when the currently focused edge button disables,
    // keeping scroller focusable during the hand-off even if overflow just vanished.
    let prev_edges = stored((false, false));
    effect(move || {
        let now = (can_prev.get(), can_next.get());
        let old = prev_edges.replace(now);
        let Some(side) = focused_nav.get_untracked() else {
            return;
        };
        let disabled_now = match side {
            NavSide::Start => old.0 && !now.0,
            NavSide::End => old.1 && !now.1,
        };
        if disabled_now {
            focused_nav.set(None);
            handing_off_focus.set(true);
            after_answer(move || {
                scroller.focus();
                after_answer(move || {
                    handing_off_focus.set(false);
                });
            });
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
            left_ctrl.scroll_by_page(if effective_rtl() { 1 } else { -1 })
        });
        collection_focus::bind("right", move || {
            right_ctrl.scroll_by_page(if effective_rtl() { -1 } else { 1 })
        });
    });

    let carousel_label = move || -> SharedString {
        props
            .label
            .get()
            .filter(|s| !s.trim().is_empty())
            .unwrap_or_else(|| local("Carousel", "轮播").into())
    };

    let snap_offsets = computed(move || {
        if !props.has_snap.get() {
            return Vec::new();
        }
        let rtl = effective_rtl();
        let pad = props.padding.get().map_or(0., |s| s.points().0);
        let vw = viewport_width.get();
        let track_x = track_origin_x.get();
        let max = (content_width.get() - vw).max(0.);
        let rects = slide_rects.get();
        if rects.is_empty() {
            return vec![px(0.)];
        }
        let mut points: Vec<Points> = rects
            .into_iter()
            .map(|(_, _, x, w)| {
                let local_x = (x - track_x).max(0.);
                let pos = if rtl {
                    ((local_x + w + pad) - vw).clamp(0., max)
                } else {
                    (local_x - pad).clamp(0., max)
                };
                px(pos)
            })
            .collect();
        points.sort_by(|a, b| a.0.total_cmp(&b.0));
        points.dedup_by(|a, b| (a.0 - b.0).abs() < 0.5);
        if points.is_empty() {
            points.push(px(0.));
        }
        points
    });

    let fade_start = computed(move || {
        props.has_edge_fade.get()
            && ((props.has_loop.get() && has_overflow.get()) || overflow_start.get())
    });
    let fade_end = computed(move || {
        props.has_edge_fade.get()
            && ((props.has_loop.get() && has_overflow.get()) || overflow_end.get())
    });

    let prev_ctrl = ctrl.clone();
    let next_ctrl = ctrl;

    let make_nav_pill = move |side: NavSide,
                              enabled: Memo<bool>,
                              action: Box<dyn Fn() + 'static>| {
        let is_start = side == NavSide::Start;
        let btn_label = move || -> SharedString {
            if is_start {
                local("Previous items", "上一组").into()
            } else {
                local("Next items", "下一组").into()
            }
        };
        let btn = interaction::transparent_interactive_chrome(view(), move || enabled.get())
            .role(AccessibilityRole::Button)
            .label(btn_label)
            .w(px(28.))
            .h(px(28.))
            .rounded_full()
            .items_center()
            .justify_center()
            .text_color(theme::foreground)
            .focusable(move || enabled.get())
            .disabled(move || !enabled.get())
            .on_focus(move || focused_nav.set(Some(side)))
            .on_blur(move || {
                if enabled.get_untracked() && focused_nav.get_untracked() == Some(side) {
                    focused_nav.set(None);
                }
            })
            .on_press(move |_: &PressEvent| {
                if enabled.get_untracked() {
                    action();
                }
            })
            .child(dynamic(move || {
                let rtl = effective_rtl();
                let icon_name = match (is_start, rtl) {
                    (true, false) | (false, true) => "chevronLeft",
                    (false, false) | (true, true) => "chevronRight",
                };
                crate::icon(icon_name).size(IconSize::Xsm).into_element()
            }));
        view()
            .rounded_full()
            .bg(popover_surface)
            .pointer_events(move || {
                if enabled.get() {
                    PointerEvents::Auto
                } else {
                    PointerEvents::None
                }
            })
            .accessibility_elements_hidden(move || !enabled.get())
            .style_with(move |s| {
                let s = ButtonElevation::Med.style(s);
                theme::transition_opacity(s, theme::MotionSpec::FAST)
                    .opacity(if enabled.get() { 1. } else { 0. })
            })
            .child(btn)
    };

    view()
        .relative()
        .w_full()
        .min_w(px(0.))
        .overflow_hidden()
        .on_layout(move |bounds: &Bounds<Points>| {
            host_width.set(bounds.size.width.0);
        })
        .role(AccessibilityRole::Region)
        .label(carousel_label)
        .accessibility_description(move || SharedString::new_static(local("carousel", "轮播")))
        .child(
            scroll()
                .horizontal()
                .scrollbar(false)
                .snap_offsets(snap_offsets)
                .snap_alignment(SnapAlignment::Start)
                .element_ref(&scroller)
                .w_full()
                .min_w(px(0.))
                .role(AccessibilityRole::Group)
                .label(carousel_label)
                .focusable(move || focused.get() || handing_off_focus.get() || has_overflow.get())
                .on_focus(move || {
                    focused.set(true);
                    handing_off_focus.set(false);
                })
                .on_blur(move || {
                    focused.set(false);
                    handing_off_focus.set(false);
                })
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
                        .style_with(|s| inline_row(s, effective_rtl()))
                        .items_center()
                        .flex_shrink_0()
                        .gap(move || props.gap.get().points())
                        .px(move || props.padding.get().map_or(px(0.), SpacingStep::points))
                        .on_layout(move |bounds: &Bounds<Points>| {
                            track_origin_x.set(bounds.origin.x.0);
                            content_width.set(bounds.size.width.0);
                        })
                        .children_each(props.children, move |child, at| {
                            let mount_id = next_slide_id.get() + 1;
                            next_slide_id.replace(mount_id);
                            untracked(|| {
                                slide_count.update(|n| *n += 1);
                            });
                            cleanup(move || {
                                slide_count.update(|n| *n = n.saturating_sub(1));
                                slide_rects
                                    .update(|rects| rects.retain(|(id, _, _, _)| *id != mount_id));
                            });
                            view()
                                .flex_shrink_0()
                                .role(AccessibilityRole::Group)
                                .label(move || -> SharedString {
                                    let current = at.index() + 1;
                                    let total = slide_count.get().max(current);
                                    if local("en", "zh") == "zh" {
                                        format!("第 {current} 张，共 {total} 张").into()
                                    } else {
                                        format!("Slide {current} of {total}").into()
                                    }
                                })
                                .accessibility_description(move || {
                                    SharedString::new_static(local("slide", "幻灯片"))
                                })
                                .on_layout(move |bounds: &Bounds<Points>| {
                                    let idx = at.index();
                                    let x = bounds.origin.x.0;
                                    let w = bounds.size.width.0;
                                    slide_rects.update(|rects| {
                                        if let Some(entry) =
                                            rects.iter_mut().find(|(id, _, _, _)| *id == mount_id)
                                        {
                                            entry.1 = idx;
                                            entry.2 = x;
                                            entry.3 = w;
                                        } else {
                                            rects.push((mount_id, idx, x, w));
                                        }
                                    });
                                })
                                .child(child)
                        }),
                ),
        )
        // Edge-fade overlays on overflowing start / end edges when hasEdgeFade is true
        .child(
            view()
                .absolute()
                .top(px(0.))
                .bottom(px(0.))
                .w(px(12.))
                .pointer_events(PointerEvents::None)
                .accessibility_elements_hidden(true)
                .style_with(move |s| {
                    let rtl = effective_rtl();
                    let s = if rtl {
                        s.right(px(0.)).bg_linear_to_l()
                    } else {
                        s.left(px(0.)).bg_linear_to_r()
                    };
                    let bg = current_surface_background();
                    theme::transition_opacity(s, theme::MotionSpec::FAST)
                        .gradient_from(bg)
                        .gradient_to(bg.opacity(0.))
                        .opacity(if fade_start.get() { 1. } else { 0. })
                }),
        )
        .child(
            view()
                .absolute()
                .top(px(0.))
                .bottom(px(0.))
                .w(px(12.))
                .pointer_events(PointerEvents::None)
                .accessibility_elements_hidden(true)
                .style_with(move |s| {
                    let rtl = effective_rtl();
                    let s = if rtl {
                        s.left(px(0.)).bg_linear_to_r()
                    } else {
                        s.right(px(0.)).bg_linear_to_l()
                    };
                    let bg = current_surface_background();
                    theme::transition_opacity(s, theme::MotionSpec::FAST)
                        .gradient_from(bg)
                        .gradient_to(bg.opacity(0.))
                        .opacity(if fade_end.get() { 1. } else { 0. })
                }),
        )
        // Floating overlay Prev / Next pills inside the carousel edges
        .child(when(move || props.has_buttons.get(), move || {
            let prev_ctrl = prev_ctrl.clone();
            let next_ctrl = next_ctrl.clone();
            view()
                .absolute()
                .top(px(0.))
                .bottom(px(0.))
                .left(px(0.))
                .right(px(0.))
                .items_center()
                .justify_between()
                .px(px(5.))
                .pointer_events(PointerEvents::BoxNone)
                .style_with(|s| inline_row(s, effective_rtl()))
                .child(make_nav_pill(
                    NavSide::Start,
                    can_prev,
                    Box::new(move || prev_ctrl.scroll_by_page(-1)),
                ))
                .child(make_nav_pill(
                    NavSide::End,
                    can_next,
                    Box::new(move || next_ctrl.scroll_by_page(1)),
                ))
        }))
}
