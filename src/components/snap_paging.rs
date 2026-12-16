//! `SnapPaging`: iOS-style snap paging on a row's snap stops.
//!
//! Mirrors upstream `SnapPaging.ts` and `snapPagingValue.ts` on NSH's
//! animation runtime: stops come from each item's start edge clamped to the
//! row's travel, view pages land on the item start edge nearest one viewport
//! on, and a release pages one view (or one item) at a time. The controller
//! binds an `x` animated value to the track's translation and can be driven
//! by button actions or touch/pan callbacks.
//!
//! Pure helpers (`nearest_stop`, `view_pages`, `snap_pages`,
//! `page_for_release`, `items_span`) carry the geometry and release policy so
//! Rust and TSX callers share one source of truth.

use super::callback::SyncCallbackProp;
use super::utility_support::{AnimatedValueHandle, SpringCurve, dev_warn, finite_f32};
use nsh_core::{
    element::{
        AnimatedValue as CoreAnimatedValue, JsObject, PropEnum, Spring, reduce_motion, spawn,
    },
    prelude::*,
    time::Instant,
};
use std::cell::RefCell;
use std::rc::Rc;

/// Released at least this fast (points/s), the row pages in the direction of
/// the velocity, from any content position. Matches upstream UIKit paging's
/// `release.advanceSpeed`.
pub const PAGING_ADVANCE_SPEED: f32 = 300.0;
/// A settle velocity slower than this (points/s) is zeroed, so the settle
/// starts at rest. Matches upstream `release.velocityFloor`.
pub const PAGING_VELOCITY_FLOOR: f32 = 225.0;
/// Slower releases settle on the page nearest the content position; past half
/// a page, the next one. Matches upstream `release.commitFraction`.
pub const PAGING_COMMIT_FRACTION: f32 = 0.5;
/// A release travels at most this many pages from the page it started on.
pub const PAGING_MAX_PAGES_FROM_START: u32 = 1;

// Derived from upstream's paging integrator:
//   v = (v + (to - x) * springPull) * friction; x += v  (960 steps/s)
// equivalent continuous spring: w0^2 ~= 254.8, damping ~= 28.43 (zeta ~= 0.89).
const PAGING_STIFFNESS: f32 = 254.8;
const PAGING_DAMPING: f32 = 28.43;
const PAGING_MASS: f32 = 1.0;

/// What one flick moves.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum SnapPageMode {
    /// One view: land on the item start edge nearest one viewport on.
    #[default]
    #[prop(rename = "view")]
    View,
    /// One item.
    #[prop(rename = "item")]
    Item,
}

/// One item's box along the row's leading edge, in points.
#[derive(Debug, Clone, Copy, PartialEq, JsObject)]
pub struct SnapPagingItem {
    /// Start edge from the row's leading edge.
    pub start: f32,
    /// End edge from the row's leading edge.
    pub end: f32,
}

/// The stops a row snaps on, and the items native snap skips at the end page.
#[derive(Debug, Clone, Default, PartialEq, JsObject)]
pub struct SnapPages {
    /// One stop per page, ascending.
    pub stops: Vec<f32>,
    /// Item indices skipped by the end page's rule.
    pub skipped: Vec<u32>,
}

/// Options of `createSnapPaging`.
#[derive(Debug, Clone, Default, PartialEq, JsObject)]
pub struct SnapPagingOptions {
    /// What one flick moves. `'view'` moves one view and lands on the item
    /// start edge nearest one viewport on; `'item'` moves one item. Defaults
    /// to `'view'`.
    pub pages: Option<SnapPageMode>,
    /// Initial number of items, used with the other initial geometry fields.
    pub item_count: Option<u32>,
    /// Initial uniform item width in points.
    pub item_width: Option<f32>,
    /// Gap between items in points. Defaults to 0.
    pub gap: Option<f32>,
    /// Row's visible width in points.
    pub viewport_width: Option<f32>,
    /// Row's leading inset in points. Defaults to 0.
    pub padding_start: Option<f32>,
    /// Row's trailing inset in points. Defaults to 0.
    pub padding_end: Option<f32>,
    /// Called when the target page changes.
    pub on_page_change: Option<SyncCallbackProp<u32>>,
    /// Called when a page move comes to rest.
    pub on_settle: Option<SyncCallbackProp<u32>>,
}

/// The stop nearest `at`, or `at` itself when the row has no stops.
pub fn nearest_stop(stops: &[f32], at: f32) -> f32 {
    stops
        .iter()
        .copied()
        .fold(stops.first().copied().unwrap_or(at), |best, stop| {
            if (stop - at).abs() < (best - at).abs() {
                stop
            } else {
                best
            }
        })
}

fn nearest_stop_index(stops: &[f32], at: f32) -> usize {
    if stops.is_empty() {
        return 0;
    }
    let mut best = 0;
    let mut best_distance = f32::INFINITY;
    for (index, stop) in stops.iter().enumerate() {
        let distance = (*stop - at).abs();
        if distance < best_distance {
            best = index;
            best_distance = distance;
        }
    }
    best
}

/// The view pages from stop `anchor`. Each lies on the stop nearest one view
/// on from the last, and at least one stop on.
pub fn view_pages(stops: &[f32], anchor: usize, width: f32) -> Vec<f32> {
    if stops.is_empty() {
        return vec![0.0];
    }
    let anchor = anchor.min(stops.len() - 1);
    let nearest = |to: f32| -> usize {
        let mut best = 0;
        for index in 1..stops.len() {
            if (stops[index] - to).abs() < (stops[best] - to).abs() {
                best = index;
            }
        }
        best
    };
    let width = if width.is_finite() && width > 0.0 {
        width
    } else {
        1.0
    };
    let mut pages = vec![stops[anchor]];
    let mut i = anchor;
    while i < stops.len() - 1 {
        i = nearest(stops[i] + width).max(i + 1);
        pages.push(stops[i]);
    }
    let mut i = anchor;
    while i > 0 {
        i = nearest(stops[i] - width).min(i - 1);
        pages.insert(0, stops[i]);
    }
    pages
}

/// The scale a scaled ancestor gives the row's rects: the rect's width over
/// the row's layout width. Scroll offsets do not have it.
pub fn row_scale(layout_width: f32, rect_width: f32) -> f32 {
    if layout_width > 0.0 && rect_width > 0.0 {
        rect_width / layout_width
    } else {
        1.0
    }
}

/// How far the row's items reach, start to end, in the row's layout pixels.
pub fn items_span(items: &[SnapPagingItem], scale: f32) -> f32 {
    if items.is_empty() {
        return 0.0;
    }
    let scale = if scale.is_finite() && scale > 0.0 {
        scale
    } else {
        1.0
    };
    let mut start = f32::INFINITY;
    let mut end = f32::NEG_INFINITY;
    for item in items {
        start = start.min(item.start / scale);
        end = end.max(item.end / scale);
    }
    (end - start).max(0.0)
}

/// The row's stops, one per page. Stops closer than half a point are one stop.
/// The end's page is the page that the end rounds to: a stop within half its
/// preceding step of the end is that page, which rests where the row ends.
/// Native snap skips the items of that stop (`skipped`).
pub fn snap_pages(
    items: &[SnapPagingItem],
    shown: f32,
    end: f32,
    padding_start: f32,
) -> SnapPages {
    let end = end.max(0.0);
    let mut stops: Vec<f32> = Vec::new();
    let mut owners: Vec<Vec<u32>> = Vec::new();
    for (index, item) in items.iter().enumerate() {
        let stop = (item.start + shown - padding_start).clamp(0.0, end);
        if stops.is_empty() || stop > *stops.last().unwrap_or(&0.0) + 0.5 {
            stops.push(stop);
            owners.push(vec![index as u32]);
        } else if let Some(owner) = owners.last_mut() {
            owner.push(index as u32);
        }
    }
    let n = stops.len();
    if n >= 3
        && stops[n - 1] >= end - 0.5
        && stops[n - 1] - stops[n - 2] < (stops[n - 2] - stops[n - 3]) / 2.0
    {
        let skipped = owners.remove(n - 2);
        stops.remove(n - 2);
        return SnapPages { stops, skipped };
    }
    if stops.is_empty() {
        stops.push(0.0);
    }
    SnapPages {
        stops,
        skipped: Vec::new(),
    }
}

/// The page a release settles on. Applies upstream UIKit's paging rule:
/// - a release at `PAGING_ADVANCE_SPEED` or faster is a flick and moves one
///   page in the direction of the velocity;
/// - a slower release settles on the page nearest the content position;
/// - a release whose velocity points back toward the start page returns there;
/// - the target is never more than one page from the start page.
pub fn page_for_release(
    pages: &[f32],
    position: f32,
    velocity: f32,
    start_index: usize,
) -> usize {
    if pages.is_empty() {
        return 0;
    }
    let from = start_index.min(pages.len() - 1);
    let velocity = if velocity.is_finite() { velocity } else { 0.0 };
    let absolute_velocity = velocity.abs();
    let reach = PAGING_MAX_PAGES_FROM_START as usize;
    let first = from.saturating_sub(reach);
    let last = (from + reach).min(pages.len() - 1);

    let mut target = nearest_page_in(pages, position, first, last);
    if absolute_velocity >= PAGING_ADVANCE_SPEED {
        target = if velocity > 0.0 {
            (from + 1).min(last)
        } else {
            from.saturating_sub(1).max(first)
        };
    } else if absolute_velocity > 0.0 {
        let start = pages[from];
        // A release moving back toward the page the drag started on settles
        // there, at any travel.
        if (velocity > 0.0 && start > position) || (velocity < 0.0 && start < position) {
            target = from;
        } else if absolute_velocity >= PAGING_VELOCITY_FLOOR {
            target = nearest_page_in(pages, position, first, last);
        }
    }
    target.clamp(first, last)
}

fn nearest_page_in(pages: &[f32], position: f32, first: usize, last: usize) -> usize {
    let mut best = first;
    let mut best_distance = f32::INFINITY;
    for index in first..=last {
        let distance = (pages[index] - position).abs();
        if distance < best_distance {
            best = index;
            best_distance = distance;
        }
    }
    best
}

#[derive(Clone, Copy, Debug)]
enum PagingMotion {
    Rest(f32),
    Spring(SpringCurve),
}

impl PagingMotion {
    fn sample(&self, now: Instant) -> f32 {
        match self {
            Self::Rest(value) => *value,
            Self::Spring(curve) => curve.sample(now).0,
        }
    }
}

struct PagingState {
    mode: SnapPageMode,
    items: Vec<SnapPagingItem>,
    view_width: f32,
    travel: f32,
    padding_start: f32,
    position: f32,
    target_position: f32,
    target_index: usize,
    anchor: usize,
    start_index: usize,
    start_position: f32,
    dragging: bool,
    motion: PagingMotion,
    generation: u64,
    destroyed: bool,
}

impl PagingState {
    fn stops(&self) -> Vec<f32> {
        self.layout_stops()
    }

    fn layout_stops(&self) -> Vec<f32> {
        snap_pages(&self.items, 0.0, self.travel, self.padding_start).stops
    }

    fn pages_from_stops(&self, stops: &[f32]) -> Vec<f32> {
        match self.mode {
            SnapPageMode::Item => stops.to_vec(),
            SnapPageMode::View => {
                let anchor = self.anchor.min(stops.len().saturating_sub(1));
                view_pages(stops, anchor, self.view_width.max(1.0))
            }
        }
    }

    fn pages(&self) -> Vec<f32> {
        let stops = self.layout_stops();
        self.pages_from_stops(&stops)
    }
}

/// Snap paging for a row of snap items, made by `createSnapPaging`.
#[class]
#[derive(Clone)]
pub struct SnapPaging {
    x: CoreAnimatedValue,
    on_page_change: Option<SyncCallbackProp<u32>>,
    on_settle: Option<SyncCallbackProp<u32>>,
    state: Rc<RefCell<PagingState>>,
}

fn notify(callback: &Option<SyncCallbackProp<u32>>, page: usize, label: &'static str) {
    let Some(callback) = callback.clone() else {
        return;
    };
    spawn(async move {
        if let Err(error) = callback.call(page as u32).await {
            dev_warn(label, &error);
        }
    });
}

fn paging_spring(velocity: f32) -> Spring {
    Spring {
        stiffness: PAGING_STIFFNESS,
        damping: PAGING_DAMPING,
        mass: PAGING_MASS,
        velocity: Some(velocity),
        frame_rate: None,
    }
}

impl SnapPaging {
    fn position_now(&self) -> f32 {
        let state = self.state.borrow();
        if state.destroyed {
            return state.position;
        }
        state.motion.sample(Instant::now())
    }

    fn sync_x(&self, position: f32) {
        self.x.set(-position);
    }

    fn nearest_page(&self, pages: &[f32], position: f32) -> usize {
        if pages.is_empty() {
            return 0;
        }
        nearest_page_in(pages, position, 0, pages.len() - 1)
    }

    fn settle(&self, target_position: f32, target_index: usize, velocity: f32) {
        let now = Instant::now();
        let (from, generation, animated) = {
            let mut state = self.state.borrow_mut();
            if state.destroyed {
                return;
            }
            let from = state.motion.sample(now);
            state.generation = state.generation.wrapping_add(1);
            let generation = state.generation;
            state.dragging = false;
            state.target_position = target_position;
            state.target_index = target_index;
            let animated = !reduce_motion() && (target_position - from).abs() > 0.01;
            if animated {
                state.motion = PagingMotion::Spring(SpringCurve::new(
                    from,
                    target_position,
                    velocity,
                    now,
                    PAGING_STIFFNESS,
                    PAGING_DAMPING,
                    PAGING_MASS,
                ));
            } else {
                state.motion = PagingMotion::Rest(target_position);
                state.position = target_position;
            }
            (from, generation, animated)
        };
        let _ = from;
        if !animated {
            self.sync_x(target_position);
            notify(&self.on_settle, target_index, "createSnapPaging onSettle");
            return;
        }
        let spring = paging_spring(velocity);
        let end = self.x.spring(-target_position, spring);
        let this = self.clone();
        spawn(async move {
            let finished = end.await;
            let expired = {
                let state = this.state.borrow();
                !finished || state.destroyed || state.generation != generation
            };
            if !expired {
                {
                    let mut state = this.state.borrow_mut();
                    state.position = target_position;
                    state.motion = PagingMotion::Rest(target_position);
                }
                notify(&this.on_settle, target_index, "createSnapPaging onSettle");
            }
        });
    }

    fn move_to_page(&self, index: usize, animated: bool, velocity: f32) {
        let (pages, previous_target) = {
            let state = self.state.borrow();
            (state.pages(), state.target_index)
        };
        if pages.is_empty() {
            return;
        }
        let target_index = index.min(pages.len() - 1);
        let target_position = pages[target_index];
        {
            let mut state = self.state.borrow_mut();
            if state.destroyed {
                return;
            }
            state.anchor = nearest_stop_index(&state.layout_stops(), target_position);
            state.target_index = target_index;
        }
        if previous_target != target_index {
            notify(
                &self.on_page_change,
                target_index,
                "createSnapPaging onPageChange",
            );
        }
        if animated {
            self.settle(target_position, target_index, velocity);
        } else {
            {
                let mut state = self.state.borrow_mut();
                state.generation = state.generation.wrapping_add(1);
                state.dragging = false;
                state.motion = PagingMotion::Rest(target_position);
                state.position = target_position;
                state.target_position = target_position;
                state.target_index = target_index;
            }
            self.sync_x(target_position);
            notify(&self.on_settle, target_index, "createSnapPaging onSettle");
        }
    }
}

#[class]
impl SnapPaging {
    /// Replaces the row's item geometry: each item's width in points, the gap
    /// between items, the row's visible width and its padding insets.
    pub fn set_layout(
        &self,
        item_widths: Vec<f32>,
        gap: f32,
        viewport_width: f32,
        padding_start: f32,
        padding_end: f32,
    ) {
        let gap = finite_f32(gap).unwrap_or(0.0).max(0.0);
        let viewport_width = finite_f32(viewport_width).unwrap_or(0.0).max(0.0);
        let padding_start = finite_f32(padding_start).unwrap_or(0.0).max(0.0);
        let padding_end = finite_f32(padding_end).unwrap_or(0.0).max(0.0);
        let mut items = Vec::with_capacity(item_widths.len());
        let mut cursor = padding_start;
        for (index, width) in item_widths.into_iter().enumerate() {
            let width = finite_f32(width).unwrap_or(0.0).max(0.0);
            if index > 0 {
                cursor += gap;
            }
            items.push(SnapPagingItem {
                start: cursor,
                end: cursor + width,
            });
            cursor += width;
        }
        let content_width = if items.is_empty() {
            0.0
        } else {
            items
                .last()
                .map(|item| item.end)
                .unwrap_or(0.0)
                + padding_end
        };
        let travel = (content_width - viewport_width).max(0.0);
        let mut state = self.state.borrow_mut();
        if state.destroyed {
            return;
        }
        state.items = items;
        state.view_width = viewport_width.max(1.0);
        state.travel = travel;
        state.padding_start = padding_start;
        let pages = state.pages();
        let clamped_position = state.position.clamp(0.0, travel);
        state.position = clamped_position;
        state.target_position = state.target_position.clamp(0.0, travel);
        state.motion = PagingMotion::Rest(clamped_position);
        if !pages.is_empty() {
            state.target_index = state.target_index.min(pages.len() - 1);
            let stops = state.layout_stops();
            state.anchor = nearest_stop_index(&stops, state.position);
        }
        drop(state);
        self.x.set(-clamped_position);
    }

    /// Updates the page size used by a flick. A new value applies from the
    /// next flick.
    pub fn set_pages(&self, pages: SnapPageMode) {
        let mut state = self.state.borrow_mut();
        if state.destroyed {
            return;
        }
        let old_pages = state.pages();
        let anchor_position = old_pages
            .get(state.target_index)
            .copied()
            .unwrap_or(state.position);
        state.mode = pages;
        let next_pages = state.pages();
        if !next_pages.is_empty() {
            state.target_index = nearest_page_in(
                &next_pages,
                anchor_position,
                0,
                next_pages.len() - 1,
            );
        } else {
            state.target_index = 0;
        }
    }

    /// The row's stops, one per page, ascending.
    pub fn stops(&self) -> Vec<f32> {
        self.state.borrow().stops()
    }

    /// The row's pages: the stops for `{pages: 'item'}`, or the view pages
    /// anchored at the takeover stop for `{pages: 'view'}`.
    pub fn pages(&self) -> Vec<f32> {
        self.state.borrow().pages()
    }

    /// The target page index, clamped to the page count.
    #[getter]
    pub fn current_page(&self) -> i32 {
        let state = self.state.borrow();
        let count = state.pages().len();
        if count == 0 {
            0
        } else {
            state.target_index.min(count - 1) as i32
        }
    }

    /// Number of pages.
    #[getter]
    pub fn page_count(&self) -> i32 {
        self.state.borrow().pages().len() as i32
    }

    /// The content offset on screen now, toward the end, in points.
    #[getter]
    pub fn position(&self) -> f32 {
        self.position_now()
    }

    /// Where the current page rests, toward the end, in points.
    #[getter]
    pub fn target_position(&self) -> f32 {
        self.state.borrow().target_position
    }

    /// How far the row can scroll, in points.
    #[getter]
    pub fn travel(&self) -> f32 {
        self.state.borrow().travel
    }

    /// The row's visible width in points.
    #[getter]
    pub fn view_width(&self) -> f32 {
        self.state.borrow().view_width
    }

    /// Whether a drag is in progress or a settle is moving the row.
    #[getter]
    pub fn is_moving(&self) -> bool {
        let state = self.state.borrow();
        state.dragging || matches!(state.motion, PagingMotion::Spring(_))
    }

    /// Whether a finger is holding the row.
    #[getter]
    pub fn is_dragging(&self) -> bool {
        self.state.borrow().dragging
    }

    /// The row's track translation value, bound to `translateX`.
    #[getter]
    pub fn x(&self) -> AnimatedValueHandle {
        AnimatedValueHandle::new(self.x)
    }

    /// The page whose rest is nearest `position`.
    pub fn nearest_page_at(&self, position: f32) -> i32 {
        let pages = self.state.borrow().pages();
        self.nearest_page(&pages, position) as i32
    }

    /// Starts holding the row where it is shown, stopping any settle.
    pub fn begin_pan(&self) {
        let now = Instant::now();
        let (position, pages) = {
            let state = self.state.borrow();
            (state.motion.sample(now), state.pages())
        };
        let page = self.nearest_page(&pages, position);
        {
            let mut state = self.state.borrow_mut();
            if state.destroyed {
                return;
            }
            state.generation = state.generation.wrapping_add(1);
            state.dragging = true;
            state.motion = PagingMotion::Rest(position);
            state.position = position;
            state.start_position = position;
            state.start_index = page;
            let stops = state.layout_stops();
            state.anchor = nearest_stop_index(&stops, position);
        }
        self.sync_x(position);
    }

    /// Moves the held row by the finger's horizontal translation in points.
    /// Dragging left (negative translation) advances toward the end.
    pub fn pan_to(&self, translation: f32) {
        let translation = finite_f32(translation).unwrap_or(0.0);
        let next = {
            let mut state = self.state.borrow_mut();
            if state.destroyed || !state.dragging {
                return;
            }
            let position = (state.start_position - translation).clamp(0.0, state.travel);
            state.motion = PagingMotion::Rest(position);
            state.position = position;
            position
        };
        self.sync_x(next);
    }

    /// Ends the held row with the content velocity in points/s toward the
    /// end, settling onto the page UIKit's paging rule picks.
    pub fn end_pan(&self, velocity: f32) {
        let velocity = if velocity.is_finite() { velocity } else { 0.0 };
        let (position, pages, start_index) = {
            let state = self.state.borrow();
            if state.destroyed {
                return;
            }
            (state.position, state.pages(), state.start_index)
        };
        if pages.is_empty() {
            return;
        }
        let target_index = page_for_release(&pages, position, velocity, start_index);
        let previous_target = self.state.borrow().target_index;
        if previous_target != target_index {
            notify(
                &self.on_page_change,
                target_index,
                "createSnapPaging onPageChange",
            );
        }
        let settle_velocity = if velocity.abs() < PAGING_VELOCITY_FLOOR {
            0.0
        } else {
            velocity
        };
        let target_position = pages[target_index];
        self.settle(target_position, target_index, settle_velocity);
    }

    /// Cancels a held row and settles it on the nearest page.
    pub fn cancel_pan(&self) {
        let (position, pages) = {
            let state = self.state.borrow();
            if state.destroyed || !state.dragging {
                return;
            }
            (state.position, state.pages())
        };
        if pages.is_empty() {
            return;
        }
        let target_index = self.nearest_page(&pages, position);
        self.settle(pages[target_index], target_index, 0.0);
    }

    /// Moves to page `index`, clamped to the page count. Animated by default.
    pub fn go_to_page(&self, index: i32, animated: Option<bool>) {
        let index = index.max(0) as usize;
        self.move_to_page(index, animated.unwrap_or(true), 0.0);
    }

    /// Moves to the next page, clamped to the last page.
    pub fn next(&self, animated: Option<bool>) {
        let (pages, current) = {
            let state = self.state.borrow();
            (state.pages(), state.target_index)
        };
        if pages.is_empty() {
            return;
        }
        let next = (current + 1).min(pages.len() - 1);
        self.move_to_page(next, animated.unwrap_or(true), 0.0);
    }

    /// Moves to the previous page, clamped to the first page.
    pub fn prev(&self, animated: Option<bool>) {
        let current = self.state.borrow().target_index;
        self.move_to_page(current.saturating_sub(1), animated.unwrap_or(true), 0.0);
    }

    /// Moves the row to `offset` (clamped to the row's travel), settling on
    /// the nearest page.
    pub fn scroll_to(&self, offset: f32, animated: Option<bool>) {
        let offset = finite_f32(offset).unwrap_or(0.0);
        let (pages, travel) = {
            let state = self.state.borrow();
            (state.pages(), state.travel)
        };
        if pages.is_empty() {
            return;
        }
        let to = offset.clamp(0.0, travel);
        let target_index = self.nearest_page(&pages, to);
        let previous_target = self.state.borrow().target_index;
        if previous_target != target_index {
            notify(
                &self.on_page_change,
                target_index,
                "createSnapPaging onPageChange",
            );
        }
        if animated.unwrap_or(true) {
            self.settle(to, target_index, 0.0);
        } else {
            {
                let mut state = self.state.borrow_mut();
                state.generation = state.generation.wrapping_add(1);
                state.dragging = false;
                state.motion = PagingMotion::Rest(to);
                state.position = to;
                state.target_position = to;
                state.target_index = target_index;
            }
            self.sync_x(to);
            notify(&self.on_settle, target_index, "createSnapPaging onSettle");
        }
    }

    /// Stops every motion and lets go of the row; the controller does nothing
    /// after this.
    pub fn destroy(&self) {
        let position = self.position_now();
        {
            let mut state = self.state.borrow_mut();
            if state.destroyed {
                return;
            }
            state.destroyed = true;
            state.dragging = false;
            state.generation = state.generation.wrapping_add(1);
            state.position = position;
            state.motion = PagingMotion::Rest(position);
        }
        self.sync_x(position);
    }
}

/// Snap paging for a row of snap items: call `setLayout` with each item's
/// width, the gap, the viewport width and the row's padding, then bind `x` to
/// the track's translateX or call `goToPage`/`next`/`prev`.
pub fn create_snap_paging(options: SnapPagingOptions) -> SnapPaging {
    let mode = options.pages.unwrap_or_default();
    let state = PagingState {
        mode,
        items: Vec::new(),
        view_width: 1.0,
        travel: 0.0,
        padding_start: 0.0,
        position: 0.0,
        target_position: 0.0,
        target_index: 0,
        anchor: 0,
        start_index: 0,
        start_position: 0.0,
        dragging: false,
        motion: PagingMotion::Rest(0.0),
        generation: 0,
        destroyed: false,
    };
    let paging = SnapPaging {
        x: nsh_core::element::animated_value(0.0),
        on_page_change: options.on_page_change,
        on_settle: options.on_settle,
        state: Rc::new(RefCell::new(state)),
    };
    if let Some(count) = options.item_count {
        let width = options.item_width.unwrap_or(0.0);
        let gap = options.gap.unwrap_or(0.0);
        let viewport = options.viewport_width.unwrap_or(0.0);
        let padding_start = options.padding_start.unwrap_or(0.0);
        let padding_end = options.padding_end.unwrap_or(0.0);
        paging.set_layout(
            vec![width; count as usize],
            gap,
            viewport,
            padding_start,
            padding_end,
        );
    }
    paging
}

#[module]
pub struct SnapPagingFunctions;

#[module(flat)]
impl SnapPagingFunctions {
    /// Create a snap paging controller for a row of snap items.
    pub fn create_snap_paging(options: SnapPagingOptions) -> SnapPaging {
        create_snap_paging(options)
    }

    /// The stop nearest `at`, or `at` itself when the row has no stops.
    pub fn nearest_stop(stops: Vec<f32>, at: f32) -> f32 {
        nearest_stop(&stops, at)
    }

    /// The row's stops, one per page, from item starts/ends along the row.
    pub fn snap_pages(
        items: Vec<SnapPagingItem>,
        shown: f32,
        end: f32,
        padding_start: f32,
    ) -> SnapPages {
        snap_pages(&items, shown, end, padding_start)
    }

    /// The view pages from stop `anchor`: each lies on the stop nearest one
    /// view on from the last, and at least one stop on.
    pub fn view_pages(stops: Vec<f32>, anchor: u32, width: f32) -> Vec<f32> {
        view_pages(&stops, anchor as usize, width)
    }

    /// The row's item span from start to end, in layout pixels.
    pub fn items_span(items: Vec<SnapPagingItem>, scale: Option<f32>) -> f32 {
        items_span(&items, scale.unwrap_or(1.0))
    }
}
