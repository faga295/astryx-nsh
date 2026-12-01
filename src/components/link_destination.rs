use super::node_content::{RetainedJsValue, retain_js_value};
use nsh_core::{
    element::{IntoProp, JsHost, JsIn, JsKind, JsOwned, PropError, TsTypes},
    prelude::*,
};

/// Router destinations preserve the original JavaScript object, including extra fields.
#[derive(Clone, Debug, PartialEq)]
pub enum LinkDestination {
    Path(SharedString),
    Route(serde_json::Map<String, serde_json::Value>),
    #[doc(hidden)]
    Script {
        original: RetainedJsValue,
        safe: bool,
    },
}

#[doc(hidden)]
pub struct OptionalLinkPath;

impl IntoProp<Option<LinkDestination>, OptionalLinkPath> for &str {
    fn into_prop(self) -> Reactive<Option<LinkDestination>> {
        Reactive::Static(Some(LinkDestination::Path(self.to_owned().into())))
    }
}
impl IntoProp<Option<LinkDestination>, OptionalLinkPath> for String {
    fn into_prop(self) -> Reactive<Option<LinkDestination>> {
        Reactive::Static(Some(LinkDestination::Path(self.into())))
    }
}

impl LinkDestination {
    pub(super) fn safe(&self) -> bool {
        match self {
            Self::Path(s) => super::valid_destination(s),
            Self::Route(object) => safe_fields(|key| match object.get(key) {
                Some(serde_json::Value::Null) | None => Ok(None),
                Some(v) => v.as_str().map(|s| Some(s.to_owned())).ok_or(()),
            }),
            Self::Script { safe, .. } => *safe,
        }
    }
}

fn safe_fields(mut field: impl FnMut(&str) -> Result<Option<String>, ()>) -> bool {
    let [Ok(path), Ok(href), Ok(protocol), Ok(host), Ok(hostname)] =
        ["pathname", "href", "protocol", "host", "hostname"].map(&mut field)
    else {
        return false;
    };
    if [path.as_deref(), href.as_deref()]
        .into_iter()
        .flatten()
        .any(|value| !value.is_empty() && !super::valid_destination(value))
    {
        return false;
    }
    let Some(protocol) = protocol.filter(|s| !s.is_empty()) else {
        return true;
    };
    let protocol = protocol.trim_end_matches(':');
    let host = host
        .filter(|s| !s.is_empty())
        .or(hostname)
        .unwrap_or_default();
    super::valid_destination(&format!("{protocol}:{host}{}", path.unwrap_or_default()))
}

fn safe_script(value: JsIn<'_>) -> bool {
    safe_fields(|key| {
        let field = value.field(key).map_err(|_| ())?;
        if field.get().is_nullish() {
            Ok(None)
        } else {
            field.get().as_string().map(Some).ok_or(())
        }
    })
}

impl JsValue for LinkDestination {
    fn ts_type(_: &mut TsTypes) -> String {
        "string | object".into()
    }
    fn from_js(value: JsIn<'_>) -> Result<Self, PropError> {
        if value.kind() == JsKind::String {
            return SharedString::from_js(value).map(Self::Path);
        }
        if value.kind() != JsKind::Object {
            return Err(value.expected("a route string or object"));
        }
        let safe = safe_script(value);
        Ok(Self::Script {
            original: retain_js_value(value)?,
            safe,
        })
    }
    fn to_js<'a>(&self, host: &'a dyn JsHost) -> Result<JsOwned<'a>, PropError> {
        match self {
            Self::Path(s) => s.to_js(host),
            Self::Route(map) => serde_json::Value::Object(map.clone()).to_js(host),
            Self::Script { original, .. } => {
                let object = original.to_js(host)?;
                if !safe_script(object.get()) {
                    return Err(PropError("Unsafe router destination".into()));
                }
                Ok(object)
            }
        }
    }
}
