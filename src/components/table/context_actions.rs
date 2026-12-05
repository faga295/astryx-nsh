use crate::components::node_content::{RetainedJsValue, retain_js_value};
use nsh_core::element::{Arg, Callback, JsHost, JsIn, JsKind, JsOwned, PropError, Ret, TsTypes};

/// Context actions may be computed from the current selection as the menu opens.
pub enum TableContextActions {
    Empty,
    Items(RetainedJsValue),
    Getter(Callback<(), RetainedJsValue>),
}

impl Arg for TableContextActions {
    fn ts_type(t: &mut TsTypes) -> String {
        t.declare("TableContextAction", |_| "export interface TableContextAction { id: string; label: JSX.Element; icon?: JSX.Element; onSelect: () => void; disabled?: boolean; group?: string; checked?: boolean; variant?: 'default' | 'destructive'; }".into());
        t.declare("TableContextActions", |_| {
            "export type TableContextActions = TableContextAction[] | (() => TableContextAction[]);"
                .into()
        });
        "TableContextActions | undefined".into()
    }

    fn from_js(value: JsIn<'_>) -> Result<Self, PropError> {
        match value.kind() {
            JsKind::Undefined | JsKind::Null => Ok(Self::Empty),
            JsKind::Array => Ok(Self::Items(retain_js_value(value)?)),
            JsKind::Function => Ok(Self::Getter(Callback::from_js(value)?)),
            _ => Err(value.expected("a list of table actions or a getter")),
        }
    }
}

pub struct ResolvedContextActions(pub(super) TableContextActions);

impl Ret for ResolvedContextActions {
    fn ts_type(_: &mut TsTypes) -> String {
        "TableContextAction[]".into()
    }

    fn into_js<'a>(self, host: &'a dyn JsHost) -> Result<JsOwned<'a>, PropError> {
        match self.0 {
            TableContextActions::Empty => Ok(JsOwned::new(host, host.new_array(vec![])?)),
            TableContextActions::Items(actions) => actions.to_js(host),
            TableContextActions::Getter(getter) => getter.call(()).map_err(PropError)?.to_js(host),
        }
    }
}
