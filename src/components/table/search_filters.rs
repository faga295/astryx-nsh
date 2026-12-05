//! Translate table filter values without losing JavaScript arrays or non-finite numbers.
use crate::components::{
    js_method::invoke,
    node_content::{RetainedJsValue, retain_js_value},
};
use nsh_core::{
    element::{Arg, JsHost, JsIn, JsKind, JsOwned, PropError, Ret, TsTypes},
    prelude::*,
};

pub struct TableFilterState(RetainedJsValue);

impl Arg for TableFilterState {
    fn ts_type(t: &mut TsTypes) -> String {
        t.declare("TableFilterValue", |_| {
            "export type TableFilterValue = string | number | string[];".into()
        });
        t.declare("toSearchFilters", |_| "export declare function toSearchFilters<T extends Record<string, unknown>>(filters: TableFilterState, columns: ReadonlyArray<{key: string; filter?: string | TableFilterFieldRef}>, searchConfig: PowerSearchConfig): PowerSearchFilter[];".into());
        t.declare("TableFilterState", |_| {
            "export type TableFilterState = Record<string, TableFilterValue | undefined>;".into()
        })
    }
    fn from_js(v: JsIn<'_>) -> Result<Self, PropError> {
        retain_js_value(v).map(Self)
    }
}

pub struct TableFilterColumns(RetainedJsValue);
impl Arg for TableFilterColumns {
    fn ts_type(t: &mut TsTypes) -> String {
        t.declare("TableFilterFieldRef", |_| {
            "export interface TableFilterFieldRef { field: string; operator?: string; }".into()
        });
        "ReadonlyArray<{ key: string; filter?: string | TableFilterFieldRef }>".into()
    }
    fn from_js(v: JsIn<'_>) -> Result<Self, PropError> {
        retain_js_value(v).map(Self)
    }
}

pub struct FilterConfig(RetainedJsValue);
impl Arg for FilterConfig {
    fn ts_type(t: &mut TsTypes) -> String {
        <crate::PowerSearchConfig as JsValue>::ts_type(t)
    }
    fn from_js(v: JsIn<'_>) -> Result<Self, PropError> {
        retain_js_value(v).map(Self)
    }
}

pub struct SearchFilters {
    pub filters: TableFilterState,
    pub columns: TableFilterColumns,
    pub config: FilterConfig,
}

fn named<'a>(items: JsIn<'a>, key: &str) -> Result<Option<JsOwned<'a>>, PropError> {
    for index in 0..items.array_len()?.unwrap_or(0) {
        let item = items.index(index)?;
        if item.get().field("key")?.get().as_string().as_deref() == Some(key) {
            return Ok(Some(item));
        }
    }
    Ok(None)
}

fn entity_list<'a>(items: JsIn<'a>) -> Result<JsOwned<'a>, PropError> {
    let host = items.host();
    let length = items.array_len()?.unwrap_or(0);
    // Array(length) preserves holes, including holes after the last entity.
    let array = JsOwned::new(host, host.new_array(vec![])?);
    let entities = invoke(
        array.get(),
        "constructor",
        vec![JsOwned::new(host, host.new_number(length as f64))],
    )?;
    for i in 0..length {
        let id = items.index(i)?;
        if id.get().kind() == JsKind::Undefined {
            continue;
        }
        let entity = JsOwned::new(host, host.new_object()?);
        let label = id
            .get()
            .as_string()
            .ok_or_else(|| id.get().expected("an entity id"))?;
        host.set_field(entity.get().raw(), "id", id.into_raw())?;
        host.set_field(entity.get().raw(), "label", host.new_string(&label)?)?;
        host.set_field(entities.get().raw(), &i.to_string(), entity.into_raw())?;
    }
    Ok(entities)
}

fn convert<'a>(input: JsOwned<'a>, kind: &str) -> Result<Option<JsOwned<'a>>, PropError> {
    let v = input.get();
    let h = v.host();
    let (key, value) = match (kind, v.kind()) {
        ("enum" | "time" | "string", JsKind::String)
        | ("float" | "integer", JsKind::Number)
        | ("enum_list" | "string_list", JsKind::Array) => ("value", input),
        ("entity_list", JsKind::Array) => ("value", entity_list(v)?),
        ("date_absolute", JsKind::String) => {
            let date = JsOwned::new(h, h.new_date(0.)?);
            let constructor = date.get().field("constructor")?;
            let millis = invoke(constructor.get(), "parse", vec![input])?;
            let seconds = (millis.get().as_number().unwrap_or(f64::NAN) / 1000.).floor();
            ("unixSeconds", JsOwned::new(h, h.new_number(seconds)))
        }
        _ => return Ok(None),
    };
    let result = JsOwned::new(h, h.new_object()?);
    h.set_field(result.get().raw(), "type", h.new_string(kind)?)?;
    h.set_field(result.get().raw(), key, value.into_raw())?;
    Ok(Some(result))
}

impl Ret for SearchFilters {
    fn ts_type(t: &mut TsTypes) -> String {
        <Vec<crate::PowerSearchFilter> as JsValue>::ts_type(t)
    }
    fn into_js<'a>(self, h: &'a dyn JsHost) -> Result<JsOwned<'a>, PropError> {
        let filters = self.filters.0.to_js(h)?;
        let columns = self.columns.0.to_js(h)?;
        let config = self.config.0.to_js(h)?;
        let mut result = Vec::new();
        for index in 0..columns.get().array_len()?.unwrap_or(0) {
            let column = columns.get().index(index)?;
            let binding = column.get().field("filter")?;
            let binding = binding.get();
            if binding.is_nullish() || binding.as_string().is_some_and(|name| name.is_empty()) {
                continue;
            }
            let key = column
                .get()
                .field("key")?
                .get()
                .as_string()
                .unwrap_or_default();
            let input = filters.get().field(&key)?;
            if input.get().is_nullish() {
                continue;
            }
            let (field_key, explicit_operator) = match binding.as_string() {
                Some(name) => (name, None),
                None => (
                    binding
                        .field("field")?
                        .get()
                        .as_string()
                        .unwrap_or_default(),
                    binding.field("operator")?.get().as_string(),
                ),
            };
            let fields = config.get().field("fields")?;
            let Some(field) = named(fields.get(), &field_key)? else {
                continue;
            };
            let operators = field.get().field("operators")?;
            let requested = match explicit_operator.filter(|key| !key.is_empty()) {
                Some(key) => Some(key),
                None => field
                    .get()
                    .field("defaultOperator")?
                    .get()
                    .as_string()
                    .filter(|key| !key.is_empty()),
            };
            let operator = match requested {
                Some(key) => {
                    let Some(op) = named(operators.get(), &key)? else {
                        continue;
                    };
                    op
                }
                None => operators.get().index(0)?,
            };
            if operator.get().is_nullish() {
                continue;
            }
            let kind = operator.get().field("value")?.get().field("type")?;
            let Some(value) = convert(input, &kind.get().as_string().unwrap_or_default())? else {
                continue;
            };
            let filter = JsOwned::new(h, h.new_object()?);
            h.set_field(filter.get().raw(), "field", h.new_string(&field_key)?)?;
            h.set_field(
                filter.get().raw(),
                "operator",
                operator.get().field("key")?.into_raw(),
            )?;
            h.set_field(filter.get().raw(), "value", value.into_raw())?;
            result.push(filter);
        }
        let items = result.into_iter().map(JsOwned::into_raw).collect();
        Ok(JsOwned::new(h, h.new_array(items)?))
    }
}
