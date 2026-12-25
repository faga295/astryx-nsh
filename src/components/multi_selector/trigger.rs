use crate::{
    DropdownMenuTriggerAction, PopoverTriggerRenderProps, UiAction,
    components::callback::{UiCommand, export_unary_function},
};
use nsh_core::{
    element::{JsHost, JsIn, JsOwned, PropError, TsTypes},
    prelude::*,
};

#[derive(Clone, Debug, PartialEq, JsObject)]
struct MultiSelectorTriggerKey {
    pub key: SharedString,
    pub default_prevented: Option<bool>,
    pub repeat: Option<bool>,
}

/// Properties delivered to the control that anchors a custom MultiSelector.
#[derive(Clone, Debug, PartialEq)]
pub struct MultiSelectorRenderTriggerProps {
    pub wiring: PopoverTriggerRenderProps,
    pub disabled: bool,
    pub read_only: bool,
    pub busy: bool,
    pub popup: SharedString,
    pub on_focus: UiAction,
    pub(super) key_handler: UiCommand<SharedString>,
}
impl JsValue for MultiSelectorRenderTriggerProps {
    fn ts_type(t: &mut TsTypes) -> String {
        t.declare("MultiSelectorRenderTriggerProps", |t| {
            format!(
                "export interface MultiSelectorRenderTriggerProps {{ id: string; ref: (node: ViewRef | null) => void; onClick?: {}; onKeyDown?: (event: {{key: string; defaultPrevented?: boolean; repeat?: boolean}}) => void; onFocus: () => void; 'aria-expanded': boolean; 'aria-controls'?: string; 'aria-haspopup'?: 'listbox' | 'dialog'; 'aria-busy'?: boolean; 'aria-readonly'?: boolean; 'aria-disabled'?: boolean; isDisabled: boolean }}",
                <DropdownMenuTriggerAction as JsValue>::ts_type(t)
            )
        })
    }
    fn from_js(v: JsIn<'_>) -> Result<Self, PropError> {
        Err(v.expected("native selector trigger props"))
    }
    fn to_js<'a>(&self, h: &'a dyn JsHost) -> Result<JsOwned<'a>, PropError> {
        let obj = JsOwned::new(h, h.new_object()?);
        let put = |name: &str, v: JsOwned<'a>| h.set_field(obj.get().raw(), name, v.into_raw());
        put(
            "id",
            format!("{}-trigger", self.wiring.aria_controls).to_js(h)?,
        )?;
        put("ref", self.wiring.trigger_ref.to_js(h)?)?;
        put("onFocus", self.on_focus.to_js(h)?)?;
        put("aria-expanded", self.wiring.aria_expanded.to_js(h)?)?;
        put("isDisabled", self.disabled.to_js(h)?)?;
        for (name, value) in [
            ("aria-disabled", self.disabled),
            ("aria-readonly", self.read_only),
            ("aria-busy", self.busy),
        ] {
            if value {
                put(name, true.to_js(h)?)?;
            }
        }
        if !self.read_only {
            put("aria-controls", self.wiring.aria_controls.to_js(h)?)?;
            put("aria-haspopup", self.popup.to_js(h)?)?;
            put("onClick", self.wiring.on_click.to_js(h)?)?;
            let key_handler = self.key_handler.clone();
            put(
                "onKeyDown",
                export_unary_function(h, move |event: MultiSelectorTriggerKey| {
                    let ignore_repeat = event.repeat == Some(true)
                        && matches!(event.key.as_ref(), "Enter" | " " | "Spacebar");
                    if event.default_prevented != Some(true) && !ignore_repeat {
                        key_handler.send(event.key);
                    }
                })?,
            )?;
        }
        Ok(obj)
    }
}
