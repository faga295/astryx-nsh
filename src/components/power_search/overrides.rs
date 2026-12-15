use super::{
    PowerSearchConfig, PowerSearchField, PowerSearchFilter, PowerSearchFilterValue,
    PowerSearchOperator,
};
use crate::{
    ContentRenderer, UiAction,
    components::callback::{UiCommand, export_unary_function},
};
use nsh_core::{
    element::{JsHost, JsIn, JsOwned, PropError, TsTypes},
    prelude::*,
};
use std::collections::BTreeMap;

#[derive(Clone, Debug, PartialEq, JsObject)]
pub struct PowerSearchTokenOverrideProps {
    pub config: PowerSearchConfig,
    pub filter: PowerSearchFilter,
    pub field: PowerSearchField,
    pub operator: PowerSearchOperator,
    pub max_length: u32,
    #[prop(skip_none)]
    pub on_click: Option<UiAction>,
    #[prop(skip_none)]
    pub on_remove: Option<UiAction>,
    pub is_disabled: bool,
    #[prop(rename = "timezoneID", skip_none)]
    pub timezone_id: Option<SharedString>,
}

#[derive(Clone, Debug, Default, PartialEq, JsObject)]
pub struct PowerSearchPartialFilter {
    pub field: SharedString,
    pub operator: Option<SharedString>,
    pub value: Option<PowerSearchFilterValue>,
}

#[derive(Clone, Copy, Debug, PartialEq, PropEnum)]
pub enum PowerSearchEditorMode {
    Create,
    Edit,
}
impl Default for PowerSearchEditorMode {
    fn default() -> Self {
        Self::Create
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct PowerSearchSave(UiCommand<Option<PowerSearchFilter>>);
impl PowerSearchSave {
    pub(super) fn new(save: impl Fn(Option<PowerSearchFilter>) + 'static) -> Self {
        Self(UiCommand::new(save))
    }
    pub fn call(&self, value: Option<PowerSearchFilter>) {
        self.0.send(value);
    }
}
impl JsValue for PowerSearchSave {
    fn ts_type(t: &mut TsTypes) -> String {
        format!(
            "(filter: {} | null) => void",
            <PowerSearchFilter as JsValue>::ts_type(t)
        )
    }
    fn from_js(v: JsIn<'_>) -> Result<Self, PropError> {
        Err(v.expected("a save action supplied by PowerSearch"))
    }
    fn to_js<'a>(&self, host: &'a dyn JsHost) -> Result<JsOwned<'a>, PropError> {
        let save = self.0.clone();
        export_unary_function(host, move |filter: Option<PowerSearchFilter>| {
            save.send(filter)
        })
    }
}
#[derive(Clone, Debug, PartialEq, JsObject)]
pub struct PowerSearchEditorProps {
    pub config: PowerSearchConfig,
    pub filter: PowerSearchPartialFilter,
    pub mode: PowerSearchEditorMode,
    pub on_save: PowerSearchSave,
    pub on_cancel: UiAction,
    pub save_button_label: Option<SharedString>,
    pub is_read_only: bool,
    #[prop(rename = "timezoneID")]
    pub timezone_id: Option<SharedString>,
}

#[derive(Clone, Debug, Default, PartialEq, JsObject)]
pub struct PowerSearchComponentOverride {
    #[prop(rename = "Token")]
    pub token: Option<ContentRenderer<PowerSearchTokenOverrideProps>>,
    #[prop(rename = "Editor")]
    pub editor: Option<ContentRenderer<PowerSearchEditorProps>>,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct PowerSearchComponents(pub BTreeMap<String, PowerSearchComponentOverride>);
impl JsValue for PowerSearchComponents {
    fn ts_type(t: &mut TsTypes) -> String {
        format!(
            "Record<string, {}>",
            <PowerSearchComponentOverride as JsValue>::ts_type(t)
        )
    }
    fn from_js(v: JsIn<'_>) -> Result<Self, PropError> {
        let mut overrides = BTreeMap::new();
        for key in v.keys()? {
            let value = v.field(&key)?;
            if !value.get().is_nullish() {
                overrides.insert(key, PowerSearchComponentOverride::from_js(value.get())?);
            }
        }
        Ok(Self(overrides))
    }
    fn to_js<'a>(&self, host: &'a dyn JsHost) -> Result<JsOwned<'a>, PropError> {
        let object = JsOwned::new(host, host.new_object()?);
        for (key, value) in &self.0 {
            host.set_field(object.get().raw(), key, value.to_js(host)?.into_raw())?;
        }
        Ok(object)
    }
}
