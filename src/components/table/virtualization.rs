use nsh_core::{
    element::{Arg, Instance, JsHost, JsIn, JsOwned, PropError, Ret, TsTypes},
    prelude::*,
};

/// Initial viewport estimate and minimum total row height in layout points.
#[derive(Clone, Copy, Debug, PartialEq, JsObject)]
pub struct UseTableRowsVirtualizationConfig {
    pub row_height: f32,
    pub initial_viewport_height: f32,
}

/// Inline viewport estimate used until the table is measured.
#[derive(Clone, Copy, Debug, PartialEq, JsObject)]
pub struct UseTableColumnsVirtualizationConfig {
    pub initial_viewport_width: f32,
}

#[class(interface)]
pub struct TableGeometry {
    pub config: UseTableRowsVirtualizationConfig,
}
#[class]
impl TableGeometry {}

#[class(interface)]
pub struct TableColumnGeometry {
    pub config: UseTableColumnsVirtualizationConfig,
}
#[class]
impl TableColumnGeometry {}

/// One opaque capability returned to a TSX caller.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum TableAxisCapability {
    Rows(UseTableRowsVirtualizationConfig),
    Columns(UseTableColumnsVirtualizationConfig),
}

impl JsValue for TableAxisCapability {
    fn ts_type(t: &mut TsTypes) -> String {
        t.declare("TableVirtualizationCapability", |_| "export interface TableVirtualizationCapability { readonly '@astryxdesign/core/table-virtualization/v1': never }".into())
    }

    fn from_js(v: JsIn<'_>) -> Result<Self, PropError> {
        if let Ok(instance) = <Instance<TableGeometry> as Arg>::from_js(v) {
            return Ok(Self::Rows(instance.with(|c| c.config)));
        }
        if let Ok(instance) = <Instance<TableColumnGeometry> as Arg>::from_js(v) {
            return Ok(Self::Columns(instance.with(|c| c.config)));
        }
        if v.kind() == nsh_core::element::JsKind::Object {
            let obj = v.field("constructor")?;
            let built_in = crate::components::list_swipe::static_builtin;
            let symbols = built_in(obj.get(), "getOwnPropertySymbols", &[v])?;
            for i in 0..symbols.get().array_len()?.unwrap_or(0) {
                let symbol = symbols.get().index(i)?;
                let brand = symbol.get().field("description")?.get().as_string();
                let descriptor =
                    || built_in(obj.get(), "getOwnPropertyDescriptor", &[v, symbol.get()]);
                match brand.as_deref() {
                    Some("@astryxdesign/core/table/virtualization-capability/v1") => {
                        return <UseTableRowsVirtualizationConfig as JsValue>::from_js(
                            descriptor()?.get().field("value")?.get(),
                        )
                        .map(Self::Rows);
                    }
                    Some("@astryxdesign/core/table/columns-virtualization-capability/v1") => {
                        return <UseTableColumnsVirtualizationConfig as JsValue>::from_js(
                            descriptor()?.get().field("value")?.get(),
                        )
                        .map(Self::Columns);
                    }
                    _ => {}
                }
            }
        }
        Err(v.expected("a table virtualization capability"))
    }

    fn to_js<'a>(&self, h: &'a dyn JsHost) -> Result<JsOwned<'a>, PropError> {
        match *self {
            Self::Rows(config) => Instance::new(TableGeometry { config }).into_js(h),
            Self::Columns(config) => Instance::new(TableColumnGeometry { config }).into_js(h),
        }
    }
}

/// Table accepts one capability per axis. Invalid lists disable both windows.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct TableVirtualizationCapability {
    pub(super) rows: Option<UseTableRowsVirtualizationConfig>,
    pub(super) columns: Option<UseTableColumnsVirtualizationConfig>,
}

impl TableVirtualizationCapability {
    /// Window rows and columns of the same table.
    pub fn both(
        rows: UseTableRowsVirtualizationConfig,
        columns: UseTableColumnsVirtualizationConfig,
    ) -> Self {
        Self {
            rows: Some(rows),
            columns: Some(columns),
        }
    }
}
impl JsValue for TableVirtualizationCapability {
    fn ts_type(t: &mut TsTypes) -> String {
        let axis = <TableAxisCapability as JsValue>::ts_type(t);
        format!("{axis} | ReadonlyArray<{axis}>")
    }
    fn from_js(v: JsIn<'_>) -> Result<Self, PropError> {
        let mut result = Self::default();
        let mut add = |value| match <TableAxisCapability as JsValue>::from_js(value) {
            Ok(TableAxisCapability::Rows(c)) if result.rows.is_none() => {
                result.rows = Some(c);
                true
            }
            Ok(TableAxisCapability::Columns(c)) if result.columns.is_none() => {
                result.columns = Some(c);
                true
            }
            _ => false,
        };
        if let Some(count) = v.array_len()? {
            for index in 0..count {
                if !add(v.index(index)?.get()) {
                    return Ok(Self::default());
                }
            }
        } else {
            add(v);
        }
        Ok(result)
    }
    fn to_js<'a>(&self, h: &'a dyn JsHost) -> Result<JsOwned<'a>, PropError> {
        let axes = self
            .rows
            .map(TableAxisCapability::Rows)
            .into_iter()
            .chain(self.columns.map(TableAxisCapability::Columns))
            .collect::<Vec<_>>();
        if let [axis] = axes.as_slice() {
            axis.to_js(h)
        } else {
            axes.to_js(h)
        }
    }
}

pub fn use_table_rows_virtualization(
    config: UseTableRowsVirtualizationConfig,
) -> TableVirtualizationCapability {
    TableVirtualizationCapability {
        rows: Some(config),
        columns: None,
    }
}
pub fn use_table_columns_virtualization(
    config: UseTableColumnsVirtualizationConfig,
) -> TableVirtualizationCapability {
    TableVirtualizationCapability {
        columns: Some(config),
        rows: None,
    }
}

#[module]
pub struct TableFunctions;
#[module(flat)]
impl TableFunctions {
    pub const DEFAULT_MIN_COLUMN_WIDTH: f32 = super::DEFAULT_MIN_COLUMN_WIDTH;

    pub fn pixel(value: f32) -> super::TableColumnWidth {
        super::pixel(value)
    }
    pub fn proportional(
        value: Option<f32>,
        options: Option<super::ProportionalWidthOptions>,
    ) -> super::TableColumnWidth {
        super::proportional(value, options)
    }
    pub fn generate_columns(data: Vec<super::TableRecord>) -> Vec<super::TableColumn> {
        super::generate_columns(&data)
    }

    /// Slice the supplied data for one page, retaining the original entries.
    pub fn paginate_data(
        data: super::pagination::TableArray,
        page: f64,
        page_size: f64,
    ) -> super::pagination::TablePage {
        super::pagination::TablePage::new(data, page, page_size)
    }

    /// Render caller-controlled pagination around this table.
    pub fn use_table_pagination(
        config: super::pager::TablePaginationArgument,
    ) -> super::TablePaginationPlugin {
        super::use_table_pagination(config.0)
    }

    /// Filter and reorder columns using the caller's active column keys.
    pub fn use_table_column_settings(
        config: super::column_settings::ColumnSettingsConfig,
    ) -> super::column_settings::SettingsPlugin {
        super::column_settings::SettingsPlugin(config)
    }

    /// Read and update the caller's controlled column visibility and order.
    pub fn use_table_column_settings_state(
        config: super::column_settings::ColumnSettingsConfig,
    ) -> super::column_settings_state::ColumnSettingsState {
        super::column_settings_state::ColumnSettingsState(config)
    }

    /// Convert active column filters to PowerSearch filters in column order.
    pub fn to_search_filters(
        filters: super::search_filters::TableFilterState,
        columns: super::search_filters::TableFilterColumns,
        search_config: super::search_filters::FilterConfig,
    ) -> super::search_filters::SearchFilters {
        super::search_filters::SearchFilters {
            filters,
            columns,
            config: search_config,
        }
    }

    /// Read a static action list or call its getter at menu-open time.
    pub fn resolve_context_actions(
        actions: super::context_actions::TableContextActions,
    ) -> super::context_actions::ResolvedContextActions {
        super::context_actions::ResolvedContextActions(actions)
    }

    /// Numeric collation ranks for runtimes using the Apple system collator.
    pub fn table_collation_ranks(locale: String, values: Vec<String>) -> Option<Vec<u32>> {
        #[cfg(target_vendor = "apple")]
        return super::collation::ranks(&locale, &values);
        #[cfg(not(target_vendor = "apple"))]
        {
            let _ = (locale, values);
            None
        }
    }

    /// Named plugin slots, in the same order used by the native Table.
    pub fn table_plugin_slots() -> Vec<String> {
        super::sticky::PLUGIN_ORDER
            .iter()
            .map(|&slot| slot.to_owned())
            .collect()
    }

    /// Install keyboard and pointer column resizing with caller-owned pixel widths.
    pub fn use_table_column_resize(
        config: super::resize::TableResizeArgument,
    ) -> super::resize::TableResizeResult {
        super::resize::TableResizeResult(config)
    }

    /// Install caller-controlled sorting on columns marked sortable.
    pub fn use_table_sortable(config: super::UseTableSortableConfig) -> super::TableSortablePlugin {
        super::use_table_sortable(config)
    }

    /// Prepend a row-number column, optionally following an external record order.
    pub fn use_table_row_index(
        config: Option<super::UseTableRowIndexConfig>,
    ) -> super::row_index::FlatRowIndex {
        super::row_index::FlatRowIndex(super::use_table_row_index(config))
    }

    /// Pin contiguous column runs to the logical start and end edges of the viewport.
    pub fn use_table_sticky_columns(
        config: super::UseTableStickyColumnsConfig,
    ) -> super::TableStickyColumnsPlugin {
        super::use_table_sticky_columns(config)
    }

    /// Render the visible flat rows when their identities and geometry permit it.
    pub fn use_table_rows_virtualization(
        config: UseTableRowsVirtualizationConfig,
    ) -> TableAxisCapability {
        TableAxisCapability::Rows(config)
    }
    /// Render the visible columns plus two columns of overscan on either side.
    pub fn use_table_columns_virtualization(
        config: UseTableColumnsVirtualizationConfig,
    ) -> TableAxisCapability {
        TableAxisCapability::Columns(config)
    }
}
