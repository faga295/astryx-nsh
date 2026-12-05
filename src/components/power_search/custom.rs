use super::super::callback::UiCommand;
use nsh_core::{
    element::{Arg, Class, Instance, JsHost, JsIn, JsOwned, PropError, Ret, TsTypes},
    prelude::*,
};

#[class(interface)]
pub struct PowerSearchCustomEditorProps {
    value: Option<SharedString>,
    placeholder: SharedString,
    disabled: bool,
    change: UiCommand<Option<SharedString>>,
}
#[class]
impl PowerSearchCustomEditorProps {
    #[getter]
    pub fn value(&self) -> Option<SharedString> {
        self.value.clone()
    }
    #[getter]
    pub fn placeholder(&self) -> SharedString {
        self.placeholder.clone()
    }
    #[getter]
    pub fn is_disabled(&self) -> bool {
        self.disabled
    }
    pub fn on_change(&self, value: Option<SharedString>) {
        if !self.disabled {
            self.change.send(value);
        }
    }
}
#[derive(Clone)]
pub struct PowerSearchEditorValue(Instance<PowerSearchCustomEditorProps>);
impl PowerSearchEditorValue {
    pub(super) fn new(
        value: Option<SharedString>,
        placeholder: SharedString,
        disabled: bool,
        change: UiCommand<Option<SharedString>>,
    ) -> Self {
        Self(Instance::new(PowerSearchCustomEditorProps {
            value,
            placeholder,
            disabled,
            change,
        }))
    }
    pub fn value(&self) -> Option<SharedString> {
        self.0.with(|p| p.value())
    }
    pub fn placeholder(&self) -> SharedString {
        self.0.with(|p| p.placeholder())
    }
    pub fn is_disabled(&self) -> bool {
        self.0.with(|p| p.is_disabled())
    }
    pub fn on_change(&self, value: Option<SharedString>) {
        self.0.with(|p| p.on_change(value));
    }
}
impl PartialEq for PowerSearchEditorValue {
    fn eq(&self, other: &Self) -> bool {
        self.0.ptr_eq(&other.0)
    }
}
impl JsValue for PowerSearchEditorValue {
    fn ts_type(t: &mut TsTypes) -> String {
        t.class(PowerSearchCustomEditorProps::DEF)
    }
    fn from_js(v: JsIn<'_>) -> Result<Self, PropError> {
        <Instance<PowerSearchCustomEditorProps> as Arg>::from_js(v).map(Self)
    }
    fn to_js<'a>(&self, h: &'a dyn JsHost) -> Result<JsOwned<'a>, PropError> {
        self.0.clone().into_js(h)
    }
}
