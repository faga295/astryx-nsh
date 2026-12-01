use super::node_content::NodeContent;
use nsh_core::{
    WebElement,
    element::{JsHost, JsIn, JsOwned, PropError, TsTypes},
    prelude::*,
};

/// The two default native containers and the semantic tags exposed by NSH.
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
pub enum VisuallyHiddenTag {
    #[default]
    Span,
    Div,
    Web(WebElement),
}

impl JsValue for VisuallyHiddenTag {
    fn ts_type(types: &mut TsTypes) -> String {
        format!("'span' | 'div' | {}", WebElement::ts_type(types))
    }
    fn from_js(value: JsIn<'_>) -> Result<Self, PropError> {
        match value.as_string().as_deref() {
            Some("span") => Ok(Self::Span),
            Some("div") => Ok(Self::Div),
            _ => WebElement::from_js(value).map(Self::Web),
        }
    }
    fn to_js<'a>(&self, host: &'a dyn JsHost) -> Result<JsOwned<'a>, PropError> {
        match self {
            Self::Span => SharedString::new_static("span").to_js(host),
            Self::Div => SharedString::new_static("div").to_js(host),
            Self::Web(tag) => tag.to_js(host),
        }
    }
}

/// Upstream accepts but discards xstyle on this component.
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
pub struct IgnoredHiddenStyle;

impl JsValue for IgnoredHiddenStyle {
    fn ts_type(_: &mut TsTypes) -> String {
        "unknown".into()
    }
    fn from_js(_: JsIn<'_>) -> Result<Self, PropError> {
        Ok(Self)
    }
    fn to_js<'a>(&self, host: &'a dyn JsHost) -> Result<JsOwned<'a>, PropError> {
        Ok(JsOwned::new(host, host.undefined()))
    }
}

/// The clipping style is reserved. Untyped callers may pass a value, which is discarded.
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
pub struct ReservedHiddenStyle;

impl JsValue for ReservedHiddenStyle {
    fn ts_type(_: &mut TsTypes) -> String {
        "never".into()
    }
    fn from_js(_: JsIn<'_>) -> Result<Self, PropError> {
        Ok(Self)
    }
    fn to_js<'a>(&self, host: &'a dyn JsHost) -> Result<JsOwned<'a>, PropError> {
        Ok(JsOwned::new(host, host.undefined()))
    }
}

#[derive(Debug, Clone, PartialEq, Props)]
pub struct VisuallyHiddenProps {
    /// Identifier on the native element.
    pub id: Prop<Option<SharedString>>,
    /// Supplementary content for assistive technology.
    pub children: Prop<NodeContent>,
    /// Use an inline, block, or NSH semantic container.
    #[prop(default, rename = "as")]
    pub tag: Prop<VisuallyHiddenTag>,
    /// Native live-region priority, for changes such as validation messages.
    #[prop(default)]
    pub accessibility_live_region: Prop<nsh_core::LiveRegion>,
    /// Accessible role of the content.
    #[prop(default)]
    pub role: Prop<AccessibilityRole>,
    /// Override the name derived from children.
    pub accessibility_label: Prop<Option<SharedString>>,
    /// Styling the clip is unsupported.
    #[prop(default, rename = "style")]
    pub reserved_style: Prop<ReservedHiddenStyle>,
    /// The native class list cannot override the clip.
    #[prop(default, rename = "class")]
    pub reserved_class: Prop<ReservedHiddenStyle>,
    /// Accepted for upstream compatibility. Clipping always applies.
    pub xstyle: Prop<Option<IgnoredHiddenStyle>>,
}

/// Expose content to assistive technology without painting it or taking layout space.
#[component]
pub fn VisuallyHidden(props: VisuallyHiddenProps, cx: Scope<NoEvent>) -> impl IntoElement {
    let host = cx.__host();
    let children = props.children;
    let spoken_text =
        computed(move || super::text::scalar_text(&children.get()).filter(|s| !s.is_empty()));
    dynamic(move || {
        let clipped = view()
            .role(move || match props.role.get() {
                AccessibilityRole::None if spoken_text.get().is_some() => AccessibilityRole::Text,
                role => role,
            })
            .optional_label(move || {
                props
                    .accessibility_label
                    .get()
                    .or_else(|| spoken_text.get().map(Into::into))
            })
            .accessibility_live_region(props.accessibility_live_region)
            .absolute()
            .top(px(0.))
            .left(px(0.))
            .size(px(1.))
            .overflow_hidden()
            .pointer_events(PointerEvents::None)
            .select_none()
            .child(
                view()
                    .absolute()
                    .top(px(1.))
                    .accessibility_elements_hidden(move || spoken_text.get().is_some())
                    .whitespace_nowrap()
                    .child(dynamic(move || children.get().render(host, "children"))),
            );
        let clipped = if let Some(id) = props.id.get() {
            clipped.native_id(&id)
        } else {
            clipped
        };
        match props.tag.get() {
            VisuallyHiddenTag::Web(tag) => clipped.web_element(tag),
            _ => clipped,
        }
    })
}
