mod fade;
mod outline;
mod preparation;
pub(super) use outline::assign_root_heading_ids;
pub use outline::{
    OutlineFunctions, OutlineItem, ParseOutlineFromMarkdownOptions, parse_outline_from_markdown,
};
mod streaming;

use super::markdown_plugins::{
    MarkdownCodeLanguages, MarkdownInlinePlugins, MarkdownPlugins, PreparedMarkdown,
};
use super::markdown_renderers::*;
use crate::{ButtonSize, ButtonVariant, SyncCallbackProp, button, theme};
use nsh_base::text_view::{
    Block, CodeBlock, ColumnAlign, CustomNode, Document, Inline, Table, TextViewClasses,
    TextViewElement, TextViewPart, TextViewParts, text_view,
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
    /// Grammar rules and custom tokenizers use the shared CodeBlock language bridge.
    #[prop(default)]
    pub code_languages: Prop<MarkdownCodeLanguages>,
    /// Enable GFM bare URLs and email addresses. Explicit links work by default.
    pub autolink: Prop<Option<MarkdownAutolink>>,
    /// Reveal arriving text progressively and parse unfinished Markdown. Reduced motion shows it immediately.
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
    let source = computed(move || props.children.get().unwrap_or_else(|| props.source.get()));
    let displayed = streaming::displayed_text(source, props.is_streaming);
    let prepared = signal(None::<PreparedMarkdown>);
    let generation = signal(0_u64);
    let clock = fade::FadeClock::new();
    let history = std::rc::Rc::new(std::cell::RefCell::new(fade::FadeHistory::default()));
    provide_context(MarkdownExtensions(prepared));
    let document =
        computed(move || prepared.with(|value| value.as_ref().map(|value| value.document.clone())));
    effect(move || {
        let next = generation.get_untracked().wrapping_add(1);
        generation.set(next);
        let source = displayed.get();
        let animate = props.is_streaming.get() && !reduce_motion();
        let offset = props.heading_level_start.get().0 - 1;
        let components = props.components.get().unwrap_or_default();
        let history = history.clone();
        preparation::prepare_document(props, source.clone(), move |mut result, error| {
            if generation.get_untracked() == next {
                history
                    .borrow_mut()
                    .prepare(source, clock, animate, |cursor| {
                        preparation::finish_document(
                            &mut result.document,
                            offset,
                            &components,
                            cursor,
                        );
                    });
                prepared.set(Some(result));
                if let Some(error) = error {
                    cx.emit(MarkdownEvent::PluginError(error));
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
    if let Some(span) = fade::render(node) {
        return span;
    }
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
                .when_some(node.attributes.get("id"), |heading, id| {
                    super::outline::heading_target(heading, id.clone().into())
                })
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

fn render_inline(inline: &Inline, props: MarkdownProps, cx: Scope<MarkdownEvent>) -> AnyElement {
    match inline {
        Inline::Custom(node) => return render_custom(node, props, cx),
        Inline::Strong { content } => text("")
            .font_weight(FontWeight::SEMIBOLD)
            .children(content.iter().map(|i| render_inline(i, props, cx))),
        Inline::Emphasis { content } => text("")
            .italic()
            .children(content.iter().map(|i| render_inline(i, props, cx))),
        Inline::Strikethrough { content } => text("")
            .line_through()
            .children(content.iter().map(|i| render_inline(i, props, cx))),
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
