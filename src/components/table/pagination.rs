use super::super::node_content::{RetainedJsValue, retain_js_value};
use nsh_core::element::{Arg, JsHost, JsIn, JsKind, JsOwned, PropError, Ret, TsTypes};
use std::ops::Range;

pub(super) fn positive_integer(value: f64, fallback: usize) -> usize {
    if value.is_finite() {
        (value as usize).max(1)
    } else {
        fallback
    }
}

fn page_range(page: f64, page_size: f64) -> Range<usize> {
    let size = positive_integer(page_size, 10);
    let start = (positive_integer(page, 1) - 1).saturating_mul(size);
    start..start.saturating_add(size)
}

/// The records on a one-based page, preserving the original records.
pub fn paginate_data<T>(data: &[T], page: f64, page_size: f64) -> &[T] {
    let range = page_range(page, page_size);
    &data[range.start.min(data.len())..range.end.min(data.len())]
}

// Slice in the caller's engine so sparse arrays and the identity of every
// selected value survive the native boundary, including non-JSON values.
pub struct TableArray(RetainedJsValue);
impl Arg for TableArray {
    fn ts_type(types: &mut TsTypes) -> String {
        types.declare("paginateData", |_| "export declare function paginateData<T>(data: T[], page: number, pageSize: number): T[];".into());
        "unknown[]".into()
    }

    fn from_js(value: JsIn<'_>) -> Result<Self, PropError> {
        if value.kind() != JsKind::Array {
            return Err(value.expected("an array"));
        }
        Ok(Self(retain_js_value(value)?))
    }
}
pub struct TablePage {
    array: TableArray,
    range: Range<usize>,
}
impl TablePage {
    pub(super) fn new(array: TableArray, page: f64, page_size: f64) -> Self {
        Self {
            array,
            range: page_range(page, page_size),
        }
    }
}
impl Ret for TablePage {
    fn ts_type(_: &mut TsTypes) -> String {
        "unknown[]".into()
    }
    fn into_js<'a>(self, host: &'a dyn JsHost) -> Result<JsOwned<'a>, PropError> {
        let array = self.array.0.to_js(host)?;
        let start = JsOwned::new(host, host.new_number(self.range.start as f64));
        let end = JsOwned::new(host, host.new_number(self.range.end as f64));
        crate::components::js_method::invoke(array.get(), "slice", vec![start, end])
    }
}
