use super::chat::words;
use crate::{ChatToolCallData, ContentRenderer, NodeContent, theme};
use nsh_core::{
    element::{JsHost, JsIn, JsKind, JsOwned, PropError, TsTypes},
    prelude::*,
};

#[derive(Clone, Debug, Default, PartialEq, JsObject)]
pub struct ChatComposerTokenBadge {
    pub value: SharedString,
    pub label: NodeContent,
    pub icon: Option<NodeContent>,
    pub variant: Option<SharedString>,
}
#[derive(Clone, Debug, PartialEq, JsObject)]
pub struct ChatComposerTokenCustom {
    pub value: SharedString,
    pub render: ContentRenderer<SharedString>,
}
/// A literal draft value with either badge content or a custom renderer.
#[derive(Clone, Debug, PartialEq)]
pub enum ChatComposerToken {
    Badge(ChatComposerTokenBadge),
    Custom(ChatComposerTokenCustom),
}
impl Default for ChatComposerToken {
    fn default() -> Self {
        Self::Badge(Default::default())
    }
}
impl ChatComposerToken {
    pub fn value(&self) -> &SharedString {
        match self {
            Self::Badge(t) => &t.value,
            Self::Custom(t) => &t.value,
        }
    }
    pub(crate) fn with_host_scope(
        self,
        host: nsh_core::NodeId,
        scope: impl Into<SharedString>,
    ) -> Self {
        let scope = scope.into();
        match self {
            Self::Badge(mut badge) => {
                badge.label = badge.label.with_host_scope(host, scope.clone());
                badge.icon = badge
                    .icon
                    .map(|icon| icon.with_host_scope(host, scope.clone()));
                Self::Badge(badge)
            }
            Self::Custom(custom) => Self::Custom(custom),
        }
    }
}
impl JsValue for ChatComposerToken {
    fn ts_type(t: &mut TsTypes) -> String {
        let badge = ChatComposerTokenBadge::ts_type(t);
        t.declare("ChatComposerTokenCustom", |_| {
            "export interface ChatComposerTokenCustom { value: string; render: () => JSX.Element; }"
                .into()
        });
        t.declare("ChatComposerToken", move |_| {
            format!("export type ChatComposerToken = {badge} | ChatComposerTokenCustom;")
        })
    }
    fn from_js(v: JsIn<'_>) -> Result<Self, PropError> {
        if v.field("render")?.get().is_nullish() {
            ChatComposerTokenBadge::from_js(v).map(Self::Badge)
        } else {
            ChatComposerTokenCustom::from_js(v).map(Self::Custom)
        }
    }
    fn to_js<'a>(&self, h: &'a dyn JsHost) -> Result<JsOwned<'a>, PropError> {
        match self {
            Self::Badge(t) => t.to_js(h),
            Self::Custom(t) => t.to_js(h),
        }
    }
}
#[derive(Clone, Debug, PartialEq, Props)]
pub struct ChatComposerTokenElementProps {
    /// Serialized value and badge content or a custom renderer.
    pub token: Prop<ChatComposerToken>,
}

/// Render a chat token as a badge or custom content.
#[component]
pub fn ChatComposerTokenElement(
    props: ChatComposerTokenElementProps,
    cx: Scope<NoEvent>,
) -> impl IntoElement {
    dynamic(move || {
        let token = match props.token.get() {
            ChatComposerToken::Custom(t) => {
                return t.render.render_value(cx.__host(), "token".into(), t.value);
            }
            ChatComposerToken::Badge(badge) => badge,
        };
        let bg = match token.variant.as_deref() {
            Some("error" | "red") => theme::danger_muted(),
            Some("info" | "blue") => {
                theme::adaptive("astryx-info-muted", AdaptiveColor::rgb(0xdbeafe, 0x153858))
            }
            Some("success" | "green") => theme::adaptive(
                "astryx-success-muted",
                AdaptiveColor::rgb(0xd7f5df, 0x164728),
            ),
            Some("warning" | "yellow") => theme::adaptive(
                "astryx-warning-muted",
                AdaptiveColor::rgb(0xfae19e, 0x50400b),
            ),
            Some("cyan") => {
                theme::adaptive("astryx-cyan-muted", AdaptiveColor::rgb(0xcffafe, 0x164e63))
            }
            Some("orange") => theme::adaptive(
                "astryx-orange-muted",
                AdaptiveColor::rgb(0xffedd5, 0x7c2d12),
            ),
            Some("pink") => {
                theme::adaptive("astryx-pink-muted", AdaptiveColor::rgb(0xfce7f3, 0x831843))
            }
            Some("purple") => theme::adaptive(
                "astryx-purple-muted",
                AdaptiveColor::rgb(0xf3e8ff, 0x581c87),
            ),
            Some("teal") => {
                theme::adaptive("astryx-teal-muted", AdaptiveColor::rgb(0xccfbf1, 0x134e4a))
            }
            _ => theme::neutral(),
        };
        view()
            .flex_row()
            .items_center()
            .gap(px(4.))
            .rounded_full()
            .px(px(6.))
            .bg(bg)
            .child(token.icon.map(|c| c.render(cx.__host(), "icon")))
            .child(token.label.render(cx.__host(), "label"))
            .into_element()
    })
}

#[derive(Clone, Debug, PartialEq, Props)]
pub struct ChatTokenizedTextProps {
    /// Native content in reading order.
    pub children: Prop<SharedString>,
    /// Literal token definitions in match-priority order.
    #[prop(default)]
    pub tokens: Prop<Vec<ChatComposerToken>>,
}
/// Replace literal token values in a message with their rendered content.
#[component]
pub fn ChatTokenizedText(props: ChatTokenizedTextProps, cx: Scope<NoEvent>) -> impl IntoElement {
    let host = cx.__host();
    view()
        .flex_row()
        .flex_wrap()
        .items_center()
        .child(dynamic(move || {
            let value = props.children.get();
            let tokens = props.tokens.get();
            let mut rest = value.as_ref();
            let mut parts = Vec::new();
            let mut token_index = 0usize;
            while let Some((offset, token)) = tokens
                .iter()
                .filter(|t| !t.value().is_empty())
                .filter_map(|t| rest.find(t.value().as_ref()).map(|i| (i, t)))
                .min_by_key(|(i, _)| *i)
            {
                if offset > 0 {
                    parts.push(text(rest[..offset].to_string()).into_element());
                }
                let last = tokens
                    .iter()
                    .rev()
                    .find(|t| t.value() == token.value())
                    .unwrap_or(token);
                parts.push(
                    chat_composer_token_element()
                        .token(last.clone().with_host_scope(host, format!("token:{token_index}")))
                        .into_element(),
                );
                token_index += 1;
                rest = &rest[offset + token.value().len()..];
            }
            if !rest.is_empty() {
                parts.push(text(rest.to_string()).into_element());
            }
            parts
        }))
}

#[derive(Clone, Debug, PartialEq, JsObject)]
pub struct ChatComposerTriggerItem {
    pub id: SharedString,
    pub label: SharedString,
    pub element: Option<NodeContent>,
    pub action: Option<NodeContent>,
    pub auxiliary_data: Option<ChatToolCallData>,
}

#[derive(Clone, Debug, PartialEq)]
pub enum ChatTriggerSelection {
    Text(SharedString),
    Token(ChatComposerToken),
}
impl JsValue for ChatTriggerSelection {
    fn ts_type(types: &mut TsTypes) -> String {
        format!("string | {}", ChatComposerToken::ts_type(types))
    }
    fn from_js(v: JsIn<'_>) -> Result<Self, PropError> {
        if v.kind() == JsKind::String {
            SharedString::from_js(v).map(Self::Text)
        } else {
            ChatComposerToken::from_js(v).map(Self::Token)
        }
    }
    fn to_js<'a>(&self, h: &'a dyn JsHost) -> Result<JsOwned<'a>, PropError> {
        match self {
            Self::Text(t) => t.to_js(h),
            Self::Token(t) => t.to_js(h),
        }
    }
}

use crate::CallbackProp;
#[derive(Clone, Debug, PartialEq)]
pub struct ChatSearchSource {
    pub search: CallbackProp<SharedString, Vec<ChatComposerTriggerItem>>,
    pub bootstrap: CallbackProp<(), Vec<ChatComposerTriggerItem>>,
    pub cancel: Option<CallbackProp>,
}
impl JsValue for ChatSearchSource {
    fn ts_type(t: &mut TsTypes) -> String {
        let item = ChatComposerTriggerItem::ts_type(t);
        t.declare("ChatSearchSource",move |_|format!("export interface ChatSearchSource {{ search(query:string): {item}[] | Promise<{item}[]>; bootstrap(): {item}[] | Promise<{item}[]>; cancel?():void; }}"))
    }
    fn from_js(v: JsIn<'_>) -> Result<Self, PropError> {
        // Preserve the source as the receiver. Stateful providers use this in cancel/search.
        let bind = |name| {
            let method = v.field(name)?;
            match method.get().invoke("bind", &[v]) {
                Err(PropError(message)) if message == "`bind` cannot be called here" => Ok(method),
                bound => bound,
            }
        };
        let cancel = v.field("cancel")?;
        Ok(Self {
            search: CallbackProp::from_js(bind("search")?.get())?,
            bootstrap: CallbackProp::from_js(bind("bootstrap")?.get())?,
            cancel: if cancel.get().is_nullish() {
                None
            } else {
                Some(CallbackProp::from_js(bind("cancel")?.get())?)
            },
        })
    }
    fn to_js<'a>(&self, h: &'a dyn JsHost) -> Result<JsOwned<'a>, PropError> {
        let obj = JsOwned::new(h, h.new_object()?);
        for (key, value) in [
            ("search", self.search.to_js(h)?),
            ("bootstrap", self.bootstrap.to_js(h)?),
            ("cancel", self.cancel.to_js(h)?),
        ] {
            h.set_field(obj.get().raw(), key, value.into_raw())?;
        }
        Ok(obj)
    }
}
#[derive(Clone, Debug, PartialEq, JsObject)]
pub struct ChatComposerTrigger {
    pub character: SharedString,
    pub search_source: ChatSearchSource,
    pub render_item: Option<ContentRenderer<ChatComposerTriggerItem>>,
    pub on_select: CallbackProp<ChatComposerTriggerItem, ChatTriggerSelection>,
    pub deserialize: Option<CallbackProp<SharedString, Option<ChatComposerToken>>>,
    pub empty_search_text: Option<NodeContent>,
    pub loading_text: Option<SharedString>,
    pub menu_label: Option<SharedString>,
    pub has_multi_word_query: Option<bool>,
}
impl ChatComposerTrigger {
    pub(crate) fn menu_label(&self) -> SharedString {
        self.menu_label
            .clone()
            .unwrap_or_else(|| words("Suggestions", "建议").into())
    }
}
