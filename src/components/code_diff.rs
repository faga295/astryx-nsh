//! Read-only, syntax-highlighted diff of one file for code review surfaces.
mod diff_texts;
mod inline_diff;
mod read_unified_diff;
#[cfg(test)]
mod tests;
mod types;

pub use read_unified_diff::split_unified_diff;
pub use types::{
    CodeDiffChangeIndicator, CodeDiffCollapsible, CodeDiffCollapsibleBool,
    CodeDiffCollapsibleOptions, CodeDiffInlineHighlight, CodeDiffLineRef, CodeDiffSide,
    CodeDiffSource, CodeDiffViewMode, DiffFileStatus, DiffLineKind, UnifiedDiffFile,
    UnifiedDiffFileChange,
};

use super::{
    code_block::{
        CodeBlockLength, SyntaxThemeDefinition, palette,
        tokenizer::{CodeLanguageInput, SyntaxToken, TokenLine, tokenize},
    },
    content_renderer::ContentRenderer,
    field::effective_rtl,
    i18n::{TranslationContext, current_locale, resolve_message},
    interaction::{self, FocusRingTone},
    markdown_plugins::MarkdownCodeLanguages,
    media_theme::{MediaThemeScope, ResolvedMediaSide},
    node_content::NodeContent,
    scrollable_area::overflow_viewport,
    syntax_theme::current_syntax_theme,
    token::{TokenColor, token},
};
use crate::{
    ButtonSize, ButtonVariant, CallbackProp, IconColor, IconSize, ScrollableAreaAxis, button, icon,
    theme, visually_hidden,
};
use diff_texts::diff_texts;
use inline_diff::{InlineDiffGranularity, InlineRange, diff_inline_ranges};
use nsh_core::{
    AccessibilityState, LineHeight, NodeId,
    color::Rgba,
    element::{
        Arg, Callback, JsHost, JsIn, JsKind, JsOwned, JsValue, LayoutCurve, LayoutTransition,
        PropError, TsTypes, reduce_motion,
    },
    prelude::*,
};
use read_unified_diff::read_unified_diff;
use std::{
    cell::{Cell, RefCell},
    collections::{BTreeMap, BTreeSet, VecDeque},
    fmt,
    rc::Rc,
    time::Duration,
};
use types::{DiffFile, DiffLine};

/// Most changed lines (outside replaced blocks) shown before auto-folding.
const MAX_UNFOLDED_CHANGED_LINES: usize = 2000;
const CODE_FONT_SIZE: f32 = 13.0;
const CODE_LINE_HEIGHT: f32 = 19.0;

/// Native JavaScript utility module exposing `splitUnifiedDiff`.
#[module]
pub struct CodeDiffFunctions;
#[module(flat)]
impl CodeDiffFunctions {
    /// Split a multi-file unified diff into one `UnifiedDiffFile` entry per file.
    pub fn split_unified_diff(text: String) -> Vec<UnifiedDiffFile> {
        split_unified_diff(&text)
    }
}

/// Line annotation renderer with zero-mount presence detection for folded diffs.
#[derive(Clone)]
pub struct CodeDiffAnnotationRenderer(CodeDiffAnnotationKind);

#[derive(Clone)]
enum CodeDiffAnnotationKind {
    Native(Rc<dyn Fn(&CodeDiffLineRef) -> Option<AnyElement>>),
    Script {
        renderer: ContentRenderer<CodeDiffLineRef>,
        probe: CodeDiffAnnotationProbe,
    },
}

impl CodeDiffAnnotationRenderer {
    /// Create a native line annotation renderer that returns `None` for unannotated lines.
    pub fn new<E: IntoElement>(render: impl Fn(&CodeDiffLineRef) -> Option<E> + 'static) -> Self {
        Self(CodeDiffAnnotationKind::Native(Rc::new(move |line_ref| {
            render(line_ref).map(IntoElement::into_element)
        })))
    }
}

impl fmt::Debug for CodeDiffAnnotationRenderer {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("CodeDiffAnnotationRenderer")
    }
}

impl PartialEq for CodeDiffAnnotationRenderer {
    fn eq(&self, other: &Self) -> bool {
        match (&self.0, &other.0) {
            (CodeDiffAnnotationKind::Native(a), CodeDiffAnnotationKind::Native(b)) => {
                Rc::ptr_eq(a, b)
            }
            (
                CodeDiffAnnotationKind::Script { renderer: a, .. },
                CodeDiffAnnotationKind::Script { renderer: b, .. },
            ) => a == b,
            _ => false,
        }
    }
}

impl JsValue for CodeDiffAnnotationRenderer {
    fn ts_type(types: &mut TsTypes) -> String {
        format!(
            "((props: {}) => JSX.Element)",
            <CodeDiffLineRef as JsValue>::ts_type(types)
        )
    }

    fn from_js(value: JsIn<'_>) -> Result<Self, PropError> {
        let renderer = <ContentRenderer<CodeDiffLineRef> as JsValue>::from_js(value)?;
        let probe = CodeDiffAnnotationProbe::from_js(value)?;
        Ok(Self(CodeDiffAnnotationKind::Script { renderer, probe }))
    }

    fn to_js<'a>(&self, host: &'a dyn JsHost) -> Result<JsOwned<'a>, PropError> {
        match &self.0 {
            CodeDiffAnnotationKind::Script { renderer, .. } => renderer.to_js(host),
            CodeDiffAnnotationKind::Native(_) => Err(PropError(
                "Native renderers cannot be exported as JavaScript".into(),
            )),
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct AnnotationPresence(bool);

impl JsValue for AnnotationPresence {
    fn ts_type(_: &mut TsTypes) -> String {
        "unknown".into()
    }

    fn from_js(value: JsIn<'_>) -> Result<Self, PropError> {
        let present = match value.kind() {
            JsKind::Undefined | JsKind::Null | JsKind::Bool => false,
            JsKind::String => value.as_string().is_some_and(|s| !s.is_empty()),
            _ => true,
        };
        Ok(Self(present))
    }

    fn to_js<'a>(&self, host: &'a dyn JsHost) -> Result<JsOwned<'a>, PropError> {
        self.0.to_js(host)
    }
}

type ProbeHunks = Vec<(usize, Vec<CodeDiffLineRef>)>;
type ProbeResult = Rc<RefCell<Option<BTreeSet<usize>>>>;
type ProbeQueue = Rc<RefCell<VecDeque<(ProbeHunks, bool, ProbeResult, Rc<Cell<bool>>)>>>;

#[derive(Clone)]
struct CodeDiffAnnotationProbe {
    dispatch: Callback<()>,
    queue: ProbeQueue,
}

impl CodeDiffAnnotationProbe {
    fn from_js(value: JsIn<'_>) -> Result<Self, PropError> {
        let callback = <Callback<CodeDiffLineRef, AnnotationPresence> as Arg>::from_js(value)?;
        let queue: ProbeQueue = Rc::default();
        let pending = queue.clone();
        let invoke: Box<dyn Fn()> = Box::new(move || {
            let item = pending.borrow_mut().pop_front();
            let Some((hunks, stop_after_first, result, cancelled)) = item else {
                return;
            };
            if cancelled.get() {
                return;
            }
            let mut annotated = BTreeSet::new();
            for (hunk_idx, lines) in hunks {
                if cancelled.get() {
                    return;
                }
                for line_ref in lines {
                    if cancelled.get() {
                        return;
                    }
                    if matches!(callback.call(line_ref), Ok(AnnotationPresence(true))) {
                        annotated.insert(hunk_idx);
                        break;
                    }
                }
                if stop_after_first && !annotated.is_empty() {
                    break;
                }
            }
            *result.borrow_mut() = Some(annotated);
        });
        #[cfg(not(target_arch = "wasm32"))]
        let bound = super::callback::export_nullary_function(value.host(), invoke)?;
        #[cfg(target_arch = "wasm32")]
        let bound = JsOwned::new(value.host(), value.host().new_function(invoke)?);
        let dispatch = <Callback<()> as Arg>::from_js(bound.get())?;
        Ok(Self { dispatch, queue })
    }

    async fn find_annotated_hunks(
        &self,
        hunks: ProbeHunks,
        stop_after_first: bool,
    ) -> BTreeSet<usize> {
        let guard = super::callback::CallbackGuard::new();
        let result: ProbeResult = Rc::default();
        self.queue
            .borrow_mut()
            .push_back((hunks, stop_after_first, result.clone(), guard.cancelled()));
        let _ = self.dispatch.call_async(()).await;
        result.borrow_mut().take().unwrap_or_default()
    }
}

/// Properties for `CodeDiff`.
#[derive(Clone, Debug, PartialEq, Props)]
pub struct CodeDiffProps {
    /// File to show: `{ before, after }` (diffed) or `{ patch }` (unified diff).
    pub source: Prop<CodeDiffSource>,
    /// Layout mode: `unified` (default) or `split` (side by side).
    #[prop(default)]
    pub view_mode: Prop<CodeDiffViewMode>,
    /// Syntax-highlighting language identifier or `CodeLanguage`. Inferred from path when omitted.
    pub language: Prop<Option<CodeLanguageInput>>,
    /// Opt-in language definitions available for file name/extension inference.
    pub code_languages: Prop<Option<MarkdownCodeLanguages>>,
    /// Show old and new line-number gutters. Defaults to true.
    #[prop(default = true)]
    pub has_line_numbers: Prop<bool>,
    /// Wrap long lines instead of scrolling horizontally. Defaults to false.
    #[prop(default)]
    pub is_wrapped: Prop<bool>,
    /// How changed lines are marked beside their code: `classic`, `bars`, or `none`.
    #[prop(default)]
    pub change_indicator: Prop<CodeDiffChangeIndicator>,
    /// Inline highlight granularity for paired lines: `word`, `char`, or `none`.
    #[prop(default)]
    pub inline_highlight: Prop<CodeDiffInlineHighlight>,
    /// Tint added and removed rows. Defaults to true.
    #[prop(default = true)]
    pub has_change_background: Prop<bool>,
    /// Disclosure configuration for the file header. Defaults to true (collapsible, starts open).
    #[prop(default)]
    pub collapsible: Prop<CodeDiffCollapsible>,
    /// Optional caller content placed at the end of the file header.
    pub end_content: Prop<Option<NodeContent>>,
    /// Render review content in a row beneath any line.
    pub render_line_annotation: Prop<Option<CodeDiffAnnotationRenderer>>,
    /// Makes each line's anchor-side number a button emitting its `CodeDiffLineRef`.
    #[prop(rename = "onLineNumberClick")]
    pub line_number_click_handler: Prop<Option<CallbackProp<CodeDiffLineRef>>>,
    /// Maximum height of the hunk viewport before vertical scrolling.
    pub max_height: Prop<Option<CodeBlockLength>>,
    /// Optional per-instance syntax theme override.
    pub syntax_theme: Prop<Option<SyntaxThemeDefinition>>,
}

fn find_matching_brace(input: &str, start: usize) -> Option<usize> {
    let mut depth = 0usize;
    for (offset, ch) in input[start..].char_indices() {
        match ch {
            '{' => depth += 1,
            '}' if depth == 0 => return Some(start + offset),
            '}' => depth -= 1,
            _ => {}
        }
    }
    None
}

fn split_icu_top_level(input: &str, max_commas: usize) -> Vec<&str> {
    let mut parts = Vec::new();
    let mut depth = 0usize;
    let mut start = 0usize;
    let mut commas = 0usize;
    for (offset, ch) in input.char_indices() {
        match ch {
            '{' => depth += 1,
            '}' => depth = depth.saturating_sub(1),
            ',' if depth == 0 && commas < max_commas => {
                parts.push(&input[start..offset]);
                start = offset + 1;
                commas += 1;
            }
            _ => {}
        }
    }
    parts.push(&input[start..]);
    parts
}

fn parse_icu_branches(rest: &str) -> Vec<(&str, &str)> {
    let mut branches = Vec::new();
    let bytes = rest.as_bytes();
    let mut idx = 0usize;
    while idx < rest.len() {
        while idx < rest.len() && bytes[idx].is_ascii_whitespace() {
            idx += 1;
        }
        let selector_start = idx;
        while idx < rest.len() && !bytes[idx].is_ascii_whitespace() && bytes[idx] != b'{' {
            idx += 1;
        }
        if selector_start == idx {
            break;
        }
        let selector = &rest[selector_start..idx];
        while idx < rest.len() && bytes[idx] != b'{' {
            idx += 1;
        }
        if idx >= rest.len() {
            break;
        }
        let body_start = idx + 1;
        let Some(close) = find_matching_brace(rest, body_start) else {
            break;
        };
        branches.push((selector, &rest[body_start..close]));
        idx = close + 1;
    }
    branches
}

fn format_icu_with_pound(
    template: &str,
    args: &[(&str, &str)],
    locale: &str,
    pound: Option<&str>,
) -> String {
    let mut out = String::with_capacity(template.len());
    let mut idx = 0usize;
    while idx < template.len() {
        let ch = template[idx..].chars().next().unwrap();
        if ch == '#'
            && let Some(val) = pound
        {
            out.push_str(val);
            idx += 1;
            continue;
        }
        if ch != '{' {
            out.push(ch);
            idx += ch.len_utf8();
            continue;
        }
        let Some(close) = find_matching_brace(template, idx + 1) else {
            out.push(ch);
            idx += ch.len_utf8();
            continue;
        };
        let inner = &template[idx + 1..close];
        let parts = split_icu_top_level(inner, 2);
        let name = parts[0].trim();
        let raw = args
            .iter()
            .find(|(key, _)| *key == name)
            .map(|(_, value)| *value);
        let rendered = match (parts.get(1).map(|part| part.trim()), raw) {
            (None, Some(value)) => Some(value.to_owned()),
            (Some("number"), Some(value)) => Some(value.to_owned()),
            (Some("plural"), Some(value)) => parts.get(2).and_then(|rest| {
                let branches = parse_icu_branches(rest.trim());
                let primary = locale
                    .split(['-', '_'])
                    .next()
                    .unwrap_or_default()
                    .to_ascii_lowercase();
                let category = if primary == "zh" {
                    "other"
                } else if value.parse::<f64>().ok() == Some(1.0) {
                    "one"
                } else {
                    "other"
                };
                branches
                    .iter()
                    .find(|(sel, _)| *sel == category)
                    .or_else(|| branches.iter().find(|(sel, _)| *sel == "other"))
                    .map(|(_, body)| format_icu_with_pound(body, args, locale, Some(value)))
            }),
            (Some("select"), Some(value)) => parts.get(2).and_then(|rest| {
                let branches = parse_icu_branches(rest.trim());
                branches
                    .iter()
                    .find(|(sel, _)| *sel == value)
                    .or_else(|| branches.iter().find(|(sel, _)| *sel == "other"))
                    .map(|(_, body)| format_icu_with_pound(body, args, locale, pound))
            }),
            _ => None,
        };
        match rendered {
            Some(value) => out.push_str(&value),
            None => {
                out.push('{');
                out.push_str(inner);
                out.push('}');
            }
        }
        idx = close + 1;
    }
    out
}

pub(super) fn format_icu_simple(template: &str, args: &[(&str, &str)], locale: &str) -> String {
    format_icu_with_pound(template, args, locale, None)
}

fn tr(key: &str, fallback_en: &str, args: &[(&str, &str)]) -> String {
    let locale = current_locale();
    let ctx = use_context::<TranslationContext>();
    let messages = ctx.and_then(|c| c.messages.get());
    let overrides = ctx.and_then(|c| c.overrides.get());
    let template = resolve_message(
        locale.as_ref(),
        messages.as_ref(),
        overrides.as_ref(),
        key,
        fallback_en,
    )
    .unwrap_or_else(|| fallback_en.to_owned());
    if args.is_empty() {
        template
    } else {
        format_icu_simple(&template, args, locale.as_ref())
    }
}

fn built_in_language_for_extension(extension: &str) -> Option<&'static str> {
    Some(match extension {
        "ts" | "mts" | "cts" => "ts",
        "tsx" => "tsx",
        "js" | "mjs" | "cjs" => "js",
        "jsx" => "jsx",
        "json" => "json",
        "html" | "htm" => "html",
        "xml" => "xml",
        "svg" => "svg",
        "css" => "css",
        "scss" => "scss",
        "less" => "less",
        "py" => "python",
        "sh" | "bash" => "bash",
        "zsh" => "zsh",
        "php" => "php",
        "hack" => "hack",
        "yaml" | "yml" => "yaml",
        "md" | "markdown" => "markdown",
        "c" | "h" => "c",
        "cpp" | "cc" | "cxx" | "hpp" | "hh" => "cpp",
        "sql" => "sql",
        "rs" => "rust",
        "kt" | "kts" => "kotlin",
        "swift" => "swift",
        "go" => "go",
        _ => return None,
    })
}

pub(super) fn infer_language(
    path: Option<&str>,
    code_languages: Option<&MarkdownCodeLanguages>,
) -> CodeLanguageInput {
    let Some(path) = path else {
        return CodeLanguageInput::Identifier("plaintext".into());
    };
    let file_name = path.rsplit('/').next().unwrap_or(path);
    let extension = file_name
        .rfind('.')
        .filter(|&dot| dot > 0)
        .map(|dot| file_name[dot + 1..].to_ascii_lowercase());
    if let Some(languages) = code_languages {
        for language in languages.0.iter().rev() {
            let name_match = language.file_names.iter().any(|name| name.as_ref() == file_name);
            let ext_match = extension.as_deref().is_some_and(|ext| {
                language
                    .file_extensions
                    .iter()
                    .any(|item| item.as_ref() == ext)
            });
            if name_match || ext_match {
                return CodeLanguageInput::Language(language.clone());
            }
        }
    }
    if let Some(ext) = extension.as_deref()
        && let Some(id) = built_in_language_for_extension(ext)
    {
        return CodeLanguageInput::Identifier(id.into());
    }
    CodeLanguageInput::Identifier("plaintext".into())
}

fn read_input(source: &CodeDiffSource) -> DiffFile {
    match source {
        CodeDiffSource::Text {
            before,
            after,
            path,
            old_path,
            context_lines,
        } => diff_texts(
            before.as_deref(),
            after.as_deref(),
            path.as_deref(),
            old_path.as_deref(),
            *context_lines,
        ),
        CodeDiffSource::Patch {
            patch,
            path,
            old_path,
        } => {
            let mut entries = read_unified_diff(patch);
            let read = if entries.is_empty() {
                DiffFile {
                    old_path: None,
                    new_path: None,
                    status: DiffFileStatus::Modified,
                    is_binary: false,
                    hunks: Vec::new(),
                }
            } else {
                entries.swap_remove(0).file
            };
            let path_str = path.as_deref();
            let old_path_str = old_path.as_deref();
            if (path_str.is_none() || path_str == read.new_path.as_deref())
                && (old_path_str.is_none() || old_path_str == read.old_path.as_deref())
            {
                return read;
            }
            let new_path = if read.status == DiffFileStatus::Deleted {
                None
            } else {
                path_str.map(str::to_owned).or_else(|| read.new_path.clone())
            };
            let header_old_path = if read.status == DiffFileStatus::Renamed {
                read.old_path.clone()
            } else {
                path_str.map(str::to_owned).or_else(|| read.old_path.clone())
            };
            let previous_path = if read.status == DiffFileStatus::Added {
                None
            } else {
                old_path_str.map(str::to_owned).or(header_old_path)
            };
            let mut status = read.status;
            if status == DiffFileStatus::Modified || status == DiffFileStatus::Renamed {
                status = if previous_path.is_some()
                    && new_path.is_some()
                    && previous_path != new_path
                {
                    DiffFileStatus::Renamed
                } else {
                    DiffFileStatus::Modified
                };
            }
            DiffFile {
                old_path: previous_path,
                new_path,
                status,
                is_binary: read.is_binary,
                hunks: read.hunks,
            }
        }
    }
}

fn effective_syntax_theme(
    explicit: Prop<Option<SyntaxThemeDefinition>>,
) -> Option<SyntaxThemeDefinition> {
    explicit.get().or_else(current_syntax_theme)
}

fn resolve_media_color(color: AdaptiveColor, side: Option<ResolvedMediaSide>) -> AdaptiveColor {
    match side {
        Some(ResolvedMediaSide::Dark) => AdaptiveColor::new(color.dark, color.dark),
        Some(ResolvedMediaSide::Light) => AdaptiveColor::new(color.light, color.light),
        None => color,
    }
}

fn layer_tint_twice(base: Hsla) -> Hsla {
    let base: Rgba = base.into();
    let alpha = 1.0 - (1.0 - base.a).powi(2);
    Rgba {
        r: base.r,
        g: base.g,
        b: base.b,
        a: alpha,
    }
    .into()
}

fn double_adaptive_tint(color: AdaptiveColor) -> AdaptiveColor {
    AdaptiveColor::new(layer_tint_twice(color.light), layer_tint_twice(color.dark))
}

fn diff_header_color(
    syntax_theme: Option<&SyntaxThemeDefinition>,
    side: Option<ResolvedMediaSide>,
) -> AdaptiveColor {
    let base = if syntax_theme.is_some_and(|st| st.tokens.contains_key("diff-header")) {
        palette::color(syntax_theme, "diff-header")
    } else {
        theme::adaptive(
            "astryx-syntax-diff-header",
            AdaptiveColor::rgb(0xf5f5f5, 0x1d1d1d),
        )
    };
    resolve_media_color(base, side)
}

fn line_ref(line: &DiffLine) -> Option<CodeDiffLineRef> {
    let is_removed = line.kind == DiffLineKind::Removed;
    let line_number = if is_removed {
        line.old_line_number
    } else {
        line.new_line_number
    }?;
    Some(CodeDiffLineRef {
        side: if is_removed {
            CodeDiffSide::Old
        } else {
            CodeDiffSide::New
        },
        line_number,
        kind: line.kind,
        text: line.content.clone().into(),
    })
}

#[derive(Clone)]
struct LineCell {
    line: DiffLine,
    line_ref: CodeDiffLineRef,
    tokens: TokenLine,
    emphasis: Vec<InlineRange>,
}

#[derive(Clone)]
struct ReplacedBlockFold {
    hunk_index: usize,
    at: usize,
    changed_lines: usize,
    is_expanded: bool,
}

struct HunkCells {
    cells: Vec<LineCell>,
    fold: Option<ReplacedBlockFold>,
}

enum UnifiedRow {
    Hunk(String),
    Line(LineCell),
    Fold(ReplacedBlockFold),
}

enum SplitRow {
    Hunk(String),
    Pair {
        old: Option<LineCell>,
        new: Option<LineCell>,
    },
    Fold(ReplacedBlockFold),
}

fn tokenize_run(lines: &[DiffLine], language: &CodeLanguageInput) -> Vec<TokenLine> {
    if matches!(language, CodeLanguageInput::Identifier(id) if id.as_ref() == "plaintext") {
        return vec![Vec::new(); lines.len()];
    }
    let old_text = lines
        .iter()
        .filter(|line| line.kind != DiffLineKind::Added)
        .map(|line| line.content.as_str())
        .collect::<Vec<_>>()
        .join("\n");
    let new_text = lines
        .iter()
        .filter(|line| line.kind != DiffLineKind::Removed)
        .map(|line| line.content.as_str())
        .collect::<Vec<_>>()
        .join("\n");
    let old_tokens = tokenize(&old_text, language).unwrap_or_default();
    let new_tokens = tokenize(&new_text, language).unwrap_or_default();
    let mut old_idx = 0usize;
    let mut new_idx = 0usize;
    lines
        .iter()
        .map(|line| match line.kind {
            DiffLineKind::Removed => {
                let tok = old_tokens.get(old_idx).cloned().unwrap_or_default();
                old_idx += 1;
                tok
            }
            DiffLineKind::Added => {
                let tok = new_tokens.get(new_idx).cloned().unwrap_or_default();
                new_idx += 1;
                tok
            }
            DiffLineKind::Context => {
                old_idx += 1;
                let tok = new_tokens.get(new_idx).cloned().unwrap_or_default();
                new_idx += 1;
                tok
            }
        })
        .collect()
}

fn add_inline_emphasis(cells: &mut [LineCell], granularity: InlineDiffGranularity) {
    let mut idx = 0usize;
    while idx < cells.len() {
        if cells[idx].line.kind != DiffLineKind::Removed {
            idx += 1;
            continue;
        }
        let rem_start = idx;
        while idx < cells.len() && cells[idx].line.kind == DiffLineKind::Removed {
            idx += 1;
        }
        let rem_end = idx;
        let add_start = idx;
        while idx < cells.len() && cells[idx].line.kind == DiffLineKind::Added {
            idx += 1;
        }
        let add_end = idx;
        let pairs = (rem_end - rem_start).min(add_end - add_start);
        for offset in 0..pairs {
            let ranges = diff_inline_ranges(
                &cells[rem_start + offset].line.content,
                &cells[add_start + offset].line.content,
                granularity,
            );
            cells[rem_start + offset].emphasis = ranges.old;
            cells[add_start + offset].emphasis = ranges.new;
        }
    }
}

fn build_cells(
    file: &DiffFile,
    language: &CodeLanguageInput,
    inline_highlight: CodeDiffInlineHighlight,
    expanded_blocks: &BTreeSet<usize>,
) -> Vec<HunkCells> {
    file.hunks
        .iter()
        .enumerate()
        .map(|(hunk_index, hunk)| {
            let mut cells = Vec::new();
            let push_run = |cells: &mut Vec<LineCell>, slice: &[DiffLine]| {
                let tokens = tokenize_run(slice, language);
                for (line, line_tokens) in slice.iter().zip(tokens) {
                    if let Some(meta) = line_ref(line) {
                        cells.push(LineCell {
                            line: line.clone(),
                            line_ref: meta,
                            tokens: line_tokens,
                            emphasis: Vec::new(),
                        });
                    }
                }
            };

            let change_start = if hunk.is_replaced_block {
                hunk.lines
                    .iter()
                    .position(|line| line.kind != DiffLineKind::Context)
            } else {
                None
            };

            let Some(change_start) = change_start else {
                push_run(&mut cells, &hunk.lines);
                let granularity = match inline_highlight {
                    CodeDiffInlineHighlight::Word => Some(InlineDiffGranularity::Word),
                    CodeDiffInlineHighlight::Char => Some(InlineDiffGranularity::Char),
                    CodeDiffInlineHighlight::None => None,
                };
                if let Some(granularity) = granularity {
                    add_inline_emphasis(&mut cells, granularity);
                }
                return HunkCells { cells, fold: None };
            };

            let changed_lines = hunk
                .lines
                .iter()
                .filter(|line| line.kind != DiffLineKind::Context)
                .count();
            let is_expanded = expanded_blocks.contains(&hunk_index);
            if is_expanded {
                push_run(&mut cells, &hunk.lines);
                let at = cells
                    .iter()
                    .position(|cell| cell.line.kind != DiffLineKind::Context)
                    .unwrap_or(0);
                return HunkCells {
                    cells,
                    fold: Some(ReplacedBlockFold {
                        hunk_index,
                        at,
                        changed_lines,
                        is_expanded,
                    }),
                };
            }
            push_run(&mut cells, &hunk.lines[..change_start]);
            let at = cells.len();
            push_run(&mut cells, &hunk.lines[change_start + changed_lines..]);
            HunkCells {
                cells,
                fold: Some(ReplacedBlockFold {
                    hunk_index,
                    at,
                    changed_lines,
                    is_expanded,
                }),
            }
        })
        .collect()
}

fn build_unified_rows(file: &DiffFile, cells: &[HunkCells]) -> Vec<UnifiedRow> {
    let mut rows = Vec::new();
    for (hunk_idx, hunk) in file.hunks.iter().enumerate() {
        rows.push(UnifiedRow::Hunk(hunk.header.clone()));
        let entry = &cells[hunk_idx];
        for (cell_idx, cell) in entry.cells.iter().enumerate() {
            if let Some(fold) = &entry.fold
                && fold.at == cell_idx
            {
                rows.push(UnifiedRow::Fold(fold.clone()));
            }
            rows.push(UnifiedRow::Line(cell.clone()));
        }
        if let Some(fold) = &entry.fold
            && fold.at == entry.cells.len()
        {
            rows.push(UnifiedRow::Fold(fold.clone()));
        }
    }
    rows
}

fn build_split_rows(file: &DiffFile, cells: &[HunkCells]) -> Vec<SplitRow> {
    let mut rows = Vec::new();
    for (hunk_idx, hunk) in file.hunks.iter().enumerate() {
        rows.push(SplitRow::Hunk(hunk.header.clone()));
        let entry = &cells[hunk_idx];
        let mut idx = 0usize;
        while idx < entry.cells.len() {
            if let Some(fold) = &entry.fold
                && fold.at == idx
            {
                rows.push(SplitRow::Fold(fold.clone()));
            }
            if entry.cells[idx].line.kind == DiffLineKind::Context {
                let cell = entry.cells[idx].clone();
                rows.push(SplitRow::Pair {
                    old: Some(cell.clone()),
                    new: Some(cell),
                });
                idx += 1;
                continue;
            }
            let rem_start = idx;
            while idx < entry.cells.len() && entry.cells[idx].line.kind == DiffLineKind::Removed {
                idx += 1;
            }
            let rem_end = idx;
            let add_start = idx;
            while idx < entry.cells.len() && entry.cells[idx].line.kind == DiffLineKind::Added {
                idx += 1;
            }
            let add_end = idx;
            let count = (rem_end - rem_start).max(add_end - add_start);
            for offset in 0..count {
                rows.push(SplitRow::Pair {
                    old: (rem_start + offset < rem_end)
                        .then(|| entry.cells[rem_start + offset].clone()),
                    new: (add_start + offset < add_end)
                        .then(|| entry.cells[add_start + offset].clone()),
                });
            }
        }
        if let Some(fold) = &entry.fold
            && fold.at == entry.cells.len()
        {
            rows.push(SplitRow::Fold(fold.clone()));
        }
    }
    rows
}

struct SpanPiece {
    start_byte: usize,
    end_byte: usize,
    token_type: Option<SharedString>,
    is_changed: bool,
}

fn utf16_to_byte(text: &str, target_utf16: usize) -> usize {
    let mut utf16 = 0usize;
    for (byte_idx, ch) in text.char_indices() {
        if utf16 >= target_utf16 {
            return byte_idx;
        }
        utf16 += ch.len_utf16();
    }
    text.len()
}

fn build_span_pieces(
    content: &str,
    tokens: &[SyntaxToken],
    emphasis: &[InlineRange],
) -> Vec<SpanPiece> {
    let total_utf16 = content.encode_utf16().count();
    let mut cuts = BTreeSet::new();
    cuts.insert(0usize);
    cuts.insert(total_utf16);
    for token in tokens {
        let start = token.start.min(total_utf16);
        let end = token.end.min(total_utf16);
        if end > start {
            cuts.insert(start);
            cuts.insert(end);
        }
    }
    for &(start, end) in emphasis {
        let start = start.min(total_utf16);
        let end = end.min(total_utf16);
        if end > start {
            cuts.insert(start);
            cuts.insert(end);
        }
    }

    let boundaries: Vec<usize> = cuts.into_iter().collect();
    let mut pieces = Vec::with_capacity(boundaries.len().saturating_sub(1));
    for pair in boundaries.windows(2) {
        let start = pair[0];
        let end = pair[1];
        if end <= start {
            continue;
        }
        let start_byte = utf16_to_byte(content, start);
        let end_byte = utf16_to_byte(content, end);
        if end_byte <= start_byte {
            continue;
        }
        let token_type = tokens
            .iter()
            .find(|tok| start >= tok.start && start < tok.end)
            .map(|tok| tok.r#type.clone());
        let is_changed = emphasis
            .iter()
            .any(|&(em_start, em_end)| start >= em_start && start < em_end);
        pieces.push(SpanPiece {
            start_byte,
            end_byte,
            token_type,
            is_changed,
        });
    }
    pieces
}

fn render_code_text(
    cell: &LineCell,
    syntax_theme: Option<&SyntaxThemeDefinition>,
    side: Option<ResolvedMediaSide>,
    is_wrapped: bool,
) -> Text {
    let tok_color = |key: &str| resolve_media_color(palette::color(syntax_theme, key), side);
    let base_fg = tok_color("variable");
    let change_bg = match cell.line.kind {
        DiffLineKind::Added => Some(double_adaptive_tint(tok_color("added"))),
        DiffLineKind::Removed => Some(double_adaptive_tint(tok_color("removed"))),
        DiffLineKind::Context => None,
    };

    let mut node = text("")
        .font_family("monospace")
        .text_size(px(CODE_FONT_SIZE))
        .line_height(LineHeight::Points(px(CODE_LINE_HEIGHT)))
        .text_color(base_fg)
        .selectable(true)
        .style_with(|style| style.writing_direction(WritingDirection::Ltr));
    if is_wrapped {
        node = node.flex_1().min_w(px(0.)).whitespace_normal();
    } else {
        node = node.whitespace_nowrap().flex_shrink(0.);
    }

    if cell.line.content.is_empty() {
        return node.child(text("\u{200b}"));
    }
    if cell.tokens.is_empty() && cell.emphasis.is_empty() {
        return node.child(text(cell.line.content.clone()));
    }
    let pieces = build_span_pieces(&cell.line.content, &cell.tokens, &cell.emphasis);
    for piece in pieces {
        let slice = cell.line.content[piece.start_byte..piece.end_byte].to_owned();
        let mut span = text(slice);
        if let Some(token_type) = piece.token_type {
            span = span.text_color(tok_color(token_type.as_ref()));
        }
        if piece.is_changed
            && let Some(bg) = change_bg
        {
            span = span.bg(bg).rounded(px(3.));
        }
        node = node.child(span);
    }
    node
}

fn render_gutter_cell(
    cell: Option<&LineCell>,
    side: CodeDiffSide,
    gutter_width: Points,
    has_change_bg: bool,
    syntax_theme: Option<&SyntaxThemeDefinition>,
    media_side: Option<ResolvedMediaSide>,
    on_click: Option<CallbackProp<CodeDiffLineRef>>,
) -> View {
    let tok_color = |key: &str| resolve_media_color(palette::color(syntax_theme, key), media_side);
    let number = cell.and_then(|c| match side {
        CodeDiffSide::Old => c.line.old_line_number,
        CodeDiffSide::New => c.line.new_line_number,
    });
    let kind = cell.map(|c| c.line.kind);
    let mut wrapper = view()
        .w(gutter_width)
        .flex_shrink(0.)
        .px(px(8.))
        .self_stretch()
        .items_start()
        .style_with(|style| style.writing_direction(WritingDirection::Ltr));
    if cell.is_none() {
        wrapper = wrapper.bg(diff_header_color(syntax_theme, media_side));
    } else if has_change_bg {
        match kind {
            Some(DiffLineKind::Added) => wrapper = wrapper.bg(tok_color("added")),
            Some(DiffLineKind::Removed) => wrapper = wrapper.bg(tok_color("removed")),
            _ => {}
        }
    }
    let fg = match kind {
        Some(DiffLineKind::Added) => tok_color("added-marker"),
        Some(DiffLineKind::Removed) => tok_color("removed-marker"),
        _ => tok_color("punctuation"),
    };
    let Some(number) = number else {
        return wrapper;
    };
    let label_text = number.to_string();
    let action_ref = cell
        .filter(|c| c.line_ref.side == side)
        .map(|c| c.line_ref.clone());

    if let (Some(click_cb), Some(target_ref)) = (on_click, action_ref) {
        let side_name = match side {
            CodeDiffSide::Old => "old",
            CodeDiffSide::New => "new",
        };
        let aria = tr(
            "@astryx.codeDiff.lineNumberButton",
            "{side, select, old {Original line {line, number}} other {Changed line {line, number}}}",
            &[("side", side_name), ("line", &label_text)],
        );
        let btn = view()
            .w_full()
            .min_w(px(16.))
            .role(AccessibilityRole::Button)
            .focusable(true)
            .cursor_pointer()
            .label(aria)
            .rounded(theme::radius_inner())
            .focus_visible(|style| interaction::focus_ring_style(style, FocusRingTone::Accent))
            .on_press(move || {
                let reply = click_cb.call(target_ref.clone());
                spawn(async move {
                    let _ = reply.await;
                });
            })
            .child(
                text(label_text)
                    .w_full()
                    .text_right()
                    .font_family("monospace")
                    .text_size(px(CODE_FONT_SIZE))
                    .line_height(LineHeight::Points(px(CODE_LINE_HEIGHT)))
                    .text_color(fg)
                    .selectable(false),
            );
        wrapper.child(btn)
    } else {
        wrapper.child(
            text(label_text)
                .w_full()
                .text_right()
                .font_family("monospace")
                .text_size(px(CODE_FONT_SIZE))
                .line_height(LineHeight::Points(px(CODE_LINE_HEIGHT)))
                .text_color(fg)
                .selectable(false),
        )
    }
}

fn render_marker_cell(
    cell: Option<&LineCell>,
    indicator: CodeDiffChangeIndicator,
    has_change_bg: bool,
    syntax_theme: Option<&SyntaxThemeDefinition>,
    media_side: Option<ResolvedMediaSide>,
) -> View {
    let tok_color = |key: &str| resolve_media_color(palette::color(syntax_theme, key), media_side);
    let kind = cell.map(|c| c.line.kind);
    let marker_width = match indicator {
        CodeDiffChangeIndicator::Classic => px(18.),
        CodeDiffChangeIndicator::Bars => px(12.),
        CodeDiffChangeIndicator::None => px(8.),
    };
    let mut wrapper = view()
        .relative()
        .w(marker_width)
        .flex_shrink(0.)
        .self_stretch()
        .items_start()
        .justify_center()
        .style_with(|style| style.writing_direction(WritingDirection::Ltr));
    if cell.is_none() {
        wrapper = wrapper.bg(diff_header_color(syntax_theme, media_side));
    } else if has_change_bg {
        match kind {
            Some(DiffLineKind::Added) => wrapper = wrapper.bg(tok_color("added")),
            Some(DiffLineKind::Removed) => wrapper = wrapper.bg(tok_color("removed")),
            _ => {}
        }
    }
    let is_change = matches!(kind, Some(DiffLineKind::Added | DiffLineKind::Removed));
    if !is_change {
        return wrapper;
    }
    let marker_fg = match kind {
        Some(DiffLineKind::Added) => tok_color("added-marker"),
        Some(DiffLineKind::Removed) => tok_color("removed-marker"),
        _ => tok_color("punctuation"),
    };
    match (indicator, kind) {
        (CodeDiffChangeIndicator::Classic, Some(DiffLineKind::Added)) => {
            wrapper = wrapper.child(
                text("+")
                    .font_family("monospace")
                    .text_size(px(CODE_FONT_SIZE))
                    .line_height(LineHeight::Points(px(CODE_LINE_HEIGHT)))
                    .text_color(marker_fg)
                    .accessibility_elements_hidden(true)
                    .selectable(false),
            );
        }
        (CodeDiffChangeIndicator::Classic, Some(DiffLineKind::Removed)) => {
            wrapper = wrapper.child(
                text("−")
                    .font_family("monospace")
                    .text_size(px(CODE_FONT_SIZE))
                    .line_height(LineHeight::Points(px(CODE_LINE_HEIGHT)))
                    .text_color(marker_fg)
                    .accessibility_elements_hidden(true)
                    .selectable(false),
            );
        }
        (CodeDiffChangeIndicator::Bars, Some(DiffLineKind::Added)) => {
            wrapper = wrapper.child(
                view()
                    .absolute()
                    .top(px(0.))
                    .bottom(px(0.))
                    .left(px(0.))
                    .w(px(3.))
                    .bg(marker_fg)
                    .accessibility_elements_hidden(true),
            );
        }
        (CodeDiffChangeIndicator::Bars, Some(DiffLineKind::Removed)) => {
            let mut dashes = view()
                .absolute()
                .top(px(0.))
                .bottom(px(0.))
                .left(px(0.))
                .w(px(3.))
                .overflow_hidden()
                .flex_col()
                .gap(px(2.))
                .accessibility_elements_hidden(true);
            for _ in 0..24 {
                dashes = dashes.child(view().w(px(3.)).h(px(2.)).flex_shrink(0.).bg(marker_fg));
            }
            wrapper = wrapper.child(dashes);
        }
        _ => {}
    }
    let hidden_label = match kind {
        Some(DiffLineKind::Added) => tr("@astryx.codeDiff.added", "Added", &[]),
        _ => tr("@astryx.codeDiff.removed", "Removed", &[]),
    };
    wrapper.child(visually_hidden(hidden_label))
}

fn render_code_cell(
    cell: Option<&LineCell>,
    has_change_bg: bool,
    is_wrapped: bool,
    syntax_theme: Option<&SyntaxThemeDefinition>,
    media_side: Option<ResolvedMediaSide>,
) -> View {
    let tok_color = |key: &str| resolve_media_color(palette::color(syntax_theme, key), media_side);
    let mut wrapper = view()
        .pe(px(16.))
        .self_stretch()
        .items_start()
        .style_with(|style| style.writing_direction(WritingDirection::Ltr));
    if is_wrapped {
        wrapper = wrapper.flex_1().min_w(px(0.));
    } else {
        wrapper = wrapper.flex_grow(1.).flex_shrink(0.);
    }
    let Some(cell) = cell else {
        return wrapper
            .min_h(px(CODE_LINE_HEIGHT))
            .bg(diff_header_color(syntax_theme, media_side));
    };
    if has_change_bg {
        match cell.line.kind {
            DiffLineKind::Added => wrapper = wrapper.bg(tok_color("added")),
            DiffLineKind::Removed => wrapper = wrapper.bg(tok_color("removed")),
            DiffLineKind::Context => {}
        }
    }
    wrapper.child(render_code_text(cell, syntax_theme, media_side, is_wrapped))
}

fn render_hunk_row(
    header: String,
    syntax_theme: Option<&SyntaxThemeDefinition>,
    media_side: Option<ResolvedMediaSide>,
    visible: bool,
) -> View {
    let bg = diff_header_color(syntax_theme, media_side);
    let fg = resolve_media_color(palette::color(syntax_theme, "punctuation"), media_side);
    view()
        .w_full()
        .px(px(12.))
        .py(px(4.))
        .bg(bg)
        .border_t(px(1.))
        .border_b(px(1.))
        .border_color(resolve_media_color(theme::border(), media_side))
        .style_with(|style| style.writing_direction(WritingDirection::Ltr))
        .child(
            text(header)
                .font_family("monospace")
                .text_size(px(12.))
                .line_height(LineHeight::Points(px(18.)))
                .text_color(fg)
                .whitespace_nowrap()
                .style_with(move |style| {
                    let s = style.writing_direction(WritingDirection::Ltr);
                    if visible { s } else { s.opacity(0.) }
                }),
        )
}

fn render_fold_banner(
    changed_lines: usize,
    is_expanded: bool,
    on_toggle: impl Fn() + 'static,
    syntax_theme: Option<&SyntaxThemeDefinition>,
    media_side: Option<ResolvedMediaSide>,
) -> View {
    let bg = diff_header_color(syntax_theme, media_side);
    let fg = resolve_media_color(palette::color(syntax_theme, "punctuation"), media_side);
    let count_str = changed_lines.to_string();
    let label = tr(
        "@astryx.codeDiff.largeChange",
        "Large change: {count, plural, one {# line} other {# lines}}",
        &[("count", &count_str)],
    );
    let btn_label = if is_expanded {
        tr("@astryx.codeDiff.hideFullDiff", "Hide full diff", &[])
    } else {
        tr("@astryx.codeDiff.showFullDiff", "Show full diff", &[])
    };
    let content = view()
        .flex_row()
        .flex_wrap()
        .items_center()
        .gap(px(12.))
        .child(
            text(label.clone())
                .text_size(px(12.))
                .line_height(LineHeight::Points(px(18.)))
                .text_color(fg),
        )
        .child(
            button(btn_label)
                .size(ButtonSize::Sm)
                .variant(ButtonVariant::Secondary)
                .on_click(on_toggle),
        );
    view()
        .w_full()
        .px(px(12.))
        .py(px(8.))
        .bg(bg)
        .border_t(px(1.))
        .border_b(px(1.))
        .border_color(resolve_media_color(theme::border(), media_side))
        .child(content)
}

fn render_fold_placeholder(
    banner_height: Signal<f32>,
    syntax_theme: Option<&SyntaxThemeDefinition>,
    media_side: Option<ResolvedMediaSide>,
) -> View {
    let bg = diff_header_color(syntax_theme, media_side);
    view()
        .w_full()
        .flex_shrink(0.)
        .h(move || px(banner_height.get()))
        .bg(bg)
        .border_t(px(1.))
        .border_b(px(1.))
        .border_color(resolve_media_color(theme::border(), media_side))
        .accessibility_elements_hidden(true)
        .pointer_events(PointerEvents::None)
}

fn widest_line<'a>(cells: &'a [HunkCells]) -> &'a str {
    let mut widest = "";
    let mut widest_width = 0usize;
    for hunk in cells {
        for cell in &hunk.cells {
            let content = cell.line.content.as_str();
            let width: usize = content
                .chars()
                .map(|ch| {
                    if ch == '\t' || ch as u32 >= 0x1100 {
                        2
                    } else {
                        1
                    }
                })
                .sum();
            if width > widest_width {
                widest = content;
                widest_width = width;
            }
        }
    }
    widest
}

fn render_sizer_row(
    sizer_text: &str,
    has_numbers: bool,
    gutter_width: Points,
    indicator: CodeDiffChangeIndicator,
) -> View {
    let marker_width = match indicator {
        CodeDiffChangeIndicator::Classic => px(18.),
        CodeDiffChangeIndicator::Bars => px(12.),
        CodeDiffChangeIndicator::None => px(8.),
    };
    let mut row = view()
        .flex_row()
        .items_stretch()
        .min_w(relative(1.))
        .h(px(0.))
        .overflow_hidden()
        .accessibility_elements_hidden(true)
        .pointer_events(PointerEvents::None)
        .style_with(|style| style.writing_direction(WritingDirection::Ltr));
    if has_numbers {
        row = row.child(view().w(gutter_width).flex_shrink(0.).px(px(8.)));
    }
    row.child(view().w(marker_width).flex_shrink(0.)).child(
        view()
            .pe(px(16.))
            .flex_grow(1.)
            .flex_shrink(0.)
            .child(
                text(sizer_text.to_owned())
                    .font_family("monospace")
                    .text_size(px(CODE_FONT_SIZE))
                    .line_height(LineHeight::Points(px(CODE_LINE_HEIGHT)))
                    .whitespace_nowrap()
                    .flex_shrink(0.),
            ),
    )
}

fn is_scroll_echo(event: &ScrollEvent, expected_left: f32) -> bool {
    let max_left = (event.content_size.width.0 - event.size.width.0).max(0.0);
    let clamped = expected_left.clamp(0.0, max_left);
    (clamped - event.offset.x.0).abs() < 1.0 || (expected_left - event.offset.x.0).abs() < 1.0
}

fn collect_probe_hunks(file: &DiffFile, include_regular_hunks: bool) -> ProbeHunks {
    file.hunks
        .iter()
        .enumerate()
        .filter_map(|(hunk_idx, hunk)| {
            if !include_regular_hunks && !hunk.is_replaced_block {
                return None;
            }
            let lines: Vec<CodeDiffLineRef> = hunk
                .lines
                .iter()
                .filter(|line| !(hunk.is_replaced_block && line.kind == DiffLineKind::Context))
                .filter_map(line_ref)
                .collect();
            (!lines.is_empty()).then_some((hunk_idx, lines))
        })
        .collect()
}

fn render_annotation_slot(
    host: NodeId,
    renderer: Option<&CodeDiffAnnotationRenderer>,
    cell: Option<&LineCell>,
    key_prefix: &str,
) -> Option<AnyElement> {
    let renderer = renderer?;
    let cell = cell?;
    match &renderer.0 {
        CodeDiffAnnotationKind::Native(render) => render(&cell.line_ref),
        CodeDiffAnnotationKind::Script { renderer, .. } => {
            let key = format!(
                "{key_prefix}:{}:{}",
                match cell.line_ref.side {
                    CodeDiffSide::Old => "old",
                    CodeDiffSide::New => "new",
                },
                cell.line_ref.line_number
            );
            Some(renderer.render_value(host, key, cell.line_ref.clone()))
        }
    }
}

/// Read-only, syntax-highlighted diff of one file, in unified or split view.
#[component]
pub fn CodeDiff(props: CodeDiffProps, cx: Scope<NoEvent>) -> impl IntoElement {
    let host = cx.__host();
    let file = computed(move || Rc::new(read_input(&props.source.get())));
    let source_path = computed(move || match props.source.get() {
        CodeDiffSource::Text { path, .. } | CodeDiffSource::Patch { path, .. } => path,
    });
    let path = computed(move || {
        let current = file.get();
        source_path
            .get()
            .map(|p| p.to_string())
            .or_else(|| current.new_path.clone())
            .or_else(|| current.old_path.clone())
    });
    let display_path = computed(move || {
        let current = file.get();
        if current.status == DiffFileStatus::Renamed
            && let (Some(old_path), Some(new_path)) =
                (current.old_path.as_deref(), current.new_path.as_deref())
        {
            return Some(tr(
                "@astryx.codeDiff.renamedPath",
                "{oldPath} → {newPath}",
                &[("oldPath", old_path), ("newPath", new_path)],
            ));
        }
        path.get()
    });
    let language = computed(move || {
        props.language.get().unwrap_or_else(|| {
            infer_language(path.get().as_deref(), props.code_languages.get().as_ref())
        })
    });

    let collapsible_cfg = computed(move || props.collapsible.get());
    let is_collapsible = computed(move || {
        collapsible_cfg.get().enabled() && display_path.get().is_some()
    });
    let initial_open = props
        .collapsible
        .get_untracked()
        .config()
        .and_then(|cfg| cfg.is_open.or(cfg.default_is_open))
        .unwrap_or(true);
    let local_open = signal(initial_open);
    let is_open = computed(move || {
        if !is_collapsible.get() {
            return true;
        }
        if let Some(controlled) = collapsible_cfg.get().config().and_then(|cfg| cfg.is_open) {
            controlled
        } else {
            local_open.get()
        }
    });
    let toggle_open = move || {
        let next = !is_open.get_untracked();
        let cfg = collapsible_cfg.get_untracked();
        if cfg.config().and_then(|c| c.is_open).is_none() {
            local_open.set(next);
        }
        if let Some(cb) = cfg.config().and_then(|c| c.on_open_change.clone()) {
            let reply = cb.call(next);
            spawn(async move {
                let _ = reply.await;
            });
        }
    };

    let file_expanded = signal::<Option<(Rc<DiffFile>, bool)>>(None);
    let block_expanded = signal::<Option<(Rc<DiffFile>, BTreeMap<usize, bool>)>>(None);
    let probed_annotated =
        signal::<Option<(Rc<DiffFile>, CodeDiffAnnotationRenderer, BTreeSet<usize>)>>(None);

    let unfolded_changed_lines = computed(move || {
        file.get()
            .hunks
            .iter()
            .filter(|hunk| !hunk.is_replaced_block)
            .flat_map(|hunk| hunk.lines.iter())
            .filter(|line| line.kind != DiffLineKind::Context)
            .count()
    });
    let is_large_file = computed(move || unfolded_changed_lines.get() > MAX_UNFOLDED_CHANGED_LINES);
    let has_replaced_block =
        computed(move || file.get().hunks.iter().any(|hunk| hunk.is_replaced_block));
    effect(move || {
        let current_file = file.get();
        let renderer = props.render_line_annotation.get();
        let large = is_large_file.get();
        let replaced = has_replaced_block.get();
        if !(large || replaced) {
            return;
        }
        let Some(renderer) = renderer else {
            return;
        };
        let CodeDiffAnnotationKind::Script { probe, .. } = &renderer.0 else {
            return;
        };
        let probe_hunks = collect_probe_hunks(&current_file, large);
        if probe_hunks.is_empty() {
            probed_annotated.set(Some((current_file, renderer, BTreeSet::new())));
            return;
        }
        let probe = probe.clone();
        let file_for_task = current_file.clone();
        let renderer_for_task = renderer.clone();
        let task = spawn(async move {
            let found = probe.find_annotated_hunks(probe_hunks, !replaced).await;
            probed_annotated.set(Some((file_for_task, renderer_for_task, found)));
        });
        cleanup(move || task.cancel());
    });
    let annotated_hunks = computed(move || -> BTreeSet<usize> {
        let large = is_large_file.get();
        let replaced = has_replaced_block.get();
        if !large && !replaced {
            return BTreeSet::new();
        }
        let current_file = file.get();
        let Some(renderer) = props.render_line_annotation.get() else {
            return BTreeSet::new();
        };
        match &renderer.0 {
            CodeDiffAnnotationKind::Native(render) => {
                let mut annotated = BTreeSet::new();
                for (hunk_idx, lines) in collect_probe_hunks(&current_file, large) {
                    if lines.iter().any(|meta| render(meta).is_some()) {
                        annotated.insert(hunk_idx);
                        if !replaced {
                            break;
                        }
                    }
                }
                annotated
            }
            CodeDiffAnnotationKind::Script { .. } => probed_annotated
                .get()
                .filter(|(saved_file, saved_renderer, _)| {
                    Rc::ptr_eq(saved_file, &current_file) && *saved_renderer == renderer
                })
                .map(|(_, _, set)| set)
                .unwrap_or_default(),
        }
    });
    let is_file_folded = computed(move || {
        if !is_large_file.get() {
            return false;
        }
        let current = file.get();
        let user_choice = file_expanded
            .get()
            .filter(|(saved, _)| Rc::ptr_eq(saved, &current))
            .map(|(_, val)| val);
        let expanded = user_choice.unwrap_or_else(|| !annotated_hunks.get().is_empty());
        !expanded
    });

    let outer_media = use_context::<MediaThemeScope>();
    let media_side = computed(move || {
        if let Some(st) = effective_syntax_theme(props.syntax_theme)
            && st.tokens.contains_key("background")
        {
            let bg = palette::color(Some(&st), "background");
            let light = bg.light;
            let dark = bg.dark;
            if light == dark {
                let light: Rgba = light.into();
                let lum = 0.2126 * light.r + 0.7152 * light.g + 0.0722 * light.b;
                return Some(if lum < 0.5 {
                    ResolvedMediaSide::Dark
                } else {
                    ResolvedMediaSide::Light
                });
            }
        }
        outer_media.and_then(|scope| scope.0.get())
    });
    provide_context(MediaThemeScope(media_side));

    let body_ref = element_ref();
    let prev_open = stored(is_open.get_untracked());
    let settled_hidden = signal(!is_open.get_untracked());
    effect(move || {
        let open = is_open.get();
        if prev_open.replace(open) != open && !reduce_motion() {
            body_ref.animate_layout(LayoutTransition::new(
                LayoutCurve::EaseInEaseOut,
                theme::DURATION_MEDIUM,
            ));
        }
        if open {
            settled_hidden.set(false);
        } else if reduce_motion() {
            settled_hidden.set(true);
        } else {
            let task = nsh_core::element::set_timeout(
                Duration::from_millis(theme::DURATION_MEDIUM as u64),
                move || {
                    if !is_open.get_untracked() {
                        settled_hidden.set(true);
                    }
                },
            );
            cleanup(move || task.cancel());
        }
    });

    let stats = computed(move || {
        let mut added = 0u32;
        let mut removed = 0u32;
        let mut max_line = 1u32;
        for hunk in &file.get().hunks {
            for line in &hunk.lines {
                match line.kind {
                    DiffLineKind::Added => added += 1,
                    DiffLineKind::Removed => removed += 1,
                    DiffLineKind::Context => {}
                }
                if let Some(num) = line.old_line_number {
                    max_line = max_line.max(num);
                }
                if let Some(num) = line.new_line_number {
                    max_line = max_line.max(num);
                }
            }
        }
        (added, removed, max_line)
    });

    let header = when(
        move || display_path.get().is_some() || props.end_content.get().is_some(),
        move || {
            let path_node = move || {
                display_path.get().map(|text_value| {
                    text(text_value)
                        .min_w(px(0.))
                        .flex_shrink(1.)
                        .truncate()
                        .font_family("monospace")
                        .font_weight(FontWeight::MEDIUM)
                        .text_size(px(12.))
                        .line_height(LineHeight::Points(px(18.)))
                        .text_color(theme::foreground)
                        .style_with(|style| style.writing_direction(WritingDirection::Ltr))
                })
            };
            let disclosure = dynamic(move || {
                if !is_collapsible.get() {
                    return view().flex_1().min_w(px(0.)).child(path_node());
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
                    .rounded(theme::radius_inner())
                    .label(move || display_path.get().unwrap_or_default())
                    .accessibility_state(move || AccessibilityState {
                        expanded: Some(is_open.get()),
                        ..Default::default()
                    })
                    .accessibility_controls(move || Some(body_ref))
                    .focus_visible(|style| {
                        interaction::focus_ring_style(style, FocusRingTone::Accent)
                    })
                    .on_press(toggle_open)
                    .child(
                        view()
                            .size(px(14.))
                            .flex_shrink(0.)
                            .items_center()
                            .justify_center()
                            .text_color(theme::icon_secondary)
                            .accessibility_elements_hidden(true)
                            .style_with(move |style| {
                                let expanded = is_open.get();
                                let rtl = effective_rtl();
                                let base = theme::transition_transform(style, theme::MotionSpec::FAST);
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
                    .child(path_node())
            });

            let status_token = dynamic(move || {
                let status = file.get().status;
                let (color, label) = match status {
                    DiffFileStatus::Added => (
                        TokenColor::Green,
                        tr("@astryx.codeDiff.statusAdded", "Added", &[]),
                    ),
                    DiffFileStatus::Deleted => (
                        TokenColor::Red,
                        tr("@astryx.codeDiff.statusDeleted", "Deleted", &[]),
                    ),
                    DiffFileStatus::Renamed => (
                        TokenColor::Blue,
                        tr("@astryx.codeDiff.statusRenamed", "Renamed", &[]),
                    ),
                    DiffFileStatus::Modified => return None,
                };
                Some(token().size(ButtonSize::Sm).color(color).label(label))
            });

            let stats_view = dynamic(move || {
                let (added, removed, _) = stats.get();
                if added == 0 && removed == 0 {
                    return None;
                }
                let added_str = added.to_string();
                let removed_str = removed.to_string();
                let added_label = tr(
                    "@astryx.codeDiff.addedCount",
                    "+{count, number}",
                    &[("count", &added_str)],
                );
                let removed_label = tr(
                    "@astryx.codeDiff.removedCount",
                    "−{count, number}",
                    &[("count", &removed_str)],
                );
                let sr_label = tr(
                    "@astryx.codeDiff.stats",
                    "{added, plural, one {# line added} other {# lines added}}, {removed, plural, one {# line removed} other {# lines removed}}",
                    &[("added", &added_str), ("removed", &removed_str)],
                );
                let green = theme::adaptive(
                    "astryx-text-green",
                    AdaptiveColor::rgb(0x00490b, 0x90ca90),
                );
                let red = theme::adaptive(
                    "astryx-text-red",
                    AdaptiveColor::rgb(0x76000c, 0xffaea7),
                );
                Some(
                    view()
                        .flex_row()
                        .flex_shrink(0.)
                        .items_center()
                        .gap(px(4.))
                        .style_with(|style| style.writing_direction(WritingDirection::Ltr))
                        .child(
                            text(added_label)
                                .font_family("monospace")
                                .text_size(px(12.))
                                .text_color(green)
                                .accessibility_elements_hidden(true),
                        )
                        .child(
                            text(removed_label)
                                .font_family("monospace")
                                .text_size(px(12.))
                                .text_color(red)
                                .accessibility_elements_hidden(true),
                        )
                        .child(visually_hidden(sr_label)),
                )
            });

            let end_slot = dynamic(move || {
                props
                    .end_content
                    .get()
                    .map(|slot| slot.render(host, "endContent"))
            });

            view()
                .flex_row()
                .items_center()
                .gap(px(8.))
                .min_w(px(0.))
                .px(px(12.))
                .py(px(8.))
                .bg(theme::surface)
                .border_b(move || px(if is_open.get() { 1. } else { 0. }))
                .border_color(theme::border)
                .child(disclosure)
                .child(status_token)
                .child(stats_view)
                .child(
                    view()
                        .flex_row()
                        .flex_shrink(0.)
                        .items_center()
                        .gap(px(8.))
                        .child(end_slot),
                )
        },
    );

    let render_body = move || dynamic(move || {
        let current_file = file.get();
        let syntax_theme = effective_syntax_theme(props.syntax_theme);
        let syntax_ref = syntax_theme.as_ref();
        let side = media_side.get();
        let tok_color = |key: &str| resolve_media_color(palette::color(syntax_ref, key), side);

        if current_file.is_binary {
            return view()
                .px(px(16.))
                .py(px(12.))
                .child(
                    text(tr("@astryx.codeDiff.binary", "Binary file not shown", &[]))
                        .text_size(px(12.))
                        .text_color(tok_color("punctuation")),
                )
                .into_element();
        }
        if current_file.hunks.is_empty() {
            return view()
                .px(px(16.))
                .py(px(12.))
                .child(
                    text(tr("@astryx.codeDiff.noChanges", "No content changes", &[]))
                        .text_size(px(12.))
                        .text_color(tok_color("punctuation")),
                )
                .into_element();
        }

        let large_file = is_large_file.get();
        let file_folded = is_file_folded.get();
        let mut container = view().flex_col().min_w(px(0.));
        let annotation_renderer = props.render_line_annotation.get();

        if large_file {
            let file_for_toggle = current_file.clone();
            container = container.child(render_fold_banner(
                unfolded_changed_lines.get(),
                !file_folded,
                move || {
                    file_expanded.set(Some((file_for_toggle.clone(), file_folded)));
                },
                syntax_ref,
                side,
            ));
        }
        if file_folded {
            return container.into_element();
        }

        let annotated_set = annotated_hunks.get();
        let block_toggles = block_expanded
            .get()
            .filter(|(saved, _)| Rc::ptr_eq(saved, &current_file))
            .map(|(_, map)| map)
            .unwrap_or_default();
        let expanded_set: BTreeSet<usize> = current_file
            .hunks
            .iter()
            .enumerate()
            .filter_map(|(hunk_idx, hunk)| {
                if !hunk.is_replaced_block {
                    return None;
                }
                let expanded = block_toggles
                    .get(&hunk_idx)
                    .copied()
                    .unwrap_or_else(|| annotated_set.contains(&hunk_idx));
                expanded.then_some(hunk_idx)
            })
            .collect();
        let lang = language.get();
        let inline_mode = props.inline_highlight.get();
        let view_mode = props.view_mode.get();
        let has_numbers = props.has_line_numbers.get();
        let is_wrapped = props.is_wrapped.get();
        let indicator = props.change_indicator.get();
        let has_change_bg = props.has_change_background.get();
        let on_line_click = props.line_number_click_handler.get();

        let cells = build_cells(&current_file, &lang, inline_mode, &expanded_set);
        let (_, _, max_line) = stats.get();
        let digits = max_line.to_string().len();
        let gutter_width = measure_text(&format!("{CODE_FONT_SIZE}px monospace"), &"0".repeat(digits))
            + px(16.);
        let area_label = display_path
            .get()
            .unwrap_or_else(|| tr("@astryx.codeDiff.label", "Diff", &[]));

        fn toggle_block_state(
            block_expanded: Signal<Option<(Rc<DiffFile>, BTreeMap<usize, bool>)>>,
            target_file: Rc<DiffFile>,
            hunk_idx: usize,
            current_expanded: bool,
        ) {
            let mut next = block_expanded
                .get_untracked()
                .filter(|(saved, _)| Rc::ptr_eq(saved, &target_file))
                .map(|(_, map)| map)
                .unwrap_or_default();
            next.insert(hunk_idx, !current_expanded);
            block_expanded.set(Some((target_file, next)));
        }

        let viewport_inner = match view_mode {
            CodeDiffViewMode::Unified => {
                let rows = build_unified_rows(&current_file, &cells);
                let mut table = view()
                    .flex_col()
                    .min_w(relative(1.))
                    .style_with(|style| style.writing_direction(WritingDirection::Ltr));
                for row in rows {
                    match row {
                        UnifiedRow::Hunk(header_text) => {
                            table = table.child(render_hunk_row(header_text, syntax_ref, side, true));
                        }
                        UnifiedRow::Fold(fold) => {
                            let target_file = current_file.clone();
                            let hunk_idx = fold.hunk_index;
                            let is_exp = fold.is_expanded;
                            table = table.child(render_fold_banner(
                                fold.changed_lines,
                                is_exp,
                                move || {
                                    toggle_block_state(
                                        block_expanded,
                                        target_file.clone(),
                                        hunk_idx,
                                        is_exp,
                                    )
                                },
                                syntax_ref,
                                side,
                            ));
                        }
                        UnifiedRow::Line(cell) => {
                            let mut line_row = view().flex_row().items_stretch().min_w(relative(1.));
                            if has_numbers {
                                line_row = line_row
                                    .child(render_gutter_cell(
                                        Some(&cell),
                                        CodeDiffSide::Old,
                                        gutter_width,
                                        has_change_bg,
                                        syntax_ref,
                                        side,
                                        on_line_click.clone(),
                                    ))
                                    .child(render_gutter_cell(
                                        Some(&cell),
                                        CodeDiffSide::New,
                                        gutter_width,
                                        has_change_bg,
                                        syntax_ref,
                                        side,
                                        on_line_click.clone(),
                                    ));
                            }
                            line_row = line_row
                                .child(render_marker_cell(
                                    Some(&cell),
                                    indicator,
                                    has_change_bg,
                                    syntax_ref,
                                    side,
                                ))
                                .child(render_code_cell(
                                    Some(&cell),
                                    has_change_bg,
                                    is_wrapped,
                                    syntax_ref,
                                    side,
                                ));
                            table = table.child(line_row);
                            if let Some(ann) = render_annotation_slot(
                                host,
                                annotation_renderer.as_ref(),
                                Some(&cell),
                                "u",
                            ) {
                                table = table.child(view().w_full().min_w(px(0.)).child(ann));
                            }
                        }
                    }
                }
                if is_wrapped {
                    table
                } else {
                    view().min_w(px(0.)).child(
                        overflow_viewport(ScrollableAreaAxis::Inline, table)
                            .role(AccessibilityRole::Group)
                            .label(area_label.clone()),
                    )
                }
            }
            CodeDiffViewMode::Split => {
                let rows = build_split_rows(&current_file, &cells);
                let border_color = resolve_media_color(theme::border(), side);
                if is_wrapped {
                    let mut stack = view()
                        .flex_col()
                        .w_full()
                        .min_w(px(0.))
                        .style_with(|style| style.writing_direction(WritingDirection::Ltr));
                    for row in rows {
                        match row {
                            SplitRow::Hunk(header_text) => {
                                stack = stack.child(render_hunk_row(
                                    header_text,
                                    syntax_ref,
                                    side,
                                    true,
                                ));
                            }
                            SplitRow::Fold(fold) => {
                                let target_file = current_file.clone();
                                let hunk_idx = fold.hunk_index;
                                let is_exp = fold.is_expanded;
                                stack = stack.child(render_fold_banner(
                                    fold.changed_lines,
                                    is_exp,
                                    move || {
                                        toggle_block_state(
                                            block_expanded,
                                            target_file.clone(),
                                            hunk_idx,
                                            is_exp,
                                        )
                                    },
                                    syntax_ref,
                                    side,
                                ));
                            }
                            SplitRow::Pair { old, new } => {
                                let old_side_pane = {
                                    let mut pane = view()
                                        .flex_1()
                                        .min_w(px(0.))
                                        .flex_col()
                                        .border_r(px(1.))
                                        .border_color(border_color);
                                    let mut line_row = view().flex_row().items_stretch().w_full();
                                    if has_numbers {
                                        line_row = line_row.child(render_gutter_cell(
                                            old.as_ref(),
                                            CodeDiffSide::Old,
                                            gutter_width,
                                            has_change_bg,
                                            syntax_ref,
                                            side,
                                            on_line_click.clone(),
                                        ));
                                    }
                                    line_row = line_row
                                        .child(render_marker_cell(
                                            old.as_ref(),
                                            indicator,
                                            has_change_bg,
                                            syntax_ref,
                                            side,
                                        ))
                                        .child(render_code_cell(
                                            old.as_ref(),
                                            has_change_bg,
                                            true,
                                            syntax_ref,
                                            side,
                                        ));
                                    pane = pane.child(line_row);
                                    let old_ann_cell = old
                                        .as_ref()
                                        .filter(|c| c.line.kind != DiffLineKind::Context);
                                    if let Some(ann) = render_annotation_slot(
                                        host,
                                        annotation_renderer.as_ref(),
                                        old_ann_cell,
                                        "so",
                                    ) {
                                        pane = pane.child(view().w_full().min_w(px(0.)).child(ann));
                                    }
                                    pane
                                };
                                let new_side_pane = {
                                    let mut pane = view().flex_1().min_w(px(0.)).flex_col();
                                    let mut line_row = view().flex_row().items_stretch().w_full();
                                    if has_numbers {
                                        line_row = line_row.child(render_gutter_cell(
                                            new.as_ref(),
                                            CodeDiffSide::New,
                                            gutter_width,
                                            has_change_bg,
                                            syntax_ref,
                                            side,
                                            on_line_click.clone(),
                                        ));
                                    }
                                    line_row = line_row
                                        .child(render_marker_cell(
                                            new.as_ref(),
                                            indicator,
                                            has_change_bg,
                                            syntax_ref,
                                            side,
                                        ))
                                        .child(render_code_cell(
                                            new.as_ref(),
                                            has_change_bg,
                                            true,
                                            syntax_ref,
                                            side,
                                        ));
                                    pane = pane.child(line_row);
                                    if let Some(ann) = render_annotation_slot(
                                        host,
                                        annotation_renderer.as_ref(),
                                        new.as_ref(),
                                        "sn",
                                    ) {
                                        pane = pane.child(view().w_full().min_w(px(0.)).child(ann));
                                    }
                                    pane
                                };
                                stack = stack.child(
                                    view()
                                        .flex_row()
                                        .items_stretch()
                                        .w_full()
                                        .child(old_side_pane)
                                        .child(new_side_pane),
                                );
                            }
                        }
                    }
                    stack
                } else {
                    let old_ref = element_ref();
                    let new_ref = element_ref();
                    let echo_guard = signal::<Option<(bool, f32)>>(None);
                    let sizer = widest_line(&cells);
                    let mut old_col = view().flex_col().min_w(relative(1.));
                    let mut new_col = view().flex_col().min_w(relative(1.));
                    for row in rows {
                        match row {
                            SplitRow::Hunk(header_text) => {
                                old_col = old_col.child(render_hunk_row(
                                    header_text.clone(),
                                    syntax_ref,
                                    side,
                                    true,
                                ));
                                new_col = new_col.child(render_hunk_row(
                                    header_text,
                                    syntax_ref,
                                    side,
                                    false,
                                ));
                            }
                            SplitRow::Fold(fold) => {
                                let target_old = current_file.clone();
                                let hunk_idx = fold.hunk_index;
                                let is_exp = fold.is_expanded;
                                let banner_height = signal(0.0_f32);
                                old_col = old_col.child(
                                    render_fold_banner(
                                        fold.changed_lines,
                                        is_exp,
                                        move || {
                                            toggle_block_state(
                                                block_expanded,
                                                target_old.clone(),
                                                hunk_idx,
                                                is_exp,
                                            )
                                        },
                                        syntax_ref,
                                        side,
                                    )
                                    .on_layout(move |bounds: &Bounds<Points>| {
                                        let next = bounds.size.height.0;
                                        if (banner_height.get_untracked() - next).abs() > 0.5 {
                                            banner_height.set(next);
                                        }
                                    }),
                                );
                                new_col = new_col.child(render_fold_placeholder(
                                    banner_height,
                                    syntax_ref,
                                    side,
                                ));
                            }
                            SplitRow::Pair { old, new } => {
                                let mut old_row = view().flex_row().items_stretch().min_w(relative(1.));
                                if has_numbers {
                                    old_row = old_row.child(render_gutter_cell(
                                        old.as_ref(),
                                        CodeDiffSide::Old,
                                        gutter_width,
                                        has_change_bg,
                                        syntax_ref,
                                        side,
                                        on_line_click.clone(),
                                    ));
                                }
                                old_row = old_row
                                    .child(render_marker_cell(
                                        old.as_ref(),
                                        indicator,
                                        has_change_bg,
                                        syntax_ref,
                                        side,
                                    ))
                                    .child(render_code_cell(
                                        old.as_ref(),
                                        has_change_bg,
                                        false,
                                        syntax_ref,
                                        side,
                                    ));
                                old_col = old_col.child(old_row);

                                let mut new_row = view().flex_row().items_stretch().min_w(relative(1.));
                                if has_numbers {
                                    new_row = new_row.child(render_gutter_cell(
                                        new.as_ref(),
                                        CodeDiffSide::New,
                                        gutter_width,
                                        has_change_bg,
                                        syntax_ref,
                                        side,
                                        on_line_click.clone(),
                                    ));
                                }
                                new_row = new_row
                                    .child(render_marker_cell(
                                        new.as_ref(),
                                        indicator,
                                        has_change_bg,
                                        syntax_ref,
                                        side,
                                    ))
                                    .child(render_code_cell(
                                        new.as_ref(),
                                        has_change_bg,
                                        false,
                                        syntax_ref,
                                        side,
                                    ));
                                new_col = new_col.child(new_row);

                                let old_ann_cell = old
                                    .as_ref()
                                    .filter(|c| c.line.kind != DiffLineKind::Context);
                                let old_ann = render_annotation_slot(
                                    host,
                                    annotation_renderer.as_ref(),
                                    old_ann_cell,
                                    "so",
                                );
                                let new_ann = render_annotation_slot(
                                    host,
                                    annotation_renderer.as_ref(),
                                    new.as_ref(),
                                    "sn",
                                );
                                if old_ann.is_some() || new_ann.is_some() {
                                    let old_h = signal(0.0_f32);
                                    let new_h = signal(0.0_f32);
                                    let row_min_h = move || px(old_h.get().max(new_h.get()));
                                    let old_ann_row = match old_ann {
                                        Some(ann) => view().w_full().min_w(px(0.)).min_h(row_min_h).child(
                                            view()
                                                .w_full()
                                                .min_w(px(0.))
                                                .on_layout(move |bounds: &Bounds<Points>| {
                                                    let next = bounds.size.height.0;
                                                    if (old_h.get_untracked() - next).abs() > 0.5 {
                                                        old_h.set(next);
                                                    }
                                                })
                                                .child(ann),
                                        ),
                                        None => view()
                                            .w_full()
                                            .min_w(px(0.))
                                            .min_h(row_min_h)
                                            .accessibility_elements_hidden(true)
                                            .pointer_events(PointerEvents::None),
                                    };
                                    let new_ann_row = match new_ann {
                                        Some(ann) => view().w_full().min_w(px(0.)).min_h(row_min_h).child(
                                            view()
                                                .w_full()
                                                .min_w(px(0.))
                                                .on_layout(move |bounds: &Bounds<Points>| {
                                                    let next = bounds.size.height.0;
                                                    if (new_h.get_untracked() - next).abs() > 0.5 {
                                                        new_h.set(next);
                                                    }
                                                })
                                                .child(ann),
                                        ),
                                        None => view()
                                            .w_full()
                                            .min_w(px(0.))
                                            .min_h(row_min_h)
                                            .accessibility_elements_hidden(true)
                                            .pointer_events(PointerEvents::None),
                                    };
                                    old_col = old_col.child(old_ann_row);
                                    new_col = new_col.child(new_ann_row);
                                }
                            }
                        }
                    }
                    old_col = old_col.child(render_sizer_row(
                        sizer,
                        has_numbers,
                        gutter_width,
                        indicator,
                    ));
                    new_col = new_col.child(render_sizer_row(
                        sizer,
                        has_numbers,
                        gutter_width,
                        indicator,
                    ));

                    let old_pane = scroll()
                        .element_ref(&old_ref)
                        .horizontal()
                        .flex_1()
                        .min_w(px(0.))
                        .border_r(px(1.))
                        .border_color(border_color)
                        .role(AccessibilityRole::Group)
                        .label(tr("@astryx.codeDiff.columnOldCode", "Original code", &[]))
                        .on_scroll(move |event: &ScrollEvent| {
                            let left = event.offset.x.0;
                            if let Some((false, expected)) = echo_guard.get_untracked()
                                && is_scroll_echo(event, expected)
                            {
                                echo_guard.set(None);
                                return;
                            }
                            echo_guard.set(Some((true, left)));
                            new_ref.scroll_to(point(px(left), px(0.)), false);
                        })
                        .child(old_col);
                    let new_pane = scroll()
                        .element_ref(&new_ref)
                        .horizontal()
                        .flex_1()
                        .min_w(px(0.))
                        .role(AccessibilityRole::Group)
                        .label(tr("@astryx.codeDiff.columnNewCode", "Changed code", &[]))
                        .on_scroll(move |event: &ScrollEvent| {
                            let left = event.offset.x.0;
                            if let Some((true, expected)) = echo_guard.get_untracked()
                                && is_scroll_echo(event, expected)
                            {
                                echo_guard.set(None);
                                return;
                            }
                            echo_guard.set(Some((false, left)));
                            old_ref.scroll_to(point(px(left), px(0.)), false);
                        })
                        .child(new_col);
                    view()
                        .flex_row()
                        .items_stretch()
                        .w_full()
                        .min_w(px(0.))
                        .style_with(|style| style.writing_direction(WritingDirection::Ltr))
                        .child(old_pane)
                        .child(new_pane)
                }
            }
        };

        container
            .child(
                overflow_viewport(ScrollableAreaAxis::Block, viewport_inner)
                    .role(AccessibilityRole::Group)
                    .label(area_label)
                    .style_with(move |style| match props.max_height.get().and_then(|h| h.length()) {
                        Some(max_h) => style.max_h(max_h),
                        None => style,
                    }),
            )
            .into_element()
    });

    view()
        .flex_col()
        .min_w(px(0.))
        .overflow_hidden()
        .rounded(theme::radius_element())
        .border_1()
        .border_color(move || resolve_media_color(theme::border(), media_side.get()))
        .bg(move || {
            resolve_media_color(
                palette::color(effective_syntax_theme(props.syntax_theme).as_ref(), "background"),
                media_side.get(),
            )
        })
        .child(header)
        .child(
            view()
                .element_ref(&body_ref)
                .min_w(px(0.))
                .overflow_hidden()
                .style_with(move |style| {
                    let open = is_open.get();
                    let s = theme::transition_surface(style, theme::MotionSpec::MEDIUM)
                        .opacity(if open { 1.0_f32 } else { 0.0 });
                    if settled_hidden.get() { s.hidden() } else { s }
                })
                .accessibility_elements_hidden(move || !is_open.get())
                .child(when(move || is_open.get(), render_body)),
        )
}
