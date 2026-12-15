use super::{TableColumn, TableWidthType, sticky::Pinned};
use nsh_core::{
    element::{StyleRefinement, layout_rtl, watch_scroll},
    geometry::Bounds,
    prelude::*,
    scroll::{KEY_LINE, KeyMove},
};
use std::{collections::HashSet, rc::Rc};

struct ColumnPositions {
    keys: Vec<SharedString>,
    edges: Rc<Vec<f32>>,
}

impl ColumnPositions {
    fn anchored_offset(&self, next: &Self, offset: f32) -> Option<f32> {
        if self.keys.is_empty() || offset <= 0. {
            return None;
        }
        let first = self.edges[1..]
            .partition_point(|&end| end <= offset)
            .min(self.keys.len() - 1);
        let pitch = self.edges[first + 1] - self.edges[first];
        let fraction = if pitch > 0. {
            ((offset - self.edges[first]) / pitch).clamp(0., 1.)
        } else {
            0.
        };
        // When the anchor disappears, keep its next surviving neighbour.
        // At the end of the table the previous survivor is the only neighbour.
        let positions: std::collections::HashMap<_, _> =
            next.keys.iter().enumerate().map(|(i, k)| (k, i)).collect();
        let index = self.keys[first..]
            .iter()
            .chain(self.keys[..first].iter().rev())
            .find_map(|key| positions.get(key).copied())?;
        Some(next.edges[index] + fraction * (next.edges[index + 1] - next.edges[index]))
    }
}

#[derive(Clone, Copy)]
pub(super) struct InlineViewport {
    element: ElementRef,
    previous: Stored<Option<ColumnPositions>>,
    negative: Stored<bool>,
    focus_return: Signal<bool>,
    measured: Signal<Option<f32>>,
    offset: Signal<f32>,
}

impl InlineViewport {
    pub(super) fn pinned_offset(self) -> Points {
        px(if layout_rtl() {
            -self.offset.get()
        } else {
            self.offset.get()
        })
    }

    pub(super) fn return_focus(self, source: ElementRef) {
        self.focus_return.set(true);
        self.element.focus_back(source);
    }

    pub(super) fn command_style(self, style: StyleRefinement) -> StyleRefinement {
        let style = style.translate_x(self.pinned_offset());
        match self.measured.get() {
            Some(width) => style.w(px(width)),
            None => style,
        }
    }

    pub fn new() -> Self {
        Self {
            element: element_ref(),
            previous: stored(None),
            negative: stored(false),
            focus_return: signal(false),
            measured: signal(None),
            offset: signal(0.),
        }
    }

    fn track(self, next: Option<ColumnPositions>) {
        let offset = self.offset.get_untracked();
        let adjusted = self.previous.with(|old| {
            let (old, next) = (old.as_ref()?, next.as_ref()?);
            if old.keys == next.keys && old.edges == next.edges {
                return None;
            }
            let width = self.measured.get_untracked()?;
            let end = (*next.edges.last()? - width).max(0.);
            let target = old.anchored_offset(next, offset)?.clamp(0., end);
            (target != offset).then_some(target)
        });
        self.previous.replace(next);
        if let Some(target) = adjusted {
            let signed = if self.negative.get() { -target } else { target };
            self.offset.set(target);
            after_answer(move || self.element.scroll_to(point(px(signed), px(0.)), false));
        }
    }

    pub fn scroll(
        self,
        width: impl Fn() -> Points + 'static,
        label: Prop<Option<SharedString>>,
        block_viewport: Option<ElementRef>,
        content: impl IntoElement,
    ) -> impl IntoElement {
        let content_width = computed(width);
        let focused = signal(false);
        let block_position = signal(ScrollEvent::default());
        let block_overflows = computed(move || {
            let e = block_position.get();
            e.size.height.0 > 0. && e.content_size.height > e.size.height
        });
        if let Some(block) = block_viewport {
            watch_scroll(move || block.node(), move |e| block_position.set(*e));
            // The named group owns focus. Its vertical viewport is a child,
            // so the host's usual lookup among focused ancestors cannot reach it.
            effect(move || {
                if focused.get() && block_overflows.get() {
                    for (key, movement) in [
                        ("up", KeyMove::Points(-KEY_LINE)),
                        ("down", KeyMove::Points(KEY_LINE)),
                        ("pageup", KeyMove::Pages(-1.)),
                        ("pagedown", KeyMove::Pages(1.)),
                        ("space", KeyMove::Pages(1.)),
                        ("shift+space", KeyMove::Pages(-1.)),
                        ("home", KeyMove::Start),
                        ("end", KeyMove::End),
                    ] {
                        on_key_with(
                            key,
                            KeyOptions {
                                for_focus: true,
                                ..Default::default()
                            },
                            move |_| {
                                let e = block_position.get_untracked();
                                let y = match movement {
                                    KeyMove::Points(delta) => e.offset.y + delta,
                                    KeyMove::Pages(n) => {
                                        e.offset.y + (e.size.height * 0.875).max(KEY_LINE) * n
                                    }
                                    KeyMove::Start => px(0.),
                                    KeyMove::End => {
                                        block.scroll_to_end(false);
                                        return;
                                    }
                                };
                                block.scroll_to(point(px(0.), y.max(px(0.))), false);
                            },
                        );
                    }
                }
            });
        }
        scroll()
            .role(AccessibilityRole::Group)
            .label(move || {
                label
                    .get()
                    .unwrap_or_else(|| super::local("Table", "表格").into())
            })
            .focusable(move || {
                focused.get()
                    || self.focus_return.get()
                    || block_overflows.get()
                    || self
                        .measured
                        .get()
                        .is_some_and(|w| content_width.get().0 > w)
            })
            .on_focus(move || focused.set(true))
            .on_blur(move || {
                focused.set(false);
                self.focus_return.set(false);
            })
            .focus_visible(|s| {
                s.outline(px(2.))
                    .outline_offset(px(-2.))
                    .outline_color(crate::theme::focus)
            })
            .element_ref(&self.element)
            .horizontal()
            .style_when(move || block_viewport.is_some(), |s| s.flex_1())
            .min_w(px(0.))
            .min_h(px(0.))
            .on_layout(move |b: &Bounds<Points>| self.measured.set(Some(b.size.width.0)))
            .on_scroll(move |e: &ScrollEvent| {
                self.negative.replace(e.offset.x.0 < 0.);
                self.offset.set(e.offset.x.0.abs());
                if e.size.width.0 > 0. {
                    self.measured.set(Some(e.size.width.0));
                }
            })
            .child(
                view()
                    .w(move || content_width.get())
                    .flex_shrink_0()
                    .style_when(move || block_viewport.is_some(), |s| s.h_full())
                    .child(content),
            )
    }
}

/// Prefix offsets at the table's minimum width. All flexible columns share one
/// scale, large enough for each of their declared floors at its own proportion.
fn offsets(columns: &[TableColumn]) -> Option<Vec<f32>> {
    let plan = super::widths::ColumnSpace::new(columns);
    let mut seen = HashSet::new();
    let mut edges = Vec::with_capacity(columns.len() + 1);
    let mut end = 0f64;
    edges.push(0.);
    for column in columns {
        let width = column.width.as_ref();
        if !seen.insert(&column.key)
            || width.is_some_and(|w| {
                !w.value.is_finite()
                    || w.value < 0.
                    || w.r#type == TableWidthType::Proportional
                        && (w.value == 0.
                            || w.min_width.is_some_and(|min| !min.is_finite() || min < 0.))
            })
        {
            return None;
        }
        end += plan.floor(width);
        if !(end as f32).is_finite() {
            return None;
        }
        edges.push(end as f32);
    }
    Some(edges)
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Part {
    Column(usize),
    Gap(usize, usize),
}

fn visible_columns(
    edges: &[f32],
    width: f32,
    offset: f32,
    keep: Option<usize>,
    pinned: Pinned,
) -> Vec<Part> {
    let count = edges.len() - 1;
    let total = edges[count];
    let left = offset.clamp(0., (total - width).max(0.));
    let visible_left = left + edges[pinned.start_count];
    let visible_right = left + width - (total - edges[pinned.end_start]);
    let start = edges[1..]
        .partition_point(|&end| end <= visible_left)
        .saturating_sub(2)
        .clamp(pinned.start_count, pinned.end_start);
    let end = (edges[..count].partition_point(|&start| start < visible_right) + 2)
        .clamp(start, pinned.end_start);
    let mut parts = Vec::new();
    let mut next = 0;
    let mut add = |index| {
        if next < index {
            parts.push(Part::Gap(next, index));
        }
        parts.push(Part::Column(index));
        next = index + 1;
    };
    for index in 0..pinned.start_count {
        add(index);
    }
    if let Some(index) = keep.filter(|&i| i >= pinned.start_count && i < start) {
        add(index);
    }
    for index in start..end {
        add(index);
    }
    if let Some(index) = keep.filter(|&i| i >= end && i < pinned.end_start) {
        add(index);
    }
    for index in pinned.end_start..count {
        add(index);
    }
    if next < count {
        parts.push(Part::Gap(next, count));
    }
    parts
}

#[derive(Clone)]
pub(super) struct Columns {
    columns: Rc<Vec<TableColumn>>,
    edges: Memo<Rc<Vec<f32>>>,
    resize: Option<super::resize::Resize>,
    window: Option<Memo<Vec<Part>>>,
    viewport_width: Memo<f32>,
    focused: Signal<Option<usize>>,
    offset: Signal<f32>,
    pinned: Pinned,
}

impl Columns {
    pub fn new(
        columns: Vec<TableColumn>,
        viewport: InlineViewport,
        seed: Option<f32>,
        admitted: bool,
        pinned: Pinned,
        resize_config: Option<Memo<Option<super::UseTableColumnResizeConfig>>>,
    ) -> Self {
        let edges = offsets(&columns);
        let can_window =
            edges.is_some() && admitted && seed.is_some_and(|w| w.is_finite() && w > 0.);
        let edges = Rc::new(edges.unwrap_or_default());

        let viewport_width = computed(move || {
            viewport
                .measured
                .get()
                .filter(|w| *w > 0.)
                .unwrap_or_else(|| seed.unwrap_or_default().max(0.))
        });
        let columns = Rc::new(columns);
        let resize = resize_config.map(|cfg| {
            super::resize::Resize::new(columns.clone(), cfg, viewport_width, viewport.offset)
        });
        let model = resize.clone();
        let edges = computed(move || {
            model
                .as_ref()
                .map_or_else(|| edges.clone(), |m| Rc::new(m.edges()))
        });
        let keys = columns.iter().map(|c| c.key.clone()).collect::<Vec<_>>();
        effect(move || {
            viewport.track(can_window.then(|| ColumnPositions {
                keys: keys.clone(),
                edges: edges.get(),
            }))
        });
        let focused = signal(None);
        let window = can_window.then(|| {
            let edges = edges.clone();
            computed(move || {
                visible_columns(
                    &edges.get(),
                    viewport_width.get(),
                    viewport.offset.get(),
                    focused.get(),
                    pinned,
                )
            })
        });
        Self {
            columns,
            resize,
            edges,
            window,
            viewport_width,
            focused,
            offset: viewport.offset,
            pinned,
        }
    }

    pub fn resize_surface(&self) -> Option<(Signal<f32>, Signal<bool>)> {
        self.resize.as_ref().map(|r| (r.height, r.over_header))
    }

    pub fn can_window(&self) -> bool {
        self.window.is_some()
    }

    pub fn len(&self) -> usize {
        self.columns.len()
    }

    pub fn width(&self) -> impl Fn() -> Points + 'static {
        let edges = self.edges;
        let measured = self.viewport_width;
        move || {
            px(edges
                .with(|e| e.last().copied().unwrap_or_default())
                .max(measured.get()))
        }
    }

    fn place_cell(
        &self,
        index: usize,
        cell: nsh_core::element::View,
        highlight: Option<Memo<bool>>,
    ) -> nsh_core::element::View {
        let edges = self.edges;
        if edges.with_untracked(|e| e.is_empty()) {
            return cell;
        }
        let total = move || edges.with(|e| e.last().copied().unwrap_or_default());
        let width = move || px(edges.with(|e| e[index + 1] - e[index]));
        let resizing = self.resize.is_some();
        let measured = self.viewport_width;
        let cell = cell.style_when(
            move || resizing || measured.get() < total(),
            move |style| style.w(width).min_w(width).flex_grow(0.).flex_shrink_0(),
        );
        let leading = index < self.pinned.start_count;
        if !leading && index < self.pinned.end_start {
            return cell;
        }
        let offset = self.offset;
        cell.bg(move || {
            if highlight.is_some_and(|s| s.get()) {
                super::selection::highlight_color()
            } else {
                crate::theme::surface()
            }
        })
        .z_index(if leading { 2 } else { 1 })
        .translate_x(move || {
            let overflow = (total() - measured.get()).max(0.);
            let x = offset.get().clamp(0., overflow);
            let delta = if leading { x } else { x - overflow };
            px(if layout_rtl() { -delta } else { delta })
        })
    }

    fn render_cell(
        &self,
        i: usize,
        header: bool,
        reference: Option<ElementRef>,
        cell: nsh_core::element::View,
        highlight: Option<Memo<bool>>,
    ) -> nsh_core::element::View {
        let cell = if let Some(resize) = &self.resize {
            if header {
                resize.header(
                    i,
                    cell,
                    self.viewport_width,
                    reference.unwrap_or_else(element_ref),
                )
            } else {
                resize.body_cell(i, cell, self.viewport_width)
            }
        } else {
            cell
        };
        self.place_cell(i, cell, highlight)
    }

    pub fn cells(
        &self,
        header: bool,
        highlight: Option<Memo<bool>>,
        render: impl Fn(usize, &TableColumn) -> nsh_core::element::View + 'static,
    ) -> Vec<AnyElement> {
        let Some(window) = self.window else {
            return self
                .columns
                .iter()
                .enumerate()
                .map(|(i, c)| {
                    self.render_cell(i, header, None, render(i, c), highlight)
                        .into_element()
                })
                .collect();
        };
        let this = self.clone();
        vec![each(
            move || window.get(),
            |part| match *part {
                Part::Gap(start, _) => (true, start),
                Part::Column(index) => (false, index),
            },
            move |part, _| match part.get_untracked() {
                Part::Gap(_, _) => {
                    let edges = this.edges.clone();
                    view()
                        .accessibility_elements_hidden(true)
                        .flex_shrink_0()
                        .w(move || {
                            let Part::Gap(start, end) = part.get() else {
                                unreachable!()
                            };
                            px(edges.with(|e| e[end] - e[start]))
                        })
                }
                Part::Column(index) => {
                    let observe_focus =
                        header || this.columns[index].key.as_ref() == super::selection::KEY;
                    let reference = observe_focus.then(element_ref);
                    let cell = this.render_cell(
                        index,
                        header,
                        reference,
                        render(index, &this.columns[index]),
                        highlight,
                    );
                    let Some(element) = reference else {
                        return cell;
                    };
                    // Keep the focused header or selection column inside the virtual window.
                    let focused = this.focused;
                    element.on_focus_in(move || focused.set(Some(index)));
                    element.on_focus_out(move || {
                        if focused.get_untracked() == Some(index) {
                            focused.set(None);
                        }
                    });
                    cell.element_ref(&element)
                }
            },
        )]
    }
}
