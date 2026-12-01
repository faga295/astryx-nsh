//! Theme maps are open to TypeScript declaration merging. Keep custom names
//! in the native value so selecting one never fails component prop decoding.
macro_rules! theme_variant {
    ($name:ident, $map:ident, $default:ident, $( $variant:ident = $key:literal ),+ $(,)?) => {
        #[derive(Clone, Debug, PartialEq, Eq)]
        pub enum $name {
            $( $variant, )+
            Custom(nsh_core::prelude::SharedString),
        }

        impl Default for $name {
            fn default() -> Self { Self::$default }
        }

        impl nsh_core::element::JsValue for $name {
            fn ts_type(types: &mut nsh_core::element::TsTypes) -> String {
                types.declare(stringify!($map), |_| concat!(
                    "export interface ", stringify!($map), " { ",
                    $( "'", $key, "': true; ", )+
                    "}"
                ).into());
                types.declare(stringify!($name), |_| concat!(
                    "export type ", stringify!($name), " = keyof ", stringify!($map), ";"
                ).into())
            }

            fn from_js(value: nsh_core::element::JsIn<'_>) -> Result<Self, nsh_core::element::PropError> {
                let value = <nsh_core::prelude::SharedString as nsh_core::element::JsValue>::from_js(value)?;
                Ok(match value.as_ref() {
                    $( $key => Self::$variant, )+
                    _ => Self::Custom(value),
                })
            }

            fn to_js<'a>(&self, host: &'a dyn nsh_core::element::JsHost) -> Result<nsh_core::element::JsOwned<'a>, nsh_core::element::PropError> {
                let key = match self {
                    $( Self::$variant => $key, )+
                    Self::Custom(value) => value.as_ref(),
                };
                Ok(nsh_core::element::JsOwned::new(host, host.new_string(key)?))
            }
        }
    };
}
pub(crate) use theme_variant;
