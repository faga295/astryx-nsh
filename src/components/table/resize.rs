use super::{TableColumn, TableWidthType, local, widths};
use crate::{SyncCallbackProp, theme};
use nsh_core::{
    AccessibilityActionDef, AccessibilityValue, Cursor,
    element::{Arg, JsHost, JsIn, JsOwned, PropError, Ret, TsTypes, layout_rtl},
    geometry::Axis,
    prelude::*,
};
use std::{collections::BTreeMap, rc::Rc};

#[derive(Clone, Debug, Default, PartialEq)]
pub struct TableColumnWidths(pub BTreeMap<String, f32>);
impl JsValue for TableColumnWidths {
    fn ts_type(_: &mut TsTypes) -> String {
        "Record<string, number>".into()
    }
    fn from_js(v: JsIn<'_>) -> Result<Self, PropError> {
        let mut map = BTreeMap::new();
        for k in v.keys()? {
            map.insert(k.clone(), <f32 as JsValue>::from_js(v.field(&k)?.get())?);
        }
        Ok(Self(map))
    }
    fn to_js<'a>(&self, h: &'a dyn JsHost) -> Result<JsOwned<'a>, PropError> {
        let obj = JsOwned::new(h, h.new_object()?);
        for (key, width) in &self.0 {
            h.set_field(obj.get().raw(), key, width.to_js(h)?.into_raw())?;
        }
        Ok(obj)
    }
}

#[derive(Clone, Debug, PartialEq, JsObject)]
pub struct UseTableColumnResizeConfig {
    pub column_widths: Option<TableColumnWidths>,
    pub on_column_resize_end: Option<SyncCallbackProp<TableColumnWidths>>,
    pub min_width: Option<f32>,
    pub max_width: Option<f32>,
    pub columns: Option<Vec<TableColumn>>,
}

#[derive(Clone, Debug, PartialEq, JsObject)]
pub struct TableColumnResizePlugin {
    pub column_resize: UseTableColumnResizeConfig,
}

/// Retain the caller's config so a hoisted hook still reads current accessors
/// when Table observes the plugin. Native rendering decodes the same config.
pub struct TableResizeArgument(pub(super) crate::components::node_content::RetainedJsValue);

impl Arg for TableResizeArgument {
    fn ts_type(t: &mut TsTypes) -> String {
        t.declare("useTableColumnResize", |_| "export declare function useTableColumnResize<T extends Record<string, unknown>>(config: Omit<UseTableColumnResizeConfig, 'columns'> & {columns?: (Omit<TableColumn, 'renderCell'> & {renderCell?: ((item: T) => JSX.Element) | null})[] | null}): TableColumnResizePlugin;".into());
        <UseTableColumnResizeConfig as JsValue>::ts_type(t)
    }
    fn from_js(v: JsIn<'_>) -> Result<Self, PropError> {
        crate::components::node_content::retain_js_value(v).map(Self)
    }
}

pub struct TableResizeResult(pub(super) TableResizeArgument);
impl Ret for TableResizeResult {
    fn ts_type(t: &mut TsTypes) -> String {
        <TableColumnResizePlugin as JsValue>::ts_type(t)
    }
    fn into_js<'a>(self, h: &'a dyn JsHost) -> Result<JsOwned<'a>, PropError> {
        let object = JsOwned::new(h, h.new_object()?);
        h.set_field(
            object.get().raw(),
            "columnResize",
            self.0.0.to_js(h)?.into_raw(),
        )?;
        Ok(object)
    }
}

#[derive(Clone, Copy)]
struct GripInteraction {
    focused: Signal<bool>,
    hover: Signal<bool>,
    active: Signal<bool>,
}

#[derive(Clone)]
pub(super) struct Resize {
    cols: Rc<Vec<TableColumn>>,
    config: Memo<Option<UseTableColumnResizeConfig>>,
    widths: Memo<Vec<f32>>,
    interactions: Rc<Vec<GripInteraction>>,
    preview: Signal<Option<Vec<f32>>>,
    pub height: Signal<f32>,
    pub over_header: Signal<bool>,
    scroll_gate: Signal<bool>,
}

impl Resize {
    pub fn new(
        cols: Rc<Vec<TableColumn>>,
        config: Memo<Option<UseTableColumnResizeConfig>>,
        viewport: Memo<f32>,
        offset: Signal<f32>,
    ) -> Self {
        let scroll_gate = signal(false);
        let last_offset = stored(offset.get_untracked());
        let timer = stored(None::<Spawned<()>>);
        effect(move || {
            let x = offset.get();
            if last_offset.replace(x) != x {
                scroll_gate.set(true);
                if let Some(previous) = timer.replace(None) {
                    previous.cancel();
                }
                timer.replace(Some(set_timeout(
                    std::time::Duration::from_millis(120),
                    move || scroll_gate.set(false),
                )));
            }
        });
        let preview = signal(None::<Vec<f32>>);
        let overrides = computed(move || config.with(|cfg| cfg.as_ref()?.column_widths.clone()));
        // Only authoritative geometry changes discard a local preview. Replacing the
        // completion callback between pointerdown and pointerup keeps the gesture alive.
        let extent = computed(move || (overrides.get(), viewport.get()));
        effect(move || {
            let _ = extent.get();
            preview.set(None);
        });
        let columns = cols.clone();
        let widths = computed(move || {
            if let Some(widths) = preview.get() {
                return widths;
            }
            let (overrides, available) = extent.get();
            let mut effective = columns.as_ref().clone();
            for col in &mut effective {
                if let Some(w) = overrides.as_ref().and_then(|m| m.0.get(col.key.as_ref()))
                    && col.resizable != Some(false)
                    && w.is_finite()
                    && *w >= 0.
                {
                    col.width = Some(super::pixel(*w));
                }
            }
            let plan = widths::ColumnSpace::new(&effective);
            let floors: Vec<f32> = effective
                .iter()
                .map(|c| plan.floor(c.width.as_ref()) as f32)
                .collect();
            let free = (available - floors.iter().sum::<f32>()).max(0.);
            let weight = |c: &TableColumn| match &c.width {
                None => 1.,
                Some(w) if w.r#type == TableWidthType::Proportional => w.value,
                _ => 0.,
            };
            let units: f32 = effective.iter().map(weight).sum();
            effective
                .iter()
                .zip(floors)
                .map(|(c, w)| {
                    if units > 0. {
                        w + free * weight(c) / units
                    } else {
                        w
                    }
                })
                .collect()
        });
        let interactions = Rc::new(
            cols.iter()
                .map(|_| GripInteraction {
                    focused: signal(false),
                    hover: signal(false),
                    active: signal(false),
                })
                .collect(),
        );
        Self {
            interactions,
            cols,
            config,
            widths,
            preview,
            height: signal(0.),
            over_header: signal(false),
            scroll_gate,
        }
    }

    pub fn edges(&self) -> Vec<f32> {
        let mut sum = 0.;
        let mut offsets = vec![0.];
        self.widths.with(|ws| {
            for w in ws {
                sum += w;
                offsets.push(sum)
            }
        });
        offsets
    }

    fn limits(&self, i: usize) -> (f32, f32) {
        self.config.with(|cfg| {
            let cfg = cfg.as_ref();
            let min = cfg
                .and_then(|c| c.min_width)
                .unwrap_or_else(|| widths::minimum(self.cols[i].width.as_ref()) as f32);
            (min, cfg.and_then(|c| c.max_width).unwrap_or(f32::INFINITY))
        })
    }

    // None disables the last proportional boundary. Some(None) resizes directly.
    fn neighbor(&self, i: usize) -> Option<Option<usize>> {
        let column = &self.cols[i];
        if column.resizable == Some(false) {
            return None;
        }
        if column
            .width
            .as_ref()
            .is_some_and(|w| w.r#type == TableWidthType::Pixel)
        {
            return Some(None);
        }
        self.config.with(|cfg| {
            let Some(configured) = cfg.as_ref().and_then(|c| c.columns.as_ref()) else {
                return Some(None);
            };
            let mut order = configured.iter().filter(|c| c.resizable != Some(false));
            if !order.any(|c| c.key == column.key) {
                return Some(None);
            }
            let next = order.next()?;
            Some(self.cols.iter().position(|c| c.key == next.key))
        })
    }

    fn change(&self, i: usize, before: &[f32], delta: f32, commit: bool, table_width: f32) {
        let Some(neighbor) = self.neighbor(i) else {
            return;
        };
        let mut next = before.to_vec();
        let (min, max) = self.limits(i);
        if let Some(n) = neighbor {
            let delta = delta.min(before[n] - self.limits(n).0).max(min - before[i]);
            next[i] += delta;
            next[n] -= delta;
        } else {
            next[i] = (before[i] + delta).max(min).min(max);
        }
        let Some(last) = self.cols.iter().rposition(|c| c.resizable != Some(false)) else {
            return;
        };
        let rest = next
            .iter()
            .enumerate()
            .filter(|(i, _)| *i != last)
            .map(|(_, w)| *w)
            .sum::<f32>();
        next[last] = (table_width - rest).max(self.limits(last).0);
        let updates = if commit {
            let updates = TableColumnWidths(
                self.cols
                    .iter()
                    .enumerate()
                    .filter(|(j, c)| *j != last && c.resizable != Some(false))
                    .map(|(j, c)| (c.key.to_string(), next[j]))
                    .collect(),
            );
            Some(updates)
        } else {
            None
        };
        self.preview.set(Some(next));
        if let Some(updates) = updates {
            if !updates.0.is_empty()
                && let Some(callback) = self
                    .config
                    .with_untracked(|c| c.as_ref()?.on_column_resize_end.clone())
            {
                let pending = callback.call(updates);
                spawn(async move {
                    if let Err(error) = pending.await {
                        eprintln!("Table column resize: {error}");
                    }
                });
            }
        }
    }

    pub fn header(
        &self,
        i: usize,
        cell: nsh_core::element::View,
        viewport: Memo<f32>,
        reference: ElementRef,
    ) -> nsh_core::element::View {
        let column = &self.cols[i];
        if column.resizable == Some(false) {
            return cell;
        }
        let plain = column
            .header
            .as_ref()
            .map(|h| h.plain_text())
            .unwrap_or_default();
        let label = signal(if plain.is_empty() {
            column.key.clone()
        } else {
            plain.clone().into()
        });
        let cell = if plain.is_empty() && column.header.is_some() {
            let fallback = column.key.clone();
            cell.element_ref(&reference)
                .on_layout(move |_: &nsh_core::geometry::Bounds<Points>| {
                    let fallback = fallback.clone();
                    spawn(async move {
                        let visible = reference.text_content().await;
                        label.set(if visible.trim().is_empty() {
                            fallback
                        } else {
                            visible.into()
                        });
                    });
                })
        } else {
            cell
        };
        let gate = self.clone();
        let state = self.clone();
        cell.label(move || label.get()).child(when(
            move || gate.neighbor(i).is_some(),
            move || state.grip(i, Some(label), viewport),
        ))
    }

    // Give each data cell its own pointer target. Raising the header above the
    // body would move it after the data rows in the host accessibility tree.
    pub fn body_cell(
        &self,
        i: usize,
        cell: nsh_core::element::View,
        viewport: Memo<f32>,
    ) -> nsh_core::element::View {
        let gate = self.clone();
        let state = self.clone();
        cell.child(when(
            move || gate.neighbor(i).is_some(),
            move || state.grip(i, None, viewport),
        ))
    }

    fn grip(
        &self,
        i: usize,
        label: Option<Signal<SharedString>>,
        viewport: Memo<f32>,
    ) -> nsh_core::element::View {
        let model = stored(self.clone());
        let now = self.widths;
        let GripInteraction {
            focused,
            hover,
            active,
        } = self.interactions[i];
        let height = self.height;
        let over_header = self.over_header;
        let scroll_gate = self.scroll_gate;
        let saved = stored(None::<(Vec<f32>, Option<Vec<f32>>, f32)>);
        let key_change = move |key: &str, shift: bool| {
            let model = model.get();
            let before = now.get_untracked();
            let (min, max) = model.limits(i);
            let step = if shift { 50. } else { 10. } * if layout_rtl() { -1. } else { 1. };
            let delta = match key {
                "left" => -step,
                "right" => step,
                "home" => min - before[i],
                "end" if max.is_finite() => max - before[i],
                _ => return,
            };
            let table = viewport.get_untracked().max(before.iter().sum());
            model.change(i, &before, delta, true, table);
        };
        effect(move || {
            if label.is_some() && focused.get() {
                for (stroke, key, shift) in [
                    ("left", "left", false),
                    ("right", "right", false),
                    ("shift+left", "left", true),
                    ("shift+right", "right", true),
                    ("home", "home", false),
                    ("end", "end", false),
                ] {
                    on_key_with(
                        stroke,
                        KeyOptions {
                            for_focus: true,
                            repeat: true,
                            ..Default::default()
                        },
                        move |_| key_change(key, shift),
                    );
                }
            }
        });
        let drag = move |e: &ResponderEvent, commit: bool| {
            saved.with(|snap| {
                if let Some((before, _, table)) = snap {
                    let dx = e.gesture.delta.x.0 * if layout_rtl() { -1. } else { 1. };
                    model.get().change(i, before, dx, commit, *table);
                }
            });
        };
        let target = view()
            .absolute()
            .app_class(Some("pointer-coarse:pointer-events-none".into()))
            .style_with(|s| {
                if layout_rtl() {
                    s.left(px(0.))
                } else {
                    s.right(px(0.))
                }
            })
            .top(px(0.))
            .h_full()
            .style_when(
                move || label.is_some() && height.get() > 0.,
                |s| s.h(move || px(height.get())),
            )
            .w(px(8.))
            .z_index(3)
            .items_end();
        let target = if let Some(label) = label {
            target
                .focusable(true)
                .on_focus(move || focused.set(true))
                .on_blur(move || focused.set(false))
                .role(AccessibilityRole::Adjustable)
                .label(move || format!("{} {}", local("Resize column", "调整列宽"), label.get()))
                .accessibility_orientation(Some(Axis::Vertical))
                .accessibility_value(move || {
                    model.with(|m| {
                        let w = now.with(|ws| ws[i]);
                        let (min, max) = m.limits(i);
                        Some(AccessibilityValue {
                            min: Some(min.min(w)),
                            now: Some(w),
                            max: Some(if max.is_finite() {
                                max.max(w)
                            } else {
                                window().width.0.max(w).max(min)
                            }),
                            text: (!max.is_finite()).then(|| {
                                format!(
                                    "{} {}",
                                    w.round(),
                                    local(if w.round() == 1. { "pixel" } else { "pixels" }, "像素")
                                )
                                .into()
                            }),
                            ..Default::default()
                        })
                    })
                })
                .accessibility_actions(
                    vec!["increment", "decrement"]
                        .into_iter()
                        .map(|s| AccessibilityActionDef {
                            name: s.into(),
                            label: None,
                        })
                        .collect::<Vec<_>>(),
                )
                .on_accessibility_action(move |s: &str| match s {
                    "increment" => key_change(if layout_rtl() { "left" } else { "right" }, false),
                    "decrement" => key_change(if layout_rtl() { "right" } else { "left" }, false),
                    _ => (),
                })
        } else {
            target.focusable(false).accessibility_elements_hidden(true)
        };
        target
            .style_with(|s| s.cursor(Cursor::ColResize))
            .on_mouse_enter(move |_: &MouseEvent| hover.set(true))
            .on_mouse_leave(move |_: &MouseEvent| hover.set(false))
            .on_press(|| {})
            .claim_touches(TouchClaim::on_start().ask(|claim: &ClaimRequest| claim.claim()))
            .keep_touches(true)
            .on_responder_grant(move |_: &ResponderEvent| {
                let before = now.get_untracked();
                let table = viewport.get_untracked().max(before.iter().sum());
                saved.replace(Some((
                    before,
                    model.with(|m| m.preview.get_untracked()),
                    table,
                )));
                active.set(true);
            })
            .on_responder_move(move |e: &ResponderEvent| drag(e, false))
            .on_responder_release(move |e: &ResponderEvent| {
                drag(e, true);
                saved.replace(None);
                active.set(false);
            })
            .on_responder_terminate(move |_: &ResponderEvent| {
                if let Some((_, previous, _)) = saved.replace(None) {
                    model.get().preview.set(previous);
                }
                active.set(false);
            })
            .child(
                view()
                    .h_full()
                    .w(move || px(if active.get() { 2. } else { 1. }))
                    .bg(move || {
                        if active.get() || focused.get() || hover.get() {
                            theme::accent()
                        } else {
                            theme::border()
                        }
                    })
                    .opacity(move || {
                        if focused.get()
                            || active.get()
                            || (!scroll_gate.get() && (hover.get() || over_header.get()))
                        {
                            1_f32
                        } else {
                            0_f32
                        }
                    }),
            )
    }
}
