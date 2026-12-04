use nsh_core::{
    MouseEvent, NodeId,
    element::{JsHost, JsIn, JsOwned, JsValue, PropError, TsTypes},
};

/// Pointer data captured as the mouse or pen enters a command option.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct CommandPaletteItemMouseEvent {
    pub mouse: MouseEvent,
    pub current_target: NodeId,
}

impl JsValue for CommandPaletteItemMouseEvent {
    fn ts_type(_: &mut TsTypes) -> String {
        "import('nsh').MouseEvent & { type: 'mouseenter'; currentTarget: import('nsh').ViewRef; altKey: boolean; ctrlKey: boolean; metaKey: boolean; shiftKey: boolean }".into()
    }

    fn from_js(value: JsIn<'_>) -> Result<Self, PropError> {
        Err(value.expected("a mouse entry from a command option"))
    }

    fn to_js<'a>(&self, host: &'a dyn JsHost) -> Result<JsOwned<'a>, PropError> {
        let event = JsOwned::new(host, host.new_object()?);
        let target = event.get().raw();
        let mouse = &self.mouse;
        host.set_field(target, "type", host.new_string("mouseenter")?)?;
        host.set_field(
            target,
            "currentTarget",
            host.node_value(self.current_target),
        )?;
        host.set_field(target, "position", mouse.position.to_js(host)?.into_raw())?;
        host.set_field(
            target,
            "pagePosition",
            mouse.page_position.to_js(host)?.into_raw(),
        )?;
        host.set_field(target, "modifiers", mouse.modifiers.to_js(host)?.into_raw())?;
        for (key, button) in [
            ("button", mouse.button),
            ("pressedButton", mouse.pressed_button),
        ] {
            let value = match button {
                Some(b) => host.new_string(b.name())?,
                None => host.null(),
            };
            host.set_field(target, key, value)?;
        }
        host.set_field(
            target,
            "pointerType",
            host.new_string(mouse.pointer_type.name())?,
        )?;
        for (key, value) in [
            ("pressure", mouse.pressure),
            ("tiltX", mouse.tilt_x),
            ("tiltY", mouse.tilt_y),
        ] {
            host.set_field(target, key, value.to_js(host)?.into_raw())?;
        }
        for (key, held) in [
            ("altKey", mouse.modifiers.alt),
            ("ctrlKey", mouse.modifiers.ctrl),
            ("metaKey", mouse.modifiers.cmd),
            ("shiftKey", mouse.modifiers.shift),
        ] {
            host.set_field(target, key, held.to_js(host)?.into_raw())?;
        }
        Ok(event)
    }
}
