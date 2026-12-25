//! Read-only source display with file coordinates, syntax colors and copy feedback.
mod grammars;
pub mod languages;
pub(crate) mod palette;
pub mod tokenizer;
use super::{
    field::effective_rtl,
    interaction::{self, FocusRingTone},
    node_content::NodeContent,
    scrollable_area::overflow_viewport,
};
use crate::{ButtonSize, ButtonVariant, IconColor, IconSize, ScrollableAreaAxis, button, icon, theme};
use nsh_core::{
    AccessibilityState,
    element::{
        ClipboardWrite, JsHost, JsIn, JsOwned, LayoutCurve, LayoutTransition, PropError, TsTypes,
        reduce_motion,
    },
    prelude::*,
};
pub use palette::SyntaxThemeDefinition;
use palette::color;
use std::{rc::Rc, time::Duration};
use tokenizer::*;

#[derive(Debug, Clone, Copy, PartialEq, Default, PropEnum)]
pub enum CodeBlockSize {
    Sm,
    #[default]
    Md,
}
#[derive(Debug, Clone, Copy, PartialEq, Default, PropEnum)]
pub enum CodeBlockContainer {
    #[default]
    Card,
    Section,
}
#[derive(Debug, Clone, Copy, PartialEq, Default, PropEnum)]
pub enum HighlightMode {
    #[default]
    Auto,
    Ranges,
    Spans,
}

/// NSH points, fractions, rems and viewport-relative units.
#[derive(Clone, Debug, PartialEq)]
pub enum CodeBlockLength {
    Points(f32),
    Css(SharedString),
}
impl JsValue for CodeBlockLength {
    fn ts_type(_: &mut TsTypes) -> String {
        "number | string".into()
    }
    fn from_js(value: JsIn<'_>) -> Result<Self, PropError> {
        if let Some(n) = value.as_number() {
            Ok(Self::Points(n as f32))
        } else {
            SharedString::from_js(value).map(Self::Css)
        }
    }
    fn to_js<'a>(&self, host: &'a dyn JsHost) -> Result<JsOwned<'a>, PropError> {
        match self {
            Self::Points(n) => n.to_js(host),
            Self::Css(s) => s.to_js(host),
        }
    }
}
impl CodeBlockLength {
    pub(super) fn length(&self) -> Option<DefiniteLength> {
        let s = match self {
            Self::Points(n) => return Some(px(*n).into()),
            Self::Css(s) => s,
        };
        let s = s.trim();
        if s == "0" {
            return Some(px(0.).into());
        }
        for unit in ["rem", "px", "%", "vw", "vh", "vmin", "vmax"] {
            if let Some(n) = s
                .strip_suffix(unit)
                .and_then(|s| s.parse::<f32>().ok())
                .filter(|n| n.is_finite())
            {
                return Some(match unit {
                    "rem" => rems(n).into(),
                    "%" => relative(n / 100.).into(),
                    "vw" => (window().width * n / 100.).into(),
                    "vh" => (window().height * n / 100.).into(),
                    "vmin" => (window().width.min(window().height) * n / 100.).into(),
                    "vmax" => (window().width.max(window().height) * n / 100.).into(),
                    _ => px(n).into(),
                });
            }
        }
        None
    }
}

#[derive(Clone, Copy, PartialEq)]
enum CodeBlockWidthMode {
    FitContent,
    Auto,
    Explicit(DefiniteLength),
}

#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct CodeBlockProps {
    /// Source to display and copy verbatim, including its final newline.
    pub code: Prop<SharedString>,
    /// Built-in identifier or a language from createCodeLanguage. Defaults to plaintext.
    #[prop(default)]
    pub language: Prop<CodeLanguageInput>,
    /// Optional file name or description in the header.
    pub title: Prop<Option<SharedString>>,
    /// Show the language alongside the title. Defaults to true.
    #[prop(default = true)]
    pub has_language_label: Prop<bool>,
    /// Show a gutter with source line numbers.
    #[prop(default)]
    pub has_line_numbers: Prop<bool>,
    /// File coordinate of the first row. Fractions round down and values below one clamp to one.
    #[prop(default = 1.)]
    pub start_line_number: Prop<f64>,
    /// File line numbers to highlight, including when the gutter is hidden.
    #[prop(default)]
    pub highlight_lines: Prop<Vec<f64>>,
    /// Separate unified diff markers and color added, removed and header rows.
    #[prop(default)]
    pub is_diff: Prop<bool>,
    /// Show the exact-source copy button. Defaults to true.
    #[prop(default = true)]
    pub has_copy_button: Prop<bool>,
    /// Caller-owned controls immediately before Copy.
    pub end_content: Prop<Option<NodeContent>>,
    /// Wrap long lines inside the viewport.
    #[prop(default)]
    pub is_wrapped: Prop<bool>,
    /// Maximum height of the scrolling code area.
    pub max_height: Prop<Option<CodeBlockLength>>,
    /// Allow the header to toggle the body at the line threshold.
    #[prop(default)]
    pub is_collapsible: Prop<bool>,
    /// Minimum displayed line count for disclosure. Defaults to ten.
    #[prop(default = 10.)]
    pub collapsible_threshold: Prop<f64>,
    /// Use medium code text by default or small supporting text.
    #[prop(default)]
    pub size: Prop<CodeBlockSize>,
    /// Defaults to fit-content.
    pub width: Prop<Option<SharedString>>,
    /// A bordered card by default or a transparent embedded section.
    #[prop(default)]
    pub container: Prop<CodeBlockContainer>,
    /// Deprecated flat tokenizer; takes precedence over the language.
    pub tokenizer: Prop<Option<CodeLanguageTokenize>>,
    /// NSH paints all three modes with styled native text runs.
    #[prop(default)]
    pub highlight_mode: Prop<HighlightMode>,
    /// Optional per-block syntax palette, including diff tints and marker colors.
    pub syntax_theme: Prop<Option<SyntaxThemeDefinition>>,
}
#[derive(Clone, Debug, PartialEq, Event)]
pub enum CodeBlockEvent {
    /// The clipboard accepted the exact source.
    Copy,
    /// The host refused the clipboard write.
    #[args(event)]
    CopyError(SharedString),
}

#[derive(Debug, Clone, Copy, PartialEq)]
enum RowKind {
    Plain,
    Added,
    Removed,
    Header,
    Context,
}
#[derive(Debug, Clone, PartialEq)]
struct Row {
    kind: RowKind,
    marker: &'static str,
    text: String,
}
fn rows(source: &str, diff: bool) -> Vec<Row> {
    let mut lines: Vec<_> = source.split('\n').collect();
    if lines.len() > 1 && lines.last() == Some(&"") {
        lines.pop();
    }
    let mut file_headers_until = 0;
    lines
        .iter()
        .enumerate()
        .map(|(i, &line)| {
            let (kind, marker) = if !diff {
                (RowKind::Plain, "")
            } else {
                if line.starts_with("--- ")
                    && lines.get(i + 1).is_some_and(|l| l.starts_with("+++ "))
                    && lines.get(i + 2).is_some_and(|l| l.starts_with("@@"))
                {
                    file_headers_until = i + 2;
                }
                if i < file_headers_until || line.starts_with("@@") {
                    (RowKind::Header, "")
                } else if line.starts_with('+') {
                    (RowKind::Added, "+")
                } else if line.starts_with('-') {
                    (RowKind::Removed, "-")
                } else if line.starts_with(' ') {
                    (RowKind::Context, " ")
                } else {
                    (RowKind::Context, "")
                }
            };
            Row {
                kind,
                marker,
                text: line[marker.len()..].to_owned(),
            }
        })
        .collect()
}
fn label(props: &CodeBlockProps) -> Option<String> {
    if !props.has_language_label.get() {
        return None;
    }
    let lang = props.language.get();
    let word = lang.label().as_ref();
    match (word, props.is_diff.get()) {
        ("plaintext", false) => None,
        ("plaintext", true) => Some("diff".into()),
        (_, true) => Some(format!("{word} diff")),
        (_, false) => Some(word.into()),
    }
}
fn header(props: &CodeBlockProps) -> Option<SharedString> {
    let title = props.title.get();
    match (title, label(props)) {
        (Some(title), Some(lang)) if !title.is_empty() => Some(format!("{title} — {lang}").into()),
        (_, Some(lang)) => Some(lang.into()),
        (title, None) => title,
    }
}

/// Optional ambient override used by `Markdown` to forward its `copyLabel` prop
/// into delegated `CodeBlock` instances without adding a non-upstream prop to `CodeBlockProps`.
#[derive(Clone, Copy)]
pub(crate) struct CodeBlockCopyLabelOverride(pub Prop<Option<SharedString>>);

/// Scopes `InheritSurfaceForeground` to the copy button alone so the Ghost button
/// and its icon inherit the active syntax theme's comment token color without
/// leaking surface-foreground inheritance to sibling `endContent` controls.
#[derive(Clone, Debug, PartialEq, Props)]
struct CopyButtonScopeProps {
    syntax_theme: Prop<Option<SyntaxThemeDefinition>>,
    children: Prop<Children>,
}

fn resolve_media_color(
    c: AdaptiveColor,
    side: Option<super::media_theme::ResolvedMediaSide>,
) -> AdaptiveColor {
    match side {
        Some(super::media_theme::ResolvedMediaSide::Dark) => AdaptiveColor::new(c.dark, c.dark),
        Some(super::media_theme::ResolvedMediaSide::Light) => AdaptiveColor::new(c.light, c.light),
        None => c,
    }
}

#[component]
fn CopyButtonScope(props: CopyButtonScopeProps) -> impl IntoElement {
    theme::enable_surface_foreground_inheritance();
    view()
        .text_color(move || {
            resolve_media_color(
                color(effective_syntax_theme(props.syntax_theme).as_ref(), "comment"),
                super::media_theme::current_media_side(),
            )
        })
        .child(props.children)
}

/// Read-only source with syntax colors, a file gutter and an optional disclosure header.
#[component]
pub fn CodeBlock(props: CodeBlockProps, cx: Scope<CodeBlockEvent>) -> impl IntoElement {
    let lines = computed(move || Rc::new(rows(&props.code.get(), props.is_diff.get())));
    let title = computed(move || header(&props));
    let collapsible = computed(move || {
        title.get().is_some()
            && props.is_collapsible.get()
            && lines.get().len() as f64 >= props.collapsible_threshold.get()
    });
    let collapsed = signal(false);
    effect(move || {
        if !collapsible.get() {
            collapsed.set(false);
        }
    });
    let painted = signal(Rc::new(Vec::<TokenLine>::new()));
    effect(move || {
        let source = if props.is_diff.get() {
            lines
                .get()
                .iter()
                .map(|row| {
                    if row.kind == RowKind::Header {
                        ""
                    } else {
                        &row.text
                    }
                })
                .collect::<Vec<_>>()
                .join("\n")
                .into()
        } else {
            props.code.get()
        };
        let language = props.language.get();
        let custom = props.tokenizer.get();
        if custom.is_none()
            && matches!(language, CodeLanguageInput::Identifier(_))
            && source.encode_utf16().count() < SYNC_TOKENIZE_THRESHOLD
        {
            painted.set(Rc::new(tokenize(&source, &language).unwrap_or_default()));
            return;
        }
        painted.set(Rc::default());
        let task = spawn(async move {
            let result = if let Some(tokenizer) = custom {
                tokenizer
                    .call((source.clone(), language.label().clone()))
                    .await
                    .map(|tokens| flat_tokens_to_lines(tokens, &source))
            } else {
                tokenize_async(&source, &language, || false).await
            };
            match result {
                Ok(tokens) => painted.set(Rc::new(tokens)),
                Err(err) => eprintln!("CodeBlock tokenizer: {err}"),
            }
        });
        cleanup(move || task.cancel());
    });
    let outer_media = use_context::<super::media_theme::MediaThemeScope>();
    let media_side = computed(move || {
        if props.container.get() == CodeBlockContainer::Card
            && let Some(st) = effective_syntax_theme(props.syntax_theme)
            && st.tokens.contains_key("background")
        {
            let bg = color(Some(&st), "background");
            let light: nsh_core::color::Rgba = bg.light.into();
            let dark: nsh_core::color::Rgba = bg.dark.into();
            if light == dark {
                let lum = 0.2126 * light.r + 0.7152 * light.g + 0.0722 * light.b;
                return Some(if lum < 0.5 {
                    super::media_theme::ResolvedMediaSide::Dark
                } else {
                    super::media_theme::ResolvedMediaSide::Light
                });
            }
        }
        outer_media.and_then(|scope| scope.0.get())
    });
    provide_context(super::media_theme::MediaThemeScope(media_side));
    let details = element_ref();
    let prev_collapsed = stored(collapsed.get_untracked());
    let settled_hidden = signal(collapsed.get_untracked());
    effect(move || {
        let now = collapsed.get();
        if prev_collapsed.replace(now) != now && !reduce_motion() {
            details.animate_layout(LayoutTransition::new(
                LayoutCurve::EaseInEaseOut,
                theme::DURATION_MEDIUM,
            ));
        }
        if !now {
            settled_hidden.set(false);
        } else if reduce_motion() {
            settled_hidden.set(true);
        } else {
            let task = nsh_core::element::set_timeout(
                Duration::from_millis(theme::DURATION_MEDIUM as u64),
                move || {
                    if collapsed.get_untracked() {
                        settled_hidden.set(true);
                    }
                },
            );
            cleanup(move || task.cancel());
        }
    });
    let comment_color = move || {
        resolve_media_color(
            color(effective_syntax_theme(props.syntax_theme).as_ref(), "comment"),
            media_side.get(),
        )
    };
    let header_controls = move || controls(&props, cx, false);
    let corner_controls = move || controls(&props, cx, true);
    let width_mode = move || match props.width.get() {
        None => CodeBlockWidthMode::FitContent,
        Some(raw) => {
            let trimmed = raw.trim();
            if trimmed.eq_ignore_ascii_case("fit-content") {
                CodeBlockWidthMode::FitContent
            } else if trimmed.eq_ignore_ascii_case("auto") {
                CodeBlockWidthMode::Auto
            } else if let Some(length) = CodeBlockLength::Css(raw).length() {
                CodeBlockWidthMode::Explicit(length)
            } else {
                CodeBlockWidthMode::Auto
            }
        }
    };
    view()
        .min_w(px(0.))
        .overflow_hidden()
        .text_color(theme::foreground)
        .app_class(move || {
            Some(
                match width_mode() {
                    CodeBlockWidthMode::FitContent => "w-fit h-fit",
                    CodeBlockWidthMode::Auto | CodeBlockWidthMode::Explicit(_) => "h-fit",
                }
                .into(),
            )
        })
        .style_with(move |style| {
            let mut style = match width_mode() {
                CodeBlockWidthMode::Explicit(length) => style.w(length).max_w(relative(1.)),
                CodeBlockWidthMode::FitContent | CodeBlockWidthMode::Auto => {
                    style.max_w(relative(1.))
                }
            };
            if props.container.get() == CodeBlockContainer::Card {
                style = style
                    .border_1()
                    .rounded(theme::radius_element())
                    .border_color(resolve_media_color(theme::border(), media_side.get()))
                    .bg(resolve_media_color(
                        color(
                            effective_syntax_theme(props.syntax_theme).as_ref(),
                            "background",
                        ),
                        media_side.get(),
                    ));
            }
            style
        })
        // The intrinsic floor contributes to the preferred width. Applying a
        // minimum to the root would override its 100% maximum in narrow parents.
        .child(when(
            move || matches!(width_mode(), CodeBlockWidthMode::FitContent),
            || view().w(px(400.)).h(px(0.)),
        ))
        .child(when(
            move || title.get().is_some(),
            move || {
                view()
                    .flex_row()
                    .items_center()
                    .px(px(16.))
                    .py(px(8.))
                    .gap(px(4.))
                    .border_b(move || px(if props.has_line_numbers.get() { 1. } else { 0. }))
                    .border_color(move || resolve_media_color(theme::border(), media_side.get()))
                    .child(dynamic(move || {
                        let title_text = move || title.get().unwrap_or_default();
                        let title_node = text(title_text)
                            .min_w(px(0.))
                            .flex_shrink(1.)
                            .whitespace_normal()
                            .font_weight(FontWeight::MEDIUM)
                            .font_family("monospace")
                            .text_size(px(12.))
                            .text_color(comment_color);
                        if !collapsible.get() {
                            return view().flex_1().min_w(px(0.)).child(title_node);
                        }
                        view()
                            .flex_1()
                            .min_w(px(0.))
                            .flex_row()
                            .items_center()
                            .gap(px(4.))
                            .cursor_pointer()
                            .role(AccessibilityRole::Button)
                            .focusable(true)
                            .label(move || {
                                let title = title_text();
                                if title.trim().is_empty() {
                                    code_label().into()
                                } else {
                                    title
                                }
                            })
                            .accessibility_state(move || AccessibilityState {
                                expanded: Some(!collapsed.get()),
                                ..Default::default()
                            })
                            .accessibility_controls(move || Some(details))
                            .focus_visible(|s| {
                                interaction::focus_ring_style(s, FocusRingTone::Accent)
                            })
                            .text_color(comment_color)
                            .on_press(move || collapsed.update(|v| *v = !*v))
                            .child(
                                view()
                                    .size(px(14.))
                                    .flex_shrink_0()
                                    .items_center()
                                    .justify_center()
                                    .overflow_hidden()
                                    .text_color(comment_color)
                                    .accessibility_elements_hidden(true)
                                    .style_with(move |s| {
                                        let expanded = !collapsed.get();
                                        let rtl = effective_rtl();
                                        let base =
                                            theme::transition_transform(s, theme::MotionSpec::FAST);
                                        let mirrored = if rtl { base.scale_x(-1.0) } else { base };
                                        mirrored.rotate(deg(if expanded {
                                            if rtl { -90.0 } else { 90.0 }
                                        } else {
                                            0.0
                                        }))
                                    })
                                    .child(
                                        icon("chevronRight")
                                            .size(IconSize::Xsm)
                                            .color(IconColor::Inherit),
                                    ),
                            )
                            .child(title_node)
                    }))
                    .child(header_controls())
            },
        ))
        .child(
            view()
                .flex_row()
                .min_h(px(0.))
                .child(
                    view()
                        .element_ref(&details)
                        .min_w(px(0.))
                        .flex_grow(1.)
                        .flex_shrink(1.)
                        .overflow_hidden()
                        .style_with(move |s| {
                            let is_collapsed = collapsed.get();
                            let s = theme::transition_surface(s, theme::MotionSpec::MEDIUM)
                                .opacity(if is_collapsed { 0.0_f32 } else { 1.0 });
                            if settled_hidden.get() { s.hidden() } else { s }
                        })
                        .accessibility_elements_hidden(collapsed)
                        .child({
                            let name =
                                move || label(&props).unwrap_or_else(|| code_label().into());
                            let content = view().child(dynamic(move || {
                                let code = view().child(dynamic(move || {
                                    body(&props, &lines.get(), &painted.get(), media_side.get())
                                }));
                                if props.is_wrapped.get() {
                                    return code;
                                }
                                view().child(
                                    overflow_viewport(ScrollableAreaAxis::Inline, code)
                                        .role(AccessibilityRole::Group)
                                        .label(name),
                                )
                            }));
                            overflow_viewport(ScrollableAreaAxis::Block, content)
                                .role(AccessibilityRole::Group)
                                .label(name)
                                .style_with(move |s| {
                                    match props.max_height.get().and_then(|h| h.length()) {
                                        Some(h) => s.max_h(h),
                                        None => s,
                                    }
                                })
                        }),
                )
                .child(when(move || title.get().is_none(), corner_controls)),
        )
}

fn code_label() -> &'static str {
    if locale().language() == "zh" {
        "代码"
    } else {
        "Code"
    }
}
#[derive(Clone, Copy, PartialEq)]
enum CopyState {
    Idle,
    Copied,
    Failed,
}
fn copy_label(state: CopyState) -> &'static str {
    match (locale().language() == "zh", state) {
        (false, CopyState::Idle) => "Copy code",
        (false, CopyState::Copied) => "Copied",
        (false, CopyState::Failed) => "Failed to copy value to clipboard.",
        (true, CopyState::Idle) => "复制代码",
        (true, CopyState::Copied) => "已复制",
        (true, CopyState::Failed) => "未能复制到剪贴板。",
    }
}
fn controls(props: &CodeBlockProps, cx: Scope<CodeBlockEvent>, is_headerless: bool) -> View {
    let (end_content, has_copy, code, syntax_theme, size) = (
        props.end_content,
        props.has_copy_button,
        props.code,
        props.syntax_theme,
        props.size,
    );
    let copy_label_override = use_context::<CodeBlockCopyLabelOverride>();
    view()
        .flex_row()
        .flex_shrink_0()
        .self_start()
        .items_center()
        .gap(px(4.))
        .when(is_headerless, |v| {
            // Upstream cornerCluster: marginInline: 8px, blockSize = 2 * 12px + lineSize * 1.45
            v.mx(px(8.)).h(move || {
                let font_size = if size.get() == CodeBlockSize::Sm {
                    12.
                } else {
                    14.
                };
                px(24. + font_size * 1.45)
            })
        })
        .child(dynamic(move || {
            end_content
                .get()
                .map(|slot| slot.render(cx.__host(), "endContent"))
        }))
        .child(when(
            move || has_copy.get(),
            move || {
                let state = signal(CopyState::Idle);
                let generation = signal(0u64);
                let idle_label = move || {
                    if let Some(custom) = copy_label_override.and_then(|o| o.0.get()) {
                        return custom;
                    }
                    SharedString::from(copy_label(CopyState::Idle))
                };
                let resolved_label = move || {
                    let st = state.get();
                    if st == CopyState::Idle {
                        return idle_label();
                    }
                    SharedString::from(copy_label(st))
                };
                let tooltip_label = move || {
                    if state.get() == CopyState::Failed {
                        SharedString::from(copy_label(CopyState::Failed))
                    } else {
                        idle_label()
                    }
                };
                copy_button_scope().syntax_theme(syntax_theme).child(
                    button(resolved_label)
                        .variant(ButtonVariant::Ghost)
                        .size(ButtonSize::Sm)
                        .tooltip(move || Some(tooltip_label()))
                        .icon(NodeContent::element(
                            icon(move || match state.get() {
                                CopyState::Idle => "copy",
                                CopyState::Copied => "check",
                                CopyState::Failed => "close",
                            })
                            .size(IconSize::Sm)
                            .color(IconColor::Inherit),
                        ))
                        .is_icon_only(true)
                        .on_click(move || {
                            let result = set_clipboard_text(code.get_untracked().to_string());
                            let next = generation.get_untracked().wrapping_add(1);
                            generation.set(next);
                            spawn(async move {
                                let next_state = if result.await == ClipboardWrite::Failed {
                                    cx.emit(CodeBlockEvent::CopyError(
                                        "Clipboard write failed".into(),
                                    ));
                                    CopyState::Failed
                                } else {
                                    cx.emit(CodeBlockEvent::Copy);
                                    CopyState::Copied
                                };
                                if generation.get_untracked() == next {
                                    state.set(next_state);
                                    announce_for_accessibility(copy_label(next_state));
                                    timer(Duration::from_secs(2)).await;
                                    if generation.get_untracked() == next {
                                        state.set(CopyState::Idle);
                                    }
                                }
                            });
                        }),
                )
            },
        ))
}
fn effective_syntax_theme(
    explicit: Prop<Option<SyntaxThemeDefinition>>,
) -> Option<SyntaxThemeDefinition> {
    explicit
        .get()
        .or_else(super::syntax_theme::current_syntax_theme)
}

fn body(
    props: &CodeBlockProps,
    rows: &[Row],
    tokens: &[TokenLine],
    side: Option<super::media_theme::ResolvedMediaSide>,
) -> View {
    let theme = effective_syntax_theme(props.syntax_theme);
    let theme = theme.as_ref();
    let tok_color = |key: &str| resolve_media_color(color(theme, key), side);
    let size = if props.size.get() == CodeBlockSize::Sm {
        12.
    } else {
        14.
    };
    let start = props.start_line_number.get();
    let start = if start.is_finite() && start > 1. {
        start.floor() as u64
    } else {
        1
    };
    let last = start.saturating_add(rows.len().saturating_sub(1) as u64);
    let gutter = measure_text(
        &format!("{size}px monospace"),
        &"0".repeat(last.to_string().len()),
    );
    let highlight = props.highlight_lines.get();
    let numbers = props.has_line_numbers.get();
    let wrapped = props.is_wrapped.get();
    let compact = !numbers && header(props).is_some();
    let mut block = view()
        .pt(px(if compact { 4. } else { 12. }))
        .pb(px(12.))
        .selectable(true);
    for (index, row) in rows.iter().enumerate() {
        let number = start.saturating_add(index as u64);
        let marker_color = match row.kind {
            RowKind::Added => "added-marker",
            RowKind::Removed => "removed-marker",
            _ => "punctuation",
        };
        let mut line = view()
            .flex_row()
            .items_start()
            .px(px(16.))
            .min_h(px(size * 1.45));
        if highlight.contains(&(number as f64)) {
            line = line.bg(resolve_media_color(
                theme::accent_muted(),
                side,
            ));
        } else if let Some(key) = match row.kind {
            RowKind::Added => Some("added"),
            RowKind::Removed => Some("removed"),
            RowKind::Header => Some("diff-header"),
            _ => None,
        } {
            line = line.bg(tok_color(key));
        }
        if numbers {
            line = line.child(
                view().pe(px(13.)).me(px(16.)).child(
                    text(number.to_string())
                        .w(gutter)
                        .font_family("monospace")
                        .text_size(px(size))
                        .style_with(|style| {
                            if effective_rtl() {
                                style.text_left()
                            } else {
                                style.text_right()
                            }
                        })
                        .text_color(tok_color(marker_color))
                        .selectable(false),
                ),
            );
        }
        if row.kind != RowKind::Plain {
            line = line.child(
                text(row.marker)
                    .w(px(size * 0.65))
                    .me(px(8.))
                    .font_family("monospace")
                    .text_size(px(size))
                    .text_color(tok_color(marker_color))
                    .selectable(false),
            );
        }
        let mut content = text("")
            .font_family("monospace")
            .text_size(px(size))
            .text_color(tok_color(if row.kind == RowKind::Header {
                "punctuation"
            } else {
                "variable"
            }));
        if wrapped {
            content = content.flex_1().min_w(px(0.)).whitespace_normal();
        } else {
            content = content.whitespace_nowrap().flex_shrink_0();
        }
        let mut chars = row.text.char_indices().peekable();
        let mut offset = 0;
        let mut previous = 0;
        for token in tokens.get(index).into_iter().flatten() {
            if token.start < offset || token.start >= token.end {
                continue;
            }
            let mut boundary = |target| {
                while offset < target {
                    let Some((_, ch)) = chars.next() else { break };
                    offset += ch.len_utf16();
                }
                (offset == target).then(|| chars.peek().map_or(row.text.len(), |(i, _)| *i))
            };
            let Some(start) = boundary(token.start) else {
                continue;
            };
            let end = boundary(token.end)
                .unwrap_or_else(|| chars.peek().map_or(row.text.len(), |(i, _)| *i));
            if start > previous {
                content = content.child(text(row.text[previous..start].to_owned()));
            }
            content = content.child(
                text(row.text[start..end].to_owned()).text_color(tok_color(&token.r#type)),
            );
            previous = end;
        }
        if previous < row.text.len() {
            content = content.child(text(row.text[previous..].to_owned()));
        }
        block = block.child(line.child(content));
    }
    if numbers {
        block = block.child(
            view()
                .absolute()
                .top(px(0.))
                .bottom(px(0.))
                .left(gutter + px(28.))
                .w(px(1.))
                .bg(theme::border),
        );
    }
    block
}

#[cfg(test)]
mod tests {
    use super::tokenizer::{CodeLanguageInput, tokenize};

    fn comment_ranges(code: &str, lang: &str) -> Vec<(usize, usize)> {
        let language = CodeLanguageInput::from(lang);
        let lines = tokenize(code, &language).expect("tokenize succeeds");
        lines[0]
            .iter()
            .filter(|tok| tok.r#type.as_ref() == "comment")
            .map(|tok| (tok.start, tok.end))
            .collect()
    }

    #[test]
    fn bash_and_yaml_comments_start_only_at_word_boundaries() {
        let cases = [
            ("bash", "curl https://example.com/#top # fetch", 30),
            ("bash", "make build;# then deploy", 11),
            ("bash", "sleep 10 &# in the background", 10),
            ("yaml", "url: https://example.com/#top # docs", 30),
        ];
        for (lang, code, expected_start) in cases {
            assert_eq!(
                comment_ranges(code, lang),
                vec![(expected_start, code.encode_utf16().count())],
                "unexpected comment tokens for {lang}: {code:?}"
            );
            assert_eq!(
                comment_ranges("# note", lang),
                vec![(0, 6)],
                "start-of-line comment should highlight for {lang}"
            );
        }
    }
}
