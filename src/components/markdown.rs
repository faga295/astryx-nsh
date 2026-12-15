mod fade;
mod outline;
mod preparation;
pub(super) use outline::assign_root_heading_ids;
pub use outline::{
    OutlineFunctions, OutlineItem, ParseOutlineFromMarkdownOptions, parse_outline_from_markdown,
};
mod streaming;

use super::code_block::CodeBlockCopyLabelOverride;
use super::content_renderer::ContentRenderer;
use super::field::{effective_rtl, inline_row, muted_surface};
use super::interaction::{self, FocusRingTone};
use super::markdown_plugins::{
    MarkdownCodeLanguages, MarkdownInlinePlugins, MarkdownPlugins, PreparedMarkdown,
};
use super::markdown_renderers::*;
use crate::{
    ButtonSize, ButtonVariant, CitationSource, CitationVariant, CodeLanguageInput, HeadingLevel,
    IconColor, IconSize, NodeContent, SyncCallbackProp, button, citation, code_block, icon, theme,
};
use nsh_base::text_view::{
    Block, CodeBlock, ColumnAlign, CustomNode, Document, Inline, ListItem as TextViewListItem,
    Table, TextViewClasses, TextViewElement, TextViewPart, TextViewParts, text_view,
};
use nsh_core::{
    AccessibilityState, Checked, LineHeight, WebElement,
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
const LIST_NODE: &str = "astryx-list";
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
    pub children: Prop<SharedString>,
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
    /// Reports the destination before navigation.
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

#[derive(Clone)]
struct MarkdownAnchorTargets(std::rc::Rc<std::cell::RefCell<std::collections::HashMap<String, ElementRef>>>);

/// Selectable Markdown prose and code with optional application renderers.
#[component]
pub fn Markdown(props: MarkdownProps, cx: Scope<MarkdownEvent>) -> impl IntoElement {
    let displayed = streaming::displayed_text(props.children, props.is_streaming);
    let prepared = signal(None::<PreparedMarkdown>);
    let generation = signal(0_u64);
    let clock = fade::FadeClock::new();
    let history = std::rc::Rc::new(std::cell::RefCell::new(fade::FadeHistory::default()));
    provide_context(MarkdownExtensions(prepared));
    provide_context(MarkdownAnchorTargets(std::rc::Rc::new(
        std::cell::RefCell::new(std::collections::HashMap::new()),
    )));
    provide_context(CodeBlockCopyLabelOverride(props.copy_label));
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
            })
            .part(TextViewPart::Code, |style| {
                style
                    .bg(muted_surface)
                    .px(px(4.))
                    .rounded(theme::radius_inner)
                    .font_family("monospace")
            }),
    );
    let block_view = move || {
        text_view()
            .document(document)
            .selectable(true)
            .render_code_block(move |code: &CodeBlock| {
                let langs = props.code_languages.get();
                render_fenced_code_block(code, (!langs.0.is_empty()).then_some(&langs))
            })
            .render_custom(move |node: &CustomNode| {
                let rendered = render_custom(node, props, cx);
                let top_level_list = node.name == LIST_NODE
                    && node
                        .attributes
                        .get("depth")
                        .and_then(|d| d.parse::<usize>().ok())
                        .unwrap_or(0)
                        == 0;
                if node.name == HEADING_NODE || top_level_list {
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
                let inlines = match block {
                    Block::Paragraph { content, .. } => Some(content),
                    Block::Custom(node) if node.name == "astryx-paragraph" => Some(node.content),
                    _ => None,
                };
                if let Some(inlines) = inlines {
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

pub(crate) fn render_fenced_code_block(
    code: &CodeBlock,
    code_languages: Option<&MarkdownCodeLanguages>,
) -> AnyElement {
    let raw_lang = code.language.as_deref().unwrap_or("plaintext");
    if let Some((is_diff, custom)) =
        super::markdown_plugins::resolve_custom_code_language(code_languages, raw_lang)
    {
        return code_block(code.code.clone())
            .language(CodeLanguageInput::from(custom))
            .is_diff(is_diff)
            .is_collapsible(true)
            .is_wrapped(true)
            .width(Some(SharedString::new_static("100%")))
            .into_element();
    }
    let first_word = raw_lang.split_whitespace().next().unwrap_or("plaintext");
    let (is_diff, lang_word) = if first_word.eq_ignore_ascii_case("diff") {
        (true, "plaintext")
    } else if let Some(rest) = first_word
        .strip_prefix("diff-")
        .or_else(|| first_word.strip_prefix("DIFF-"))
    {
        (true, if rest.is_empty() { "plaintext" } else { rest })
    } else {
        (
            false,
            if first_word.is_empty() {
                "plaintext"
            } else {
                first_word
            },
        )
    };
    code_block(code.code.clone())
        .language(CodeLanguageInput::from(lang_word))
        .is_diff(is_diff)
        .is_collapsible(true)
        .is_wrapped(true)
        .width(Some(SharedString::new_static("100%")))
        .into_element()
}

#[derive(Clone, Debug, PartialEq, Props)]
struct HeadingTextScopeProps {
    level: Prop<u32>,
    children: Prop<Children>,
}

#[component]
fn HeadingTextScope(props: HeadingTextScopeProps) -> impl IntoElement {
    let style_fn = move |style: StyleRefinement| {
        let (size, lh_mult, weight) = HeadingLevel::from(props.level.get()).typography();
        style
            .text_size(px(size))
            .line_height(LineHeight::Multiple(lh_mult))
            .font_weight(weight)
            .text_color(theme::foreground)
    };
    provide_context(
        TextViewParts::new()
            .part(TextViewPart::Root, style_fn)
            .part(TextViewPart::Paragraph, style_fn)
            .part(TextViewPart::Code, |style| {
                style
                    .bg(muted_surface)
                    .px(px(4.))
                    .rounded(theme::radius_inner)
                    .font_family("monospace")
            }),
    );
    view().min_w(px(0.)).child(props.children)
}

#[derive(Clone, Debug, PartialEq, Props)]
struct NestedListBlockScopeProps {
    children: Prop<Children>,
}

#[component]
fn NestedListBlockScope(props: NestedListBlockScopeProps) -> impl IntoElement {
    provide_context(
        TextViewParts::new()
            .part(TextViewPart::Root, |style| {
                style
                    .gap(px(4.))
                    .text_size(px(14.))
                    .line_height(LineHeight::Points(px(20.)))
                    .text_color(theme::foreground)
            })
            .part(TextViewPart::Paragraph, |style| {
                style
                    .w_full()
                    .text_size(px(14.))
                    .line_height(LineHeight::Points(px(20.)))
            })
            .part(TextViewPart::Rule, |style| {
                style.border_color(theme::border)
            })
            .part(TextViewPart::Code, |style| {
                style
                    .bg(muted_surface)
                    .px(px(4.))
                    .rounded(theme::radius_inner)
                    .font_family("monospace")
            }),
    );
    view().min_w(px(0.)).flex_1().child(props.children)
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
            if let Some(render) = props.components.get().and_then(|c| c.link) {
                let children = match &render {
                    ContentRenderer::Native(_) => NodeContent::element(
                        text("").children(
                            node.content
                                .iter()
                                .map(|inline| render_inline(inline, props, cx)),
                        ),
                    ),
                    ContentRenderer::Script(_) => NodeContent::Text(node.text.clone().into()),
                };
                let link_key = node
                    .attributes
                    .get("key")
                    .map(String::as_str)
                    .unwrap_or_default();
                return render.render(
                    cx.__host(),
                    format!("astryx-link:{link_key}"),
                    MarkdownLinkProps { href, children },
                );
            }
            let anchors = use_context::<MarkdownAnchorTargets>();
            // A view with `.__link_href(...)` emits a real `<a>` tag on Web
            // while still routing presses through `on_link_click` on every host.
            view()
                .role(AccessibilityRole::Link)
                .focusable(true)
                .__link_href(Some(href.clone()))
                .label(node.text.clone())
                .copy_text(node.text.clone())
                .align_text_bottom()
                .cursor(Cursor::Pointer)
                .focus_visible(|style| interaction::focus_ring_style(style, FocusRingTone::Accent))
                .on_press(move || {
                    cx.emit(MarkdownEvent::LinkPress(href.clone()));
                    let handler = props.on_link_click.get_untracked();
                    let href = href.clone();
                    let anchors = anchors.clone();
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
                        if let Some(fragment) = href.strip_prefix('#') {
                            if let Some(target) = anchors
                                .as_ref()
                                .and_then(|map| map.0.borrow().get(fragment).copied())
                            {
                                target.reveal(
                                    nsh_core::RevealOptions::default().animated(!reduce_motion()),
                                );
                            }
                            return;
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
            let heading_ref = element_ref();
            if let (Some(id), Some(anchors)) = (
                node.attributes.get("id"),
                use_context::<MarkdownAnchorTargets>(),
            ) {
                anchors.0.borrow_mut().insert(id.clone(), heading_ref);
            }
            view()
                .element_ref(&heading_ref)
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
                    heading_text_scope()
                        .level(level)
                        .child(render_inline_block(&node.content, props, cx)),
                )
                .when_some(permalink, |heading, href| {
                    heading.child(
                        button(copy_heading_label.clone())
                            .variant(ButtonVariant::Ghost)
                            .size(ButtonSize::Sm)
                            .is_icon_only(true)
                            .icon(crate::NodeContent::new(|| {
                                crate::icon("externalLink").size(crate::IconSize::Sm)
                            }))
                            .tooltip(copy_heading_label)
                            .on_click(move || {
                                drop(set_clipboard_text(href.clone()));
                            }),
                    )
                })
                .into_element()
        }
        LIST_NODE => {
            let depth = node
                .attributes
                .get("depth")
                .and_then(|d| d.parse::<usize>().ok())
                .unwrap_or(0);
            match node.children.as_slice() {
                [Block::List {
                    ordered,
                    start,
                    items,
                    ..
                }] => render_list(*ordered, *start, items, depth, props, cx).into_element(),
                _ => text(node.text.clone()).into_element(),
            }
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
        .render_code_block(move |code: &CodeBlock| {
            let langs = props.code_languages.get();
            render_fenced_code_block(code, (!langs.0.is_empty()).then_some(&langs))
        })
        .render_custom(move |node: &CustomNode| render_custom(node, props, cx))
}

fn ordered_marker(number: u32, depth: usize) -> String {
    match depth % 3 {
        1 => {
            // lower-alpha: a., b., ..., z., aa., ...
            let mut n = number;
            let mut letters = Vec::new();
            while n > 0 {
                let rem = ((n - 1) % 26) as u8;
                letters.push((b'a' + rem) as char);
                n = (n - 1) / 26;
            }
            letters.reverse();
            let s: String = letters.into_iter().collect();
            format!("{s}.")
        }
        2 => {
            // lower-roman
            let mut n = number;
            let mut out = String::new();
            for (val, sym) in [
                (1000, "m"),
                (900, "cm"),
                (500, "d"),
                (400, "cd"),
                (100, "c"),
                (90, "xc"),
                (50, "l"),
                (40, "xl"),
                (10, "x"),
                (9, "ix"),
                (5, "v"),
                (4, "iv"),
                (1, "i"),
            ] {
                while n >= val {
                    out.push_str(sym);
                    n -= val;
                }
            }
            if out.is_empty() {
                format!("{number}.")
            } else {
                format!("{out}.")
            }
        }
        _ => format!("{number}."),
    }
}

fn render_list(
    ordered: bool,
    start: u32,
    items: &[TextViewListItem],
    depth: usize,
    props: MarkdownProps,
    cx: Scope<MarkdownEvent>,
) -> impl IntoElement {
    let list_web_el = if ordered {
        WebElement::Ol
    } else {
        WebElement::Ul
    };
    view()
        .role(AccessibilityRole::List)
        .web_element(list_web_el)
        .w_full()
        .children(items.iter().enumerate().map(|(index, item)| {
            let item_blocks = item.children.clone();
            let body = nested_list_block_scope().child(
                text_view()
                    .document(Document::new(item_blocks))
                    .selectable(true)
                    .render_code_block(move |code: &CodeBlock| {
            let langs = props.code_languages.get();
            render_fenced_code_block(code, (!langs.0.is_empty()).then_some(&langs))
        })
                    .render_custom(move |node: &CustomNode| render_custom(node, props, cx)),
            );
            let marker: AnyElement = if let Some(checked) = item.checked {
                let item_label = Document::new(item.children.clone()).plain_text();
                view()
                    .role(AccessibilityRole::Checkbox)
                    .label(item_label)
                    .accessibility_state(AccessibilityState {
                        checked: Some(if checked {
                            Checked::True
                        } else {
                            Checked::False
                        }),
                        disabled: true,
                        ..Default::default()
                    })
                    .mt(px(2.))
                    .size(px(16.))
                    .flex_shrink_0()
                    .rounded(px(4.))
                    .border_1()
                    .items_center()
                    .justify_center()
                    .style_with(move |s| {
                        if checked {
                            s.bg(theme::accent())
                                .border_color(theme::accent())
                                .text_color(theme::on_accent())
                        } else {
                            s.bg(theme::surface())
                                .border_color(super::field::control_border())
                        }
                    })
                    .when(checked, |box_view| {
                        box_view.child(
                            icon("check")
                                .size(IconSize::Xsm)
                                .color(IconColor::Inherit),
                        )
                    })
                    .into_element()
            } else if ordered {
                text(ordered_marker(start.saturating_add(index as u32), depth))
                    .min_w(px(18.))
                    .flex_shrink_0()
                    .text_size(px(14.))
                    .line_height(LineHeight::Points(px(20.)))
                    .text_color(theme::foreground)
                    .into_element()
            } else {
                // Upstream unordered bullet: 6x6px primary-color circular dot (disc / circle / square by depth % 3)
                let dot = match depth % 3 {
                    1 => view()
                        .size(px(6.))
                        .rounded_full()
                        .border_1()
                        .border_color(theme::foreground),
                    2 => view().size(px(6.)).bg(theme::foreground),
                    _ => view().size(px(6.)).rounded_full().bg(theme::foreground),
                };
                view()
                    .w(px(16.))
                    .h(px(20.))
                    .flex_shrink_0()
                    .items_center()
                    .justify_center()
                    .accessibility_elements_hidden(true)
                    .child(dot)
                    .into_element()
            };
            view()
                .web_element(WebElement::Li)
                .style_with(|s| inline_row(s, effective_rtl()))
                .items_start()
                .min_h(px(28.))
                .py(px(4.))
                .gap(px(8.))
                .child(marker)
                .child(body)
        }))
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
                    .child(nested_list_block_scope().child(
                        render_inline_block(content, props, cx).classes(TextViewClasses {
                            root: Some(if header {
                                format!("{part} font-semibold").into()
                            } else {
                                part.into()
                            }),
                            ..TextViewClasses::default()
                        }),
                    ))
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
            .text_color(theme::secondary_foreground)
            .children(content.iter().map(|i| render_inline(i, props, cx))),
        Inline::Code { code } => text(code.clone())
            .font_family("monospace")
            .bg(muted_surface)
            .px(px(4.))
            .rounded(theme::radius_inner),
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
        "astryx-custom-heading" => components.heading.map(|render| {
            let level = node
                .attributes
                .get("level")
                .and_then(|l| l.parse::<u32>().ok())
                .unwrap_or(1);
            let children = match &render {
                ContentRenderer::Native(_) => {
                    NodeContent::element(render_inline_block(&node.content, props, cx))
                }
                ContentRenderer::Script(_) => NodeContent::Text(text.clone()),
            };
            render.render(
                host,
                key,
                MarkdownHeadingProps {
                    level: MarkdownHeadingLevel::from(level),
                    children,
                    id: node.attributes.get("id").cloned().map(Into::into),
                    source_lines: source_lines(node),
                },
            )
        }),
        "astryx-paragraph" => components.paragraph.map(|render| {
            let children = match &render {
                ContentRenderer::Native(_) => {
                    NodeContent::element(render_inline_block(&node.content, props, cx))
                }
                ContentRenderer::Script(_) => NodeContent::Text(text.clone()),
            };
            render.render(
                host,
                key,
                MarkdownParagraphProps {
                    children,
                    source_lines: source_lines(node),
                },
            )
        }),
        "astryx-blockquote" => components.blockquote.map(|render| {
            let children = match &render {
                ContentRenderer::Native(_) => NodeContent::element(
                    text_view()
                        .document(Document::new(node.children.clone()))
                        .selectable(true)
                        .render_code_block(move |code: &CodeBlock| {
                            let langs = props.code_languages.get();
                            render_fenced_code_block(code, (!langs.0.is_empty()).then_some(&langs))
                        })
                        .render_custom(move |child: &CustomNode| render_custom(child, props, cx)),
                ),
                ContentRenderer::Script(_) => NodeContent::Text(text.clone()),
            };
            render.render(
                host,
                key,
                MarkdownBlockquoteProps {
                    children,
                    source_lines: source_lines(node),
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
            let citation_variant = match variant {
                MarkdownCitationStyle::Label => CitationVariant::Label,
                MarkdownCitationStyle::Number => CitationVariant::Number,
            };
            let title = source
                .title
                .clone()
                .or_else(|| source.url.clone())
                .unwrap_or_else(|| number.to_string().into());
            let citation_source = CitationSource {
                title: Some(title),
                url: source.url,
                src: source.src,
                icon: source
                    .icon
                    .map(|icon| icon.with_host_scope(host, key.clone())),
            };
            Some(
                citation()
                    .source(citation_source)
                    .number(number)
                    .variant(citation_variant)
                    .into_element(),
            )
        }
        _ => None,
    }
}
