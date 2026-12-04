use crate::components::node_content::{RetainedJsValue, retain_js_value};
use crate::{ContentRenderer, NodeContent};
use nsh_core::{
    element::{JsHost, JsIn, JsOwned, PropError, TsTypes},
    prelude::*,
};

/// Cell display values in insertion order and the original row supplied to a custom renderer.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct TableRecord {
    pub fields: Vec<(String, serde_json::Value)>,
    original: Option<RetainedJsValue>,
    pub(super) group_header: Option<super::TableGroupHeader>,
    // These values have text representations, but are invalid as field keys.
    special_cells: Vec<(String, SpecialCell)>,
    rust_identity: std::rc::Rc<()>,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum SpecialCell {
    Date,
    BigInt,
    NonFiniteNumber,
}

impl TableRecord {
    pub fn new(fields: impl IntoIterator<Item = (String, serde_json::Value)>) -> Self {
        Self {
            fields: fields.into_iter().collect(),
            original: None,
            group_header: None,
            special_cells: Vec::new(),
            rust_identity: Default::default(),
        }
    }
    pub(super) fn identity(&self) -> (bool, u64) {
        match &self.original {
            Some(value) => (true, value.identity()),
            None => (
                false,
                std::rc::Rc::as_ptr(&self.rust_identity) as usize as u64,
            ),
        }
    }
    pub fn display(&self, key: &str) -> String {
        self.fields
            .iter()
            .find(|(k, _)| k == key)
            .map_or_else(String::new, |(_, v)| match v {
                serde_json::Value::String(s) => s.clone(),
                serde_json::Value::Number(n) if n.is_f64() => {
                    let n = n.as_f64().expect("finite JSON number");
                    if n == 0. {
                        "0".into()
                    } else if n.abs() >= 1e21 {
                        format!("{n:e}").replace('e', "e+")
                    } else if n.abs() < 1e-6 {
                        format!("{n:e}")
                    } else {
                        n.to_string()
                    }
                }
                serde_json::Value::Bool(_) | serde_json::Value::Number(_) => v.to_string(),
                _ => String::new(),
            })
    }
}
impl JsValue for TableRecord {
    fn ts_type(_: &mut TsTypes) -> String {
        "Record<string, unknown>".into()
    }
    fn from_js(v: JsIn<'_>) -> Result<Self, PropError> {
        let mut fields = vec![];
        let mut special_cells = Vec::new();
        for key in v.keys()? {
            let field = v.field(&key)?;
            let f = field.get();
            let display = if let Some(s) = f.as_string() {
                serde_json::Value::String(s)
            } else if let Some(b) = f.as_bool() {
                b.into()
            } else if let Some(n) = f.as_number() {
                if n.is_finite() {
                    n.into()
                } else {
                    special_cells.push((key.clone(), SpecialCell::NonFiniteNumber));
                    let label = if n.is_nan() {
                        "NaN"
                    } else if n > 0. {
                        "Infinity"
                    } else {
                        "-Infinity"
                    };
                    label.into()
                }
            } else if let Some(ms) = f.as_date() {
                special_cells.push((key.clone(), SpecialCell::Date));
                if ms.is_finite() {
                    super::super::js_method::invoke(f, "toISOString", vec![])?
                        .get()
                        .as_string()
                        .into()
                } else {
                    serde_json::Value::Null
                }
            } else if f.kind() == nsh_core::element::JsKind::Other {
                // The host groups BigInt and Symbol together. Only BigInt's
                // decimal representation is printable as a default table cell.
                let text = super::super::js_method::invoke(f, "toString", vec![])?
                    .get()
                    .as_string();
                if let Some(text) = text.filter(|s| {
                    let digits = s.strip_prefix('-').unwrap_or(s);
                    !digits.is_empty() && digits.bytes().all(|b| b.is_ascii_digit())
                }) {
                    special_cells.push((key.clone(), SpecialCell::BigInt));
                    text.into()
                } else {
                    serde_json::Value::Null
                }
            } else {
                serde_json::Value::Null
            };
            fields.push((key, display));
        }
        // Only synthetic records carry the symbol. Ordinary caller records may
        // have the same groupKey/count columns or shadow Object.constructor.
        let group_header = if fields.iter().any(|(key, _)| key == "groupKey")
            && fields.iter().any(|(key, _)| key == "count")
        {
            super::super::js_method::symbol_field(v, "astryx.table.groupedRows.header")?
                .map(|marker| super::TableGroupHeader::from_js(marker.get()))
                .transpose()?
        } else {
            None
        };
        Ok(Self {
            fields,
            group_header,
            original: Some(retain_js_value(v)?),
            special_cells,
            rust_identity: Default::default(),
        })
    }
    fn to_js<'a>(&self, h: &'a dyn JsHost) -> Result<JsOwned<'a>, PropError> {
        if let Some(original) = &self.original {
            return original.to_js(h);
        }
        let obj = JsOwned::new(h, h.new_object()?);
        for (key, value) in &self.fields {
            h.set_field(obj.get().raw(), key, value.to_js(h)?.into_raw())?;
        }
        Ok(obj)
    }
}
#[derive(Clone, Copy, Debug, PartialEq, PropEnum)]
pub enum TableWidthType {
    Proportional,
    Pixel,
}
#[derive(Clone, Debug, PartialEq, JsObject)]
pub struct TableColumnWidth {
    pub r#type: TableWidthType,
    pub value: f32,
    pub min_width: Option<f32>,
}
#[derive(Clone, Copy, Debug, Default, PartialEq, PropEnum)]
pub enum TableColumnAlign {
    #[default]
    Start,
    Center,
    End,
}
#[derive(Clone, Debug, Default, PartialEq, JsObject)]
pub struct TableColumn {
    pub key: SharedString,
    pub header: Option<NodeContent>,
    /// Independent controls beside the sortable label or tree disclosure.
    pub render_header_after: Option<ContentRenderer<SharedString>>,
    /// Full-width content on the second line of the header cell.
    pub render_header_below: Option<ContentRenderer<SharedString>>,
    pub width: Option<TableColumnWidth>,
    pub align: Option<TableColumnAlign>,
    pub sortable: Option<super::TableColumnSortable>,
    pub resizable: Option<bool>,
    pub render_cell: Option<ContentRenderer<TableRecord>>,
}
/// Fixed column width in layout points.
pub fn pixel(value: f32) -> TableColumnWidth {
    TableColumnWidth {
        r#type: TableWidthType::Pixel,
        value,
        min_width: None,
    }
}

pub const DEFAULT_MIN_COLUMN_WIDTH: f32 = 120.;

#[derive(Clone, Debug, Default, PartialEq, JsObject)]
pub struct ProportionalWidthOptions {
    pub min_width: Option<f32>,
}

/// Proportional width and its minimum readable size in layout points.
pub fn proportional(
    value: Option<f32>,
    options: Option<ProportionalWidthOptions>,
) -> TableColumnWidth {
    TableColumnWidth {
        r#type: TableWidthType::Proportional,
        value: value.unwrap_or(1.),
        min_width: Some(
            options
                .and_then(|o| o.min_width)
                .unwrap_or(DEFAULT_MIN_COLUMN_WIDTH),
        ),
    }
}

/// Infer column keys and widths from the first record and up to five sample rows.
pub fn generate_columns(rows: &[TableRecord]) -> Vec<TableColumn> {
    let Some(first) = rows.first() else {
        return vec![];
    };
    first
        .fields
        .iter()
        .map(|(key, _)| {
            use unicode_segmentation::UnicodeSegmentation;
            let mut chars = key.graphemes(true);
            let label = chars
                .next()
                .map(|first| first.to_uppercase() + chars.as_str())
                .unwrap_or_default();
            let mut size = label.encode_utf16().count();
            let mut longest = size;
            for row in rows.iter().take(5) {
                if row
                    .special_cells
                    .iter()
                    .any(|(k, kind)| k == key && *kind != SpecialCell::NonFiniteNumber)
                {
                    continue;
                }
                let s = row.display(key);
                size = size.max(s.encode_utf16().count());
                longest = longest.max(
                    s.split([' ', '\t', '\n'])
                        .map(|v| v.encode_utf16().count())
                        .max()
                        .unwrap_or(0),
                );
            }
            TableColumn {
                key: key.clone().into(),
                header: Some(label.into()),
                width: Some(TableColumnWidth {
                    r#type: TableWidthType::Proportional,
                    value: if size <= 6 {
                        1.
                    } else if size <= 15 {
                        2.
                    } else {
                        3.
                    },
                    min_width: Some(
                        (8. * longest as f32).max(super::DEFAULT_FLEXIBLE_COLUMN_MIN_WIDTH),
                    ),
                }),
                ..Default::default()
            }
        })
        .collect()
}

/// Row identity from a record field or a synchronous accessor of the original record.
#[derive(Clone, Debug, PartialEq)]
pub enum TableIdKey {
    Field(SharedString),
    Accessor(crate::SyncCallbackProp<TableRecord, TableRowId>),
}

impl From<&str> for TableIdKey {
    fn from(key: &str) -> Self {
        Self::Field(key.to_owned().into())
    }
}

#[derive(Clone, Debug, PartialEq)]
pub enum TableRowId {
    String(SharedString),
    Number(f64),
}

impl JsValue for TableRowId {
    fn ts_type(_: &mut TsTypes) -> String {
        "string | number".into()
    }

    fn from_js(value: JsIn<'_>) -> Result<Self, PropError> {
        if let Some(key) = value.as_string() {
            return Ok(Self::String(key.into()));
        }
        if let Some(key) = value.as_number().filter(|n| n.is_finite()) {
            return Ok(Self::Number(key));
        }
        Err(value.expected("a string or finite row number"))
    }

    fn to_js<'a>(&self, h: &'a dyn JsHost) -> Result<JsOwned<'a>, PropError> {
        match self {
            Self::String(key) => key.to_js(h),
            Self::Number(key) => key.to_js(h),
        }
    }
}
impl JsValue for TableIdKey {
    fn ts_type(t: &mut TsTypes) -> String {
        format!(
            "string | {}",
            crate::SyncCallbackProp::<TableRecord, TableRowId>::ts_type(t)
        )
    }
    fn from_js(value: JsIn<'_>) -> Result<Self, PropError> {
        if let Some(key) = value.as_string() {
            return Ok(Self::Field(key.into()));
        }
        crate::SyncCallbackProp::from_js(value).map(Self::Accessor)
    }
    fn to_js<'a>(&self, h: &'a dyn JsHost) -> Result<JsOwned<'a>, PropError> {
        match self {
            Self::Field(key) => key.to_js(h),
            Self::Accessor(cb) => cb.to_js(h),
        }
    }
}

#[derive(Clone, PartialEq)]
pub(super) struct DataRow {
    pub id: String,
    pub valid_id: bool,
    pub item: TableRecord,
}

pub(super) fn window_keys(mut rows: Vec<DataRow>, windowing: bool) -> (Vec<DataRow>, bool) {
    let mut valid_ids = true;
    if windowing {
        let mut counts = std::collections::HashMap::new();
        for record in &rows {
            *counts.entry(record.id.clone()).or_insert(0usize) += 1;
        }
        for (index, record) in rows.iter_mut().enumerate() {
            if !record.valid_id || counts[&record.id] != 1 {
                valid_ids = false;
                record.id = format!("fallback:{index}");
            } else {
                record.id = format!("key:{}", record.id);
            }
        }
    }
    (rows, valid_ids)
}

pub(super) fn keyed_rows(
    data: Prop<Option<Vec<TableRecord>>>,
    key: Prop<Option<TableIdKey>>,
) -> Signal<Option<Vec<DataRow>>> {
    let resolved = signal(None);
    effect(move || {
        let key = key.get();
        let Some(rows) = data.get() else {
            resolved.set(None);
            return;
        };
        if let Some(TableIdKey::Accessor(accessor)) = key {
            // The engine owns JavaScript callbacks. Publish the new rows and their keys
            // together, and cancel the previous computation if the data changes in flight.
            let task = spawn(async move {
                let mut entries = Vec::with_capacity(rows.len());
                for (i, row) in rows.into_iter().enumerate() {
                    let (id, valid_id) = match accessor.call(row.clone()).await {
                        Ok(TableRowId::String(s)) => (format!("s:{s}"), true),
                        Ok(TableRowId::Number(n)) => (format!("n:{n}"), true),
                        Err(_) => (format!("invalid:{i}"), false),
                    };
                    entries.push(DataRow {
                        id,
                        valid_id,
                        item: row,
                    });
                }
                resolved.set(Some(entries));
            });
            cleanup(move || task.cancel());
        } else {
            let rows = rows
                .into_iter()
                .enumerate()
                .map(|(i, row)| {
                    let (id, valid_id) = match &key {
                        Some(TableIdKey::Field(name)) => {
                            let valid = !row.special_cells.iter().any(|(k, _)| k == name.as_str())
                                && row.fields.iter().any(|(k, v)| {
                                    k == name.as_str() && (v.is_string() || v.is_number())
                                });
                            (row.display(name), valid)
                        }
                        _ => (i.to_string(), false),
                    };
                    DataRow {
                        id,
                        valid_id,
                        item: row,
                    }
                })
                .collect();
            resolved.set(Some(rows));
        }
    });
    resolved
}
