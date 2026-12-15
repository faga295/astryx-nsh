use super::node_content::NodeContent;
use nsh_core::{
    element::{JsHost, JsIn, JsOwned, PropError, TsTypes},
    prelude::*,
};
use std::collections::BTreeMap;

/// A Markdown renderer whose primitive results are rendered as native text.
pub use super::content_renderer::ContentRenderer as MarkdownRenderer;
#[derive(Clone, Debug, Default, PartialEq, JsObject)]
pub struct MarkdownSource {
    #[prop(skip_none)]
    pub title: Option<SharedString>,
    #[prop(skip_none)]
    pub url: Option<SharedString>,
    #[prop(skip_none)]
    pub src: Option<SharedString>,
    /// Native icon content, or a legacy image URL string.
    #[prop(skip_none)]
    pub icon: Option<NodeContent>,
}
#[derive(Clone, Debug, Default, PartialEq)]
pub struct MarkdownSources(pub BTreeMap<String, MarkdownSource>);
impl JsValue for MarkdownSources {
    fn ts_type(types: &mut TsTypes) -> String {
        format!("Record<string, {}>", MarkdownSource::ts_type(types))
    }
    fn from_js(value: JsIn<'_>) -> Result<Self, PropError> {
        let mut sources = BTreeMap::new();
        for key in value.keys()? {
            sources.insert(
                key.clone(),
                MarkdownSource::from_js(value.field(&key)?.get())?,
            );
        }
        Ok(Self(sources))
    }
    fn to_js<'a>(&self, host: &'a dyn JsHost) -> Result<JsOwned<'a>, PropError> {
        let object = JsOwned::new(host, host.new_object()?);
        for (key, value) in &self.0 {
            host.set_field(object.get().raw(), key, value.to_js(host)?.into_raw())?;
        }
        Ok(object)
    }
}
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PropEnum)]
pub enum MarkdownCitationStyle {
    #[default]
    Label,
    Number,
}
#[derive(Clone, Debug, PartialEq, JsObject)]
pub struct MarkdownSourceLines {
    pub start: u32,
    pub end: u32,
}
#[derive(Clone, Debug, PartialEq, JsObject)]
pub struct MarkdownCodeProps {
    pub code: SharedString,
    #[prop(skip_none)]
    pub language: Option<SharedString>,
    #[prop(skip_none)]
    pub source_lines: Option<MarkdownSourceLines>,
}
#[derive(Clone, Debug, PartialEq, JsObject)]
pub struct MarkdownInlineCodeProps {
    pub children: SharedString,
}
#[derive(Clone, Debug, PartialEq, JsObject)]
pub struct MarkdownMathProps {
    pub value: SharedString,
    pub display: super::markdown::MarkdownDisplay,
    #[prop(skip_none)]
    pub source_lines: Option<MarkdownSourceLines>,
}
#[derive(Clone, Debug, PartialEq, JsObject)]
pub struct MarkdownImageProps {
    pub src: SharedString,
    pub alt: SharedString,
    #[prop(skip_none)]
    pub source_lines: Option<MarkdownSourceLines>,
}
#[derive(Clone, Debug, PartialEq, JsObject)]
pub struct MarkdownCitationProps {
    pub source: MarkdownSource,
    pub number: u32,
    pub variant: MarkdownCitationStyle,
}
#[derive(Clone, Debug, PartialEq, JsObject)]
pub struct MarkdownRuleProps {
    #[prop(skip_none)]
    pub source_lines: Option<MarkdownSourceLines>,
}
#[derive(Clone, Debug, PartialEq, JsObject)]
pub struct MarkdownLinkProps {
    pub href: SharedString,
    pub children: NodeContent,
}
#[derive(Clone, Debug, PartialEq, JsObject)]
pub struct MarkdownHeadingProps {
    pub level: super::markdown::MarkdownHeadingLevel,
    pub children: NodeContent,
    #[prop(skip_none)]
    pub id: Option<SharedString>,
    #[prop(skip_none)]
    pub source_lines: Option<MarkdownSourceLines>,
}
#[derive(Clone, Debug, PartialEq, JsObject)]
pub struct MarkdownParagraphProps {
    pub children: NodeContent,
    #[prop(skip_none)]
    pub source_lines: Option<MarkdownSourceLines>,
}
#[derive(Clone, Debug, PartialEq, JsObject)]
pub struct MarkdownBlockquoteProps {
    pub children: NodeContent,
    #[prop(skip_none)]
    pub source_lines: Option<MarkdownSourceLines>,
}
/// Custom Markdown renderers matching upstream `MarkdownComponents`.
/// Source-line metadata is included when the source-lines plugin is installed.
#[derive(Clone, Debug, Default, PartialEq, JsObject)]
pub struct MarkdownComponents {
    #[prop(skip_none)]
    pub code: Option<MarkdownRenderer<MarkdownCodeProps>>,
    #[prop(skip_none)]
    pub inline_code: Option<MarkdownRenderer<MarkdownInlineCodeProps>>,
    #[prop(skip_none)]
    pub math: Option<MarkdownRenderer<MarkdownMathProps>>,
    #[prop(skip_none)]
    pub citation: Option<MarkdownRenderer<MarkdownCitationProps>>,
    #[prop(skip_none)]
    pub link: Option<MarkdownRenderer<MarkdownLinkProps>>,
    #[prop(skip_none)]
    pub heading: Option<MarkdownRenderer<MarkdownHeadingProps>>,
    #[prop(skip_none)]
    pub paragraph: Option<MarkdownRenderer<MarkdownParagraphProps>>,
    #[prop(skip_none)]
    pub image: Option<MarkdownRenderer<MarkdownImageProps>>,
    #[prop(skip_none)]
    pub blockquote: Option<MarkdownRenderer<MarkdownBlockquoteProps>>,
    #[prop(skip_none)]
    pub hr: Option<MarkdownRenderer<MarkdownRuleProps>>,
}
