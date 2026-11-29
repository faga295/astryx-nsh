use super::markdown_plugins::{
    MarkdownCodeLanguages, MarkdownInlinePlugins, MarkdownPlugins, PreparedMarkdown,
    prepare_markdown,
};
use super::markdown_renderers::*;
use crate::{ButtonSize, ButtonVariant, SyncCallbackProp, button, theme};
use nsh_base::text_view::{
    Block, CodeBlock, ColumnAlign, CustomNode, Document, Inline, MarkdownOptions, MarkdownPlugin,
    Parser, Table, TextViewClasses, TextViewElement, TextViewPart, TextViewParts, text_view,
};
use nsh_core::{
    element::{JsHost, JsIn, JsOwned, PropError, StyleRefinement, TsTypes},
    prelude::*,
};

/// Whether Markdown occupies a document block or an inline text span.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum MarkdownDisplay {
    #[default]
    Block,
    Inline,
}

/// A heading level in the upstream range 1 through 6.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct MarkdownHeadingLevel(u8);
impl Default for MarkdownHeadingLevel {
    fn default() -> Self {
        Self(1)
    }
}
impl From<u32> for MarkdownHeadingLevel {
    fn from(value: u32) -> Self {
        Self(value.clamp(1, 6) as u8)
    }
}
impl JsValue for MarkdownHeadingLevel {
    fn ts_type(_: &mut TsTypes) -> String {
        "1 | 2 | 3 | 4 | 5 | 6".into()
    }
    fn from_js(value: JsIn<'_>) -> Result<Self, PropError> {
        let level = u32::from_js(value)?;
        if (1..=6).contains(&level) {
            Ok(Self(level as u8))
        } else {
            Err(value.expected("a heading level from 1 through 6"))
        }
    }
    fn to_js<'a>(&self, host: &'a dyn JsHost) -> Result<JsOwned<'a>, PropError> {
        (self.0 as u32).to_js(host)
    }
}

/// Returning false from onLinkClick cancels navigation.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum MarkdownLinkDecision {
    #[default]
    Continue,
    Prevent,
}

impl JsValue for MarkdownLinkDecision {
    fn ts_type(_: &mut TsTypes) -> String {
        "void | false".into()
    }
    fn from_js(value: JsIn<'_>) -> Result<Self, PropError> {
        if value.as_bool() == Some(false) {
            Ok(Self::Prevent)
        } else {
            // Only a synchronous literal false cancels. A returned Promise
            // is not awaited by the upstream click contract.
            Ok(Self::Continue)
        }
    }
    fn to_js<'a>(&self, host: &'a dyn JsHost) -> Result<JsOwned<'a>, PropError> {
        Ok(JsOwned::new(
            host,
            match self {
                Self::Prevent => host.new_bool(false),
                Self::Continue => host.undefined(),
            },
        ))
    }
}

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
    /// Markdown source, matching the upstream string children API.
    pub children: Prop<Option<SharedString>>,
    /// CommonMark source with GitHub-flavored tables, task lists, and autolinks.
    /// Compatibility alias; children takes precedence when supplied.
    #[prop(default)]
    pub source: Prop<SharedString>,
    /// Render block prose or inline content. Defaults to block.
    #[prop(default)]
    pub display: Prop<MarkdownDisplay>,
    /// Called before native navigation. Return false to cancel it.
    /// Native hosts do not supply a DOM MouseEvent.
    pub on_link_click: Prop<Option<SyncCallbackProp<SharedString, MarkdownLinkDecision>>>,
    /// Citation metadata keyed by the IDs referenced in the source.
    pub sources: Prop<Option<MarkdownSources>>,
    /// Show citation labels or their document-order numbers. Defaults to label.
    #[prop(default)]
    pub citation_style: Prop<MarkdownCitationStyle>,
    /// Custom code, inlineCode, math, citation, image and rule renderers.
    pub components: Prop<Option<MarkdownComponents>>,
    /// Upstream branded AST transforms, syntax extensions and renderers.
    #[prop(default)]
    pub plugins: Prop<MarkdownPlugins>,
    /// Match prose with global JavaScript RegExp patterns and custom renderers.
    /// RegExp receiver calls require the native JavaScript host.
    #[prop(default)]
    pub inline_plugins: Prop<MarkdownInlinePlugins>,
    /// Additional code tokenizers or grammars; the last matching language wins.
    /// The Web host supports tokenizer-based languages.
    #[prop(default)]
    pub code_languages: Prop<MarkdownCodeLanguages>,
    /// Enable GFM bare URLs and email addresses. Explicit links work by default.
    pub autolink: Prop<Option<MarkdownAutolink>>,
    /// Use the streaming grammar while more source is arriving.
    #[prop(default)]
    pub is_streaming: Prop<bool>,
    /// Spacing between document blocks.
    #[prop(default)]
    pub density: Prop<MarkdownDensity>,
    /// Accessible level of a first-level Markdown heading (1 through 6).
    #[prop(default)]
    pub heading_level_start: Prop<MarkdownHeadingLevel>,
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
    /// A navigation callback or native URL opener failed.
    #[args(event)]
    LinkError(SharedString),
    /// A syntax, transform or tokenization callback failed.
    #[args(event)]
    PluginError(SharedString),
}

#[derive(Clone, Copy)]
struct MarkdownExtensions(Signal<Option<PreparedMarkdown>>);

/// Selectable Markdown prose and code with optional application renderers.
#[component]
pub fn Markdown(props: MarkdownProps, cx: Scope<MarkdownEvent>) -> impl IntoElement {
    let prepared = signal(None::<PreparedMarkdown>);
    let generation = signal(0_u64);
    provide_context(MarkdownExtensions(prepared));
    let document =
        computed(move || prepared.with(|value| value.as_ref().map(|value| value.document.clone())));
    effect(move || {
        let next = generation.get_untracked().wrapping_add(1);
        generation.set(next);
        let offset = props.heading_level_start.get().0 - 1;
        let source = props.children.get().unwrap_or_else(|| props.source.get());
        let streaming = props.is_streaming.get();
        let display = props.display.get();
        let autolink = props.autolink.get();
        let components = props.components.get().unwrap_or_default();
        let sources = props.sources.get();
        let plugins = props.plugins.get();
        let inline_plugins = props.inline_plugins.get();
        let code_languages = props.code_languages.get();
        let raw = read_document_raw(
            &source,
            streaming,
            autolink,
            display,
            &components,
            sources.as_ref(),
        );
        if plugins.0.is_empty() && inline_plugins.0.is_empty() && code_languages.0.is_empty() {
            let mut result = PreparedMarkdown::default();
            result.document = finish_document(raw, offset, &components);
            prepared.set(Some(result));
            return;
        }
        spawn(async move {
            let parsing_components = components.clone();
            let parsing_sources = sources.clone();
            let result = prepare_markdown(
                source,
                !streaming,
                if display == MarkdownDisplay::Inline {
                    "inline".into()
                } else {
                    "block".into()
                },
                raw.clone(),
                plugins,
                inline_plugins,
                code_languages,
                move |source| {
                    read_document_raw(
                        source,
                        streaming,
                        autolink,
                        display,
                        &parsing_components,
                        parsing_sources.as_ref(),
                    )
                },
            )
            .await;
            if generation.get_untracked() != next {
                return;
            }
            match result {
                Ok(mut result) => {
                    result.document = finish_document(result.document, offset, &components);
                    prepared.set(Some(result));
                }
                Err(error) => {
                    let mut fallback = PreparedMarkdown::default();
                    fallback.document = finish_document(raw, offset, &components);
                    prepared.set(Some(fallback));
                    cx.emit(MarkdownEvent::PluginError(error.into()));
                }
            }
        });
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
    let block_view = move || {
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
                            .child(
                                text(code.language.clone().unwrap_or_default()).text_size(px(12.)),
                            )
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
                let rendered = render_custom(node, props, cx);
                if node.name == HEADING_NODE {
                    view().style_with(prose).child(rendered).into_element()
                } else {
                    rendered
                }
            })
    };
    dynamic(move || {
        if props.display.get() == MarkdownDisplay::Inline {
            let document = document.get().unwrap_or_default();
            let mut content = Vec::new();
            for block in document.blocks {
                if let Block::Paragraph { content: inlines } = block {
                    if !content.is_empty() {
                        content.push(Inline::text("\n"));
                    }
                    content.extend(inlines);
                }
            }
            text("")
                .children(
                    content
                        .iter()
                        .map(|inline| render_inline(inline, props, cx)),
                )
                .into_element()
        } else {
            block_view().into_element()
        }
    })
}

fn prose_style(style: StyleRefinement, props: MarkdownProps) -> StyleRefinement {
    let style = style.w(relative(1.)).max_w(move || {
        props.content_width.get().map_or_else(
            || px(680.).into(),
            |width| {
                if width == DefiniteLength::from(px(0.)) {
                    Length::Auto
                } else {
                    width.into()
                }
            },
        )
    });
    match props.content_align.get() {
        MarkdownContentAlign::Start => style.self_start(),
        MarkdownContentAlign::Center => style.self_center(),
    }
}

fn render_custom(node: &CustomNode, props: MarkdownProps, cx: Scope<MarkdownEvent>) -> AnyElement {
    if let Some(context) = use_context::<MarkdownExtensions>() {
        if let Some(rendered) = context.0.with(|prepared| {
            prepared
                .as_ref()
                .and_then(|prepared| prepared.render_custom(cx.__host(), node))
        }) {
            return rendered;
        }
    }
    if let Some(rendered) = render_component(node, props, cx) {
        return rendered;
    }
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
                .on_press(move || {
                    cx.emit(MarkdownEvent::LinkPress(href.clone()));
                    let handler = props.on_link_click.get_untracked();
                    // source/onLinkPress remains the legacy caller-owned navigation path.
                    if handler.is_none() && props.children.get_untracked().is_none() {
                        return;
                    }
                    let href = href.clone();
                    spawn(async move {
                        if let Some(handler) = handler {
                            match handler.call(href.clone()).await {
                                Ok(MarkdownLinkDecision::Prevent) => return,
                                Ok(MarkdownLinkDecision::Continue) => {}
                                Err(error) => {
                                    cx.emit(MarkdownEvent::LinkError(error.into()));
                                    return;
                                }
                            }
                        }
                        // Relative application routes require a caller-supplied navigator.
                        if nsh_core::open_url::check_url(&href).is_ok() {
                            if !open_url(href.to_string()).await {
                                cx.emit(MarkdownEvent::LinkError(
                                    "The host could not open the link".into(),
                                ));
                            }
                        }
                    });
                })
                .child(
                    text("").underline().text_color(theme::accent).children(
                        node.content
                            .iter()
                            .map(|inline| render_inline(inline, props, cx)),
                    ),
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
            let permalink = node.attributes.get("id").and_then(|id| {
                use_context::<MarkdownExtensions>().and_then(|context| {
                    context.0.with(|prepared| {
                        prepared
                            .as_ref()
                            .and_then(|prepared| prepared.heading_link(id))
                            .map(str::to_owned)
                    })
                })
            });
            let copy_heading_label: SharedString = format!("Copy link to {}", node.text).into();
            view()
                .flex_row()
                .items_center()
                .gap(px(8.))
                .role(AccessibilityRole::Header)
                .accessibility_level(level)
                .label(node.text.clone())
                .child(
                    render_inline_block(&node.content, props, cx).classes(TextViewClasses {
                        root: Some(format!("{typography} font-semibold").into()),
                        ..TextViewClasses::default()
                    }),
                )
                .when_some(permalink, |heading, href| {
                    heading.child(
                        button(copy_heading_label.clone())
                            .variant(ButtonVariant::Ghost)
                            .size(ButtonSize::Sm)
                            .is_icon_only(true)
                            .tooltip(copy_heading_label)
                            .child(text("↗"))
                            .on_click(move || {
                                drop(set_clipboard(href.clone()));
                            }),
                    )
                })
                .into_element()
        }
        TABLE_NODE => match node.children.as_slice() {
            [Block::Table(table)] => render_table(table, props, cx).into_element(),
            _ => text(node.text.clone()).into_element(),
        },
        _ => text(node.text.clone()).into_element(),
    }
}

fn render_inline_block(
    content: &[Inline],
    props: MarkdownProps,
    cx: Scope<MarkdownEvent>,
) -> TextViewElement {
    text_view()
        .document(Document::new(vec![Block::paragraph(content.to_vec())]))
        .selectable(true)
        .render_custom(move |node: &CustomNode| render_custom(node, props, cx))
}

fn render_table(table: &Table, props: MarkdownProps, cx: Scope<MarkdownEvent>) -> impl IntoElement {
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
                    .child(
                        render_inline_block(content, props, cx).classes(TextViewClasses {
                            root: Some(if header {
                                format!("{part} font-semibold").into()
                            } else {
                                part.into()
                            }),
                            ..TextViewClasses::default()
                        }),
                    )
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

#[cfg(test)]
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

fn render_inline(inline: &Inline, props: MarkdownProps, cx: Scope<MarkdownEvent>) -> AnyElement {
    match inline {
        Inline::Custom(node) => render_custom(node, props, cx),
        Inline::Strong { content } => text("")
            .font_weight(FontWeight::SEMIBOLD)
            .children(content.iter().map(|i| render_inline(i, props, cx)))
            .into_element(),
        Inline::Emphasis { content } => text("")
            .italic()
            .children(content.iter().map(|i| render_inline(i, props, cx)))
            .into_element(),
        Inline::Strikethrough { content } => text("")
            .line_through()
            .children(content.iter().map(|i| render_inline(i, props, cx)))
            .into_element(),
        _ => render_link_label(inline),
    }
}

#[cfg(test)]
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

#[cfg(test)]
fn read_document_with_components(
    source: &str,
    streaming: bool,
    heading_offset: u8,
    autolink: Option<MarkdownAutolink>,
    display: MarkdownDisplay,
    components: &MarkdownComponents,
    sources: Option<&MarkdownSources>,
) -> Document {
    let document = read_document_raw(source, streaming, autolink, display, components, sources);
    finish_document(document, heading_offset, components)
}

fn read_document_raw(
    source: &str,
    streaming: bool,
    autolink: Option<MarkdownAutolink>,
    display: MarkdownDisplay,
    components: &MarkdownComponents,
    sources: Option<&MarkdownSources>,
) -> Document {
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
    let parser = if let Some(sources) = sources {
        parser.plugin(Citations(sources.0.keys().cloned().collect()))
    } else {
        parser
    };
    parser.markdown(source)
}

fn finish_document(
    mut document: Document,
    heading_offset: u8,
    components: &MarkdownComponents,
) -> Document {
    let mut state = Extensions {
        components,
        numbers: Default::default(),
        next_key: 0,
    };
    state.blocks(&mut document.blocks);
    prepare_blocks(&mut document.blocks, heading_offset);
    for footnote in &mut document.footnotes {
        state.blocks(&mut footnote.children);
        prepare_blocks(&mut footnote.children, heading_offset);
    }
    document
}

fn prepare_blocks(blocks: &mut [Block], heading_offset: u8) {
    for block in blocks {
        match block {
            Block::Paragraph { content } => prepare_inlines(content),
            Block::Heading {
                level,
                content,
                anchor,
            } => {
                prepare_inlines(content);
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
                Block::Paragraph { content } | Block::Heading { content, .. } => {
                    self.inlines(content)
                }
                Block::Blockquote { children, .. } => self.blocks(children),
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
                    Block::Paragraph { content } if content.len() == 1 => {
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

fn source_lines(node: &CustomNode) -> Option<MarkdownSourceLines> {
    Some(MarkdownSourceLines {
        start: node.attributes.get("sourceLineStart")?.parse().ok()?,
        end: node.attributes.get("sourceLineEnd")?.parse().ok()?,
    })
}

fn render_component(
    node: &CustomNode,
    props: MarkdownProps,
    cx: Scope<MarkdownEvent>,
) -> Option<AnyElement> {
    let components = props.components.get().unwrap_or_default();
    let key = format!(
        "{}:{}",
        node.name,
        node.attributes
            .get("key")
            .map(String::as_str)
            .unwrap_or_default()
    );
    let host = cx.__host();
    let text: SharedString = node.text.clone().into();
    match node.name.as_str() {
        "astryx-citation-fragment" => Some(
            nsh_core::element::text("")
                .children(
                    node.content
                        .iter()
                        .map(|inline| render_inline(inline, props, cx)),
                )
                .into_element(),
        ),
        "astryx-code" => components.code.map(|render| {
            render.render(
                host,
                key,
                MarkdownCodeProps {
                    code: text,
                    source_lines: source_lines(node),
                    language: node.attributes.get("language").cloned().map(Into::into),
                },
            )
        }),
        "astryx-inline-code" => components
            .inline_code
            .map(|render| render.render(host, key, MarkdownInlineCodeProps { children: text })),
        "astryx-math" => components.math.map(|render| {
            render.render(
                host,
                key,
                MarkdownMathProps {
                    source_lines: source_lines(node),
                    value: text,
                    display: if node.attributes.get("display").is_some_and(|v| v == "block") {
                        MarkdownDisplay::Block
                    } else {
                        MarkdownDisplay::Inline
                    },
                },
            )
        }),
        "astryx-image" => components.image.map(|render| {
            render.render(
                host,
                key,
                MarkdownImageProps {
                    source_lines: source_lines(node),
                    src: node
                        .attributes
                        .get("src")
                        .cloned()
                        .unwrap_or_default()
                        .into(),
                    alt: text,
                },
            )
        }),
        "astryx-rule" => components.hr.map(|render| {
            render.render(
                host,
                key,
                MarkdownRuleProps {
                    source_lines: source_lines(node),
                },
            )
        }),
        "astryx-citation" => {
            let source = props.sources.get()?.0.get(&node.text)?.clone();
            let number = node
                .attributes
                .get("number")
                .and_then(|n| n.parse().ok())
                .unwrap_or(1);
            let variant = props.citation_style.get();
            if let Some(render) = components.citation {
                return Some(render.render(
                    host,
                    key,
                    MarkdownCitationProps {
                        source,
                        number,
                        variant,
                    },
                ));
            }
            let title = source
                .title
                .clone()
                .or_else(|| source.url.clone())
                .unwrap_or_else(|| number.to_string().into());
            let label = if variant == MarkdownCitationStyle::Number {
                number.to_string().into()
            } else {
                title.clone()
            };
            let url = source
                .url
                .filter(|url| destination(url, &["http", "https", "mailto", "tel"]).is_some());
            let (image_icon, native_icon) = match source.icon {
                Some(crate::NodeContent::Text(url)) => (Some(url), None),
                Some(icon) => (None, Some(icon)),
                None => (source.src, None),
            };
            let image_icon =
                image_icon.filter(|url| destination(url, &["http", "https"]).is_some());
            let chip = view()
                .flex_row()
                .items_center()
                .gap(px(4.))
                .px(px(4.))
                .rounded(px(4.))
                .border_1()
                .border_color(theme::border)
                .bg(theme::surface)
                .label(title)
                .when(variant == MarkdownCitationStyle::Label, |chip| {
                    chip.when_some(image_icon, |chip, src| {
                        chip.child(
                            nsh_core::element::image(src)
                                .w(px(16.))
                                .h(px(16.))
                                .object_fit(ResizeMode::Contain),
                        )
                    })
                })
                .when(variant == MarkdownCitationStyle::Label, |chip| {
                    chip.when_some(native_icon, |chip, icon| {
                        chip.child(icon.render(host, format!("{key}:icon")))
                    })
                })
                .child(nsh_core::element::text(label).text_size(px(12.)))
                .when_some(url, |chip, url| {
                    chip.role(AccessibilityRole::Link)
                        .cursor(Cursor::Pointer)
                        .on_press(move || {
                            let url = url.clone();
                            spawn(async move {
                                if nsh_core::open_url::check_url(&url).is_ok() {
                                    let _ = open_url(url.to_string()).await;
                                }
                            });
                        })
                });
            Some(chip.into_element())
        }
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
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
            if let Block::Paragraph { content } = block {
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
        let [Block::Paragraph { content }] = doc.blocks.as_slice() else {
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
