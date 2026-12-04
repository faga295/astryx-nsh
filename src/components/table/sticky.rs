use super::TableColumn;
use nsh_core::{
    element::{JsHost, JsIn, JsOwned, PropError, TsTypes},
    prelude::*,
};

/// Pin the contiguous run through the last matching start key or from the first end key.
#[derive(Clone, Debug, Default, PartialEq, JsObject)]
pub struct UseTableStickyColumnsConfig {
    pub start_keys: Option<Vec<SharedString>>,
    pub end_keys: Option<Vec<SharedString>>,
}

#[derive(Clone, Debug, PartialEq, JsObject)]
pub struct TableStickyColumnsPlugin {
    pub sticky_columns: UseTableStickyColumnsConfig,
}

pub fn use_table_sticky_columns(config: UseTableStickyColumnsConfig) -> TableStickyColumnsPlugin {
    TableStickyColumnsPlugin {
        sticky_columns: config,
    }
}

/// Restrict and order columns at this point in the plugin installation order.
#[derive(Clone, Debug, PartialEq, JsObject)]
pub struct TableColumnSettingsPlugin {
    pub active_column_keys: Vec<SharedString>,
}
impl TableColumnSettingsPlugin {
    pub(super) fn apply<V>(&self, columns: &mut Vec<(TableColumn, V)>) {
        self.order_by_key(columns, |(column, _)| &column.key);
    }

    pub(super) fn order_by_key<T>(&self, columns: &mut Vec<T>, key: impl Fn(&T) -> &SharedString) {
        let order: std::collections::HashMap<_, _> = self
            .active_column_keys
            .iter()
            .enumerate()
            .map(|(i, key)| (key, i))
            .collect();
        columns.retain(|column| order.contains_key(key(column)));
        columns.sort_by_key(|column| order[key(column)]);
    }
}

pub(super) const PLUGIN_ORDER: [&str; 5] =
    ["columnSettings", "sort", "tree", "selection", "pagination"];

/// Plugin instances keyed by caller-chosen names, in installation order.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct TablePlugins(pub Vec<(String, TablePlugin)>);

#[derive(Clone, Debug, PartialEq)]
pub enum TablePlugin {
    StickyColumns(TableStickyColumnsPlugin),
    ColumnSettings(TableColumnSettingsPlugin),
    LiveColumnSettings(super::column_settings::LiveColumnSettings),
    ColumnTransform(super::TableColumnTransformPlugin),
    RowIndex(super::TableRowIndexPlugin),
    ScriptRowIndex(super::row_index::ScriptRowIndex),
    Sortable(super::TableSortablePlugin),
    Selection(super::TableSelectionPlugin),
    RowStatus(super::TableRowStatusPlugin),
    Tree(super::TableTreeDataPlugin),
    Resize(super::TableColumnResizePlugin),
    Detail(super::TableRowExpansionPlugin),
    Infinite(super::TableInfiniteScrollPlugin),
    Grouped(super::TableGroupedRowsPlugin),
    Pagination(super::TablePaginationPlugin),
}

impl From<TableStickyColumnsPlugin> for TablePlugin {
    fn from(value: TableStickyColumnsPlugin) -> Self {
        Self::StickyColumns(value)
    }
}
impl From<super::TableRowIndexPlugin> for TablePlugin {
    fn from(value: super::TableRowIndexPlugin) -> Self {
        Self::RowIndex(value)
    }
}
impl From<super::TableSortablePlugin> for TablePlugin {
    fn from(value: super::TableSortablePlugin) -> Self {
        Self::Sortable(value)
    }
}
impl From<super::TablePaginationPlugin> for TablePlugin {
    fn from(value: super::TablePaginationPlugin) -> Self {
        Self::Pagination(value)
    }
}
impl TablePlugins {
    pub(super) fn ordered(mut self) -> Self {
        self.0.sort_by_key(|(name, _)| {
            PLUGIN_ORDER
                .iter()
                .position(|&slot| slot == name)
                .unwrap_or(PLUGIN_ORDER.len())
        });
        self
    }
    pub(super) fn pagination(&self) -> Option<super::UseTablePaginationConfig> {
        self.0.iter().rev().find_map(|(_, plugin)| match plugin {
            TablePlugin::Pagination(p) => Some(p.pagination.clone()),
            _ => None,
        })
    }
    pub(super) fn sort(&self) -> Option<super::UseTableSortableConfig> {
        self.0.iter().rev().find_map(|(_, plugin)| match plugin {
            TablePlugin::Sortable(p) => Some(p.sortable.clone()),
            _ => None,
        })
    }
    pub(super) fn row_index(&self) -> Option<(super::UseTableRowIndexConfig, Option<crate::ContentRenderer<super::RowIndexCell>>)> {
        self.0.iter().find_map(|(_, plugin)| match plugin {
            TablePlugin::RowIndex(p) => Some((p.row_index.clone(), None)),
            TablePlugin::ScriptRowIndex(p) => Some((p.config.clone(), Some(p.render.clone()))),
            _ => None,
        })
    }
}
impl JsValue for TablePlugins {
    fn ts_type(t: &mut TsTypes) -> String {
        format!(
            "Record<string, {} | {} | {} | {} | {} | {} | {} | {} | {} | {} | {} | {} | {}>",
            TableStickyColumnsPlugin::ts_type(t),
            TableColumnSettingsPlugin::ts_type(t),
            super::TableColumnTransformPlugin::ts_type(t),
            super::TableRowIndexPlugin::ts_type(t),
            super::TableSortablePlugin::ts_type(t),
            super::TablePaginationPlugin::ts_type(t),
            super::TableSelectionPlugin::ts_type(t),
            super::TableRowStatusPlugin::ts_type(t),
            super::TableColumnResizePlugin::ts_type(t),
            super::TableRowExpansionPlugin::ts_type(t),
            super::TableInfiniteScrollPlugin::ts_type(t),
            super::TableGroupedRowsPlugin::ts_type(t),
            super::TableTreeDataPlugin::ts_type(t)
        )
    }
    fn from_js(v: JsIn<'_>) -> Result<Self, PropError> {
        let mut entries = Vec::new();
        for key in v.keys()? {
            let value = v.field(&key)?;
            let plugin = if !matches!(
                value.get().field("rowIndex")?.get().kind(),
                nsh_core::element::JsKind::Undefined
            ) {
                let column = value.get().field("rowIndexColumn")?;
                if !column.get().is_nullish() {
                    TablePlugin::ScriptRowIndex(super::row_index::ScriptRowIndex::decode(value.get(), column.get())?)
                } else if value.get().field("transformColumns")?.get().kind() == nsh_core::element::JsKind::Function {
                    TablePlugin::ColumnTransform(super::TableColumnTransformPlugin::from_js(value.get())?)
                } else {
                    super::TableRowIndexPlugin::from_js(value.get())?.into()
                }
            } else if value.get().field("bindColumnSettings")?.get().kind()
                == nsh_core::element::JsKind::Function
            {
                TablePlugin::LiveColumnSettings(
                    super::column_settings::LiveColumnSettings::from_js(value.get())?,
                )
            } else if value.get().field("transformColumns")?.get().kind()
                == nsh_core::element::JsKind::Function
            {
                TablePlugin::ColumnTransform(super::TableColumnTransformPlugin::from_js(
                    value.get(),
                )?)
            } else if !value.get().field("columnResize")?.get().is_nullish() {
                TablePlugin::Resize(super::TableColumnResizePlugin::from_js(value.get())?)
            } else if !value.get().field("bindDetailRow")?.get().is_nullish() {
                TablePlugin::Detail(super::TableRowExpansionPlugin::from_js(value.get())?)
            } else if !value.get().field("loadCommand")?.get().is_nullish() {
                TablePlugin::Infinite(super::TableInfiniteScrollPlugin::from_js(value.get())?)
            } else if !value.get().field("onToggleGroup")?.get().is_nullish() {
                TablePlugin::Grouped(super::TableGroupedRowsPlugin::from_js(value.get())?)
            } else if !value.get().field("bindTreeData")?.get().is_nullish() {
                TablePlugin::Tree(super::TableTreeDataPlugin::from_js(value.get())?)
            } else if !value.get().field("rowStatus")?.get().is_nullish() {
                TablePlugin::RowStatus(super::TableRowStatusPlugin::from_js(value.get())?)
            } else if !value.get().field("activeColumnKeys")?.get().is_nullish() {
                TablePlugin::ColumnSettings(TableColumnSettingsPlugin::from_js(value.get())?)
            } else if !value.get().field("pagination")?.get().is_nullish() {
                super::TablePaginationPlugin::from_js(value.get())?.into()
            } else if !value.get().field("selectionHeader")?.get().is_nullish() {
                TablePlugin::Selection(super::TableSelectionPlugin::from_js(value.get())?)
            } else if !value.get().field("sortable")?.get().is_nullish() {
                super::TableSortablePlugin::from_js(value.get())?.into()
            } else if !value.get().field("stickyColumns")?.get().is_nullish() {
                TableStickyColumnsPlugin::from_js(value.get())?.into()
            } else {
                // A plugin can contribute declarations without a native transform.
                continue;
            };
            entries.push((key, plugin));
        }
        Ok(Self(entries))
    }
    fn to_js<'a>(&self, h: &'a dyn JsHost) -> Result<JsOwned<'a>, PropError> {
        let obj = JsOwned::new(h, h.new_object()?);
        for (key, plugin) in &self.0 {
            let value = match plugin {
                TablePlugin::StickyColumns(p) => p.to_js(h)?,
                TablePlugin::RowIndex(p) => p.to_js(h)?,
                TablePlugin::ScriptRowIndex(p) => p.to_js(h)?,
                TablePlugin::Sortable(p) => p.to_js(h)?,
                TablePlugin::Pagination(p) => p.to_js(h)?,
                TablePlugin::Selection(p) => p.to_js(h)?,
                TablePlugin::RowStatus(p) => p.to_js(h)?,
                TablePlugin::Tree(p) => p.to_js(h)?,
                TablePlugin::Resize(p) => p.to_js(h)?,
                TablePlugin::Detail(p) => p.to_js(h)?,
                TablePlugin::Infinite(p) => p.to_js(h)?,
                TablePlugin::Grouped(p) => p.to_js(h)?,
                TablePlugin::ColumnSettings(p) => p.to_js(h)?,
                TablePlugin::LiveColumnSettings(p) => p.to_js(h)?,
                TablePlugin::ColumnTransform(p) => p.to_js(h)?,
            };
            h.set_field(obj.get().raw(), key, value.into_raw())?;
        }
        Ok(obj)
    }
}

#[derive(Clone, Copy)]
pub(super) struct Pinned {
    pub start_count: usize,
    pub end_start: usize,
}
impl Pinned {
    pub fn resolve(columns: &[TableColumn], plugins: TablePlugins) -> Self {
        let mut start_count = 0;
        let mut end_start = columns.len();
        for (_, plugin) in plugins.0 {
            let TablePlugin::StickyColumns(plugin) = plugin else {
                continue;
            };
            let config = plugin.sticky_columns;
            if let Some(keys) = config.start_keys {
                if let Some(i) = columns.iter().rposition(|c| keys.contains(&c.key)) {
                    start_count = start_count.max(i + 1);
                }
            }
            if let Some(keys) = config.end_keys {
                if let Some(i) = columns.iter().position(|c| keys.contains(&c.key)) {
                    end_start = end_start.min(i);
                }
            }
        }
        Self {
            start_count,
            end_start: end_start.max(start_count),
        }
    }
}
