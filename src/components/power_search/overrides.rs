use super::{
    PowerSearchConfig, PowerSearchField, PowerSearchFilter, PowerSearchFilterValue,
    PowerSearchOperator,
};
use crate::{ContentRenderer, DropdownMenuTriggerAction, components::callback::UiCommand};
use nsh_core::{
    element::{Instance, JsHost, JsIn, JsOwned, PropError, Ret, TsTypes},
    prelude::*,
};
use std::collections::BTreeMap;

#[derive(Clone, Debug, PartialEq, JsObject)]
pub struct PowerSearchTokenProps {
    pub config: PowerSearchConfig,
    pub filter: PowerSearchFilter,
    pub field: PowerSearchField,
    pub operator: PowerSearchOperator,
    pub max_length: u32,
    #[prop(skip_none)]
    pub on_click: Option<DropdownMenuTriggerAction>,
    #[prop(skip_none)]
    pub on_remove: Option<DropdownMenuTriggerAction>,
    pub is_disabled: bool,
    #[prop(rename = "timezoneID", skip_none)]
    pub timezone_id: Option<SharedString>,
}

#[derive(Clone, Debug, PartialEq, JsObject)]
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

#[class(interface)]
pub(crate) struct PowerSearchSaveBridge(UiCommand<Option<PowerSearchFilter>>);
#[class]
impl PowerSearchSaveBridge {
    pub fn save(&self, filter: Option<PowerSearchFilter>) {
        self.0.send(filter);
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
        let bridge = Instance::new(PowerSearchSaveBridge(self.0.clone())).into_js(host)?;
        let method = bridge.get().field("save")?;
        crate::components::js_method::invoke(method.get(), "bind", vec![bridge])
    }
}
#[derive(Clone, Debug, PartialEq, JsObject)]
pub struct PowerSearchEditorProps {
    pub config: PowerSearchConfig,
    pub filter: PowerSearchPartialFilter,
    pub mode: PowerSearchEditorMode,
    pub on_save: PowerSearchSave,
    pub on_cancel: DropdownMenuTriggerAction,
    pub save_button_label: Option<SharedString>,
    pub is_read_only: bool,
    #[prop(rename = "timezoneID")]
    pub timezone_id: Option<SharedString>,
}

#[derive(Clone, Debug, Default, PartialEq, JsObject)]
pub struct PowerSearchComponentOverride {
    #[prop(rename = "Token")]
    pub token: Option<ContentRenderer<PowerSearchTokenProps>>,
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
