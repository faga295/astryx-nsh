use crate::{ContentRenderer, NodeContent, SpacingStep};
use nsh_core::{geometry::Bounds, prelude::*};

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
    let measured = signal(Vec::<Option<f32>>::new());
    let gap = move || props.gap.get().points().0;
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
    let hidden = computed(move || {
        range.get().map(|visible| {
            all.with(|items| {
                items
                    .iter()
                    .filter(|v| !visible.contains(&(v.index as usize)))
                    .cloned()
                    .collect::<Vec<_>>()
            })
        })
    });
    let reported = stored(Vec::<OverflowItem>::new());
    effect(move || {
        if let Some(value) = hidden.get()
            && reported.get() != value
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
    // Each child is mounted exactly once. Folded children retain their intrinsic width
    // outside the visible flow, including size changes that would let them grow back.
    let content = view()
        .flex_row()
        .min_w(px(0.))
        .items_center()
        .overflow_hidden()
        .gap(move || px(gap()))
        .style_when(move || props.max_rows.get() > 1, |s| s.flex_wrap())
        .on_layout(move |b: &Bounds<Points>| {
            if props.behavior.get_untracked() == OverflowBehavior::ObserveSelf {
                available.set(Some(b.size.width.0));
            }
        })
        .child(dynamic(move || {
            props.overflow_renderer.get().map(|renderer| {
                view()
                    .absolute()
                    .invisible()
                    .accessibility_elements_hidden(true)
                    .on_layout(move |b: &Bounds<Points>| indicator_width.set(Some(b.size.width.0)))
                    .child(renderer.render_value(cx.__host(), "measureIndicator".into(), all.get()))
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
            measured.set(vec![None; entries.len()]);
            entries
                .into_iter()
                .enumerate()
                .map(|(index, entry)| {
                    view()
                        .flex_shrink(0.)
                        .style_when(
                            move || range.get().is_some_and(|r| !r.contains(&index)),
                            |s| s.absolute().invisible(),
                        )
                        .accessibility_elements_hidden(move || {
                            range.get().is_some_and(|r| !r.contains(&index))
                        })
                        .on_layout(move |b: &Bounds<Points>| {
                            let width = Some(b.size.width.0);
                            if measured
                                .with_untracked(|v| v.get(index).is_some_and(|w| *w != width))
                            {
                                measured.update(|v| v[index] = width);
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
        .on_layout(move |b: &Bounds<Points>| {
            if props.behavior.get_untracked() == OverflowBehavior::ObserveParent {
                available.set(Some(b.size.width.0));
            }
        })
        .child(content)
}
