use crate::{ContentRenderer, NodeContent, SpacingStep};
use nsh_core::{PointerEvents, geometry::Bounds, prelude::*};

#[derive(Clone, Copy, Debug, Default, PartialEq, PropEnum)]
pub enum OverflowCollapseFrom {
    Start,
    #[default]
    End,
}
#[derive(Clone, Copy, Debug, Default, PartialEq, PropEnum)]
pub enum OverflowBehavior {
    #[default]
    ObserveSelf,
    ObserveParent,
}
#[derive(Clone, Debug, PartialEq, JsObject)]
pub struct OverflowItem {
    pub index: u32,
    pub child: NodeContent,
}
#[derive(Clone, Debug, PartialEq, Props)]
pub struct OverflowListProps {
    pub children: Prop<NodeContent>,
    #[prop(default=SpacingStep::from(2.))]
    pub gap: Prop<SpacingStep>,
    #[prop(default)]
    pub min_visible_items: Prop<u32>,
    pub max_visible_items: Prop<Option<u32>>,
    #[prop(default = 1u32)]
    pub max_rows: Prop<u32>,
    #[prop(default)]
    pub collapse_from: Prop<OverflowCollapseFrom>,
    #[prop(default)]
    pub behavior: Prop<OverflowBehavior>,
    pub overflow_renderer: Prop<Option<ContentRenderer<Vec<OverflowItem>>>>,
}
#[derive(Clone, Debug, PartialEq, Event)]
pub enum OverflowListEvent {
    #[args(event)]
    OverflowChange(Vec<OverflowItem>),
}

/// Simulate the same greedy row breaks as flex-wrap, reserving the indicator only when items fold.
fn visible_range(
    widths: &[f32],
    available: f32,
    gap: f32,
    rows: usize,
    min: usize,
    max: usize,
    from: OverflowCollapseFrom,
    indicator: Option<f32>,
) -> std::ops::Range<usize> {
    let n = widths.len();
    let floor = min.min(n);
    let cap = max.max(floor).min(n);
    let range = |count: usize| {
        if from == OverflowCollapseFrom::End {
            0..count
        } else {
            (n - count)..n
        }
    };
    let fits = |count: usize| {
        let indicator = indicator.filter(|_| count < n);
        let before = indicator.filter(|_| from == OverflowCollapseFrom::Start);
        let after = indicator.filter(|_| from == OverflowCollapseFrom::End);
        let mut row = 1usize;
        let mut used = None;
        for w in before
            .into_iter()
            .chain(widths[range(count)].iter().copied())
            .chain(after)
        {
            if w > available + 0.01 {
                return false;
            }
            used = Some(match used {
                Some(prev) if prev + gap + w > available + 0.01 => {
                    row += 1;
                    if row > rows.max(1) {
                        return false;
                    }
                    w
                }
                Some(prev) => prev + gap + w,
                None => w,
            });
        }
        true
    };
    // The unfolded row has no indicator and can fit even when the previous count does not.
    if fits(cap) {
        return range(cap);
    }
    let mut low = floor;
    let mut high = cap;
    while low < high {
        let mid = low + (high - low).div_ceil(2);
        if fits(mid) {
            low = mid;
        } else {
            high = mid - 1;
        }
    }
    range(low)
}
fn items(content: NodeContent, all: &mut Vec<OverflowItem>) {
    match content {
        NodeContent::List(children) => {
            for child in children {
                items(child, all);
            }
        }
        NodeContent::Empty | NodeContent::Bool(_) => {}
        child => all.push(OverflowItem {
            index: all.len() as u32,
            child,
        }),
    }
}
/// Fold a horizontal list when the measured items no longer fit the available rows.
#[component]
pub fn OverflowList(props: OverflowListProps, cx: Scope<OverflowListEvent>) -> impl IntoElement {
    let all = computed(move || {
        let mut result = vec![];
        items(props.children.get(), &mut result);
        result
    });
    let available = signal(None::<f32>);
    let indicator_width = signal(None::<f32>);
    let measure_indicator_needed = signal(true);
    let measured = signal(Vec::<Option<f32>>::new());
    let measured_heights = signal(Vec::<Option<f32>>::new());
    let last_range = signal(None::<std::ops::Range<usize>>);
    let gap = move || props.gap.get().points().0;

    // Re-measure the indicator whenever the item count or overflow renderer changes,
    // keeping the prior width cached so folded items never flash visible.
    effect(move || {
        let _ = all.with(Vec::len);
        let has_renderer = props.overflow_renderer.get().is_some();
        if has_renderer {
            measure_indicator_needed.set(true);
        } else {
            indicator_width.set(None);
            measure_indicator_needed.set(false);
        }
    });

    let range = computed(move || {
        let count = all.with(Vec::len);
        let sizes = measured.get();
        let Some(width) = available.get() else {
            return None;
        };
        if sizes.len() != count {
            return None;
        }
        let sizes = sizes.into_iter().collect::<Option<Vec<_>>>()?;
        let indicator = if props.overflow_renderer.get().is_some() {
            Some(indicator_width.get()?)
        } else {
            None
        };
        Some(visible_range(
            &sizes,
            width,
            gap(),
            props.max_rows.get() as usize,
            props.min_visible_items.get() as usize,
            props.max_visible_items.get().map_or(count, |v| v as usize),
            props.collapse_from.get(),
            indicator,
        ))
    });
    effect(move || {
        if let Some(r) = range.get() {
            last_range.set(Some(r));
        }
    });
    // Preserve the last measured visible range during transient re-measurement after
    // children updates so folded items never flash visible for a frame.
    let display_range = computed(move || {
        let count = all.with(Vec::len);
        range.get().or_else(|| {
            last_range.get().map(|r| {
                let start = r.start.min(count);
                let end = r.end.min(count).max(start);
                start..end
            })
        })
    });
    let hidden = computed(move || {
        display_range.get().map(|visible| {
            all.with(|items| {
                items
                    .iter()
                    .filter(|v| !visible.contains(&(v.index as usize)))
                    .cloned()
                    .collect::<Vec<_>>()
            })
        })
    });
    let has_overflow = computed(move || hidden.get().is_some_and(|h| !h.is_empty()));
    let row_height = computed(move || {
        measured_heights
            .get()
            .into_iter()
            .flatten()
            .fold(0.0_f32, f32::max)
    });
    let unfolded_width = computed(move || {
        let sizes = measured.get().into_iter().collect::<Option<Vec<_>>>()?;
        if sizes.is_empty() {
            return None;
        }
        let g = gap();
        let total = sizes.iter().copied().sum::<f32>() + g * (sizes.len().saturating_sub(1) as f32);
        Some(total)
    });
    let collapsed_floor = computed(move || {
        let sizes = measured.get().into_iter().collect::<Option<Vec<_>>>()?;
        let min_vis = (props.min_visible_items.get() as usize).min(sizes.len());
        let g = gap();
        let ind = props
            .overflow_renderer
            .get()
            .and_then(|_| indicator_width.get())
            .unwrap_or(0.);
        let slice = if props.collapse_from.get() == OverflowCollapseFrom::End {
            &sizes[..min_vis]
        } else {
            &sizes[sizes.len().saturating_sub(min_vis)..]
        };
        let items_w: f32 = slice.iter().copied().sum();
        let pieces = slice.len() + usize::from(ind > 0.);
        let floor = items_w + ind + g * (pieces.saturating_sub(1) as f32);
        let full = unfolded_width.get().unwrap_or(floor);
        Some(floor.min(full))
    });
    let reported = stored(Vec::<OverflowItem>::new());
    effect(move || {
        if let Some(value) = range.get().map(|visible| {
            all.with(|items| {
                items
                    .iter()
                    .filter(|v| !visible.contains(&(v.index as usize)))
                    .cloned()
                    .collect::<Vec<_>>()
            })
        }) && reported.get() != value
        {
            reported.replace(value.clone());
            cx.emit(OverflowListEvent::OverflowChange(value));
        }
    });
    let indicator = move |side| {
        dynamic(move || {
            let Some(renderer) = props.overflow_renderer.get() else {
                return view().hidden().into_element();
            };
            if props.collapse_from.get() != side {
                return view().hidden().into_element();
            }
            match hidden.get() {
                Some(items) if !items.is_empty() => {
                    renderer.render_value(cx.__host(), "overflowIndicator".into(), items)
                }
                _ => view().hidden().into_element(),
            }
        })
    };
    let is_multi_row = move || props.max_rows.get() > 1;
    let observe_parent = move || props.behavior.get() == OverflowBehavior::ObserveParent;

    // Each child is mounted exactly once. Folded children retain their intrinsic width
    // outside the visible flow, including size changes that would let them grow back.
    let content = view()
        .relative()
        .flex_row()
        .min_w(px(0.))
        .overflow_hidden()
        .gap(move || px(gap()))
        .style_with(move |mut s| {
            if is_multi_row() {
                s = s.flex_wrap().content_start();
                let rh = row_height.get();
                let rows = props.max_rows.get().max(1);
                if rh > 0. {
                    let cap = rh * (rows as f32) + gap() * ((rows - 1) as f32);
                    s = s.max_h(px(cap));
                }
            } else {
                s = s.items_center();
                if let Some(floor) = collapsed_floor.get()
                    && floor > 0.
                {
                    s = s.min_w(px(floor));
                }
            }
            if observe_parent() && has_overflow.get() {
                s = s.w(relative(1.));
            }
            s
        })
        .on_layout(move |b: &Bounds<Points>| {
            if props.behavior.get_untracked() == OverflowBehavior::ObserveSelf {
                available.set(Some(b.size.width.0));
            }
        })
        .child(dynamic(move || {
            if !measure_indicator_needed.get() {
                return None;
            }
            props.overflow_renderer.get().map(|renderer| {
                view()
                    .absolute()
                    .h(px(0.))
                    .overflow_hidden()
                    .invisible()
                    .pointer_events(PointerEvents::None)
                    .accessibility_elements_hidden(true)
                    .focusable(false)
                    .child(
                        view()
                            .flex_row()
                            .items_center()
                            .on_layout(move |b: &Bounds<Points>| {
                                if b.size.width.0 > 0. {
                                    indicator_width.set(Some(b.size.width.0));
                                    measure_indicator_needed.set(false);
                                }
                            })
                            .child(renderer.render_value(
                                cx.__host(),
                                "measureIndicator".into(),
                                all.get(),
                            )),
                    )
            })
        }))
        .child(dynamic(move || {
            if props.overflow_renderer.get().is_some() {
                Some(indicator(OverflowCollapseFrom::Start))
            } else {
                None
            }
        }))
        .child(dynamic(move || {
            let entries = all.get();
            let count = entries.len();
            untracked(|| {
                measured.update(|v| {
                    v.resize(count, None);
                });
                measured_heights.update(|v| {
                    v.resize(count, None);
                });
            });
            entries
                .into_iter()
                .enumerate()
                .map(|(index, entry)| {
                    let is_folded = move || display_range.get().is_some_and(|r| !r.contains(&index));
                    view()
                        .flex_shrink(0.)
                        .style_when(is_folded, |s| s.absolute().invisible())
                        .pointer_events(move || {
                            if is_folded() {
                                PointerEvents::None
                            } else {
                                PointerEvents::Auto
                            }
                        })
                        .accessibility_elements_hidden(is_folded)
                        .on_layout(move |b: &Bounds<Points>| {
                            let width = Some(b.size.width.0);
                            let height = Some(b.size.height.0);
                            if measured
                                .with_untracked(|v| v.get(index).is_some_and(|w| *w != width))
                            {
                                measured.update(|v| {
                                    if index < v.len() {
                                        v[index] = width;
                                    }
                                });
                            }
                            if measured_heights
                                .with_untracked(|v| v.get(index).is_some_and(|h| *h != height))
                            {
                                measured_heights.update(|v| {
                                    if index < v.len() {
                                        v[index] = height;
                                    }
                                });
                            }
                        })
                        .child(entry.child.render(cx.__host(), format!("child:{index}")))
                })
                .collect::<Vec<_>>()
        }))
        .child(dynamic(move || {
            if props.overflow_renderer.get().is_some() {
                Some(indicator(OverflowCollapseFrom::End))
            } else {
                None
            }
        }));
    view()
        .min_w(px(0.))
        .max_w(relative(1.))
        .style_with(move |mut s| {
            if observe_parent() {
                s = s.flex_1().w(relative(1.));
                if !is_multi_row()
                    && let Some(floor) = collapsed_floor.get()
                    && floor > 0.
                {
                    s = s.min_w(px(floor));
                }
            } else if !is_multi_row()
                && let Some(floor) = collapsed_floor.get()
                && floor > 0.
            {
                s = s.min_w(px(floor));
            }
            s
        })
        .on_layout(move |b: &Bounds<Points>| {
            if props.behavior.get_untracked() == OverflowBehavior::ObserveParent {
                available.set(Some(b.size.width.0));
            }
        })
        .child(content)
}
