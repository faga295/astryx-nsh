use crate::{NodeContent, SearchSource, SelectorOptionData};
use nsh_core::{
    element::{JsHost, JsIn, JsOwned, PropError, TsTypes},
    prelude::*,
};
use serde_json::{Value, json};

#[derive(Clone, Debug, Default, PartialEq, JsObject)]
pub struct PowerSearchOperatorValue {
    pub r#type: SharedString,
    pub values: Option<Vec<SelectorOptionData>>,
    pub search_source: Option<SearchSource>,
    pub render_item: Option<crate::ContentRenderer<crate::SearchableItem>>,
    pub is_arbitrary_string_allowed: Option<bool>,
    pub min_value: Option<Value>,
    pub max_value: Option<Value>,
    pub units: Option<SharedString>,
    #[prop(rename = "Editor")]
    pub editor: Option<crate::ContentRenderer<super::PowerSearchEditorValue>>,
    pub get_string: Option<crate::SyncCallbackProp<SharedString, SharedString>>,
    pub is_past_allowed: Option<bool>,
    pub is_future_allowed: Option<bool>,
    pub is_date_only: Option<bool>,
}
#[derive(Clone, Debug, Default, PartialEq, JsObject)]
pub struct PowerSearchOperator {
    pub key: SharedString,
    pub label: Option<SharedString>,
    pub i18n_key: Option<SharedString>,
    pub value: PowerSearchOperatorValue,
}
impl PowerSearchOperator {
    pub(super) fn title(&self) -> SharedString {
        if let Some(label) = &self.label {
            return label.clone();
        }
        let Some(key) = &self.i18n_key else {
            return self.key.clone();
        };
        let translations = global::<nsh_core::i18n::Translations>().get();
        let language = translations
            .pick(locale_settings().languages.iter())
            .unwrap_or_else(locale);
        if let Some(label) = translations.lookup(language.as_str(), key) {
            return label.into_owned().into();
        }
        let Some(operator) = key.strip_prefix("@astryx.powersearch.operator.") else {
            return self.key.clone();
        };
        // Shipped operator labels use the pinned Astryx catalogs. App translations take priority.
        thread_local! {
            static LABELS: nsh_core::i18n::Translations = nsh_core::i18n::Translations::from_json(
                include_str!("operator-labels.json")
            ).expect("valid PowerSearch operator catalog");
        }
        let tag = match (language.language(), language.region()) {
            ("zh", Some("TW" | "HK" | "MO")) => "zh-TW",
            ("zh", _) if language.as_str().contains("Hant") => "zh-TW",
            ("pt", Some("PT")) => "pt-PT",
            _ => language.as_str(),
        };
        LABELS.with(|labels| {
            labels
                .lookup(tag, operator)
                .map_or_else(|| self.key.clone(), |label| label.into_owned().into())
        })
    }
}
#[derive(Clone, Debug, Default, PartialEq, JsObject)]
pub struct PowerSearchField {
    pub key: SharedString,
    pub label: SharedString,
    pub operators: Vec<PowerSearchOperator>,
    pub default_operator: Option<SharedString>,
    pub icon: Option<NodeContent>,
    pub group: Option<SharedString>,
    pub description: Option<SharedString>,
    pub typeahead_aliases: Option<Vec<SharedString>>,
    pub typeahead_min_query_length: Option<u32>,
    pub is_value_match_allowed: Option<bool>,
}
impl PowerSearchField {
    pub(super) fn operator(&self, key: Option<&str>) -> Option<&PowerSearchOperator> {
        match key.or_else(|| self.default_operator.as_deref().filter(|s| !s.is_empty())) {
            Some(key) => self.operators.iter().find(|op| op.key.as_ref() == key),
            None => self.operators.first(),
        }
    }
}
#[derive(Clone, Debug, Default, PartialEq, JsObject)]
pub struct PowerSearchConfig {
    pub name: SharedString,
    pub fields: Vec<PowerSearchField>,
    pub content_search_field_key: Option<SharedString>,
}
#[derive(Clone, Debug, Default, PartialEq)]
pub struct PowerSearchFilterValue(pub Value);
impl JsValue for PowerSearchFilterValue {
    fn ts_type(t: &mut TsTypes) -> String {
        t.declare("PowerSearchFilterValue", |_|"export interface PowerSearchFilterValue { readonly type:string; readonly value?:unknown; readonly unixSeconds?:number }".into())
    }
    fn from_js(v: JsIn<'_>) -> Result<Self, PropError> {
        Value::from_js(v).map(Self)
    }
    fn to_js<'a>(&self, h: &'a dyn JsHost) -> Result<JsOwned<'a>, PropError> {
        self.0.to_js(h)
    }
}
#[derive(Clone, Debug, Default, PartialEq, JsObject)]
pub struct PowerSearchFilter {
    pub field: SharedString,
    pub operator: SharedString,
    pub value: PowerSearchFilterValue,
    pub is_read_only: Option<bool>,
}

pub(super) fn label(value: &Value) -> String {
    match value {
        Value::String(s) => s.clone(),
        Value::Array(v) => v.iter().map(label).collect::<Vec<_>>().join(", "),
        Value::Object(map) => map
            .get("label")
            .or_else(|| map.get("value"))
            .map(label)
            .unwrap_or_default(),
        Value::Null => String::new(),
        v => v.to_string(),
    }
}
pub(super) fn scalar(
    kind: &PowerSearchOperatorValue,
    text: &str,
    tz: chrono_tz::Tz,
) -> Option<Value> {
    let s = text.trim();
    let numeric = |n: f64| {
        n.is_finite()
            && kind
                .min_value
                .as_ref()
                .and_then(Value::as_f64)
                .is_none_or(|min| n >= min)
            && kind
                .max_value
                .as_ref()
                .and_then(Value::as_f64)
                .is_none_or(|max| n <= max)
    };
    let value = match kind.r#type.as_ref() {
        "empty" => return Some(json!({"type":"empty"})),
        "integer" => {
            let n = s.parse::<i64>().ok()?;
            if !numeric(n as f64) {
                return None;
            }
            json!(n)
        }
        "float" => {
            let n = s.parse::<f64>().ok()?;
            if !numeric(n) {
                return None;
            }
            json!(n)
        }
        "time" => {
            let parse = |s: &str| {
                chrono::NaiveTime::parse_from_str(s, "%H:%M")
                    .or_else(|_| chrono::NaiveTime::parse_from_str(s, "%H:%M:%S"))
                    .ok()
            };
            let time = parse(s)?;
            let bound = |v: &Option<Value>| v.as_ref().and_then(Value::as_str).and_then(parse);
            if bound(&kind.min_value).is_some_and(|min| time < min)
                || bound(&kind.max_value).is_some_and(|max| time > max)
            {
                return None;
            }
            json!(s)
        }
        "date_absolute" => {
            use chrono::TimeZone;
            let local = if let Ok(d) = s.parse::<chrono::NaiveDate>() {
                d.and_hms_opt(0, 0, 0)?
            } else {
                chrono::NaiveDateTime::parse_from_str(s, "%Y-%m-%dT%H:%M")
                    .or_else(|_| s.parse())
                    .ok()?
            };
            return Some(
                json!({"type":"date_absolute","unixSeconds":tz.from_local_datetime(&local).earliest()?.timestamp()}),
            );
        }
        "string" | "date_relative" if !s.is_empty() => json!(s),
        _ => return None,
    };
    Some(json!({"type":kind.r#type.as_ref(),"value":value}))
}
