//! The static source keeps the caller's array live, including each option's identity.
use super::{RetainedJsValue, SearchSource, SearchableItem, retain_js_value};
use crate::components::js_method::invoke;
use nsh_core::{
    element::{Arg, Callback, Instance, JsHost, JsIn, JsKind, JsOwned, PropError, Ret, TsTypes},
    prelude::*,
};

pub struct StaticItems(RetainedJsValue);

impl Arg for StaticItems {
    fn ts_type(t: &mut TsTypes) -> String {
        <SearchSource as JsValue>::ts_type(t);
        t.declare("createStaticSource", |_| "export declare function createStaticSource<T extends SearchableItem>(items: T[], options?: CreateStaticSourceOptions<T>): SearchSource<T>;".into());
        "SearchableItem[]".into()
    }

    fn from_js(value: JsIn<'_>) -> Result<Self, PropError> {
        if value.kind() != JsKind::Array {
            return Err(value.expected("an array of searchable items"));
        }
        Ok(Self(retain_js_value(value)?))
    }
}

#[derive(Clone)]
pub struct SourceOptions(Option<RetainedJsValue>);

impl JsValue for SourceOptions {
    fn ts_type(t: &mut TsTypes) -> String {
        t.declare("CreateStaticSourceOptions", |_| "export interface CreateStaticSourceOptions<T extends SearchableItem = SearchableItem> { keywords?: (item: T) => string[]; }".into())
    }
    fn from_js(value: JsIn<'_>) -> Result<Self, PropError> {
        let keywords = value.field("keywords")?;
        if !keywords.get().is_nullish() && keywords.get().kind() != JsKind::Function {
            return Err(keywords.get().expected("a keyword getter"));
        }
        Ok(Self(JsValue::from_js(keywords.get())?))
    }
    fn to_js<'a>(&self, host: &'a dyn JsHost) -> Result<JsOwned<'a>, PropError> {
        let options = JsOwned::new(host, host.new_object()?);
        if let Some(keywords) = &self.0 {
            host.set_field(
                options.get().raw(),
                "keywords",
                keywords.to_js(host)?.into_raw(),
            )?;
        }
        Ok(options)
    }
}

#[class(interface)]
pub struct StaticSearchSource {
    items: RetainedJsValue,
    options: Option<SourceOptions>,
}

#[class]
impl StaticSearchSource {
    /// Return the original array, including changes made since the source was created.
    pub fn bootstrap(&self) -> RetainedJsValue {
        self.items.clone()
    }

    /// Search by label or by the optional keywords, in the caller's item order.
    pub fn search(&self, query: String) -> StaticMatches {
        // ECMAScript trim includes the byte-order mark and excludes U+0085.
        let query =
            query.trim_matches(|c: char| (c.is_whitespace() && c != '\u{85}') || c == '\u{feff}');
        StaticMatches {
            items: self.items.clone(),
            options: self.options.clone(),
            query: query.to_lowercase(),
        }
    }
}

pub struct StaticMatches {
    items: RetainedJsValue,
    options: Option<SourceOptions>,
    query: String,
}

impl Ret for StaticMatches {
    fn ts_type(t: &mut TsTypes) -> String {
        <Vec<SearchableItem> as JsValue>::ts_type(t)
    }
    fn into_js<'a>(self, host: &'a dyn JsHost) -> Result<JsOwned<'a>, PropError> {
        let values = self.items.to_js(host)?;
        if self.query.is_empty() {
            return Ok(values);
        }
        let keywords: Option<Callback<RetainedJsValue, Vec<String>>> = self
            .options
            .and_then(|options| options.0)
            .map(|getter| Arg::from_js(getter.to_js(host)?.get()))
            .transpose()?;
        let values = values.get();
        let mut matches = Vec::new();
        for i in 0..values.array_len()?.unwrap_or(0) {
            let item = values.index(i)?;
            // Array.filter skips holes and entries removed by an earlier keyword callback.
            if item.get().kind() == JsKind::Undefined {
                continue;
            }
            let label = item.get().field("label")?;
            let label = label
                .get()
                .as_string()
                .ok_or_else(|| label.get().expected("a label"))?;
            if label.to_lowercase().contains(&self.query) {
                matches.push(item);
            } else if let Some(keywords) = &keywords {
                let words = keywords
                    .call(retain_js_value(item.get())?)
                    .map_err(PropError)?;
                if words
                    .iter()
                    .any(|word| word.to_lowercase().contains(&self.query))
                {
                    matches.push(item);
                }
            }
        }
        let items = matches.into_iter().map(JsOwned::into_raw).collect();
        Ok(JsOwned::new(host, host.new_array(items)?))
    }
}

pub struct StaticSource(StaticSearchSource);
impl Ret for StaticSource {
    fn ts_type(t: &mut TsTypes) -> String {
        <SearchSource as JsValue>::ts_type(t)
    }
    fn into_js<'a>(self, host: &'a dyn JsHost) -> Result<JsOwned<'a>, PropError> {
        let instance = Instance::new(self.0);
        let source = JsOwned::new(host, host.new_object()?);
        for name in ["search", "bootstrap"] {
            let receiver = instance.clone().into_js(host)?;
            let method = receiver.get().field(name)?;
            let bound = invoke(method.get(), "bind", vec![receiver])?;
            host.set_field(source.get().raw(), name, bound.into_raw())?;
        }
        Ok(source)
    }
}

#[module]
pub struct SearchSourceFunctions;
#[module(flat)]
impl SearchSourceFunctions {
    /// Create a synchronous search source matching labels and optional keywords by substring.
    pub fn create_static_source(
        items: StaticItems,
        options: Option<SourceOptions>,
    ) -> StaticSource {
        StaticSource(StaticSearchSource {
            items: items.0,
            options,
        })
    }
}
