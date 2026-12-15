use super::fade::FadeCursor;
use super::{
    HEADING_NODE, LINK_NODE, LIST_NODE, MarkdownAutolink, MarkdownComponents, MarkdownDisplay,
    MarkdownProps, MarkdownSources, TABLE_NODE, destination,
};
use crate::components::callback::CallFrame;
use crate::components::markdown_plugins::{
    PreparedMarkdown, SyntaxPalette, apply_markdown_plugins,
};
use nsh_base::text_view::{
    Block, CustomNode, Document, Inline, MarkdownOptions, MarkdownPlugin, Parser,
};
use nsh_core::prelude::*;

pub(super) fn prepare_document(
    props: MarkdownProps,
    source: SharedString,
    publish: impl FnOnce(PreparedMarkdown, Option<SharedString>) + 'static,
) {
    let streaming = props.is_streaming.get();
    let display = props.display.get();
    let components = props.components.get().unwrap_or_default();
    let parser = document_parser(
        streaming,
        props.autolink.get(),
        display,
        &components,
        props.sources.get().as_ref(),
    );
    let raw = parser.markdown(&source);
    let plugins = props.plugins.get();
    let inline = props.inline_plugins.get();
    let languages = props.code_languages.get();
    if plugins.0.is_empty() && inline.0.is_empty() && languages.0.is_empty() {
        publish(PreparedMarkdown::from(raw), None);
        return;
    }
    let palette = if languages.0.is_empty() {
        SyntaxPalette::default()
    } else {
        SyntaxPalette::ambient()
    };

    spawn(async move {
        let display = match display {
            MarkdownDisplay::Inline => "inline",
            MarkdownDisplay::Block => "block",
        };
        match apply_markdown_plugins(
            source,
            !streaming,
            CallFrame::Posted,
            display.into(),
            &raw,
            plugins,
            inline,
            languages,
            palette,
            |modified| parser.markdown(modified),
        )
        .await
        {
            Ok(result) => publish(result, None),
            Err(error) => publish(PreparedMarkdown::from(raw), Some(error.into())),
        }
    });
}

struct InlineOnly;

impl MarkdownPlugin for InlineOnly {
    fn name(&self) -> &str {
        "astryx-inline-display"
    }
    fn configure(&self, options: &mut markdown::ParseOptions) {
        let c = &mut options.constructs;
        c.block_quote = false;
        c.code_indented = false;
        c.code_fenced = false;
        c.definition = false;
        c.gfm_footnote_definition = false;
        c.gfm_label_start_footnote = false;
        c.gfm_table = false;
        c.gfm_task_list_item = false;
        c.heading_atx = false;
        c.heading_setext = false;
        c.list_item = false;
        c.thematic_break = false;
    }
}

struct ExplicitLinksOnly;

impl MarkdownPlugin for ExplicitLinksOnly {
    fn name(&self) -> &str {
        "astryx-explicit-links-only"
    }

    fn configure(&self, options: &mut markdown::ParseOptions) {
        options.constructs.autolink = false;
        options.constructs.gfm_autolink_literal = false;
    }
}

pub(super) fn document_parser(
    streaming: bool,
    autolink: Option<MarkdownAutolink>,
    display: MarkdownDisplay,
    components: &MarkdownComponents,
    sources: Option<&MarkdownSources>,
) -> Parser {
    let parser = Parser::new().options(MarkdownOptions {
        math: components.math.is_some(),
        html: false,
        streaming,
        ..MarkdownOptions::default()
    });
    let parser = match autolink {
        None => parser.plugin(ExplicitLinksOnly),
        Some(MarkdownAutolink::Gfm) => parser,
    };
    let parser = if display == MarkdownDisplay::Inline {
        parser.plugin(InlineOnly)
    } else {
        parser
    };
    if let Some(sources) = sources {
        parser.plugin(Citations(sources.0.keys().cloned().collect()))
    } else {
        parser
    }
}

pub(super) fn finish_document(
    document: &mut Document,
    heading_offset: u8,
    components: &MarkdownComponents,
    fade: &mut FadeCursor<'_>,
) {
    let mut state = Extensions {
        components,
        numbers: Default::default(),
        next_key: 0,
    };
    state.blocks(&mut document.blocks);
    let mut link_key = 0_u32;
    prepare_blocks(&mut document.blocks, heading_offset, fade, 0, &mut link_key);
    for footnote in &mut document.footnotes {
        state.blocks(&mut footnote.children);
        prepare_blocks(
            &mut footnote.children,
            heading_offset,
            fade,
            0,
            &mut link_key,
        );
    }
}

fn prepare_blocks(
    blocks: &mut [Block],
    heading_offset: u8,
    fade: &mut FadeCursor<'_>,
    list_depth: usize,
    link_key: &mut u32,
) {
    for block in blocks {
        match block {
            Block::Paragraph { content, .. } => prepare_inlines(content, fade, false, link_key),
            Block::Heading {
                level,
                content,
                anchor,
                ..
            } => {
                prepare_inlines(content, fade, false, link_key);
                let label: String = content.iter().map(Inline::plain_text).collect();
                let mut heading = CustomNode::new(HEADING_NODE)
                    .with_attribute("level", (*level + heading_offset).min(6).to_string())
                    .with_text(label);
                if let Some(anchor) = anchor {
                    heading.attributes.insert("id".into(), anchor.clone());
                }
                heading.content = std::mem::take(content);
                *block = Block::Custom(heading);
            }
            Block::Blockquote { children, .. } => {
                prepare_blocks(children, heading_offset, fade, list_depth, link_key)
            }
            Block::List {
                ordered,
                start,
                loose,
                items,
            } => {
                for item in items.iter_mut() {
                    prepare_blocks(
                        &mut item.children,
                        heading_offset,
                        fade,
                        list_depth + 1,
                        link_key,
                    );
                }
                let list_block = Block::List {
                    ordered: *ordered,
                    start: *start,
                    loose: *loose,
                    items: std::mem::take(items),
                };
                let mut node = CustomNode::new(LIST_NODE)
                    .with_attribute("depth", list_depth.to_string());
                node.children.push(list_block);
                *block = Block::Custom(node);
            }
            Block::Table(table) => {
                for cell in table.head.iter_mut().chain(table.rows.iter_mut().flatten()) {
                    prepare_inlines(&mut cell.content, fade, false, link_key);
                }
                let mut node = CustomNode::new(TABLE_NODE);
                node.children.push(Block::Table(std::mem::take(table)));
                *block = Block::Custom(node);
            }
            Block::Custom(node) => match node.name.as_str() {
                "astryx-custom-heading" => {
                    prepare_inlines(&mut node.content, fade, false, link_key);
                    let raw_level = node
                        .attributes
                        .get("level")
                        .and_then(|s| s.parse::<u8>().ok())
                        .unwrap_or(1);
                    node.attributes.insert(
                        "level".into(),
                        (raw_level + heading_offset).min(6).to_string(),
                    );
                    node.text = node.content.iter().map(Inline::plain_text).collect();
                }
                "astryx-paragraph" => {
                    prepare_inlines(&mut node.content, fade, false, link_key);
                    node.text = node.content.iter().map(Inline::plain_text).collect();
                }
                "astryx-blockquote" => {
                    prepare_blocks(
                        &mut node.children,
                        heading_offset,
                        fade,
                        list_depth,
                        link_key,
                    );
                    node.text = Document::new(node.children.clone()).plain_text();
                }
                _ => {}
            },
            Block::CodeBlock(code) => code.wrap = true,
            _ => {}
        }
    }
}

fn prepare_inlines(
    inlines: &mut Vec<Inline>,
    fade: &mut FadeCursor<'_>,
    link: bool,
    link_key: &mut u32,
) {
    let animate = fade.animating();
    let mut decorated = Vec::new();
    for inline in inlines.iter_mut() {
        if let Inline::Text { text } = &*inline {
            if animate {
                fade.text(text, link, &mut decorated);
            } else {
                fade.advance(text);
            }
            continue;
        }
        match inline {
            Inline::Link { url, content, .. } => {
                prepare_inlines(content, fade, true, link_key);
                if let Some(href) = destination(url, &["http", "https", "mailto", "tel"]) {
                    let k = *link_key;
                    *link_key += 1;
                    let mut link = CustomNode::new(LINK_NODE)
                        .with_attribute("href", href)
                        .with_attribute("key", k.to_string());
                    link.text = content.iter().map(Inline::plain_text).collect();
                    link.content = std::mem::take(content);
                    *inline = Inline::Custom(link);
                } else {
                    *inline = Inline::text(inline.plain_text());
                }
            }
            Inline::FootnoteReference { label, index } => {
                let k = *link_key;
                *link_key += 1;
                let number = format!("[{index}]");
                let mut link = CustomNode::new(LINK_NODE)
                    .with_attribute("href", format!("#footnote-{label}"))
                    .with_attribute("key", k.to_string())
                    .with_text(number.clone());
                link.content = vec![Inline::text(number)];
                *inline = Inline::Custom(link);
            }
            Inline::Image(image) => {
                if let Some(destination) = destination(&image.src, &["http", "https"]) {
                    if destination.len() != image.src.len() {
                        image.src = destination.to_owned();
                    }
                } else {
                    *inline = Inline::text(std::mem::take(&mut image.alt));
                }
            }
            Inline::Strong { content }
            | Inline::Emphasis { content }
            | Inline::Strikethrough { content } => prepare_inlines(content, fade, link, link_key),
            _ => {}
        }
        if animate {
            decorated.push(std::mem::replace(inline, Inline::Break));
        }
    }
    if animate {
        *inlines = decorated;
    }
}

/// Resolve citations while source escapes are still available. Code, link
/// destinations and image descriptions never pass through this text hook.
struct Citations(std::collections::BTreeSet<String>);
impl MarkdownPlugin for Citations {
    fn name(&self) -> &str {
        "astryx-citations"
    }
    fn inline(
        &self,
        node: &markdown::mdast::Node,
        cx: &mut nsh_base::text_view::ParseContext<'_>,
    ) -> Option<Inline> {
        let markdown::mdast::Node::Text(_) = node else {
            return None;
        };
        let source = cx.node_source(node)?;
        let mut content = Vec::new();
        let mut start = 0;
        let mut escaped = false;
        for (index, c) in source.char_indices() {
            if index < start {
                continue;
            }
            if escaped {
                escaped = false;
                continue;
            }
            if c == '\\' {
                escaped = true;
                continue;
            }
            let close = match c {
                '[' => ']',
                '【' => '】',
                _ => continue,
            };
            let body = index + c.len_utf8();
            let Some(end) = source[body..].find(close).map(|offset| body + offset) else {
                continue;
            };
            let id = &source[body..end];
            let next = end + close.len_utf8();
            if id.is_empty() || source[next..].starts_with('(') || !self.0.contains(id) {
                continue;
            }
            if index > start {
                content.push(Inline::text(citation_text(&source[start..index])));
            }
            content.push(Inline::Custom(
                CustomNode::new("astryx-citation")
                    .with_text(id)
                    .with_attribute("marker", &source[index..next]),
            ));
            start = next;
        }
        if content.is_empty() {
            return None;
        }
        if start < source.len() {
            content.push(Inline::text(citation_text(&source[start..])));
        }
        let mut fragment = CustomNode::new("astryx-citation-fragment");
        fragment.content = content;
        Some(Inline::Custom(fragment))
    }
}
fn citation_text(source: &str) -> String {
    let trimmed = source.trim_matches([' ', '\t']);
    if trimmed.is_empty() {
        return source.to_owned();
    }
    let start = source.len() - source.trim_start_matches([' ', '\t']).len();
    let end = start + trimmed.len();
    let decoded = Parser::new()
        .options(MarkdownOptions {
            math: false,
            html: false,
            ..MarkdownOptions::default()
        })
        .plugin(InlineOnly)
        .plugin(ExplicitLinksOnly)
        .markdown(trimmed)
        .plain_text();
    format!("{}{}{}", &source[..start], decoded, &source[end..])
}

fn restore_citations(content: &mut Vec<Inline>) {
    let mut restored = Vec::new();
    for mut inline in std::mem::take(content) {
        match &mut inline {
            Inline::Custom(node) if node.name == "astryx-citation-fragment" => {
                restore_citations(&mut node.content);
                restored.append(&mut node.content);
                continue;
            }
            Inline::Custom(node) if node.name == "astryx-citation" => {
                inline = Inline::text(
                    node.attributes
                        .get("marker")
                        .cloned()
                        .unwrap_or_else(|| format!("[{}]", node.text)),
                );
            }
            Inline::Strong { content }
            | Inline::Emphasis { content }
            | Inline::Strikethrough { content } => restore_citations(content),
            _ => {}
        }
        restored.push(inline);
    }
    *content = restored;
}

struct Extensions<'a> {
    components: &'a MarkdownComponents,
    numbers: std::collections::BTreeMap<String, u32>,
    next_key: u32,
}
impl Extensions<'_> {
    fn node(&mut self, name: &str, value: impl Into<String>) -> CustomNode {
        let key = self.next_key;
        self.next_key += 1;
        CustomNode::new(name)
            .with_text(value)
            .with_attribute("key", key.to_string())
    }
    fn blocks(&mut self, blocks: &mut [Block]) {
        for block in blocks {
            let source_lines = if let Block::Custom(node) = block {
                if node.name == "astryx-source-lines" && node.children.len() == 1 {
                    let attrs = node.attributes.clone();
                    *block = node.children.remove(0);
                    Some(attrs)
                } else {
                    None
                }
            } else {
                None
            };
            match block {
                Block::Paragraph { content, .. } => {
                    self.inlines(content);
                    if self.components.paragraph.is_some() {
                        let plain: String = content.iter().map(Inline::plain_text).collect();
                        let mut node = self.node("astryx-paragraph", plain);
                        node.content = std::mem::take(content);
                        *block = Block::Custom(node);
                    }
                }
                Block::Heading {
                    level,
                    content,
                    anchor,
                    ..
                } => {
                    self.inlines(content);
                    if self.components.heading.is_some() {
                        let plain: String = content.iter().map(Inline::plain_text).collect();
                        let mut node = self
                            .node("astryx-custom-heading", plain)
                            .with_attribute("level", level.to_string());
                        if let Some(id) = anchor {
                            node.attributes.insert("id".into(), id.clone());
                        }
                        node.content = std::mem::take(content);
                        *block = Block::Custom(node);
                    }
                }
                Block::Blockquote { children, .. } => {
                    self.blocks(children);
                    if self.components.blockquote.is_some() {
                        let plain = Document::new(children.clone()).plain_text();
                        let mut node = self.node("astryx-blockquote", plain);
                        node.children = std::mem::take(children);
                        *block = Block::Custom(node);
                    }
                }
                Block::List { items, .. } => {
                    for item in items {
                        self.blocks(&mut item.children)
                    }
                }
                Block::Table(table) => {
                    for cell in table.head.iter_mut().chain(table.rows.iter_mut().flatten()) {
                        self.inlines(&mut cell.content)
                    }
                }
                Block::CodeBlock(code) if self.components.code.is_some() => {
                    let mut node = self.node("astryx-code", code.code.clone());
                    if let Some(language) = &code.language {
                        node.attributes.insert("language".into(), language.clone());
                    }
                    *block = Block::Custom(node);
                }
                Block::Math { tex } if self.components.math.is_some() => {
                    *block = Block::Custom(
                        self.node("astryx-math", tex.clone())
                            .with_attribute("display", "block"),
                    )
                }
                Block::Rule if self.components.hr.is_some() => {
                    *block = Block::Custom(self.node("astryx-rule", ""))
                }
                _ => {}
            }
            if let Some(lines) = source_lines {
                match block {
                    Block::Custom(node) => node.attributes.extend(lines),
                    Block::Paragraph { content, .. } if content.len() == 1 => {
                        if let Inline::Custom(node) = &mut content[0] {
                            if node.name == "astryx-image" {
                                node.attributes.extend(lines);
                            }
                        }
                    }
                    _ => {}
                }
            }
        }
    }
    fn inlines(&mut self, inlines: &mut Vec<Inline>) {
        let mut result = Vec::new();
        for mut inline in std::mem::take(inlines) {
            match &mut inline {
                Inline::Custom(node) if node.name == "astryx-citation-fragment" => {
                    self.inlines(&mut node.content)
                }
                Inline::Custom(node) if node.name == "astryx-citation" => {
                    let next = self.numbers.len() as u32 + 1;
                    let number = *self.numbers.entry(node.text.clone()).or_insert(next);
                    node.attributes.insert("number".into(), number.to_string());
                    node.attributes
                        .insert("key".into(), self.next_key.to_string());
                    self.next_key += 1;
                }
                Inline::Strong { content }
                | Inline::Emphasis { content }
                | Inline::Strikethrough { content } => self.inlines(content),
                // Link labels still support code/math/image renderers, but citations
                // are literal inside an existing link.
                Inline::Link { content, .. } => {
                    restore_citations(content);
                    self.inlines(content);
                }
                Inline::Code { code } if self.components.inline_code.is_some() => {
                    inline = Inline::Custom(self.node("astryx-inline-code", code.clone()))
                }
                Inline::Math { tex } if self.components.math.is_some() => {
                    inline = Inline::Custom(
                        self.node("astryx-math", tex.clone())
                            .with_attribute("display", "inline"),
                    )
                }
                Inline::Image(image) if self.components.image.is_some() => {
                    if let Some(src) = destination(&image.src, &["http", "https"]) {
                        inline = Inline::Custom(
                            self.node("astryx-image", image.alt.clone())
                                .with_attribute("src", src),
                        );
                    }
                }
                _ => {}
            }
            result.push(inline);
        }
        *inlines = result;
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{MarkdownInlineCodeProps, MarkdownMathProps, MarkdownRenderer, MarkdownSource};

    fn read_document(
        source: &str,
        streaming: bool,
        heading_offset: u8,
        autolink: Option<MarkdownAutolink>,
    ) -> Document {
        read_document_display(
            source,
            streaming,
            heading_offset,
            autolink,
            MarkdownDisplay::Block,
        )
    }

    fn read_document_display(
        source: &str,
        streaming: bool,
        heading_offset: u8,
        autolink: Option<MarkdownAutolink>,
        display: MarkdownDisplay,
    ) -> Document {
        read_document_with_components(
            source,
            streaming,
            heading_offset,
            autolink,
            display,
            &MarkdownComponents::default(),
            None,
        )
    }

    fn read_document_with_components(
        source: &str,
        streaming: bool,
        heading_offset: u8,
        autolink: Option<MarkdownAutolink>,
        display: MarkdownDisplay,
        components: &MarkdownComponents,
        sources: Option<&MarkdownSources>,
    ) -> Document {
        let mut document =
            document_parser(streaming, autolink, display, components, sources).markdown(source);
        finish_document(
            &mut document,
            heading_offset,
            components,
            &mut FadeCursor::default(),
        );
        document
    }

    #[test]
    fn inline_display_preserves_block_markers_and_emphasis() {
        let doc = read_document_display(
            "# Title\n\n**strong**",
            false,
            0,
            None,
            MarkdownDisplay::Inline,
        );
        assert!(
            doc.blocks
                .iter()
                .all(|block| matches!(block, Block::Paragraph { .. }))
        );
        assert!(doc.plain_text().contains("# Title"));
        assert!(format!("{doc:?}").contains("Strong"));
    }

    #[test]
    fn citations_respect_escapes_code_and_reuse_numbers() {
        let sources = MarkdownSources(
            [
                (
                    "a".into(),
                    MarkdownSource {
                        title: Some("Alpha".into()),
                        ..Default::default()
                    },
                ),
                ("b".into(), MarkdownSource::default()),
            ]
            .into(),
        );
        let doc = read_document_with_components(
            r"See [a], 【b】, [a], \[a], `[a]`, [missing] and [link](https://example.com).",
            false,
            0,
            None,
            MarkdownDisplay::Block,
            &MarkdownComponents::default(),
            Some(&sources),
        );
        let mut numbers = Vec::new();
        fn collect(inlines: &[Inline], numbers: &mut Vec<String>) {
            for inline in inlines {
                if let Inline::Custom(node) = inline {
                    if node.name == "astryx-citation" {
                        numbers.push(node.attributes["number"].clone());
                    }
                    collect(&node.content, numbers);
                }
            }
        }
        for block in &doc.blocks {
            if let Block::Paragraph { content, .. } = block {
                collect(content, &mut numbers);
            }
        }
        assert_eq!(numbers, vec!["1", "2", "1"]);
        assert!(format!("{doc:?}").contains("[missing]"));
    }

    #[test]
    fn component_math_is_opt_in_and_custom_nodes_have_distinct_keys() {
        let components = MarkdownComponents {
            math: Some(MarkdownRenderer::new(|props: &MarkdownMathProps| {
                text(props.value.clone())
            })),
            inline_code: Some(MarkdownRenderer::new(|props: &MarkdownInlineCodeProps| {
                text(props.children.clone())
            })),
            ..Default::default()
        };
        let doc = read_document_with_components(
            "`x` $x$ `x`",
            false,
            0,
            None,
            MarkdownDisplay::Block,
            &components,
            None,
        );
        let [Block::Paragraph { content, .. }] = doc.blocks.as_slice() else {
            panic!("expected a paragraph")
        };
        let keys: Vec<_> = content
            .iter()
            .filter_map(|inline| {
                if let Inline::Custom(node) = inline {
                    Some(node.attributes["key"].clone())
                } else {
                    None
                }
            })
            .collect();
        assert_eq!(keys.len(), 3);
        assert!(keys.iter().collect::<std::collections::BTreeSet<_>>().len() == 3);
        assert!(!format!("{:?}", read_document("$x$", false, 0, None)).contains("Math"));
    }

    #[test]
    fn heading_levels_shift_and_clamp_inside_quotes() {
        let document = read_document("# Top\n\n> ##### Nested", false, 2, None);
        let [Block::Custom(top), Block::Blockquote { children, .. }] = document.blocks.as_slice()
        else {
            panic!("expected a heading and a blockquote");
        };
        let [Block::Custom(nested)] = children.as_slice() else {
            panic!("expected a nested heading");
        };
        assert_eq!(top.attributes.get("level").map(String::as_str), Some("3"));
        assert_eq!(
            nested.attributes.get("level").map(String::as_str),
            Some("6")
        );
    }

    #[test]
    fn bare_autolinks_are_opt_in() {
        let source =
            "https://example.com and <https://example.org> and [explicit](https://example.net)";
        for streaming in [false, true] {
            let default = read_document(source, streaming, 0, None);
            let enabled = read_document(source, streaming, 0, Some(MarkdownAutolink::Gfm));
            let count_links = |document: Document| {
                let [Block::Paragraph { content, .. }] = document.blocks.as_slice() else {
                    panic!("expected one paragraph");
                };
                content
                    .iter()
                    .filter(
                        |inline| matches!(inline, Inline::Custom(node) if node.name == LINK_NODE),
                    )
                    .count()
            };
            assert_eq!(count_links(default), 1);
            assert_eq!(count_links(enabled), 3);
        }
    }

    #[test]
    fn renders_literal_html_and_keeps_readable_destination_fallbacks() {
        let source = "<em>literal</em> $10 and $20\n\n\
            [**local file**][file] ![image description](data:image/png,empty)\n\n\
            [file]: file:///notes.md";
        let document = read_document(source, false, 0, None);
        assert_eq!(
            document.plain_text(),
            "<em>literal</em> $10 and $20\n\nlocal file image description"
        );
        let Block::Paragraph { content, .. } = &document.blocks[1] else {
            panic!("expected a paragraph after the literal HTML");
        };
        assert!(
            content
                .iter()
                .all(|inline| matches!(inline, Inline::Text { .. }))
        );
    }

    #[test]
    fn wraps_fenced_code_without_modifying_the_copy_text() {
        let document = read_document(
            "> ```rust\n> let first = 1;\n> let second = 2;\n> ```",
            false,
            0,
            None,
        );
        let [Block::Blockquote { children, .. }] = document.blocks.as_slice() else {
            panic!("expected a quoted code block");
        };
        let [Block::CodeBlock(code)] = children.as_slice() else {
            panic!("expected the quote to contain one fence");
        };
        assert!(code.wrap);
        assert_eq!(code.code, "let first = 1;\nlet second = 2;");
    }
}
