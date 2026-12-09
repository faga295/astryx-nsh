use super::{MarkdownDisplay, preparation::document_parser};
use crate::components::callback::CallFrame;
use crate::components::markdown_plugins::{
    MarkdownPlugins, PreparedMarkdown, SyntaxPalette, apply_markdown_plugins,
};
use nsh_base::text_view::{Block, Document, Inline};
use nsh_core::prelude::*;
use std::{
    collections::HashMap,
    future::Future,
    task::{Context, Poll, Waker},
};

#[derive(Debug, Clone, PartialEq, JsObject)]
pub struct OutlineItem {
    pub id: SharedString,
    pub label: SharedString,
    pub level: u32,
}

#[derive(Debug, Clone, Default, PartialEq, JsObject)]
pub struct ParseOutlineFromMarkdownOptions {
    pub plugins: Option<MarkdownPlugins>,
    pub is_final: Option<bool>,
}

// The default upstream projection numbers only root headings. The heading-links
// plugin owns its separate Unicode IDs and numbers headings at every depth.
pub(crate) fn assign_root_heading_ids(document: &mut Document) {
    fn assign(blocks: &mut [Block], root: bool, counts: &mut HashMap<String, usize>) {
        for block in blocks {
            let (content, anchor) = match block {
                Block::Heading {
                    content, anchor, ..
                } if root => (content, anchor),
                Block::Heading { anchor, .. } => {
                    *anchor = None;
                    continue;
                }
                Block::Blockquote { children, .. } => {
                    assign(children, false, counts);
                    continue;
                }
                Block::List { items, .. } => {
                    for item in items {
                        assign(&mut item.children, false, counts);
                    }
                    continue;
                }
                _ => continue,
            };
            let text: String = content.iter().map(Inline::plain_text).collect();
            let mut slug = String::new();
            let mut gap = false;
            for ch in text.to_lowercase().chars() {
                if matches!(ch, '\'' | '"') {
                    continue;
                }
                if ch.is_ascii_alphanumeric() {
                    if gap {
                        slug.push('-');
                    }
                    slug.push(ch);
                    gap = false;
                } else {
                    gap = !slug.is_empty();
                }
            }
            if slug.is_empty() {
                slug.push_str("section");
            }
            let count = counts.entry(slug.clone()).or_insert(0usize);
            *anchor = Some(if *count == 0 {
                slug
            } else {
                format!("{slug}-{count}")
            });
            *count += 1;
        }
    }
    let mut counts = HashMap::new();
    assign(&mut document.blocks, true, &mut counts);
    for footnote in &mut document.footnotes {
        assign(&mut footnote.children, false, &mut counts);
    }
}

pub fn parse_outline_from_markdown(
    source: &str,
    options: Option<ParseOutlineFromMarkdownOptions>,
) -> Vec<OutlineItem> {
    let options = options.unwrap_or_default();
    let is_final = options.is_final.unwrap_or(true);
    let parser = document_parser(
        !is_final,
        None,
        MarkdownDisplay::Block,
        &Default::default(),
        None,
    );
    let raw = parser.markdown(source);
    let plugins = options.plugins.unwrap_or_default();
    let prepared = if !plugins.0.iter().any(|plugin| plugin.has_outline_effect()) {
        PreparedMarkdown::from(raw)
    } else {
        let result = {
            let mut work = std::pin::pin!(apply_markdown_plugins(
                source.to_owned().into(),
                is_final,
                CallFrame::Active,
                "block".into(),
                &raw,
                plugins,
                Default::default(),
                Default::default(),
                SyntaxPalette::default(),
                |source| parser.markdown(source),
            ));
            match work.as_mut().poll(&mut Context::from_waker(Waker::noop())) {
                Poll::Ready(result) => result,
                Poll::Pending => {
                    Err("Outline Markdown transforms must return synchronously".into())
                }
            }
        };
        result.unwrap_or_else(|error| {
            eprintln!("Outline Markdown plugin: {error}");
            PreparedMarkdown::from(raw)
        })
    };
    prepared
        .document
        .blocks
        .into_iter()
        .filter_map(|block| {
            let Block::Heading {
                level,
                content,
                anchor: Some(id),
                ..
            } = block
            else {
                return None;
            };
            let label: String = content.iter().map(Inline::plain_text).collect();
            Some(OutlineItem {
                id: id.into(),
                label: label.trim().to_owned().into(),
                level: level.into(),
            })
        })
        .collect()
}

#[module]
pub struct OutlineFunctions;
#[module(flat)]
impl OutlineFunctions {
    /// Extract root heading labels and IDs using the same parser and transforms as Markdown.
    pub fn parse_outline_from_markdown(
        source: String,
        options: Option<ParseOutlineFromMarkdownOptions>,
    ) -> Vec<OutlineItem> {
        parse_outline_from_markdown(&source, options)
    }

    /// Read the current Markdown outline, including transforms and streaming finality.
    pub fn use_outline_from_markdown(
        source: String,
        options: Option<ParseOutlineFromMarkdownOptions>,
    ) -> Vec<OutlineItem> {
        parse_outline_from_markdown(&source, options)
    }
}
