use super::{TableColumnAlign, local};
use crate::{IconColor, IconSize, NodeContent, SyncCallbackProp, theme};
use nsh_core::{
    NodeId,
    element::{JsHost, JsIn, JsOwned, PropError, TsTypes},
    prelude::*,
};
use std::collections::BTreeMap;

#[derive(Clone, Copy, Debug, PartialEq, Eq, PropEnum)]
pub enum TableSortDirection {
    Ascending,
    Descending,
}

#[derive(Clone, Debug, PartialEq)]
pub struct TableSortEntry {
    pub sort_key: SharedString,
    pub direction: TableSortDirection,
}

impl JsValue for TableSortEntry {
    fn ts_type(t: &mut TsTypes) -> String {
        t.declare("TableSortEntry", |t| format!(
            "export interface TableSortEntry<K extends string = string> {{ sortKey: K; direction: {}; }}",
            TableSortDirection::ts_type(t)
        ))
    }

    fn from_js(v: JsIn<'_>) -> Result<Self, PropError> {
        Ok(Self {
            sort_key: SharedString::from_js(v.field("sortKey")?.get())?,
            direction: TableSortDirection::from_js(v.field("direction")?.get())?,
        })
    }

    fn to_js<'a>(&self, h: &'a dyn JsHost) -> Result<JsOwned<'a>, PropError> {
        let obj = JsOwned::new(h, h.new_object()?);
        h.set_field(
            obj.get().raw(),
            "sortKey",
            self.sort_key.to_js(h)?.into_raw(),
        )?;
        h.set_field(
            obj.get().raw(),
            "direction",
            self.direction.to_js(h)?.into_raw(),
        )?;
        Ok(obj)
    }
}

pub type TableSortState = Vec<TableSortEntry>;

/// `data-*` attributes attached to a column's Sort button.
/// Reserved theme (`data-variant`, `data-size`, `data-elevation`) and
/// `data-astryx*` attributes are dropped. On `nsh-core 0.11.1`, only
/// `data-testid` can be emitted onto the rendered element (`View::test_id`);
/// other entries are preserved and filtered for API parity.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct TableSortButtonDataAttributes(pub BTreeMap<String, Option<String>>);

impl JsValue for TableSortButtonDataAttributes {
    fn ts_type(t: &mut TsTypes) -> String {
        t.declare("TableSortButtonDataAttributes", |_| {
            "export type TableSortButtonDataAttributes = { [key: `data-${string}`]: string | undefined };".into()
        })
    }

    fn from_js(v: JsIn<'_>) -> Result<Self, PropError> {
        let mut attrs = BTreeMap::new();
        for key in v.keys()? {
            if !key.to_ascii_lowercase().starts_with("data-") {
                continue;
            }
            let field = v.field(&key)?;
            let value = field.get();
            if value.is_nullish() {
                attrs.insert(key, None);
            } else if let Some(text) = value.as_string() {
                attrs.insert(key, Some(text));
            }
        }
        Ok(Self(attrs))
    }

    fn to_js<'a>(&self, h: &'a dyn JsHost) -> Result<JsOwned<'a>, PropError> {
        let obj = JsOwned::new(h, h.new_object()?);
        for (key, value) in &self.0 {
            if let Some(value) = value {
                h.set_field(obj.get().raw(), key, value.to_js(h)?.into_raw())?;
            }
        }
        Ok(obj)
    }
}

const SORT_BUTTON_OWN_ATTRIBUTES: &[&str] = &[
    "data-variant",
    "data-size",
    "data-elevation",
    "data-astryx-pressable",
];

fn is_own_sort_button_attribute(key: &str) -> bool {
    let name = key.to_ascii_lowercase();
    if SORT_BUTTON_OWN_ATTRIBUTES.contains(&name.as_str()) {
        return true;
    }
    let rest = name.strip_prefix("data-").unwrap_or(&name);
    rest.split('-').next() == Some("astryx")
}

fn filter_sort_button_data_attributes(
    attrs: &TableSortButtonDataAttributes,
) -> BTreeMap<String, String> {
    attrs
        .0
        .iter()
        .filter_map(|(key, value)| {
            if !key.to_ascii_lowercase().starts_with("data-")
                || is_own_sort_button_attribute(key)
            {
                return None;
            }
            Some((key.clone(), value.clone()?))
        })
        .collect()
}

#[derive(Clone, Debug, Default, PartialEq, JsObject)]
pub struct TableSortableColumnConfig {
    pub sort_key: Option<SharedString>,
    pub button_data_attributes: Option<TableSortButtonDataAttributes>,
}

/// Enable sorting by the column's own key or supply a different sort key.
#[derive(Clone, Debug, PartialEq)]
pub enum TableColumnSortable {
    Enabled(bool),
    Config(TableSortableColumnConfig),
}
impl TableColumnSortable {
    pub(super) fn key(&self, column: &SharedString) -> Option<SharedString> {
        match self {
            Self::Enabled(false) => None,
            Self::Enabled(true) => Some(column.clone()),
            Self::Config(config) => Some(config.sort_key.as_ref().unwrap_or(column).clone()),
        }
    }

    pub(super) fn button_data_attributes(&self) -> Option<BTreeMap<String, String>> {
        match self {
            Self::Config(config) => config
                .button_data_attributes
                .as_ref()
                .map(filter_sort_button_data_attributes),
            Self::Enabled(_) => None,
        }
    }
}
impl JsValue for TableColumnSortable {
    fn ts_type(t: &mut TsTypes) -> String {
        format!("boolean | {}", TableSortableColumnConfig::ts_type(t))
    }
    fn from_js(v: JsIn<'_>) -> Result<Self, PropError> {
        if let Some(flag) = v.as_bool() {
            Ok(Self::Enabled(flag))
        } else {
            TableSortableColumnConfig::from_js(v).map(Self::Config)
        }
    }
    fn to_js<'a>(&self, h: &'a dyn JsHost) -> Result<JsOwned<'a>, PropError> {
        match self {
            Self::Enabled(flag) => flag.to_js(h),
            Self::Config(config) => config.to_js(h),
        }
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct UseTableSortableConfig {
    pub sort: TableSortState,
    pub on_sort_change: SyncCallbackProp<TableSortState>,
    pub allow_unsorted_state: Option<bool>,
    pub is_multi_sort_enabled: Option<bool>,
}

impl JsValue for UseTableSortableConfig {
    fn ts_type(t: &mut TsTypes) -> String {
        t.declare("TableSortState", |t| {
            format!(
                "export type TableSortState<K extends string = string> = {}<K>[];",
                TableSortEntry::ts_type(t)
            )
        });
        t.declare("useTableSortable", |_| "export declare function useTableSortable<T extends Record<string, unknown>, K extends string = string>(config: UseTableSortableConfig<K>): TableSortablePlugin;".into());
        t.declare("UseTableSortableConfig", |_| {
            "export interface UseTableSortableConfig<K extends string = string> {
  sort: TableSortState<K>;
  onSortChange: (sort: TableSortState<K>) => void;
  allowUnsortedState?: boolean;
  isMultiSortEnabled?: boolean;
}"
            .into()
        })
    }

    fn from_js(v: JsIn<'_>) -> Result<Self, PropError> {
        Ok(Self {
            sort: TableSortState::from_js(v.field("sort")?.get())?,
            on_sort_change: SyncCallbackProp::from_js(v.field("onSortChange")?.get())?,
            allow_unsorted_state: Option::from_js(v.field("allowUnsortedState")?.get())?,
            is_multi_sort_enabled: Option::from_js(v.field("isMultiSortEnabled")?.get())?,
        })
    }

    fn to_js<'a>(&self, h: &'a dyn JsHost) -> Result<JsOwned<'a>, PropError> {
        let obj = JsOwned::new(h, h.new_object()?);
        for (key, value) in [
            ("sort", self.sort.to_js(h)?),
            ("onSortChange", self.on_sort_change.to_js(h)?),
        ] {
            h.set_field(obj.get().raw(), key, value.into_raw())?;
        }
        for (key, value) in [
            ("allowUnsortedState", self.allow_unsorted_state),
            ("isMultiSortEnabled", self.is_multi_sort_enabled),
        ] {
            if let Some(value) = value {
                h.set_field(obj.get().raw(), key, value.to_js(h)?.into_raw())?;
            }
        }
        Ok(obj)
    }
}

#[derive(Clone, Debug, PartialEq, JsObject)]
pub struct TableSortablePlugin {
    pub sortable: UseTableSortableConfig,
}

/// Add sort controls to eligible headers. The caller owns the sort and row order.
pub fn use_table_sortable(config: UseTableSortableConfig) -> TableSortablePlugin {
    TableSortablePlugin { sortable: config }
}

#[derive(Clone, Copy)]
enum Change {
    Cycle { shift: bool },
    Set(TableSortDirection),
    Clear,
}
impl UseTableSortableConfig {
    fn position(&self, key: &str) -> Option<usize> {
        self.sort
            .iter()
            .position(|entry| entry.sort_key.as_str() == key)
    }
    fn changed(&self, key: &SharedString, change: Change) -> TableSortState {
        let index = self.position(key);
        let current = index.map(|i| self.sort[i].direction);
        use TableSortDirection::*;
        let direction = match change {
            Change::Set(value) => Some(value),
            Change::Clear => None,
            Change::Cycle { .. } => match current {
                None => Some(Ascending),
                Some(Ascending) => Some(Descending),
                Some(Descending) => (self.allow_unsorted_state == Some(false)).then_some(Ascending),
            },
        };
        let keep_others = matches!(change, Change::Clear)
            || (matches!(change, Change::Cycle { shift: true })
                && self.is_multi_sort_enabled == Some(true));
        let entry = direction.map(|direction| TableSortEntry {
            sort_key: key.clone(),
            direction,
        });
        if !keep_others {
            return entry.into_iter().collect();
        }
        let mut sort = self.sort.clone();
        match (index, entry) {
            (_, None) if matches!(change, Change::Clear) => sort.retain(|e| &e.sort_key != key),
            (Some(i), None) => {
                sort.remove(i);
            }
            (Some(i), Some(entry)) => sort[i] = entry,
            (None, Some(entry)) => sort.push(entry),
            (None, None) => {}
        }
        sort
    }
}

pub(super) fn header(
    config: Memo<Option<UseTableSortableConfig>>,
    key: SharedString,
    label: NodeContent,
    column_key: SharedString,
    align: TableColumnAlign,
    button_data_attributes: Option<BTreeMap<String, String>>,
    host: NodeId,
) -> AnyElement {
    let key = stored(key);
    let direction = computed(move || {
        config.with(|cfg| {
            let cfg = cfg.as_ref()?;
            cfg.position(&key.get()).map(|i| cfg.sort[i].direction)
        })
    });
    let priority = computed(move || {
        config.with(|cfg| {
            let cfg = cfg.as_ref()?;
            (cfg.is_multi_sort_enabled == Some(true) && cfg.sort.len() > 1)
                .then(|| cfg.position(&key.get()).map(|i| (i + 1, cfg.sort.len())))
                .flatten()
        })
    });
    let change = move |action| {
        if let Some(cfg) = config.get_untracked() {
            let result = cfg.on_sort_change.call(cfg.changed(&key.get(), action));
            spawn(async move {
                if let Err(e) = result.await {
                    eprintln!("Table onSortChange: {e}");
                }
            });
        }
    };
    use TableSortDirection::*;
    let keyboard_shift = stored(false);
    let name = label.plain_text();
    let mut button = view();
    if let Some(attrs) = button_data_attributes.as_ref()
        && let Some((_, test_id)) = attrs
            .iter()
            .find(|(key, _)| key.eq_ignore_ascii_case("data-testid"))
    {
        button = button.test_id(test_id);
    }
    let button = button
        .optional_label((!name.is_empty()).then(|| SharedString::from(name)))
        .role(AccessibilityRole::Button)
        .focusable(true)
        .min_w(px(0.))
        .w_full()
        .flex_row()
        .items_center()
        .gap(px(4.))
        .style_with(move |style| match align {
            TableColumnAlign::Start => style.justify_start(),
            TableColumnAlign::Center => style.justify_center(),
            TableColumnAlign::End => style.justify_end(),
        })
        .optional_accessibility_description(move || match (direction.get(), priority.get()) {
            (Some(d), rank) => {
                let desc = if d == Ascending {
                    local("Ascending", "升序")
                } else {
                    local("Descending", "降序")
                };
                Some(
                    match rank {
                        Some((rank, total)) => {
                            if nsh_core::element::locale().language() == "zh" {
                                format!("{desc}，排序优先级 {rank}，共 {total} 项")
                            } else {
                                format!("{desc}. Priority {rank} of {total}")
                            }
                        }
                        None => desc.to_owned(),
                    }
                    .into(),
                )
            }
            _ => None,
        })
        .cursor_pointer()
        .rounded(theme::radius_inner())
        .style_with(|s| theme::transition_colors(s, theme::MotionSpec::FAST))
        .hover(|s| s.bg(theme::neutral()))
        .focus_visible(|s| s.outline(px(2.)).outline_color(theme::focus))
        // Keyboard activation on Web supplies a press without pointer modifiers.
        .on_key_down(move |e: &KeyEvent| {
            if matches!(e.key.as_ref(), "Enter" | " ") && !e.repeat {
                keyboard_shift.replace(e.modifiers.shift);
            }
        })
        .on_blur(move || {
            keyboard_shift.replace(false);
        })
        .on_press(move |e: &PressEvent| {
            let shifted_key = keyboard_shift.replace(false);
            change(Change::Cycle {
                shift: e.modifiers.shift || (e.clicks == 0 && shifted_key),
            })
        })
        .child(
            view()
                .min_w(px(0.))
                .flex_shrink(1.0_f32)
                .child(label.render(host, format!("header:{column_key}"))),
        )
        .child(
            view()
                .accessibility_elements_hidden(true)
                .child(dynamic(move || {
                    crate::icon(match direction.get() {
                        Some(Ascending) => "arrowUp",
                        Some(Descending) => "arrowDown",
                        None => "arrowsUpDown",
                    })
                    .size(IconSize::Xsm)
                    .color(if direction.get().is_some() {
                        IconColor::Accent
                    } else {
                        IconColor::Secondary
                    })
                })),
        )
        .child(dynamic(move || {
            priority.get().map(|(rank, _)| {
                text(rank.to_string())
                    .text_size(px(10.))
                    .accessibility_elements_hidden(true)
            })
        }));
    let option = move |dir: Option<TableSortDirection>| {
        let label = move || match dir {
            Some(Ascending) => local("Sort ascending", "升序排序"),
            Some(Descending) => local("Sort descending", "降序排序"),
            None => local("Clear sort", "清除排序"),
        };
        let icon = match dir {
            Some(Ascending) => "arrowUp",
            Some(Descending) => "arrowDown",
            None => "close",
        };
        nsh_base::menu_item()
            .flex_row()
            .items_center()
            .gap(px(8.))
            .px(px(8.))
            .min_h(px(32.))
            .rounded(px(4.))
            .hover(|style| style.bg(theme::neutral))
            .focus_visible(|style| style.outline(px(2.)).outline_color(theme::focus))
            .accessibility_label(move || Some(label().into()))
            .checked(move || dir.map(|d| direction.get() == Some(d)))
            .on_select(move || change(dir.map_or(Change::Clear, Change::Set)))
            .child(crate::icon(icon).size(IconSize::Xsm))
            .child(text(label).flex_1())
            .child(when(
                move || dir.is_some() && direction.get() == dir,
                || crate::icon("check").size(IconSize::Xsm),
            ))
    };
    nsh_base::context_menu()
        .trigger(button)
        .popup_style(|s| {
            s.min_w(px(160.))
                .p(px(6.))
                .bg(theme::surface)
                .border_1()
                .border_color(theme::border)
                .rounded(px(6.))
        })
        .child(option(Some(Ascending)))
        .child(option(Some(Descending)))
        .child(when(
            move || direction.get().is_some(),
            move || option(None),
        ))
        .into_element()
}
