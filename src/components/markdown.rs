use crate::{ButtonSize, ButtonVariant, button, theme};
use nsh_base::text_view::{
    Block, CodeBlock, ColumnAlign, CustomNode, Document, Inline, MarkdownOptions, MarkdownPlugin,
    Parser, Table, TextViewClasses, TextViewElement, TextViewPart, TextViewParts, text_view,
};
use nsh_core::{element::StyleRefinement, prelude::*};

const LINK_NODE: &str = "astryx-link";
const HEADING_NODE: &str = "astryx-heading";
const TABLE_NODE: &str = "astryx-table";
const TABLE_COLUMN_MIN_WIDTH: f32 = 96.0;

/// Spacing between the blocks of a Markdown document.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum MarkdownDensity {
    /// Spacing for standalone documents.
    #[default]
    Default,
    /// Tighter spacing for documents embedded in a smaller surface.
    Compact,
}

/// Placement of prose within the available width.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum MarkdownContentAlign {
    #[default]
    Start,
    Center,
}

/// Optional GitHub-flavored recognition of bare URLs and email addresses.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PropEnum)]
pub enum MarkdownAutolink {
    Gfm,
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

#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct MarkdownProps {
    /// CommonMark source with GitHub-flavored tables, task lists, and autolinks.
    pub source: Prop<SharedString>,
    /// Enable GFM bare URLs and email addresses. Explicit links work by default.
    pub autolink: Prop<Option<MarkdownAutolink>>,
    /// Use the streaming grammar while more source is arriving.
    #[prop(default)]
    pub is_streaming: Prop<bool>,
    /// Spacing between document blocks.
    #[prop(default)]
    pub density: Prop<MarkdownDensity>,
    /// Accessible level of a first-level Markdown heading (1 through 6).
    #[prop(default = 1)]
    pub heading_level_start: Prop<u32>,
    /// Maximum prose width in points or a percentage. Defaults to 680 points.
    pub content_width: Prop<Option<DefiniteLength>>,
    /// Align prose within the available document width. Defaults to start.
    #[prop(default)]
    pub content_align: Prop<MarkdownContentAlign>,
    /// Accessible name of each fenced code block's copy button.
    pub copy_label: Prop<Option<SharedString>>,
}

#[derive(Debug, Clone, PartialEq, Event)]
pub enum MarkdownEvent {
    /// Reports the destination. The caller owns the navigation.
    #[args(href)]
    LinkPress(SharedString),
}

/// Selectable Markdown prose and code, with link activation handled by the caller.
#[component]
pub fn Markdown(props: MarkdownProps, cx: Scope<MarkdownEvent>) -> impl IntoElement {
    let document = computed(move || {
        let offset = props.heading_level_start.get().clamp(1, 6) as u8 - 1;
        props.source.with(|source| {
            Some(read_document(
                source,
                props.is_streaming.get(),
                offset,
                props.autolink.get(),
            ))
        })
    });
    let prose = move |style| prose_style(style, props);
    provide_context(
        TextViewParts::new()
            .part(TextViewPart::Paragraph, prose)
            .part(TextViewPart::List, prose)
            .part(TextViewPart::Blockquote, prose)
            .part(TextViewPart::Root, move |style| {
                style
                    .gap(move || match props.density.get() {
                        MarkdownDensity::Default => px(12.),
                        MarkdownDensity::Compact => px(6.),
                    })
                    .text_color(theme::foreground)
            })
            .part(TextViewPart::Rule, |style| {
                style.border_color(theme::border)
            }),
    );
    text_view()
        .document(document)
        .selectable(true)
        .render_code_block(move |code: &CodeBlock| {
            let clipboard_text = code.code.clone();
            view()
                .min_w_0()
                .rounded(px(8.))
                .border_1()
                .border_color(theme::border)
                .bg(theme::surface)
                .child(
                    view()
                        .flex_row()
                        .justify_between()
                        .items_center()
                        .gap(px(8.))
                        .px(px(8.))
                        .pt(px(4.))
                        .child(text(code.language.clone().unwrap_or_default()).text_size(px(12.)))
                        .child(
                            button(move || {
                                props.copy_label.get().unwrap_or_else(|| "Copy code".into())
                            })
                            .variant(ButtonVariant::Ghost)
                            .size(ButtonSize::Sm)
                            .on_click(move || drop(set_clipboard(clipboard_text.clone()))),
                        ),
                )
                .child(
                    text_view()
                        .document(Document::new(vec![Block::CodeBlock(code.clone())]))
                        .selectable(true)
                        .classes(TextViewClasses {
                            code_block: Some("border-0 bg-transparent".into()),
                            ..TextViewClasses::default()
                        }),
                )
        })
        .render_custom(move |node: &CustomNode| {
            let rendered = render_custom(node, cx);
            if node.name == HEADING_NODE {
                view().style_with(prose).child(rendered).into_element()
            } else {
                rendered
            }
        })
}

fn prose_style(style: StyleRefinement, props: MarkdownProps) -> StyleRefinement {
    let style = style.w(relative(1.)).max_w(move || {
        props
            .content_width
            .get()
            .map_or_else(|| px(680.).into(), Length::from)
    });
    match props.content_align.get() {
        MarkdownContentAlign::Start => style.self_start(),
        MarkdownContentAlign::Center => style.self_center(),
    }
}

fn render_custom(node: &CustomNode, cx: Scope<MarkdownEvent>) -> AnyElement {
    match node.name.as_str() {
        LINK_NODE => {
            let Some(href) = node.attributes.get("href") else {
                return text(node.text.clone()).into_element();
            };
            let href = SharedString::from(href.clone());
            // A view participates in keyboard traversal on every host. TextView's
            // own attributed link spans participate in native traversal only.
            view()
                .role(AccessibilityRole::Link)
                .label(node.text.clone())
                .copy_text(node.text.clone())
                .align_text_bottom()
                .cursor(Cursor::Pointer)
                .focus_visible(|style| {
                    style
                        .outline(px(2.))
                        .outline_offset(px(2.))
                        .outline_color(theme::focus)
                })
                .on_press(move || cx.emit(MarkdownEvent::LinkPress(href.clone())))
                .child(
                    text("")
                        .underline()
                        .text_color(theme::accent)
                        .children(node.content.iter().map(render_link_label)),
                )
                .into_element()
        }
        HEADING_NODE => {
            let level = node
                .attributes
                .get("level")
                .and_then(|level| level.parse::<u32>().ok())
                .unwrap_or(1);
            let typography = match level {
                1 => "text-3xl",
                2 => "text-2xl",
                3 => "text-xl",
                4 => "text-lg",
                _ => "text-base",
            };
            view()
                .role(AccessibilityRole::Header)
                .accessibility_level(level)
                .label(node.text.clone())
                .child(
                    render_inline_block(&node.content, cx).classes(TextViewClasses {
                        root: Some(format!("{typography} font-semibold").into()),
                        ..TextViewClasses::default()
                    }),
                )
                .into_element()
        }
        TABLE_NODE => match node.children.as_slice() {
            [Block::Table(table)] => render_table(table, cx).into_element(),
            _ => text(node.text.clone()).into_element(),
        },
        _ => text(node.text.clone()).into_element(),
    }
}

fn render_inline_block(content: &[Inline], cx: Scope<MarkdownEvent>) -> TextViewElement {
    text_view()
        .document(Document::new(vec![Block::paragraph(content.to_vec())]))
        .selectable(true)
        .render_custom(move |node: &CustomNode| render_custom(node, cx))
}

fn render_table(table: &Table, cx: Scope<MarkdownEvent>) -> impl IntoElement {
    let columns = table.head.len();
    let minimum = px(TABLE_COLUMN_MIN_WIDTH * columns as f32);
    let overflows = signal(false);
    let name = table
        .head
        .iter()
        .map(|cell| {
            cell.content
                .iter()
                .map(Inline::plain_text)
                .collect::<String>()
        })
        .filter(|header| !header.is_empty())
        .collect::<Vec<_>>()
        .join(", ");
    let row = |cells: &[nsh_base::text_view::TableCell], header: bool| {
        view()
            .flex_row()
            .role(AccessibilityRole::Row)
            .children((0..columns).map(|column| {
                let content = cells
                    .get(column)
                    .map_or(&[][..], |cell| cell.content.as_slice());
                let part = match table.align.get(column) {
                    Some(ColumnAlign::Center) => "text-center",
                    Some(ColumnAlign::Right) => "text-right",
                    _ => "",
                };
                view()
                    .role(if header {
                        AccessibilityRole::ColumnHeader
                    } else {
                        AccessibilityRole::Cell
                    })
                    .flex_1()
                    .min_w(px(TABLE_COLUMN_MIN_WIDTH))
                    .px(px(10.))
                    .py(px(6.))
                    .border_r_1()
                    .border_b_1()
                    .border_color(theme::border)
                    .when(header, |cell| cell.bg(theme::neutral))
                    .child(render_inline_block(content, cx).classes(TextViewClasses {
                        root: Some(if header {
                            format!("{part} font-semibold").into()
                        } else {
                            part.into()
                        }),
                        ..TextViewClasses::default()
                    }))
            }))
    };
    scroll()
        .horizontal()
        .min_w_0()
        .role(AccessibilityRole::Region)
        .label(if name.is_empty() {
            "Table".to_owned()
        } else {
            name
        })
        .focusable(overflows)
        .on_layout(move |bounds: &Bounds<Points>| {
            overflows.set(bounds.size.width < minimum);
        })
        .focus_visible(|style| {
            style
                .outline(px(2.))
                .outline_offset(px(-2.))
                .outline_color(theme::focus)
        })
        .child(
            view()
                .role(AccessibilityRole::Table)
                .w_full()
                .min_w(minimum)
                .border_l_1()
                .border_t_1()
                .border_color(theme::border)
                .child(row(&table.head, true))
                .children(table.rows.iter().map(|cells| row(cells, false))),
        )
}

fn render_link_label(inline: &Inline) -> AnyElement {
    match inline {
        Inline::Strong { content } => text("")
            .font_weight(FontWeight::SEMIBOLD)
            .children(content.iter().map(render_link_label)),
        Inline::Emphasis { content } => text("")
            .italic()
            .children(content.iter().map(render_link_label)),
        Inline::Strikethrough { content } => text("")
            .line_through()
            .children(content.iter().map(render_link_label)),
        Inline::Code { code } => text(code.clone()).font_family("monospace"),
        Inline::Image(image) => {
            // Inline attachments need explicit dimensions for remote images.
            let size = signal(Size::new(px(1.), px(1.)));
            return nsh_core::element::image(image.src.clone())
                .object_fit(ResizeMode::Contain)
                .w(move || size.get().width)
                .h(move || size.get().height)
                .on_load(move |loaded: &Size<DevicePixels>| {
                    size.set(Size::new(
                        px(loaded.width.0 as f32),
                        px(loaded.height.0 as f32),
                    ));
                })
                .role(AccessibilityRole::Image)
                .label(image.alt.clone())
                .when_some(image.title.clone(), |el, title| el.hint(title))
                .into_element();
        }
        _ => text(inline.plain_text()),
    }
    .into_element()
}

fn read_document(
    source: &str,
    streaming: bool,
    heading_offset: u8,
    autolink: Option<MarkdownAutolink>,
) -> Document {
    let parser = Parser::new().options(MarkdownOptions {
        math: false,
        html: false,
        streaming,
        ..MarkdownOptions::default()
    });
    let parser = match autolink {
        None => parser.plugin(ExplicitLinksOnly),
        Some(MarkdownAutolink::Gfm) => parser,
    };
    let mut document = parser.markdown(source);
    prepare_blocks(&mut document.blocks, heading_offset);
    for footnote in &mut document.footnotes {
        prepare_blocks(&mut footnote.children, heading_offset);
    }
    document
}

fn prepare_blocks(blocks: &mut [Block], heading_offset: u8) {
    for block in blocks {
        match block {
            Block::Paragraph { content } => prepare_inlines(content),
            Block::Heading { level, content, .. } => {
                prepare_inlines(content);
                let label: String = content.iter().map(Inline::plain_text).collect();
                let mut heading = CustomNode::new(HEADING_NODE)
                    .with_attribute("level", (*level + heading_offset).min(6).to_string())
                    .with_text(label);
                heading.content = std::mem::take(content);
                *block = Block::Custom(heading);
            }
            Block::Blockquote { children, .. } => prepare_blocks(children, heading_offset),
            Block::List { items, .. } => {
                for item in items {
                    prepare_blocks(&mut item.children, heading_offset);
                }
            }
            Block::Table(table) => {
                for cell in table.head.iter_mut().chain(table.rows.iter_mut().flatten()) {
                    prepare_inlines(&mut cell.content);
                }
                let mut node = CustomNode::new(TABLE_NODE);
                node.children.push(Block::Table(std::mem::take(table)));
                *block = Block::Custom(node);
            }
            Block::CodeBlock(code) => code.wrap = true,
            _ => {}
        }
    }
}

fn prepare_inlines(inlines: &mut [Inline]) {
    for inline in inlines {
        match inline {
            Inline::Link { url, content, .. } => {
                prepare_inlines(content);
                if let Some(href) = destination(url, &["http", "https", "mailto", "tel"]) {
                    let mut link = CustomNode::new(LINK_NODE).with_attribute("href", href);
                    link.text = content.iter().map(Inline::plain_text).collect();
                    link.content = std::mem::take(content);
                    *inline = Inline::Custom(link);
                } else {
                    *inline = Inline::text(inline.plain_text());
                }
            }
            Inline::FootnoteReference { label, index } => {
                let number = format!("[{index}]");
                let mut link = CustomNode::new(LINK_NODE)
                    .with_attribute("href", format!("#footnote-{label}"))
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
            | Inline::Strikethrough { content } => prepare_inlines(content),
            _ => {}
        }
    }
}

fn destination<'a>(value: &'a str, schemes: &[&str]) -> Option<&'a str> {
    let value = value.trim();
    if value.is_empty() || value.contains(|c: char| c.is_control() || c == '\\') {
        return None;
    }
    if let Some((scheme, _)) = value.split(['/', '#', '?']).next()?.split_once(':') {
        return schemes
            .iter()
            .any(|allowed| scheme.eq_ignore_ascii_case(allowed))
            .then_some(value);
    }
    Some(value)
}

#[cfg(test)]
mod tests {
    use super::*;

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
                let [Block::Paragraph { content }] = document.blocks.as_slice() else {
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
        let Block::Paragraph { content } = &document.blocks[1] else {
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
