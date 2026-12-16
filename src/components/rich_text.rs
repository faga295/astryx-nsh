//! Rich text viewer, editor, formatting toolbar, and auto-link plugin.
use super::callback::{SyncCallbackProp, UiCommand};
use super::control_ref::ControlRef;
use super::field::{
    FieldLabelIds, accent_muted, control_foreground, control_surface, effective_rtl, field_props,
    hover_inset_ring_color, inline_row, local, muted_surface,
};
use super::interaction::{self, FocusRingTone};
use super::markdown_plugins::{MarkdownCodeLanguages, MarkdownExtensionProps, MarkdownPlugins};
use super::scrollable_area::{ScrollableAreaAxis, overflow_viewport};
use super::rich_text_core::{
    AutoLinkAttributes, AutoLinkMatcher, FORMAT_BOLD, FORMAT_CODE, FORMAT_ITALIC,
    FORMAT_STRIKETHROUGH, FORMAT_UNDERLINE, auto_link_markdown,
    auto_link_markdown_with_matchers_attrs, decode_initial_markdown, editor_state_json_to_html,
    editor_state_json_to_plain_text, empty_editor_state_json, extract_markdown_link_urls,
    find_last_markdown_link, markdown_to_editor_state_json_with_link_attrs,
    new_tab_link_attributes, parse_editor_state_json, sanitize_link_target, serialize_plain_text,
};
use crate::{
    ButtonSize, ButtonVariant, FieldSize, FieldStatusPlacement, HeadingLevel, IconColor, IconSize,
    NodeContent, SelectorItem, SelectorOptionData, SelectorVariant, TextSize, TextWeight, button,
    divider, icon, icon_button, selector, theme, toggle_button, toolbar,
};
use nsh_core::{
    AccessibilityState, Checked, LineHeight, NodeId, PointerEvents, WebElement,
    element::{ImageSrc, KeyOptions, input},
    geometry::Axis,
    keymap::When,
    prelude::*,
};
use serde_json::Value;
use std::{
    collections::HashMap,
    sync::{Arc, Mutex},
};
use unicode_segmentation::UnicodeSegmentation;

const DEFAULT_EDITOR_MIN_HEIGHT: f32 = 72.0;

#[derive(Clone, Debug, Default)]
struct RichTextSnapshot {
    markdown: String,
    json: String,
    text: String,
    html: String,
}

#[derive(Clone, Copy, Debug)]
enum RichTextCommand {
    Focus,
    Clear,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum InlineFormatKind {
    Bold,
    Italic,
    Underline,
    Strikethrough,
    Code,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum BlockFormatKind {
    Paragraph,
    H1,
    H2,
    H3,
    Quote,
    Bullet,
    Number,
}

impl BlockFormatKind {
    fn value(self) -> &'static str {
        match self {
            Self::Paragraph => "paragraph",
            Self::H1 => "h1",
            Self::H2 => "h2",
            Self::H3 => "h3",
            Self::Quote => "quote",
            Self::Bullet => "bullet",
            Self::Number => "number",
        }
    }

    fn from_value(value: &str) -> Option<Self> {
        match value {
            "paragraph" => Some(Self::Paragraph),
            "h1" => Some(Self::H1),
            "h2" => Some(Self::H2),
            "h3" => Some(Self::H3),
            "quote" => Some(Self::Quote),
            "bullet" => Some(Self::Bullet),
            "number" => Some(Self::Number),
            _ => None,
        }
    }

    fn icon_name(self) -> &'static str {
        self.value()
    }
}

#[derive(Clone)]
struct RichTextEditorCtx {
    markdown: Signal<SharedString>,
    undo_stack: Signal<Vec<SharedString>>,
    redo_stack: Signal<Vec<SharedString>>,
    is_disabled: Prop<bool>,
    is_read_only: Prop<bool>,
    has_markdown_shortcuts: Prop<bool>,
    auto_link_enabled: Signal<bool>,
    auto_link_new_tab: Signal<bool>,
    toolbar_new_tab_links: Signal<bool>,
    auto_link_matchers: Signal<Option<Vec<AutoLinkMatcher>>>,
    auto_link_urls: Signal<Vec<SharedString>>,
    last_auto_link_url: Signal<Option<SharedString>>,
    auto_link_gen: Signal<u64>,
    link_attrs: Arc<Mutex<HashMap<String, AutoLinkAttributes>>>,
    link_attrs_version: Signal<u64>,
    auto_link_listener:
        Arc<Mutex<Option<Arc<dyn Fn(Option<SharedString>, Option<SharedString>) + Send + Sync>>>>,
    link_shortcut_handler: Arc<Mutex<Option<Arc<dyn Fn() + Send + Sync>>>>,
    emit_change: Arc<dyn Fn(SharedString) + Send + Sync>,
    focus_editor: Arc<dyn Fn() + Send + Sync>,
}

impl RichTextEditorCtx {
    fn is_editable(&self) -> bool {
        !self.is_disabled.get_untracked() && !self.is_read_only.get_untracked()
    }

    fn is_editable_tracked(&self) -> bool {
        !self.is_disabled.get() && !self.is_read_only.get()
    }

    fn set_link_attrs(&self, url: &str, attrs: AutoLinkAttributes) {
        if let Ok(mut map) = self.link_attrs.lock() {
            map.insert(url.to_owned(), attrs);
        }
        self.link_attrs_version.update(|v| *v = v.wrapping_add(1));
    }

    fn to_editor_json(&self, md: &str) -> String {
        let default_new_tab = self.toolbar_new_tab_links.get_untracked();
        let shortcuts = self.has_markdown_shortcuts.get_untracked();
        let attrs_guard = self.link_attrs.lock().ok();
        markdown_to_editor_state_json_with_link_attrs(
            md,
            default_new_tab,
            attrs_guard.as_deref(),
            shortcuts,
        )
    }

    fn sync_auto_link_presence(&self, current_md: &str) {
        if !self.auto_link_enabled.get_untracked() {
            return;
        }
        let present = extract_markdown_link_urls(current_md);
        let tracked = self.auto_link_urls.get_untracked();
        let still_present: Vec<SharedString> = tracked
            .into_iter()
            .filter(|u| present.iter().any(|p| p == u.as_ref()))
            .collect();
        let next_last = still_present.last().cloned();
        self.auto_link_urls.set(still_present);
        if next_last.is_none() && self.last_auto_link_url.get_untracked().is_some() {
            self.notify_auto_link(None);
        } else if next_last != self.last_auto_link_url.get_untracked() && next_last.is_some() {
            self.notify_auto_link(next_last);
        }
    }

    fn commit_markdown(&self, next: String, record_history: bool) {
        let prev = self.markdown.get_untracked();
        if prev.as_ref() == next.as_str() {
            return;
        }
        if record_history {
            self.undo_stack.update(|stack| {
                stack.push(prev);
                if stack.len() > 100 {
                    stack.remove(0);
                }
            });
            self.redo_stack.update(|stack| stack.clear());
        }
        let next_shared: SharedString = next.into();
        self.markdown.set(next_shared.clone());
        let json: SharedString = self.to_editor_json(&next_shared).into();
        (self.emit_change)(json);
        self.sync_auto_link_presence(&next_shared);
    }

    fn notify_auto_link(&self, next_url: Option<SharedString>) {
        let prev_url = self.last_auto_link_url.get_untracked();
        if prev_url == next_url {
            return;
        }
        self.last_auto_link_url.set(next_url.clone());
        if let Ok(guard) = self.auto_link_listener.lock()
            && let Some(listener) = guard.as_ref()
        {
            listener(next_url, prev_url);
        }
    }

    fn apply_auto_link(&self, only_after_boundary: bool) {
        if !self.auto_link_enabled.get_untracked() || !self.is_editable() {
            return;
        }
        let current = self.markdown.get_untracked();
        if only_after_boundary && !current.ends_with([' ', '\n', '\t']) {
            return;
        }
        let open_in_new_tab = self.auto_link_new_tab.get_untracked();
        if let Some(custom_matchers) = self.auto_link_matchers.get_untracked() {
            let ctx = self.clone();
            let snapshot = current.clone();
            let generation = self.auto_link_gen.get_untracked().wrapping_add(1);
            self.auto_link_gen.set(generation);
            spawn(async move {
                let (linked, entries) =
                    auto_link_markdown_with_matchers_attrs(&snapshot, &custom_matchers).await;
                if ctx.auto_link_gen.get_untracked() != generation
                    || !ctx.auto_link_enabled.get_untracked()
                    || !ctx.is_editable()
                {
                    return;
                }
                let latest = ctx.markdown.get_untracked();
                if linked != snapshot.as_ref() {
                    let final_md = if latest == snapshot {
                        Some(linked)
                    } else if let Some(suffix) = latest.strip_prefix(snapshot.as_ref()) {
                        // User continued typing while async matcher ran: preserve suffix safely.
                        Some(format!("{linked}{suffix}"))
                    } else {
                        None
                    };
                    if let Some(final_md) = final_md {
                        let mut next_urls = ctx.auto_link_urls.get_untracked();
                        for (url, attrs_opt) in entries {
                            // Upstream custom matchers control attributes explicitly; default to same-tab
                            // when attributes are omitted.
                            let resolved = attrs_opt.unwrap_or_default();
                            ctx.set_link_attrs(&url, resolved);
                            let s: SharedString = url.into();
                            next_urls.retain(|u| u != &s);
                            next_urls.push(s);
                        }
                        let last_url = next_urls.last().cloned();
                        ctx.auto_link_urls.set(next_urls);
                        ctx.commit_markdown(final_md, true);
                        ctx.notify_auto_link(last_url);
                    }
                }
            });
            return;
        }
        let (linked, urls) = auto_link_markdown(&current);
        if linked != current.as_ref() {
            let mut next_urls = self.auto_link_urls.get_untracked();
            let default_attrs = if open_in_new_tab {
                new_tab_link_attributes()
            } else {
                AutoLinkAttributes::default()
            };
            for url in urls {
                self.set_link_attrs(&url, default_attrs.clone());
                let s: SharedString = url.into();
                next_urls.retain(|u| u != &s);
                next_urls.push(s);
            }
            let last_url = next_urls.last().cloned();
            self.auto_link_urls.set(next_urls);
            self.commit_markdown(linked, true);
            self.notify_auto_link(last_url);
        }
    }

    fn active_line(&self) -> String {
        let current = self.markdown.get();
        current.lines().last().unwrap_or("").to_owned()
    }

    fn active_block_kind(&self) -> BlockFormatKind {
        let line = self.active_line();
        let trimmed = line.trim_start();
        if trimmed.starts_with("### ") {
            BlockFormatKind::H3
        } else if trimmed.starts_with("## ") {
            BlockFormatKind::H2
        } else if trimmed.starts_with("# ") {
            BlockFormatKind::H1
        } else if trimmed.starts_with("> ") || trimmed == ">" {
            BlockFormatKind::Quote
        } else if trimmed.starts_with("- ") || trimmed.starts_with("* ") {
            BlockFormatKind::Bullet
        } else if let Some(dot) = trimmed.find(". ")
            && dot > 0
            && trimmed[..dot].chars().all(|c| c.is_ascii_digit())
        {
            BlockFormatKind::Number
        } else {
            BlockFormatKind::Paragraph
        }
    }

    fn has_active_inline(&self, kind: InlineFormatKind) -> bool {
        let line = self.active_line();
        let (_, body) = split_block_prefix(&line);
        let stripped = body.trim();
        if stripped.is_empty() {
            return false;
        }
        has_inline_wrapper(stripped, kind)
    }

    fn active_link_parts(&self) -> Option<(String, String)> {
        let line = self.active_line();
        let (_, _, label, url) = find_last_markdown_link(&line)?;
        Some((label, url))
    }

    fn has_active_link(&self) -> bool {
        self.active_link_parts().is_some()
    }

    fn toggle_inline(&self, kind: InlineFormatKind) {
        if !self.is_editable() {
            return;
        }
        let (open, close, sample) = match kind {
            InlineFormatKind::Bold => ("**", "**", "bold"),
            InlineFormatKind::Italic => ("*", "*", "italic"),
            InlineFormatKind::Underline => ("<u>", "</u>", "underlined"),
            InlineFormatKind::Strikethrough => ("~~", "~~", "strikethrough"),
            InlineFormatKind::Code => ("`", "`", "code"),
        };
        let current = self.markdown.get_untracked();
        let trimmed = current.trim_end();
        let next = if trimmed.is_empty() {
            format!("{open}{sample}{close}")
        } else {
            let mut lines: Vec<&str> = current.split('\n').collect();
            if let Some(last) = lines.last_mut() {
                let (prefix, body) = split_block_prefix(last);
                let t = body.trim();
                let updated_body = if t.is_empty() {
                    format!("{open}{sample}{close}")
                } else if has_inline_wrapper(t, kind) {
                    unwrap_inline_wrapper(t, kind)
                } else {
                    format!("{open}{t}{close}")
                };
                let updated = format!("{prefix}{updated_body}");
                let mut owned: Vec<String> = lines[..lines.len() - 1]
                    .iter()
                    .map(|s| (*s).to_owned())
                    .collect();
                owned.push(updated);
                owned.join("\n")
            } else {
                format!("{open}{sample}{close}")
            }
        };
        self.commit_markdown(next, true);
    }

    fn apply_block(&self, kind: BlockFormatKind) {
        if !self.is_editable() {
            return;
        }
        let current = self.markdown.get_untracked();
        let mut lines: Vec<String> = if current.is_empty() {
            vec![String::new()]
        } else {
            current.split('\n').map(ToOwned::to_owned).collect()
        };
        if let Some(last) = lines.last_mut() {
            let (_, stripped) = split_block_prefix(last);
            let stripped = stripped.to_owned();
            let prefix = match kind {
                BlockFormatKind::Paragraph => "",
                BlockFormatKind::H1 => "# ",
                BlockFormatKind::H2 => "## ",
                BlockFormatKind::H3 => "### ",
                BlockFormatKind::Quote => "> ",
                BlockFormatKind::Bullet => "- ",
                BlockFormatKind::Number => "1. ",
            };
            *last = format!("{prefix}{stripped}");
        }
        self.commit_markdown(lines.join("\n"), true);
    }

    fn insert_or_update_link(
        &self,
        url: &str,
        label: &str,
        open_in_new_tab: bool,
        replace_existing: bool,
    ) -> bool {
        if !self.is_editable() {
            return false;
        }
        let Some(safe) = sanitize_link_target(url) else {
            return false;
        };
        let attrs = if open_in_new_tab {
            new_tab_link_attributes()
        } else {
            AutoLinkAttributes::default()
        };
        self.set_link_attrs(&safe, attrs);

        let current = self.markdown.get_untracked();
        if replace_existing {
            let mut lines: Vec<String> = current.split('\n').map(ToOwned::to_owned).collect();
            if let Some(last) = lines.last_mut()
                && let Some((start, end, existing_label, _existing_url)) =
                    find_last_markdown_link(last)
            {
                let next_label = if label.trim().is_empty() {
                    existing_label
                } else {
                    label.trim().to_owned()
                };
                last.replace_range(start..end, &format!("[{next_label}]({safe})"));
                self.commit_markdown(lines.join("\n"), true);
                return true;
            }
        }

        let text_label = if label.trim().is_empty() {
            safe.as_str()
        } else {
            label.trim()
        };
        let snippet = format!("[{text_label}]({safe})");
        let next = if current.trim().is_empty() {
            snippet
        } else if current.ends_with([' ', '\n']) {
            format!("{current}{snippet}")
        } else {
            format!("{current} {snippet}")
        };
        self.commit_markdown(next, true);
        true
    }

    fn remove_last_link(&self) {
        if !self.is_editable() {
            return;
        }
        let current = self.markdown.get_untracked();
        let mut lines: Vec<String> = current.split('\n').map(ToOwned::to_owned).collect();
        if let Some(last) = lines.last_mut()
            && let Some((start, end, label, _url)) = find_last_markdown_link(last)
        {
            last.replace_range(start..end, &label);
            self.commit_markdown(lines.join("\n"), true);
        }
    }

    fn undo(&self) {
        if !self.is_editable() {
            return;
        }
        let mut prev_val = None;
        self.undo_stack.update(|stack| {
            prev_val = stack.pop();
        });
        if let Some(prev) = prev_val {
            let current = self.markdown.get_untracked();
            self.redo_stack.update(|stack| stack.push(current));
            self.markdown.set(prev.clone());
            let json: SharedString = self.to_editor_json(&prev).into();
            (self.emit_change)(json);
            self.sync_auto_link_presence(&prev);
        }
    }

    fn redo(&self) {
        if !self.is_editable() {
            return;
        }
        let mut next_val = None;
        self.redo_stack.update(|stack| {
            next_val = stack.pop();
        });
        if let Some(next) = next_val {
            let current = self.markdown.get_untracked();
            self.undo_stack.update(|stack| stack.push(current));
            self.markdown.set(next.clone());
            let json: SharedString = self.to_editor_json(&next).into();
            (self.emit_change)(json);
            self.sync_auto_link_presence(&next);
        }
    }
}

fn split_block_prefix(line: &str) -> (&str, &str) {
    let lead_len = line.len() - line.trim_start().len();
    let trimmed = &line[lead_len..];
    for pat in [
        "### ", "## ", "# ", "> ", "- [x] ", "- [X] ", "- [ ] ", "* [x] ", "* [X] ", "* [ ] ",
        "- ", "* ",
    ] {
        if trimmed.starts_with(pat) {
            let split_at = lead_len + pat.len();
            return (&line[..split_at], &line[split_at..]);
        }
    }
    if trimmed == ">" {
        return (line, "");
    }
    if let Some(dot) = trimmed.find(". ")
        && dot > 0
        && trimmed[..dot].chars().all(|c| c.is_ascii_digit())
    {
        let split_at = lead_len + dot + 2;
        return (&line[..split_at], &line[split_at..]);
    }
    (&line[..lead_len], trimmed)
}

fn has_single_unpaired_star(s: &str) -> bool {
    let bytes = s.as_bytes();
    let mut i = 0;
    while i < bytes.len() {
        if bytes[i] == b'*' {
            if bytes.get(i + 1) == Some(&b'*') {
                i += 2;
                continue;
            }
            return true;
        }
        i += 1;
    }
    false
}

fn has_inline_wrapper(stripped: &str, kind: InlineFormatKind) -> bool {
    match kind {
        InlineFormatKind::Bold => {
            if stripped.starts_with("***") && stripped.ends_with("***") && stripped.len() > 6 {
                let inner = &stripped[3..stripped.len() - 3];
                return !inner.contains("**");
            }
            stripped.starts_with("**")
                && stripped.ends_with("**")
                && stripped.len() > 4
                && !stripped[2..stripped.len() - 2].contains("**")
        }
        InlineFormatKind::Italic => {
            if stripped.starts_with("***") && stripped.ends_with("***") && stripped.len() > 6 {
                let inner = &stripped[3..stripped.len() - 3];
                return !inner.contains('*');
            }
            stripped.starts_with('*')
                && stripped.ends_with('*')
                && !stripped.starts_with("**")
                && !stripped.ends_with("**")
                && stripped.len() > 2
                && !has_single_unpaired_star(&stripped[1..stripped.len() - 1])
        }
        InlineFormatKind::Underline => {
            stripped.starts_with("<u>")
                && stripped.ends_with("</u>")
                && stripped.len() > 7
                && !stripped[3..stripped.len() - 4].contains("</u>")
        }
        InlineFormatKind::Strikethrough => {
            stripped.starts_with("~~")
                && stripped.ends_with("~~")
                && stripped.len() > 4
                && !stripped[2..stripped.len() - 2].contains("~~")
        }
        InlineFormatKind::Code => {
            stripped.starts_with('`')
                && stripped.ends_with('`')
                && stripped.len() > 2
                && !stripped[1..stripped.len() - 1].contains('`')
        }
    }
}

fn unwrap_inline_wrapper(stripped: &str, kind: InlineFormatKind) -> String {
    let (open_len, close_len) = match kind {
        InlineFormatKind::Bold => (2, 2),
        InlineFormatKind::Italic => (1, 1),
        InlineFormatKind::Underline => (3, 4),
        InlineFormatKind::Strikethrough => (2, 2),
        InlineFormatKind::Code => (1, 1),
    };
    if stripped.len() >= open_len + close_len {
        stripped[open_len..stripped.len() - close_len].to_owned()
    } else {
        stripped.to_owned()
    }
}

// =============================================================================
// Direct lossless Lexical JSON renderer for RichTextView
// =============================================================================

fn render_lexical_inline(node: &Value, plugins: &MarkdownPlugins, host: NodeId) -> AnyElement {
    let kind = node.get("type").and_then(Value::as_str).unwrap_or("");
    match kind {
        "text" | "code-highlight" => {
            let content = node.get("text").and_then(Value::as_str).unwrap_or("");
            let fmt = node.get("format").and_then(Value::as_u64).unwrap_or(0);
            let mut run = text(content.to_owned());
            if fmt & FORMAT_CODE != 0 {
                run = run
                    .font_family("monospace")
                    .bg(muted_surface)
                    .px(px(4.))
                    .rounded(theme::radius_inner);
            }
            if fmt & FORMAT_BOLD != 0 {
                run = run.font_weight(FontWeight::SEMIBOLD);
            }
            if fmt & FORMAT_ITALIC != 0 {
                run = run.italic();
            }
            if fmt & FORMAT_UNDERLINE != 0 {
                run = run.underline();
            }
            if fmt & FORMAT_STRIKETHROUGH != 0 {
                run = run.line_through().text_color(theme::secondary_foreground);
            }
            run.into_element()
        }
        "tab" => {
            let content = node.get("text").and_then(Value::as_str).unwrap_or("\t");
            text(content.to_owned()).into_element()
        }
        "linebreak" => text("\n").into_element(),
        "astryx-markdown-extension" => {
            if let Some(rendered) = render_lexical_extension(node, plugins, host) {
                return rendered;
            }
            let source = node
                .get("source")
                .and_then(Value::as_str)
                .unwrap_or("");
            return text(source.to_owned())
                .text_color(theme::foreground)
                .into_element();
        }
        "link" | "autolink" => {
            let raw_url = node.get("url").and_then(Value::as_str).unwrap_or("");
            let plain = serialize_plain_text(node);
            let children: Vec<AnyElement> = node
                .get("children")
                .and_then(Value::as_array)
                .map(|arr| {
                    arr.iter()
                        .map(|child| render_lexical_inline(child, plugins, host))
                        .collect()
                })
                .unwrap_or_default();
            let Some(safe_str) = sanitize_link_target(raw_url) else {
                return text("").children(children).into_element();
            };
            let safe_url: SharedString = safe_str.into();
            let target_attr = node
                .get("target")
                .and_then(Value::as_str)
                .map(ToOwned::to_owned);
            let href = safe_url.clone();
            view()
                .role(AccessibilityRole::Link)
                .focusable(true)
                .__link_href(Some(safe_url.clone()))
                .label(if plain.is_empty() {
                    safe_url.to_string()
                } else {
                    plain
                })
                .when_some(target_attr, |el, target| {
                    if target == "_blank" {
                        el.hint(local("Opens in a new tab", "在新标签页中打开"))
                    } else {
                        el
                    }
                })
                .align_text_bottom()
                .cursor(Cursor::Pointer)
                .focus_visible(|s| interaction::focus_ring_style(s, FocusRingTone::Accent))
                .on_press(move || {
                    let url = href.clone();
                    spawn(async move {
                        if nsh_core::open_url::check_url(&url).is_ok() {
                            let _ = open_url(url.to_string()).await;
                        }
                    });
                })
                .child(
                    text("")
                        .underline()
                        .text_color(theme::accent)
                        .children(children),
                )
                .into_element()
        }
        "list" => view().into_element(),
        _ => {
            let children: Vec<AnyElement> = node
                .get("children")
                .and_then(Value::as_array)
                .map(|arr| {
                    arr.iter()
                        .map(|child| render_lexical_inline(child, plugins, host))
                        .collect()
                })
                .unwrap_or_default();
            text("").children(children).into_element()
        }
    }
}

fn render_lexical_inline_children(
    node: &Value,
    plugins: &MarkdownPlugins,
    host: NodeId,
) -> Vec<AnyElement> {
    node.get("children")
        .and_then(Value::as_array)
        .map(|arr| {
            arr.iter()
                .filter(|ch| ch.get("type").and_then(Value::as_str) != Some("list"))
                .map(|child| render_lexical_inline(child, plugins, host))
                .collect()
        })
        .unwrap_or_default()
}

fn render_lexical_list(
    node: &Value,
    depth: usize,
    code_languages: Option<&MarkdownCodeLanguages>,
    plugins: &MarkdownPlugins,
    host: NodeId,
) -> AnyElement {
    let list_type = node
        .get("listType")
        .and_then(Value::as_str)
        .unwrap_or("bullet");
    let start = node.get("start").and_then(Value::as_u64).unwrap_or(1);
    let ordered = list_type == "number";
    let items = node
        .get("children")
        .and_then(Value::as_array)
        .cloned()
        .unwrap_or_default();
    let mut visible_idx = 0u64;
    let mut rows = Vec::new();
    for item in &items {
        let item_children = item
            .get("children")
            .and_then(Value::as_array)
            .cloned()
            .unwrap_or_default();
        let nested_lists: Vec<&Value> = item_children
            .iter()
            .filter(|ch| ch.get("type").and_then(Value::as_str) == Some("list"))
            .collect();
        let inline_nodes: Vec<&Value> = item_children
            .iter()
            .filter(|ch| ch.get("type").and_then(Value::as_str) != Some("list"))
            .collect();

        // Lexical sometimes wraps a nested list in its own listitem with no inline text.
        if inline_nodes.is_empty() && !nested_lists.is_empty() {
            for nested in nested_lists {
                rows.push(
                    view()
                        .ps(px(20.))
                        .w_full()
                        .child(render_lexical_list(
                            nested,
                            depth + 1,
                            code_languages,
                            plugins,
                            host,
                        ))
                        .into_element(),
                );
            }
            continue;
        }

        let marker: AnyElement = if list_type == "check" {
            let checked = item
                .get("checked")
                .and_then(Value::as_bool)
                .unwrap_or(false);
            let item_label: String = inline_nodes.iter().map(|n| serialize_plain_text(n)).collect();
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
                .when(checked, |b| {
                    b.child(icon("check").size(IconSize::Xsm).color(IconColor::Inherit))
                })
                .into_element()
        } else if ordered {
            let num = start + visible_idx;
            visible_idx += 1;
            text(format!("{num}."))
                .min_w(px(18.))
                .flex_shrink_0()
                .text_size(px(14.))
                .line_height(LineHeight::Points(px(20.)))
                .text_color(theme::foreground)
                .into_element()
        } else {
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

        let mut body_col = view().flex_1().min_w(px(0.)).gap(px(4.)).child(
            text("")
                .selectable(true)
                .text_size(px(14.))
                .line_height(LineHeight::Points(px(20.)))
                .text_color(theme::foreground)
                .children(
                    inline_nodes
                        .iter()
                        .map(|n| render_lexical_inline(n, plugins, host)),
                ),
        );
        for nested in nested_lists {
            body_col = body_col.child(
                view()
                    .ps(px(4.))
                    .w_full()
                    .child(render_lexical_list(
                            nested,
                            depth + 1,
                            code_languages,
                            plugins,
                            host,
                        )),
            );
        }

        rows.push(
            view()
                .web_element(WebElement::Li)
                .style_with(|s| inline_row(s, effective_rtl()))
                .items_start()
                .min_h(px(28.))
                .py(px(4.))
                .gap(px(8.))
                .child(marker)
                .child(body_col)
                .into_element(),
        );
    }

    view()
        .role(AccessibilityRole::List)
        .web_element(if ordered {
            WebElement::Ol
        } else {
            WebElement::Ul
        })
        .w_full()
        .children(rows)
        .into_element()
}

fn render_lexical_block(
    node: &Value,
    code_languages: Option<&MarkdownCodeLanguages>,
    plugins: &MarkdownPlugins,
    host: NodeId,
) -> AnyElement {
    let kind = node.get("type").and_then(Value::as_str).unwrap_or("");
    match kind {
        "heading" => {
            let level = match node.get("tag").and_then(Value::as_str).unwrap_or("h1") {
                "h1" => 1u32,
                "h2" => 2,
                "h3" => 3,
                "h4" => 4,
                "h5" => 5,
                _ => 6,
            };
            let (size, lh_mult, weight) = HeadingLevel::from(level).typography();
            let plain = serialize_plain_text(node);
            view()
                .role(AccessibilityRole::Header)
                .accessibility_level(level)
                .label(plain)
                .child(
                    text("")
                        .selectable(true)
                        .text_size(px(size))
                        .line_height(LineHeight::Multiple(lh_mult))
                        .font_weight(weight)
                        .text_color(theme::foreground)
                        .children(render_lexical_inline_children(node, plugins, host)),
                )
                .into_element()
        }
        "quote" => {
            let children = node
                .get("children")
                .and_then(Value::as_array)
                .cloned()
                .unwrap_or_default();
            let has_block_children = children.iter().any(|ch| {
                matches!(
                    ch.get("type").and_then(Value::as_str),
                    Some("paragraph" | "heading" | "list" | "quote" | "code" | "table")
                )
            });
            let mut body = view()
                .border_s(px(3.))
                .border_color(theme::border)
                .ps(px(12.))
                .py(px(2.))
                .gap(px(4.));
            if has_block_children {
                body = body.children(
                    children
                        .iter()
                        .map(|ch| render_lexical_block(ch, code_languages, plugins, host)),
                );
            } else {
                body = body.child(
                    text("")
                        .selectable(true)
                        .text_size(px(14.))
                        .line_height(LineHeight::Points(px(20.)))
                        .text_color(theme::secondary_foreground)
                        .children(render_lexical_inline_children(node, plugins, host)),
                );
            }
            body.into_element()
        }
        "code" => {
            let lang = node
                .get("language")
                .and_then(Value::as_str)
                .filter(|s| !s.is_empty())
                .map(ToOwned::to_owned);
            let code = serialize_plain_text(node);
            let block = nsh_base::text_view::CodeBlock::new(lang, code);
            super::markdown::render_fenced_code_block(&block, code_languages)
        }
        "list" => render_lexical_list(node, 0, code_languages, plugins, host),
        "table" => {
            let rows = node
                .get("children")
                .and_then(Value::as_array)
                .cloned()
                .unwrap_or_default();
            let col_count = rows
                .first()
                .and_then(|r| r.get("children").and_then(Value::as_array))
                .map_or(0, Vec::len);
            let min_width = px(96.0 * col_count.max(1) as f32);
            let overflows = signal(false);
            scroll()
                .horizontal()
                .min_w_0()
                .role(AccessibilityRole::Group)
                .label(local("Table", "表格"))
                .focusable(overflows)
                .focus_visible(|s| interaction::focus_ring_style(s, FocusRingTone::Accent))
                .on_layout(move |bounds: &Bounds<Points>| {
                    overflows.set(bounds.size.width < min_width);
                })
                .on_scroll(move |ev: &ScrollEvent| {
                    overflows.set(ev.content_size.width > ev.size.width);
                })
                .child(
                    view()
                        .role(AccessibilityRole::Table)
                        .w_full()
                        .min_w(min_width)
                        .border_l_1()
                        .border_t_1()
                        .border_color(theme::border)
                        .children(rows.iter().map(|row| {
                            let cells = row
                                .get("children")
                                .and_then(Value::as_array)
                                .cloned()
                                .unwrap_or_default();
                            view()
                                .flex_row()
                                .role(AccessibilityRole::Row)
                                .children(cells.iter().map(|cell| {
                                    let is_header = cell
                                        .get("headerState")
                                        .and_then(Value::as_u64)
                                        .unwrap_or(0)
                                        > 0;
                                    let cell_blocks = cell
                                        .get("children")
                                        .and_then(Value::as_array)
                                        .cloned()
                                        .unwrap_or_default();
                                    let mut cell_col = view().w_full().gap(px(4.));
                                    if cell_blocks.is_empty() {
                                        cell_col = cell_col.child(text(""));
                                    } else {
                                        for blk in &cell_blocks {
                                            cell_col = cell_col.child(
                                                text("")
                                                    .selectable(true)
                                                    .text_size(px(14.))
                                                    .line_height(LineHeight::Points(px(20.)))
                                                    .text_color(theme::foreground)
                                                    .when(is_header, |t| {
                                                        t.font_weight(FontWeight::SEMIBOLD)
                                                    })
                                                    .children(render_lexical_inline_children(blk, plugins, host)),
                                            );
                                        }
                                    }
                                    view()
                                        .role(if is_header {
                                            AccessibilityRole::ColumnHeader
                                        } else {
                                            AccessibilityRole::Cell
                                        })
                                        .flex_1()
                                        .min_w(px(96.))
                                        .px(px(10.))
                                        .py(px(6.))
                                        .border_r_1()
                                        .border_b_1()
                                        .border_color(theme::border)
                                        .when(is_header, |c| c.bg(theme::neutral))
                                        .child(cell_col)
                                }))
                        })),
                )
                .into_element()
        }
        "astryx-markdown-extension" => {
            if let Some(rendered) = render_lexical_extension(node, plugins, host) {
                rendered
            } else {
                let source = node
                    .get("source")
                    .and_then(Value::as_str)
                    .unwrap_or("");
                text(source.to_owned())
                    .text_color(theme::foreground)
                    .into_element()
            }
        }
        "horizontalrule" => divider().into_element(),
        _ => text("")
            .selectable(true)
            .text_size(px(14.))
            .line_height(LineHeight::Points(px(20.)))
            .text_color(theme::foreground)
            .children(render_lexical_inline_children(node, plugins, host))
            .into_element(),
    }
}


fn render_lexical_extension(
    node: &Value,
    plugins: &MarkdownPlugins,
    host: NodeId,
) -> Option<AnyElement> {
    let plugin_name = node.get("plugin").and_then(Value::as_str)?;
    let name = node.get("name").and_then(Value::as_str)?;
    let plugin = plugins
        .0
        .iter()
        .find(|plugin| plugin.name.as_ref() == plugin_name)?;
    let renderer = plugin.renderer_for(name)?;
    let extension = serde_json::json!({
        "type": "extension",
        "plugin": plugin_name,
        "name": name,
        "display": node.get("display").and_then(Value::as_str).unwrap_or("inline"),
        "source": node.get("source").and_then(Value::as_str).unwrap_or(""),
        "data": node.get("data").cloned().unwrap_or(Value::Null),
    });
    let identity = plugin.renderer_identity(name).unwrap_or(0);
    use std::hash::{Hash, Hasher};
    let mut hasher = std::collections::hash_map::DefaultHasher::new();
    serde_json::to_string(node).unwrap_or_default().hash(&mut hasher);
    let key = format!(
        "richtext-plugin-node:{plugin_name}:{name}:{identity}:{:x}",
        hasher.finish()
    );
    Some(
        renderer
            .render_snapshot(
                host,
                key,
                MarkdownExtensionProps {
                    node: extension,
                },
            )
            .into_element(),
    )
}

fn render_lexical_document(
    root_doc: &Value,
    code_languages: Option<&MarkdownCodeLanguages>,
    plugins: &MarkdownPlugins,
    host: NodeId,
) -> AnyElement {
    let blocks = root_doc["root"]["children"]
        .as_array()
        .cloned()
        .unwrap_or_default();
    view()
        .w_full()
        .gap(px(10.))
        .text_size(px(14.))
        .line_height(LineHeight::Points(px(20.)))
        .text_color(theme::foreground)
        .children(
            blocks
                .iter()
                .map(|blk| render_lexical_block(blk, code_languages, plugins, host)),
        )
        .into_element()
}

// =============================================================================
// RichTextView
// =============================================================================

#[derive(Clone, Debug, Event)]
pub enum RichTextViewEvent {
    #[args(event)]
    ParseError(SharedString),
}

#[derive(Clone, Debug, PartialEq, Props)]
pub struct RichTextViewProps {
    pub value: Prop<SharedString>,
    pub error_fallback: Prop<Option<NodeContent>>,
    #[prop(default)]
    pub code_languages: Prop<MarkdownCodeLanguages>,
    #[prop(default)]
    pub markdown_extensions: Prop<MarkdownPlugins>,
    pub plugins: Prop<Option<NodeContent>>,
    pub namespace: Prop<Option<SharedString>>,
    pub class_name: Prop<Option<SharedString>>,
    #[prop(default)]
    pub style: Prop<nsh_core::element::Style>,
}

#[component]
pub fn RichTextView(props: RichTextViewProps, cx: Scope<RichTextViewEvent>) -> impl IntoElement {
    let host = cx.__host();
    let last_reported = signal(Option::<SharedString>::None);

    let parsed = computed(move || {
        let raw = props.value.get();
        parse_editor_state_json(&raw)
    });

    effect(move || {
        let raw = props.value.get();
        match parse_editor_state_json(&raw) {
            Ok(_) => {
                last_reported.set(None);
            }
            Err(err) => {
                if last_reported.get_untracked().as_deref() != Some(raw.as_ref()) {
                    last_reported.set(Some(raw));
                    cx.emit(RichTextViewEvent::ParseError(err.into()));
                }
            }
        }
    });

    // Upstream RichTextView renders plain document content inside an unlabelled container
    // (no spurious role="region" landmark, no role="textbox").
    view()
        .app_class(props.class_name)
        .inline_style(props.style)
        .w_full()
        .text_color(theme::foreground)
        .child(dynamic(move || {
            let langs = props.code_languages.get();
            let langs_opt = (!langs.0.is_empty()).then_some(&langs);
            let plugins = props.markdown_extensions.get();
            match parsed.get() {
                Ok(doc) => render_lexical_document(&doc, langs_opt, &plugins, host),
                Err(_) => match props.error_fallback.get() {
                    Some(fallback) => fallback.render(host, "fallback"),
                    None => view().into_element(),
                },
            }
        }))
        .child(dynamic(move || {
            props
                .plugins
                .get()
                .map(|p| view().h(px(0.)).w(px(0.)).child(p.render(host, "plugins")))
        }))
}

// =============================================================================
// RichTextEditorHandle & RichTextEditor
// =============================================================================

#[class(interface)]
pub struct RichTextEditorHandle {
    commands: UiCommand<RichTextCommand>,
    snapshot: Arc<Mutex<RichTextSnapshot>>,
}

#[class]
impl RichTextEditorHandle {
    pub fn focus(&self) {
        self.commands.send(RichTextCommand::Focus);
    }

    pub fn clear(&self) {
        self.commands.send(RichTextCommand::Clear);
    }

    pub fn get_markdown(&self) -> String {
        self.snapshot
            .lock()
            .map(|s| s.markdown.clone())
            .unwrap_or_default()
    }

    pub fn get_json(&self) -> String {
        self.snapshot
            .lock()
            .map(|s| s.json.clone())
            .unwrap_or_else(|_| empty_editor_state_json())
    }

    pub fn get_text(&self) -> String {
        self.snapshot
            .lock()
            .map(|s| s.text.clone())
            .unwrap_or_default()
    }

    #[allow(non_snake_case)]
    pub fn getHTML(&self) -> String {
        self.snapshot
            .lock()
            .map(|s| s.html.clone())
            .unwrap_or_default()
    }
}

impl RichTextEditorHandle {
    pub fn get_html(&self) -> String {
        self.getHTML()
    }
}

#[derive(Clone, Debug, Event)]
pub enum RichTextEditorEvent {
    #[args(event)]
    Change(SharedString),
}

field_props! {
    RichTextEditorProps {
        pub value: Prop<Option<SharedString>>,
        pub default_value: Prop<Option<SharedString>>,
        pub placeholder: Prop<Option<SharedString>>,
        #[prop(default)]
        pub is_read_only: Prop<bool>,
        #[prop(default)]
        pub size: Prop<FieldSize>,
        pub min_height: Prop<Option<DefiniteLength>>,
        pub max_length: Prop<Option<u32>>,
        pub toolbar: Prop<Option<NodeContent>>,
        pub plugins: Prop<Option<NodeContent>>,
        #[prop(default)]
        pub show_preview: Prop<bool>,
        #[prop(default)]
        pub has_auto_focus: Prop<bool>,
        #[prop(default = true)]
        pub has_markdown_shortcuts: Prop<bool>,
        #[prop(default)]
        pub code_languages: Prop<MarkdownCodeLanguages>,
        #[prop(default)]
        pub markdown_extensions: Prop<MarkdownPlugins>,
        #[prop(alias = "tabOutHint")]
        pub tab_escape_hint: Prop<Option<SharedString>>,
        pub handle_ref: Prop<Option<ControlRef<RichTextEditorHandle>>>,
    }
}

#[component]
pub fn RichTextEditor(
    props: RichTextEditorProps,
    cx: Scope<RichTextEditorEvent>,
) -> impl IntoElement {
    let host = cx.__host();
    let field = props.field();
    let editor_ref = element_ref();
    let focused = signal(false);

    let decode_external = move |raw: &str| -> String {
        let trimmed = raw.trim();
        if !props.has_markdown_shortcuts.get_untracked()
            && trimmed.starts_with('{')
            && let Ok(plain) = editor_state_json_to_plain_text(trimmed)
        {
            return plain;
        }
        decode_initial_markdown(Some(raw))
    };

    let initial_md = props
        .value
        .get_untracked()
        .or_else(|| props.default_value.get_untracked())
        .map(|raw| decode_external(&raw))
        .unwrap_or_default();
    let markdown = signal(SharedString::from(initial_md));
    let undo_stack = signal(Vec::<SharedString>::new());
    let redo_stack = signal(Vec::<SharedString>::new());
    let auto_link_enabled = signal(false);
    let auto_link_new_tab = signal(true);
    let toolbar_new_tab_links = signal(true);
    let auto_link_matchers = signal(Option::<Vec<AutoLinkMatcher>>::None);
    let auto_link_urls = signal(Vec::<SharedString>::new());
    let last_auto_link_url = signal(Option::<SharedString>::None);
    let auto_link_gen = signal(0_u64);
    let link_attrs = Arc::new(Mutex::new(HashMap::<String, AutoLinkAttributes>::new()));
    let link_attrs_version = signal(0_u64);
    let auto_link_listener = Arc::new(Mutex::new(
        Option::<Arc<dyn Fn(Option<SharedString>, Option<SharedString>) + Send + Sync>>::None,
    ));
    let link_shortcut_handler = Arc::new(Mutex::new(Option::<Arc<dyn Fn() + Send + Sync>>::None));

    let pending_emitted_json =
        Arc::new(Mutex::new(std::collections::VecDeque::<SharedString>::new()));

    {
        let pending = pending_emitted_json.clone();
        effect(move || {
            if let Some(ext) = props.value.get() {
                // Skip echoing back any JSON this editor recently emitted in controlled mode
                // (JS onChange callbacks can flush asynchronously across rapid keystrokes),
                // preserving raw multiline buffers, trailing newlines, and hasMarkdownShortcuts=false.
                if let Ok(mut queue) = pending.lock() {
                    if let Some(idx) = queue
                        .iter()
                        .position(|emitted| emitted.as_ref() == ext.as_ref())
                    {
                        queue.drain(..=idx);
                        return;
                    }
                    queue.clear();
                }
                let decoded = decode_external(&ext);
                if markdown.get_untracked().as_ref() != decoded.as_str() {
                    markdown.set(decoded.into());
                }
            }
        });
    }

    let snapshot = Arc::new(Mutex::new(RichTextSnapshot::default()));
    {
        let snap = snapshot.clone();
        let attrs_map = link_attrs.clone();
        effect(move || {
            let md = markdown.get();
            let _ver = link_attrs_version.get();
            let default_new_tab = toolbar_new_tab_links.get();
            let shortcuts = props.has_markdown_shortcuts.get();
            let attrs_guard = attrs_map.lock().ok();
            let json = markdown_to_editor_state_json_with_link_attrs(
                &md,
                default_new_tab,
                attrs_guard.as_deref(),
                shortcuts,
            );
            let plain = editor_state_json_to_plain_text(&json).unwrap_or_else(|_| md.to_string());
            let html = editor_state_json_to_html(&json).unwrap_or_default();
            if let Ok(mut guard) = snap.lock() {
                guard.markdown = md.to_string();
                guard.json = json;
                guard.text = plain;
                guard.html = html;
            }
        });
    }

    let emit_change: Arc<dyn Fn(SharedString) + Send + Sync> = {
        let pending = pending_emitted_json.clone();
        Arc::new(move |json| {
            if let Ok(mut queue) = pending.lock() {
                if queue.len() >= 64 {
                    queue.pop_front();
                }
                queue.push_back(json.clone());
            }
            cx.emit(RichTextEditorEvent::Change(json));
        })
    };

    let focus_fn: Arc<dyn Fn() + Send + Sync> = {
        let r = editor_ref.clone();
        Arc::new(move || {
            if !props.is_disabled.get_untracked() && !props.is_read_only.get_untracked() {
                r.focus();
            }
        })
    };

    if props.has_auto_focus.get_untracked() {
        let focus_on_mount = focus_fn.clone();
        after_answer(move || focus_on_mount());
    }

    let ctx = RichTextEditorCtx {
        markdown,
        undo_stack,
        redo_stack,
        is_disabled: props.is_disabled,
        is_read_only: props.is_read_only,
        has_markdown_shortcuts: props.has_markdown_shortcuts,
        auto_link_enabled,
        auto_link_new_tab,
        toolbar_new_tab_links,
        auto_link_matchers,
        auto_link_urls,
        last_auto_link_url,
        auto_link_gen,
        link_attrs: link_attrs.clone(),
        link_attrs_version,
        auto_link_listener,
        link_shortcut_handler: link_shortcut_handler.clone(),
        emit_change: emit_change.clone(),
        focus_editor: focus_fn.clone(),
    };
    provide_context(ctx.clone());

    // Bind Cmd/Ctrl+K via keymap (`When::Always`, `for_focus: true`) so it fires even while the
    // native multiline input has keyboard focus on both Web and native/Headless hosts.
    {
        let shortcut_ref = link_shortcut_handler.clone();
        let ctx_key = ctx.clone();
        effect(move || {
            if !focused.get() || !ctx_key.is_editable_tracked() {
                return;
            }
            let opts = KeyOptions {
                when: When::Always,
                for_focus: true,
                ..Default::default()
            };
            let s1 = shortcut_ref.clone();
            on_key_with("cmd+k", opts, move |_| {
                if let Ok(guard) = s1.lock()
                    && let Some(handler) = guard.as_ref()
                {
                    handler();
                }
            });
            let s2 = shortcut_ref.clone();
            on_key_with("ctrl+k", opts, move |_| {
                if let Ok(guard) = s2.lock()
                    && let Some(handler) = guard.as_ref()
                {
                    handler();
                }
            });
        });
    }

    let cmd_ctx = ctx.clone();
    let commands = UiCommand::<RichTextCommand>::new(move |cmd| match cmd {
        RichTextCommand::Focus => (cmd_ctx.focus_editor)(),
        RichTextCommand::Clear => {
            if cmd_ctx.is_editable() {
                cmd_ctx.commit_markdown(String::new(), true);
            }
        }
    });
    ControlRef::install(props.handle_ref, move || RichTextEditorHandle {
        commands: commands.clone(),
        snapshot: snapshot.clone(),
    });

    let focus_entry = move || {
        if !props.is_disabled.get_untracked() && !props.is_read_only.get_untracked() {
            editor_ref.focus();
        }
    };

    // Upstream editorBody: paddingBlock 4px (sm/md) or 8px (lg)
    let padding_y = move || match props.size.get() {
        FieldSize::Lg => px(8.),
        FieldSize::Sm | FieldSize::Md => px(4.),
    };

    // Upstream default minHeight is 4.5rem (72px)
    let editor_min_h = move || match props.min_height.get() {
        Some(len) => Length::from(len),
        None => Length::from(px(DEFAULT_EDITOR_MIN_HEIGHT)),
    };

    let has_status_icon = move || {
        field.status.get().is_some() && field.placement.get() != FieldStatusPlacement::Detached
    };

    let ctx_change = ctx.clone();
    let ctx_blur = ctx.clone();
    let ctx_preview = ctx.clone();
    let ctx_count = ctx.clone();

    let frame = view()
        .rounded(theme::radius_element)
        .border_1()
        .border_color(move || {
            if focused.get() && field.status.get().is_none() {
                theme::accent()
            } else {
                field.status_color()
            }
        })
        .bg(control_surface)
        .text_color(control_foreground)
        .style_with(|s| theme::transition_surface(s, theme::MotionSpec::FAST))
        .hover(move |s| {
            s.inset_ring(move || {
                if focused.get() || !props.is_disabled.get() {
                    px(2.)
                } else {
                    px(0.)
                }
            })
            .inset_ring_color(move || {
                if focused.get() {
                    accent_muted()
                } else {
                    hover_inset_ring_color(field.status.get())
                }
            })
        })
        .focus_within(move |s| {
            s.border_color(move || {
                if field.status.get().is_some() {
                    field.status_color()
                } else {
                    theme::accent()
                }
            })
            .inset_ring(px(2.))
            .inset_ring_color(accent_muted)
        })
        .opacity(move || if props.is_disabled.get() { 0.5_f32 } else { 1. })
        .style_when(move || props.is_disabled.get(), |s| s.cursor(Cursor::Default))
        .overflow_hidden()
        .child(dynamic(move || {
            props.toolbar.get().map(|tb| {
                view()
                    .border_b(px(1.))
                    .border_color(theme::border)
                    .child(tb.render(host, "toolbar"))
            })
        }))
        .child(
            view()
                .relative()
                .py(padding_y)
                .style_with(move |s| {
                    let end_pad = if has_status_icon() { 32. } else { 8. };
                    if effective_rtl() {
                        s.pr(px(8.)).pl(px(end_pad))
                    } else {
                        s.pl(px(8.)).pr(px(end_pad))
                    }
                })
                .child(
                    input()
                        .element_ref(&editor_ref)
                        .multiline(true)
                        .label(move || field.name())
                        .accessibility_state(move || AccessibilityState {
                            invalid: field.invalid(),
                            disabled: props.is_disabled.get(),
                            ..Default::default()
                        })
                        .optional_accessibility_description(move || {
                            let base = field.description(None, props.is_read_only.get());
                            let editable = !props.is_disabled.get() && !props.is_read_only.get();
                            let hint = if !editable {
                                None
                            } else {
                                match props.tab_escape_hint.get() {
                                    Some(explicit) if explicit.trim().is_empty() => None,
                                    Some(explicit) => Some(explicit),
                                    None => Some(
                                        local(
                                            "Press Escape then Tab to move focus out of the editor.",
                                            "按 Escape 再按 Tab 可将焦点移出编辑器。",
                                        )
                                        .into(),
                                    ),
                                }
                            };
                            match (base, hint) {
                                (Some(b), Some(h)) => Some(format!("{b}. {h}").into()),
                                (Some(b), None) => Some(b),
                                (None, Some(h)) => Some(h),
                                (None, None) => None,
                            }
                        })
                        .disabled(props.is_disabled)
                        .readonly(move || props.is_disabled.get() || props.is_read_only.get())
                        .min_h(editor_min_h)
                        .w_full()
                        .text_size(super::field::body_input_font_size)
                        .text_color(move || {
                            if props.is_disabled.get() {
                                theme::text_disabled()
                            } else {
                                control_foreground()
                            }
                        })
                        .value(move || markdown.get().to_string())
                        .placeholder(move || {
                            props
                                .placeholder
                                .get()
                                .unwrap_or_else(|| local("Write something…", "请输入内容…").into())
                                .to_string()
                        })
                        .on_focus(move || focused.set(true))
                        .on_change(move |next: &str| {
                            if !ctx_change.is_editable() {
                                return;
                            }
                            ctx_change.commit_markdown(next.to_owned(), true);
                            ctx_change.apply_auto_link(true);
                        })
                        .on_blur(move || {
                            focused.set(false);
                            ctx_blur.apply_auto_link(false);
                        }),
                )
                .child(when(has_status_icon, move || {
                    view()
                        .absolute()
                        .top(px(8.))
                        .style_with(move |s| {
                            if effective_rtl() {
                                s.left(px(8.))
                            } else {
                                s.right(px(8.))
                            }
                        })
                        .z_index(1)
                        .pointer_events(PointerEvents::BoxNone)
                        .flex_row()
                        .items_center()
                        .child(field.indicator())
                })),
        )
        .child(when(
            move || props.show_preview.get(),
            move || {
                let ctx_p = ctx_preview.clone();
                view()
                    .border_t(px(1.))
                    .border_color(theme::border)
                    .px(px(10.))
                    .py(px(8.))
                    .child(
                        rich_text_view()
                            .code_languages(props.code_languages)
                            .markdown_extensions(props.markdown_extensions)
                            .value(move || {
                                let md = markdown.get();
                                let _ver = link_attrs_version.get();
                                SharedString::from(ctx_p.to_editor_json(&md))
                            }),
                    )
            },
        ))
        .child(dynamic(move || {
            props
                .plugins
                .get()
                .map(|p| view().h(px(0.)).w(px(0.)).child(p.render(host, "plugins")))
        }));

    let plain_char_count = computed(move || {
        let md = markdown.get();
        let _ver = link_attrs_version.get();
        let _shortcuts = props.has_markdown_shortcuts.get();
        let json = ctx_count.to_editor_json(&md);
        let plain = editor_state_json_to_plain_text(&json).unwrap_or_else(|_| md.to_string());
        plain.graphemes(true).count()
    });

    let control_with_counter = view().w_full().child(frame).child(when(
        move || props.max_length.get().is_some(),
        move || {
            let over_limit = move || {
                let limit = props.max_length.get().unwrap_or(0) as usize;
                plain_char_count.get() > limit
            };
            view()
                .flex_row()
                .justify_end()
                .mt(px(4.))
                .child(
                    text(move || {
                        let limit = props.max_length.get().unwrap_or(0);
                        let count = plain_char_count.get();
                        format!("{count} / {limit}")
                    })
                    .text_size(px(12.))
                    .text_color(move || {
                        if over_limit() {
                            theme::danger()
                        } else {
                            theme::secondary_foreground()
                        }
                    }),
                )
        },
    ));

    field.wrap(
        control_with_counter,
        focus_entry,
        None,
        FieldLabelIds::default(),
        host,
    )
}

// =============================================================================
// Bundled 16px SVG toolbar glyphs (from upstream RichTextEditorToolbar.tsx)
// =============================================================================

fn toolbar_svg_markup(name: &str) -> Option<&'static str> {
    match name {
        "bold" => Some(
            r#"<svg xmlns="http://www.w3.org/2000/svg" width="16" height="16" viewBox="0 0 24 24" fill="none"><path d="M6 4h7a4 4 0 0 1 0 8H6zM6 12h8a4 4 0 0 1 0 8H6z" stroke="currentColor" stroke-width="2" stroke-linejoin="round"/></svg>"#,
        ),
        "italic" => Some(
            r#"<svg xmlns="http://www.w3.org/2000/svg" width="16" height="16" viewBox="0 0 24 24" fill="none"><path d="M10 4h6M8 20h6M14 4l-4 16" stroke="currentColor" stroke-width="2" stroke-linecap="round"/></svg>"#,
        ),
        "underline" => Some(
            r#"<svg xmlns="http://www.w3.org/2000/svg" width="16" height="16" viewBox="0 0 24 24" fill="none"><path d="M6 4v6a6 6 0 0 0 12 0V4M5 21h14" stroke="currentColor" stroke-width="2" stroke-linecap="round"/></svg>"#,
        ),
        "strikethrough" => Some(
            r#"<svg xmlns="http://www.w3.org/2000/svg" width="16" height="16" viewBox="0 0 24 24" fill="none"><path d="M4 12h16M8 6a4 3 0 0 1 8 0M8 16a4 3 0 0 0 8 0" stroke="currentColor" stroke-width="2" stroke-linecap="round"/></svg>"#,
        ),
        "code" => Some(
            r#"<svg xmlns="http://www.w3.org/2000/svg" width="16" height="16" viewBox="0 0 24 24" fill="none"><path d="M9 8l-4 4 4 4M15 8l4 4-4 4" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"/></svg>"#,
        ),
        "link" => Some(
            r#"<svg xmlns="http://www.w3.org/2000/svg" width="16" height="16" viewBox="0 0 24 24" fill="none"><path d="M10 13a5 5 0 0 0 7 0l3-3a5 5 0 0 0-7-7l-1.5 1.5M14 11a5 5 0 0 0-7 0l-3 3a5 5 0 0 0 7 7l1.5-1.5" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"/></svg>"#,
        ),
        "quote" => Some(
            r#"<svg xmlns="http://www.w3.org/2000/svg" width="16" height="16" viewBox="0 0 24 24" fill="none"><path d="M6 17h3l2-4V7H5v6h3zM15 17h3l2-4V7h-6v6h3z" stroke="currentColor" stroke-width="2" stroke-linejoin="round"/></svg>"#,
        ),
        "bullet" => Some(
            r#"<svg xmlns="http://www.w3.org/2000/svg" width="16" height="16" viewBox="0 0 24 24" fill="none"><path d="M9 6h11M9 12h11M9 18h11" stroke="currentColor" stroke-width="2" stroke-linecap="round"/><circle cx="4.5" cy="6" r="1.5" fill="currentColor"/><circle cx="4.5" cy="12" r="1.5" fill="currentColor"/><circle cx="4.5" cy="18" r="1.5" fill="currentColor"/></svg>"#,
        ),
        "number" => Some(
            r#"<svg xmlns="http://www.w3.org/2000/svg" width="16" height="16" viewBox="0 0 24 24" fill="none"><path d="M10 6h10M10 12h10M10 18h10M4 4h1v4M3.5 8h2M3.5 11.2a1.2 1.2 0 0 1 2.2.7c0 .9-2.2 1.8-2.2 2.6h2.4M3.5 16.5h2.2l-1.1 1.4a1.2 1.2 0 1 1-1.1 1.6" stroke="currentColor" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round"/></svg>"#,
        ),
        "undo" => Some(
            r#"<svg xmlns="http://www.w3.org/2000/svg" width="16" height="16" viewBox="0 0 24 24" fill="none"><path d="M9 7L4 12l5 5M4 12h11a5 5 0 0 1 0 10" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"/></svg>"#,
        ),
        "redo" => Some(
            r#"<svg xmlns="http://www.w3.org/2000/svg" width="16" height="16" viewBox="0 0 24 24" fill="none"><path d="M15 7l5 5-5 5M20 12H9a5 5 0 0 0 0 10" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"/></svg>"#,
        ),
        _ => None,
    }
}

fn toolbar_glyph(name: &'static str, directional: bool) -> AnyElement {
    if let Some(markup) = toolbar_svg_markup(name) {
        let icon_el = svg(ImageSrc::svg_markup(markup))
            .size(px(16.))
            .flex_shrink_0()
            .accessibility_elements_hidden(true);
        if directional {
            view()
                .size(px(16.))
                .items_center()
                .justify_center()
                .flex_shrink_0()
                .accessibility_elements_hidden(true)
                .style_with(|s| if effective_rtl() { s.scale_x(-1.0) } else { s })
                .child(icon_el)
                .into_element()
        } else {
            icon_el.into_element()
        }
    } else {
        let label = match name {
            "paragraph" => "¶",
            "h1" => "H1",
            "h2" => "H2",
            "h3" => "H3",
            _ => name,
        };
        crate::text(label)
            .size(TextSize::Small)
            .weight(TextWeight::Bold)
            .into_element()
    }
}

// =============================================================================
// RichTextEditorToolbar
// =============================================================================

#[derive(Clone, Debug, PartialEq, Props)]
pub struct RichTextEditorToolbarProps {
    pub label: Prop<Option<SharedString>>,
    pub heading_levels: Prop<Option<Vec<SharedString>>>,
    #[prop(default = FieldSize::Sm)]
    pub size: Prop<FieldSize>,
    #[prop(default)]
    pub is_disabled: Prop<bool>,
    #[prop(default = true)]
    pub has_undo_redo: Prop<bool>,
    #[prop(default = true)]
    pub has_block_format: Prop<bool>,
    #[prop(default = true)]
    pub has_inline_format: Prop<bool>,
    #[prop(default = true)]
    pub has_link: Prop<bool>,
    pub prompt_for_url: Prop<Option<SyncCallbackProp<SharedString, Option<SharedString>>>>,
    #[prop(default = true)]
    pub has_new_tab_links: Prop<bool>,
    pub end_content: Prop<Option<NodeContent>>,
    pub class_name: Prop<Option<SharedString>>,
    #[prop(default)]
    pub style: Prop<nsh_core::element::Style>,
}

fn is_renderable_toolbar_node(content: &NodeContent) -> bool {
    match content {
        NodeContent::Empty => false,
        NodeContent::Bool(b) => *b,
        NodeContent::Text(s) => !s.is_empty(),
        NodeContent::List(items) => items.iter().any(is_renderable_toolbar_node),
        _ => true,
    }
}

#[component]
pub fn RichTextEditorToolbar(
    props: RichTextEditorToolbarProps,
    cx: Scope<NoEvent>,
) -> impl IntoElement {
    let host = cx.__host();
    let ctx = use_context::<RichTextEditorCtx>();
    let link_open = signal(false);
    let link_editing_existing = signal(false);
    let link_url = signal(SharedString::default());
    let link_label = signal(SharedString::default());
    let link_error = signal(false);
    let link_anchor_ref = element_ref();
    let link_url_input_ref = element_ref();

    let open_or_toggle_link = {
        let ctx_t = ctx.clone();
        let prompt_prop = props.prompt_for_url;
        let has_link_prop = props.has_link;
        let disabled_prop = props.is_disabled;
        let new_tab_prop = props.has_new_tab_links;
        move || {
            if !has_link_prop.get_untracked() || disabled_prop.get_untracked() {
                return;
            }
            let Some(editor) = ctx_t.clone() else {
                return;
            };
            if !editor.is_editable() {
                return;
            }
            if let Some(prompt) = prompt_prop.get_untracked() {
                if editor.has_active_link() {
                    editor.remove_last_link();
                    (editor.focus_editor)();
                    return;
                }
                let hint = SharedString::from(editor.active_line());
                let open_in_new_tab = new_tab_prop.get_untracked();
                spawn(async move {
                    if let Ok(Some(url)) = prompt.call(hint).await
                        && !url.trim().is_empty()
                    {
                        editor.insert_or_update_link(&url, "", open_in_new_tab, false);
                    }
                    (editor.focus_editor)();
                });
            } else if link_open.get_untracked() {
                link_open.set(false);
                (editor.focus_editor)();
            } else {
                if let Some((existing_label, existing_url)) = editor.active_link_parts() {
                    link_url.set(existing_url.into());
                    link_label.set(existing_label.into());
                    link_editing_existing.set(true);
                } else {
                    link_url.set(SharedString::default());
                    link_label.set(SharedString::default());
                    link_editing_existing.set(false);
                }
                link_error.set(false);
                link_open.set(true);
                after_answer(move || link_url_input_ref.focus());
            }
        }
    };

    if let Some(editor) = ctx.clone() {
        let e1 = editor.clone();
        effect(move || {
            e1.toolbar_new_tab_links.set(props.has_new_tab_links.get());
        });
        let trigger_shortcut = open_or_toggle_link.clone();
        let shortcut_fn: Arc<dyn Fn() + Send + Sync> = Arc::new(move || {
            trigger_shortcut();
        });
        if let Ok(mut guard) = editor.link_shortcut_handler.lock() {
            *guard = Some(shortcut_fn);
        }
        cleanup(move || {
            if let Ok(mut guard) = editor.link_shortcut_handler.lock() {
                *guard = None;
            }
        });
    }

    let toolbar_disabled = {
        let ctx = ctx.clone();
        move || {
            props.is_disabled.get()
                || ctx
                    .as_ref()
                    .is_some_and(|c| !c.is_editable_tracked())
        }
    };

    let btn_size = move || match props.size.get() {
        FieldSize::Sm => ButtonSize::Sm,
        FieldSize::Md => ButtonSize::Md,
        FieldSize::Lg => ButtonSize::Lg,
    };

    let toolbar_label = move || {
        props
            .label
            .get()
            .filter(|s| !s.trim().is_empty())
            .unwrap_or_else(|| local("Text formatting", "文本格式").into())
    };

    let can_undo_disabled = {
        let td = toolbar_disabled.clone();
        let ctx = ctx.clone();
        move || {
            td() || ctx
                .as_ref()
                .is_none_or(|c| c.undo_stack.with(|s| s.is_empty()))
        }
    };

    let can_redo_disabled = {
        let td = toolbar_disabled.clone();
        let ctx = ctx.clone();
        move || {
            td() || ctx
                .as_ref()
                .is_none_or(|c| c.redo_stack.with(|s| s.is_empty()))
        }
    };

    let current_block = {
        let ctx = ctx.clone();
        move || {
            ctx.as_ref()
                .map_or(BlockFormatKind::Paragraph, |c| c.active_block_kind())
        }
    };

    let block_options = move || {
        let levels = props.heading_levels.get().unwrap_or_else(|| {
            vec![
                SharedString::new_static("h1"),
                SharedString::new_static("h2"),
                SharedString::new_static("h3"),
            ]
        });
        let mut opts: Vec<SelectorItem> = vec![SelectorItem::Option(SelectorOptionData {
            value: SharedString::new_static("paragraph"),
            label: Some(local("Paragraph", "正文").into()),
            icon: Some(NodeContent::new(|| toolbar_glyph("paragraph", false))),
            ..Default::default()
        })];
        for level in levels {
            match level.as_ref() {
                "h1" => opts.push(SelectorItem::Option(SelectorOptionData {
                    value: SharedString::new_static("h1"),
                    label: Some(local("Heading 1", "一级标题").into()),
                    icon: Some(NodeContent::new(|| toolbar_glyph("h1", false))),
                    ..Default::default()
                })),
                "h2" => opts.push(SelectorItem::Option(SelectorOptionData {
                    value: SharedString::new_static("h2"),
                    label: Some(local("Heading 2", "二级标题").into()),
                    icon: Some(NodeContent::new(|| toolbar_glyph("h2", false))),
                    ..Default::default()
                })),
                "h3" => opts.push(SelectorItem::Option(SelectorOptionData {
                    value: SharedString::new_static("h3"),
                    label: Some(local("Heading 3", "三级标题").into()),
                    icon: Some(NodeContent::new(|| toolbar_glyph("h3", false))),
                    ..Default::default()
                })),
                _ => {}
            }
        }
        opts.push(SelectorItem::Option(SelectorOptionData {
            value: SharedString::new_static("bullet"),
            label: Some(local("Bulleted list", "无序列表").into()),
            icon: Some(NodeContent::new(|| toolbar_glyph("bullet", false))),
            ..Default::default()
        }));
        opts.push(SelectorItem::Option(SelectorOptionData {
            value: SharedString::new_static("number"),
            label: Some(local("Numbered list", "有序列表").into()),
            icon: Some(NodeContent::new(|| toolbar_glyph("number", false))),
            ..Default::default()
        }));
        opts.push(SelectorItem::Option(SelectorOptionData {
            value: SharedString::new_static("quote"),
            label: Some(local("Block quote", "引用").into()),
            icon: Some(NodeContent::new(|| toolbar_glyph("quote", false))),
            ..Default::default()
        }));
        opts
    };

    let ctx_undo = ctx.clone();
    let ctx_redo = ctx.clone();
    let ctx_block = ctx.clone();
    let ctx_inline = ctx.clone();
    let ctx_link = ctx.clone();
    let td_block = toolbar_disabled.clone();
    let td_inline = toolbar_disabled.clone();
    let td_link = toolbar_disabled.clone();

    let toolbar_actions = NodeContent::new(move || {
        let ctx_undo = ctx_undo.clone();
        let ctx_redo = ctx_redo.clone();
        let ctx_block = ctx_block.clone();
        let ctx_inline = ctx_inline.clone();
        let ctx_link = ctx_link.clone();
        let td_block = td_block.clone();
        let td_inline = td_inline.clone();
        let td_link = td_link.clone();
        let can_undo_disabled = can_undo_disabled.clone();
        let can_redo_disabled = can_redo_disabled.clone();
        let current_block = current_block.clone();

        let actions_row = view()
            .flex_row()
            .min_w(px(0.))
            .items_center()
            .gap(px(4.))
            .child(when(
                move || props.has_undo_redo.get(),
                move || {
                    let c1 = ctx_undo.clone();
                    let c2 = ctx_redo.clone();
                    let d1 = can_undo_disabled.clone();
                    let d2 = can_redo_disabled.clone();
                    view()
                        .flex_row()
                        .items_center()
                        .gap(px(2.))
                        .child(
                            icon_button(
                                local("Undo", "撤销"),
                                NodeContent::new(|| toolbar_glyph("undo", true)),
                            )
                            .variant(ButtonVariant::Ghost)
                            .size(move || Some(btn_size()))
                            .tooltip(Some(SharedString::from(local("Undo", "撤销"))))
                            .is_disabled(d1)
                            .on_click(move || {
                                if let Some(editor) = &c1 {
                                    editor.undo();
                                }
                            }),
                        )
                        .child(
                            icon_button(
                                local("Redo", "重做"),
                                NodeContent::new(|| toolbar_glyph("redo", true)),
                            )
                            .variant(ButtonVariant::Ghost)
                            .size(move || Some(btn_size()))
                            .tooltip(Some(SharedString::from(local("Redo", "重做"))))
                            .is_disabled(d2)
                            .on_click(move || {
                                if let Some(editor) = &c2 {
                                    editor.redo();
                                }
                            }),
                        )
                },
            ))
            .child(when(
                move || props.has_undo_redo.get() && props.has_block_format.get(),
                || {
                    view()
                        .h(px(20.))
                        .self_center()
                        .child(divider().orientation(Axis::Vertical))
                },
            ))
            .child(when(
                move || props.has_block_format.get(),
                move || {
                    let c_block = ctx_block.clone();
                    let td_sel = td_block.clone();
                    let td_cls = td_block.clone();
                    let cur = current_block.clone();
                    let cur_icon = current_block.clone();
                    view().flex_shrink_0().child(
                        selector(local("Block format", "段落格式"))
                            .is_label_hidden(true)
                            .variant(SelectorVariant::Ghost)
                            .size(props.size)
                            .control_class_name(move || {
                                Some(
                                    if td_cls() {
                                        "cursor-default"
                                    } else {
                                        "cursor-pointer"
                                    }
                                    .into(),
                                )
                            })
                            .value(move || Some(SharedString::new_static(cur().value())))
                            .options(block_options)
                            .start_icon(move || {
                                let name = cur_icon().icon_name();
                                Some(NodeContent::new(move || toolbar_glyph(name, false)))
                            })
                            .is_disabled(td_sel)
                            .on_change(SyncCallbackProp::sync(move |next: Option<SharedString>| {
                                if let (Some(editor), Some(val)) = (&c_block, next)
                                    && let Some(kind) = BlockFormatKind::from_value(val.as_ref())
                                {
                                    editor.apply_block(kind);
                                }
                            })),
                    )
                },
            ))
            .child(when(
                move || {
                    (props.has_block_format.get() || props.has_undo_redo.get())
                        && (props.has_inline_format.get() || props.has_link.get())
                },
                || {
                    view()
                        .h(px(20.))
                        .self_center()
                        .child(divider().orientation(Axis::Vertical))
                },
            ))
            .child(when(
                move || props.has_inline_format.get(),
                move || {
                    let mut group = view().flex_row().items_center().gap(px(2.));
                    for (icon_name, label, kind) in [
                        ("bold", local("Bold", "加粗"), InlineFormatKind::Bold),
                        ("italic", local("Italic", "斜体"), InlineFormatKind::Italic),
                        (
                            "underline",
                            local("Underline", "下划线"),
                            InlineFormatKind::Underline,
                        ),
                        (
                            "strikethrough",
                            local("Strikethrough", "删除线"),
                            InlineFormatKind::Strikethrough,
                        ),
                        ("code", local("Inline code", "行内代码"), InlineFormatKind::Code),
                    ] {
                        let c_press = ctx_inline.clone();
                        let c_active = ctx_inline.clone();
                        let d = td_inline.clone();
                        group = group.child(
                            toggle_button()
                                .label(label)
                                .icon(Some(NodeContent::new(move || {
                                    toolbar_glyph(icon_name, false)
                                })))
                                .size(move || Some(btn_size()))
                                .is_icon_only(true)
                                .is_pressed(move || {
                                    c_active
                                        .as_ref()
                                        .is_some_and(|e| e.has_active_inline(kind))
                                })
                                .is_disabled(d)
                                .on_pressed_change(SyncCallbackProp::sync(
                                    move |(_next, _ev): (bool, crate::ButtonClickEvent)| {
                                        if let Some(editor) = &c_press {
                                            editor.toggle_inline(kind);
                                        }
                                    },
                                )),
                        );
                    }
                    group
                },
            ))
            .child(when(move || props.has_link.get(), {
                let open_link = open_or_toggle_link.clone();
                move || {
                    let link_ctx_active = ctx_link.clone();
                    let d_link = td_link.clone();
                    let trigger_link = open_link.clone();

                    view().element_ref(&link_anchor_ref).child(
                        toggle_button()
                            .label(local("Insert link", "插入链接"))
                            .icon(Some(NodeContent::new(|| toolbar_glyph("link", false))))
                            .size(move || Some(btn_size()))
                            .is_icon_only(true)
                            .is_pressed(move || {
                                link_open.get()
                                    || link_ctx_active
                                        .as_ref()
                                        .is_some_and(|e| e.has_active_link())
                            })
                            .is_disabled(d_link)
                            .on_pressed_change(SyncCallbackProp::sync(
                                move |(_next, _ev): (bool, crate::ButtonClickEvent)| {
                                    trigger_link();
                                },
                            )),
                    )
                }
            }))
            .child(dynamic(move || {
                props
                    .end_content
                    .get()
                    .filter(is_renderable_toolbar_node)
                    .map(|end| {
                        let has_leading_groups = props.has_undo_redo.get()
                            || props.has_block_format.get()
                            || props.has_inline_format.get()
                            || props.has_link.get();
                        view()
                            .flex_row()
                            .items_center()
                            .gap(px(4.))
                            .when(has_leading_groups, |row| {
                                row.child(
                                    view()
                                        .h(px(20.))
                                        .self_center()
                                        .child(divider().orientation(Axis::Vertical)),
                                )
                            })
                            .child(end.with_host(host).render(host, "endContent"))
                    })
            }));
        overflow_viewport(ScrollableAreaAxis::Inline, actions_row)
            .style_with(|s| s.min_w(px(0.)).flex_1())
            .into_element()
    });

    let ctx_popover = ctx.clone();

    view()
        .app_class(props.class_name)
        .inline_style(props.style)
        .px(px(4.))
        .child(
            toolbar()
                .label(toolbar_label)
                .size(move || Some(btn_size()))
                .start_content(Some(toolbar_actions)),
        )
        // Rendered as a non-modal sibling of Toolbar (matching upstream RichTextEditorToolbar)
        // so the popover form's controls do not inherit Toolbar's roving ActionGroup.
        .child(when(
            move || props.has_link.get() && link_open.get(),
            move || {
                let c_apply = ctx_popover.clone();
                let c_apply_url = ctx_popover.clone();
                let c_apply_lbl = ctx_popover.clone();
                let c_rem = ctx_popover.clone();
                let c_cancel = ctx_popover.clone();
                let c_escape = ctx_popover.clone();
                let c_outside = ctx_popover.clone();
                let has_existing = link_editing_existing.get();

                let submit_link = move |editor_opt: &Option<RichTextEditorCtx>| {
                    let url = link_url.get_untracked();
                    let label = link_label.get_untracked();
                    if let Some(editor) = editor_opt {
                        if editor.insert_or_update_link(
                            &url,
                            &label,
                            props.has_new_tab_links.get_untracked(),
                            link_editing_existing.get_untracked(),
                        ) {
                            link_url.set(SharedString::default());
                            link_label.set(SharedString::default());
                            link_error.set(false);
                            link_open.set(false);
                            (editor.focus_editor)();
                        } else {
                            link_error.set(true);
                        }
                    }
                };

                overlay()
                    .anchor_content(&link_anchor_ref)
                    .placement(Placement::Bottom)
                    .align(Align::Start)
                    .offset(px(6.))
                    .on_cancel(move || {
                        link_open.set(false);
                        if let Some(editor) = &c_escape {
                            (editor.focus_editor)();
                        }
                    })
                    .on_press_outside(move |_: &Point<Points>| {
                        link_open.set(false);
                        if let Some(editor) = &c_outside {
                            (editor.focus_editor)();
                        }
                    })
                    .child(super::table::layer_content(move || {
                        let c_apply = c_apply.clone();
                        let c_apply_url = c_apply_url.clone();
                        let c_apply_lbl = c_apply_lbl.clone();
                        let c_rem = c_rem.clone();
                        let c_cancel = c_cancel.clone();
                        view()
                            .role(AccessibilityRole::Dialog)
                            .label(local("Insert link", "插入链接"))
                            .bg(theme::surface)
                            .text_color(theme::portal_foreground)
                            .border_1()
                            .border_color(theme::portal_border)
                            .rounded(theme::radius_container)
                            .p(px(10.))
                            .gap(px(8.))
                            .w(px(260.))
                            .child(
                                input()
                                    .element_ref(&link_url_input_ref)
                                    .label(local("Link URL", "链接地址"))
                                    .placeholder(local(
                                        "https://example.com",
                                        "https://example.com",
                                    ))
                                    .value(move || link_url.get().to_string())
                                    .h(px(30.))
                                    .px(px(8.))
                                    .rounded(theme::radius_inner)
                                    .border_1()
                                    .border_color(move || {
                                        if link_error.get() {
                                            theme::danger()
                                        } else {
                                            theme::portal_border()
                                        }
                                    })
                                    .text_color(theme::portal_foreground)
                                    .on_change(move |s: &str| {
                                        link_url.set(s.to_owned().into());
                                        link_error.set(false);
                                    })
                                    .on_submit(move |_: &str| submit_link(&c_apply_url)),
                            )
                            .child(
                                input()
                                    .label(local("Link text", "链接文本"))
                                    .placeholder(local("Optional label", "可选显示文本"))
                                    .value(move || link_label.get().to_string())
                                    .h(px(30.))
                                    .px(px(8.))
                                    .rounded(theme::radius_inner)
                                    .border_1()
                                    .border_color(theme::portal_border)
                                    .text_color(theme::portal_foreground)
                                    .on_change(move |s: &str| {
                                        link_label.set(s.to_owned().into());
                                    })
                                    .on_submit(move |_: &str| submit_link(&c_apply_lbl)),
                            )
                            .child(when(
                                move || link_error.get(),
                                || {
                                    text(local(
                                        "Enter a valid http, https, mailto, or tel URL",
                                        "请输入有效的链接地址",
                                    ))
                                    .size(px(12.))
                                    .text_color(theme::danger)
                                },
                            ))
                            .child(
                                view()
                                    .flex_row()
                                    .justify_end()
                                    .gap(px(6.))
                                    .when(has_existing, |row| {
                                        row.child(
                                            button(local("Remove", "移除"))
                                                .size(ButtonSize::Sm)
                                                .variant(ButtonVariant::Ghost)
                                                .on_click(move || {
                                                    if let Some(editor) = &c_rem {
                                                        editor.remove_last_link();
                                                        (editor.focus_editor)();
                                                    }
                                                    link_open.set(false);
                                                }),
                                        )
                                    })
                                    .child(
                                        button(local("Cancel", "取消"))
                                            .size(ButtonSize::Sm)
                                            .variant(ButtonVariant::Ghost)
                                            .on_click(move || {
                                                link_open.set(false);
                                                if let Some(editor) = &c_cancel {
                                                    (editor.focus_editor)();
                                                }
                                            }),
                                    )
                                    .child(
                                        button(local("Apply link", "应用链接"))
                                            .size(ButtonSize::Sm)
                                            .variant(ButtonVariant::Primary)
                                            .on_click(move || submit_link(&c_apply)),
                                    ),
                            )
                    }))
            },
        ))
}

// =============================================================================
// RichTextEditorAutoLinkPlugin
// =============================================================================

/// Callback invoked with `(url, prevUrl)` whenever auto-linking detects or clears a URL.
pub type AutoLinkChangeHandler = SyncCallbackProp<(Option<SharedString>, Option<SharedString>)>;

#[derive(Clone, Debug, PartialEq, Props)]
pub struct RichTextEditorAutoLinkPluginProps {
    #[prop(default = true)]
    pub is_enabled: Prop<bool>,
    #[prop(default = true)]
    pub open_in_new_tab: Prop<bool>,
    pub matchers: Prop<Option<Vec<AutoLinkMatcher>>>,
    pub on_change: Prop<Option<AutoLinkChangeHandler>>,
}

#[component]
pub fn RichTextEditorAutoLinkPlugin(props: RichTextEditorAutoLinkPluginProps) -> impl IntoElement {
    let ctx = use_context::<RichTextEditorCtx>();

    if let Some(editor) = ctx {
        let on_change_prop = props.on_change;
        let listener: Arc<dyn Fn(Option<SharedString>, Option<SharedString>) + Send + Sync> =
            Arc::new(move |url, prev_url| {
                if let Some(handler) = on_change_prop.get_untracked() {
                    let task = handler.call((url, prev_url));
                    spawn(async move {
                        let _ = task.await;
                    });
                }
            });
        let e1 = editor.clone();
        effect(move || {
            let enabled = props.is_enabled.get();
            let new_tab = props.open_in_new_tab.get();
            let custom_matchers = props.matchers.get();
            e1.auto_link_enabled.set(enabled);
            e1.auto_link_new_tab.set(new_tab);
            e1.auto_link_matchers.set(custom_matchers);
            if let Ok(mut guard) = e1.auto_link_listener.lock() {
                *guard = enabled.then(|| listener.clone());
            }
        });
        cleanup(move || {
            editor.auto_link_enabled.set(false);
            editor.auto_link_new_tab.set(true);
            editor.auto_link_matchers.set(None);
            if let Ok(mut guard) = editor.auto_link_listener.lock() {
                *guard = None;
            }
        });
    }

    view().w(px(0.)).h(px(0.))
}
