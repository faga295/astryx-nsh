use super::{DataRow, TableColumn, TableColumnAlign, TableRecord, pixel};
use crate::components::node_content::{RetainedJsValue, retain_js_value};
use crate::{NodeContent, SyncCallbackProp};
use nsh_core::element::{Instance, JsHost, JsIn, JsOwned, PropError, Ret, TsTypes};
use nsh_core::prelude::*;
use std::collections::HashMap;

#[derive(Clone, Debug, Default, PartialEq, JsObject)]
pub struct UseTableRowIndexConfig {
    pub data: Option<Vec<TableRecord>>,
    pub get_row_key: Option<SyncCallbackProp<TableRecord, SharedString>>,
    pub label: Option<NodeContent>,
    pub start_from: Option<f64>,
}
#[derive(Clone, Debug, PartialEq, JsObject)]
pub struct TableRowIndexPlugin {
    pub row_index: UseTableRowIndexConfig,
}

pub fn use_table_row_index(config: Option<UseTableRowIndexConfig>) -> TableRowIndexPlugin {
    TableRowIndexPlugin {
        row_index: config.unwrap_or_default(),
    }
}

#[derive(Clone, Debug, PartialEq, JsObject)]
pub(super) struct RowIndexCell {
    pub item: TableRecord,
    pub logical_index: usize,
}

/// The installed package's synthetic column can be inspected by subsequent JS plugins.
#[derive(Clone, Debug, PartialEq)]
pub struct ScriptRowIndex {
    pub(super) config: UseTableRowIndexConfig,
    pub(super) column: RetainedJsValue,
    pub(super) definition: TableColumn,
    pub(super) render: crate::ContentRenderer<RowIndexCell>,
    pub(super) bind: Option<crate::ContentRenderer<super::binding::TableBinding<RowIndexTarget>>>,
    original: RetainedJsValue,
}

impl ScriptRowIndex {
    pub(super) fn decode(plugin: JsIn<'_>, column: JsIn<'_>) -> Result<Self, PropError> {
        // The JS lookup reads its reference rows only when a cell first needs a number.
        let config = plugin.field("rowIndex")?;
        let mut definition = TableColumn::from_js(column)?;
        definition.render_cell = None;
        Ok(Self {
            config: UseTableRowIndexConfig {
                start_from: JsValue::from_js(config.get().field("startFrom")?.get())?,
                ..Default::default()
            },
            column: retain_js_value(column)?,
            definition,
            render: JsValue::from_js(plugin.field("renderIndexCell")?.get())?,
            original: retain_js_value(plugin)?,
            bind: JsValue::from_js(plugin.field("bindRowIndex")?.get())?,
        })
    }

    pub(super) fn observe(
        &self,
        host: nsh_core::NodeId,
        key: &str,
        state: Signal<super::TablePlugin>,
    ) -> AnyElement {
        let target = RowIndexTarget(crate::components::callback::UiCommand::new(move |next| {
            state.set(super::TablePlugin::ScriptRowIndex(next));
        }));
        self.bind
            .as_ref()
            .expect("mounted row index observer")
            .render_value(
                host,
                format!("row-index-layout:{key}"),
                super::binding::TableBinding(Instance::new(target)),
            )
    }

    pub(super) fn to_js<'a>(&self, host: &'a dyn JsHost) -> Result<JsOwned<'a>, PropError> {
        self.original.to_js(host)
    }
}

impl nsh_core::element::Arg for ScriptRowIndex {
    fn ts_type(_: &mut TsTypes) -> String {
        "unknown".into()
    }
    fn from_js(value: JsIn<'_>) -> Result<Self, PropError> {
        Self::decode(value, value.field("rowIndexColumn")?.get())
    }
}

#[class(interface)]
pub struct RowIndexTarget(crate::components::callback::UiCommand<ScriptRowIndex>);

#[class]
impl RowIndexTarget {
    /// Refresh the synthetic column and its fixed-height windowing eligibility.
    pub fn update(&self, index: ScriptRowIndex) {
        self.0.send(index);
    }
}

pub struct FlatRowIndex(pub TableRowIndexPlugin);
impl Ret for FlatRowIndex {
    fn ts_type(t: &mut TsTypes) -> String {
        <TableRowIndexPlugin as JsValue>::ts_type(t);
        t.declare("FlatRowIndexPlugin", |_| "export interface FlatRowIndexPlugin extends TableRowIndexPlugin { readonly rowModel: 'flat' }".into())
    }
    fn into_js<'a>(self, host: &'a dyn JsHost) -> Result<JsOwned<'a>, PropError> {
        let plugin = self.0.to_js(host)?;
        host.set_field(plugin.get().raw(), "rowModel", host.new_string("flat")?)?;
        Ok(plugin)
    }
}

pub(super) const KEY: &str = "__rowIndex";

const MIN_WIDTH: f32 = 48.;
pub(super) fn windowed_width(rows: usize, inset: f32, has_border: bool) -> f32 {
    let digits = measure_text("12px monospace", &rows.to_string());
    let padding = 2. * inset;
    let border = if has_border { 1. } else { 0. };
    MIN_WIDTH.max((digits.0 + padding + border + 1.).ceil())
}

impl UseTableRowIndexConfig {
    pub(super) fn column(&self) -> TableColumn {
        TableColumn {
            key: KEY.into(),
            resizable: Some(false),
            header: Some(self.label.clone().unwrap_or_else(|| "#".into())),
            width: Some(pixel(MIN_WIDTH)),
            align: Some(TableColumnAlign::End),
            ..Default::default()
        }
    }
}

/// A windowed table numbers logical rows without calling a secondary key accessor.
/// Otherwise an explicit reference list controls numbering even across subsets.
#[derive(Clone, Copy)]
pub(super) struct RowNumbers {
    first: f64,
    positions: Option<Signal<Vec<Option<usize>>>>,
}
impl RowNumbers {
    pub(super) fn new(config: UseTableRowIndexConfig, rows: &[DataRow], windowed: bool) -> Self {
        let first = config.start_from.unwrap_or(1.);
        let Some(data) = config.data.filter(|_| !windowed) else {
            return Self {
                first,
                positions: None,
            };
        };
        let positions = signal(Vec::new());
        if let Some(key) = config.get_row_key {
            let records: Vec<_> = rows.iter().map(|row| row.item.clone()).collect();
            spawn(async move {
                let mut index = HashMap::new();
                for (i, record) in data.into_iter().enumerate() {
                    if let Ok(id) = key.call(record).await {
                        index.insert(id, i);
                    }
                }
                let mut matched = Vec::with_capacity(records.len());
                for record in records {
                    matched.push(
                        key.call(record)
                            .await
                            .ok()
                            .and_then(|id| index.get(&id).copied()),
                    );
                }
                positions.set(matched);
            });
        } else {
            let by_identity: HashMap<_, _> = data
                .iter()
                .enumerate()
                .map(|(i, record)| (record.identity(), i))
                .collect();
            positions.set(
                rows.iter()
                    .map(|row| by_identity.get(&row.item.identity()).copied())
                    .collect(),
            );
        }
        Self {
            first,
            positions: Some(positions),
        }
    }
    pub(super) fn label(self, index: usize) -> String {
        let index = match self.positions {
            Some(positions) => positions.with(|p| p.get(index).copied().flatten()),
            None => Some(index),
        };
        index.map_or_else(String::new, |n| (self.first + n as f64).to_string())
    }
}
