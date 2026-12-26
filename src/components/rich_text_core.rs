//! Serialized Lexical JSON <-> Markdown / HTML conversion, URL sanitization, and auto-linking.
use super::callback::SyncCallbackProp;
use nsh_core::prelude::*;
use regex::Regex;
use serde_json::{Map, Value, json};
use std::{collections::HashMap, sync::OnceLock};

pub(crate) const FORMAT_BOLD: u64 = 1;
pub(crate) const FORMAT_ITALIC: u64 = 2;
pub(crate) const FORMAT_STRIKETHROUGH: u64 = 4;
pub(crate) const FORMAT_UNDERLINE: u64 = 8;
pub(crate) const FORMAT_CODE: u64 = 16;

/// Attributes written onto links created to open in a new tab (`target="_blank"`, `rel="noopener noreferrer"`).
pub const NEW_TAB_LINK_ATTRIBUTES: (&str, &str) = ("_blank", "noopener noreferrer");

/// Stable icon registry keys used by `RichTextEditorToolbar` and `RichTextEditorSelectionToolbar`.
/// Matches upstream `RICHTEXT_ICON_KEYS`.
pub const RICHTEXT_ICON_KEYS: &[(&str, &str)] = &[
    ("bold", "richtext:bold"),
    ("italic", "richtext:italic"),
    ("underline", "richtext:underline"),
    ("strikethrough", "richtext:strikethrough"),
    ("code", "richtext:code"),
    ("link", "richtext:link"),
    ("paragraph", "richtext:paragraph"),
    ("h1", "richtext:h1"),
    ("h2", "richtext:h2"),
    ("h3", "richtext:h3"),
    ("quote", "richtext:quote"),
    ("bullet", "richtext:bullet"),
    ("number", "richtext:number"),
    ("undo", "richtext:undo"),
    ("redo", "richtext:redo"),
];

/// Maximum span exported for table cells (`colSpan` / `rowSpan`), matching HTML and upstream `MAX_SPAN`.
pub const MAX_TABLE_SPAN: usize = 1000;

/// Error returned when RichText cannot adopt a Markdown plugin extension.
/// Matches upstream `RichTextExtensionError`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RichTextExtensionError {
    pub plugin: String,
    pub capability: String,
    pub claimant: Option<String>,
}

impl RichTextExtensionError {
    pub fn new(
        plugin: impl Into<String>,
        capability: impl Into<String>,
        claimant: Option<impl Into<String>>,
    ) -> Self {
        Self {
            plugin: plugin.into(),
            capability: capability.into(),
            claimant: claimant.map(Into::into),
        }
    }
}

impl std::fmt::Display for RichTextExtensionError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match &self.claimant {
            None => write!(
                f,
                "RichText cannot adopt Markdown plugin \"{}\": RichText does not run its {}.",
                self.plugin, self.capability
            ),
            Some(claimant) => write!(
                f,
                "RichText cannot use Markdown plugin \"{}\" with {}: both claim its {}.",
                self.plugin, claimant, self.capability
            ),
        }
    }
}

impl std::error::Error for RichTextExtensionError {}

/// Returns the effective table cell span clamped to `1..=MAX_TABLE_SPAN`.
pub(crate) fn table_span_of(value: Option<&Value>) -> usize {
    let raw = value.and_then(|v| {
        v.as_u64().or_else(|| {
            v.as_f64()
                .filter(|f| f.is_finite() && *f > 1.0)
                .map(|f| f.floor() as u64)
        })
    });
    match raw {
        Some(n) if n > 1 => (n as usize).min(MAX_TABLE_SPAN),
        _ => 1,
    }
}

/// Returns whether a serialized node is an unlinked auto-link node.
pub(crate) fn is_unlinked_autolink_node(node: &Value) -> bool {
    node.get("type").and_then(Value::as_str) == Some("autolink")
        && node.get("isUnlinked").and_then(Value::as_bool) == Some(true)
}

#[derive(Clone, Debug, Default, PartialEq, Eq, JsObject)]
pub struct AutoLinkAttributes {
    #[prop(skip_none)]
    pub target: Option<SharedString>,
    #[prop(skip_none)]
    pub rel: Option<SharedString>,
}

/// Returns the standard new-tab link attributes (`target="_blank"`, `rel="noopener noreferrer"`).
pub fn new_tab_link_attributes() -> AutoLinkAttributes {
    AutoLinkAttributes {
        target: Some(SharedString::new_static(NEW_TAB_LINK_ATTRIBUTES.0)),
        rel: Some(SharedString::new_static(NEW_TAB_LINK_ATTRIBUTES.1)),
    }
}

/// Match returned by a custom `RichTextEditorAutoLinkPlugin` matcher.
#[derive(Clone, Debug, Default, PartialEq, JsObject)]
pub struct AutoLinkMatch {
    pub index: u32,
    pub length: u32,
    pub text: SharedString,
    pub url: SharedString,
    #[prop(skip_none)]
    pub attributes: Option<AutoLinkAttributes>,
}

/// Custom matcher function `(text: string) => AutoLinkMatch | null`.
pub type AutoLinkMatcher = SyncCallbackProp<SharedString, Option<AutoLinkMatch>>;

/// Default URL + email auto-link matchers matching upstream `DEFAULT_LINK_MATCHERS`.
pub fn default_link_matchers() -> Vec<AutoLinkMatcher> {
    vec![
        SyncCallbackProp::sync(|text: SharedString| {
            let m = url_matcher_re().find(text.as_ref())?;
            let raw = m.as_str();
            let url = sanitize_url(raw);
            if !validate_url(&url) {
                return None;
            }
            Some(AutoLinkMatch {
                index: text[..m.start()].encode_utf16().count() as u32,
                length: raw.encode_utf16().count() as u32,
                text: raw.to_owned().into(),
                url: url.into(),
                attributes: Some(new_tab_link_attributes()),
            })
        }),
        SyncCallbackProp::sync(|text: SharedString| {
            let m = email_matcher_re().find(text.as_ref())?;
            let raw = m.as_str();
            let url = format!("mailto:{raw}");
            if !validate_url(&url) {
                return None;
            }
            Some(AutoLinkMatch {
                index: text[..m.start()].encode_utf16().count() as u32,
                length: raw.encode_utf16().count() as u32,
                text: raw.to_owned().into(),
                url: url.into(),
                attributes: Some(new_tab_link_attributes()),
            })
        }),
    ]
}

fn has_scheme_re() -> &'static Regex {
    static RE: OnceLock<Regex> = OnceLock::new();
    RE.get_or_init(|| Regex::new(r"(?i)^[a-z][a-z0-9+.-]*:").unwrap())
}

fn host_with_port_re() -> &'static Regex {
    static RE: OnceLock<Regex> = OnceLock::new();
    RE.get_or_init(|| {
        Regex::new(r"(?i)^(?:localhost|[a-z0-9-]+(?:\.[a-z0-9-]+)+):\d{1,5}(?:[/?#]|$)").unwrap()
    })
}

fn url_matcher_re() -> &'static Regex {
    static RE: OnceLock<Regex> = OnceLock::new();
    RE.get_or_init(|| {
        Regex::new(r"(?:https?://(?:www\.)?|www\.)[-a-zA-Z0-9@:%._+~#=]{1,256}\.[a-zA-Z0-9()]{1,6}\b[-a-zA-Z0-9()@:%_+.~#?&/=]*").unwrap()
    })
}

fn email_matcher_re() -> &'static Regex {
    static RE: OnceLock<Regex> = OnceLock::new();
    RE.get_or_init(|| {
        Regex::new(r"\b[a-zA-Z0-9._%+-]+@[a-zA-Z0-9-]+(?:\.[a-zA-Z0-9-]+)+\b").unwrap()
    })
}

fn with_default_scheme(url: &str) -> String {
    if has_scheme_re().is_match(url) && !host_with_port_re().is_match(url) {
        url.to_owned()
    } else {
        format!("https://{url}")
    }
}

fn parse_safe_url(url: &str) -> Option<String> {
    let trimmed = url.trim();
    if trimmed.is_empty() || trimmed.chars().any(|c| c.is_control() || c.is_whitespace()) {
        return None;
    }
    let candidate = with_default_scheme(trimmed);
    let colon = candidate.find(':')?;
    let scheme = candidate[..colon].to_ascii_lowercase();
    match scheme.as_str() {
        "http" | "https" => {
            let rest = candidate.get(colon + 1..)?;
            let after_slashes = rest.strip_prefix("//")?;
            let host = after_slashes.split(['/', '?', '#']).next().unwrap_or("");
            if host.is_empty() || host.starts_with('.') || host.ends_with('.') {
                return None;
            }
            Some(candidate)
        }
        "mailto" => {
            let addr = candidate.get(colon + 1..)?;
            if addr.contains('@') && !addr.starts_with('@') && !addr.ends_with('@') {
                Some(candidate)
            } else {
                None
            }
        }
        "tel" => {
            let num = candidate.get(colon + 1..)?;
            if !num.is_empty() && num.chars().any(|c| c.is_ascii_digit()) {
                Some(candidate)
            } else {
                None
            }
        }
        _ => None,
    }
}

pub fn sanitize_url(url: &str) -> String {
    parse_safe_url(url).unwrap_or_else(|| "about:blank".to_owned())
}

pub fn validate_url(url: &str) -> bool {
    parse_safe_url(url).is_some()
}

/// Whether a stored link may be opened directly from the editor: its address explicitly names one
/// of the safe schemes (`http`, `https`, `mailto`, `tel`). Matches upstream `isOpenableUrl`.
pub fn is_openable_url(url: &str) -> bool {
    let trimmed = url.trim();
    has_scheme_re().is_match(trimmed) && validate_url(trimmed)
}

/// The address as shown in the link popover: strips `http://` / `https://` and any single trailing
/// slash. Matches upstream `displayUrl`.
pub fn display_url(url: &str) -> String {
    let lower = url.to_ascii_lowercase();
    let without_scheme = if lower.starts_with("https://") {
        &url[8..]
    } else if lower.starts_with("http://") {
        &url[7..]
    } else {
        url
    };
    without_scheme
        .strip_suffix('/')
        .unwrap_or(without_scheme)
        .to_owned()
}

/// Converts an entered address under the link rules, returning `None` when refused.
/// Matches upstream `toLinkHref`.
pub fn to_link_href(entered: &str) -> Option<String> {
    let trimmed = entered.trim();
    if trimmed.is_empty() {
        return None;
    }
    let href = sanitize_url(trimmed);
    if href == "about:blank" {
        None
    } else {
        Some(href)
    }
}

/// Whether `url` is a safe absolute URL (`http`/`https`/`mailto`/`tel`) OR a safe relative
/// link target (`/path`, `./path`, `../path`, `#anchor`, `?query`, `issues/7`), matching
/// upstream `isAllowedLinkTarget`. Rejects executable schemes (`javascript:`, `data:`, `vbscript:`)
/// and protocol-relative URLs (`//evil.example`).
pub fn is_allowed_link_target(url: &str) -> bool {
    sanitize_link_target(url).is_some()
}

pub fn sanitize_link_target(url: &str) -> Option<String> {
    let trimmed = url.trim();
    if trimmed.is_empty() || trimmed.chars().any(|c| c.is_control() || c.is_whitespace() || c == '\\') {
        return None;
    }
    // Protocol-relative URLs (`//host`) are not safe relative paths.
    if trimmed.starts_with("//") {
        return None;
    }
    if trimmed.starts_with('/')
        || trimmed.starts_with("./")
        || trimmed.starts_with("../")
        || trimmed.starts_with('#')
        || trimmed.starts_with('?')
    {
        return Some(trimmed.to_owned());
    }
    if has_scheme_re().is_match(trimmed) && !host_with_port_re().is_match(trimmed) {
        return parse_safe_url(trimmed);
    }
    // Check if the leading segment looks like a domain/host (has a dot or `localhost:port`).
    let first_seg = trimmed.split(['/', '?', '#']).next().unwrap_or("");
    if first_seg.contains('.') || host_with_port_re().is_match(trimmed) {
        return parse_safe_url(trimmed);
    }
    // Otherwise treat as a safe relative path (e.g. `issues/7`), provided no colon precedes `/`.
    if !first_seg.contains(':') {
        return Some(trimmed.to_owned());
    }
    None
}

pub fn empty_editor_state_json() -> String {
    json!({
        "root": {
            "children": [{
                "children": [],
                "direction": null,
                "format": "",
                "indent": 0,
                "type": "paragraph",
                "version": 1
            }],
            "direction": null,
            "format": "",
            "indent": 0,
            "type": "root",
            "version": 1
        }
    })
    .to_string()
}

fn text_node(text: &str, format: u64) -> Value {
    json!({
        "detail": 0,
        "format": format,
        "mode": "normal",
        "style": "",
        "text": text,
        "type": "text",
        "version": 1
    })
}

fn link_node_with_attrs(
    url: &str,
    children: Vec<Value>,
    default_open_in_new_tab: bool,
    per_link_attrs: Option<&HashMap<String, AutoLinkAttributes>>,
) -> Value {
    let safe_url = sanitize_link_target(url).unwrap_or_else(|| "about:blank".to_owned());
    let (target, rel) = if let Some(attrs) = per_link_attrs.and_then(|m| m.get(&safe_url).or_else(|| m.get(url))) {
        (
            attrs
                .target
                .as_ref()
                .map_or(Value::Null, |t| Value::String(t.to_string())),
            attrs
                .rel
                .as_ref()
                .map_or(Value::Null, |r| Value::String(r.to_string())),
        )
    } else if default_open_in_new_tab {
        (
            Value::String(NEW_TAB_LINK_ATTRIBUTES.0.to_owned()),
            Value::String(NEW_TAB_LINK_ATTRIBUTES.1.to_owned()),
        )
    } else {
        (Value::Null, Value::Null)
    };
    json!({
        "children": children,
        "direction": "ltr",
        "format": "",
        "indent": 0,
        "rel": rel,
        "target": target,
        "title": null,
        "type": "link",
        "url": safe_url,
        "version": 1
    })
}

/// Scans a Markdown link `[label](url)` starting at byte 0 of `rest`, handling nested
/// `[...]` inside the label and balanced `(...)` inside the destination URL.
/// Returns `(label_slice, url_slice, total_consumed_bytes)`.
pub(crate) fn scan_markdown_link(rest: &str) -> Option<(&str, &str, usize)> {
    if !rest.starts_with('[') {
        return None;
    }
    let bytes = rest.as_bytes();
    let mut bracket_depth = 0usize;
    let mut close_bracket = None;
    let mut i = 0;
    while i < bytes.len() {
        match bytes[i] {
            b'\\' if i + 1 < bytes.len() => i += 2,
            b'[' => {
                bracket_depth += 1;
                i += 1;
            }
            b']' => {
                bracket_depth = bracket_depth.saturating_sub(1);
                if bracket_depth == 0 {
                    close_bracket = Some(i);
                    break;
                }
                i += 1;
            }
            _ => i += 1,
        }
    }
    let cb = close_bracket?;
    if bytes.get(cb + 1) != Some(&b'(') {
        return None;
    }
    let url_start = cb + 2;
    let mut paren_depth = 1usize;
    let mut j = url_start;
    while j < bytes.len() {
        match bytes[j] {
            b'\\' if j + 1 < bytes.len() => j += 2,
            b'(' => {
                paren_depth += 1;
                j += 1;
            }
            b')' => {
                paren_depth -= 1;
                if paren_depth == 0 {
                    let label = &rest[1..cb];
                    let url = &rest[url_start..j];
                    return Some((label, url, j + 1));
                }
                j += 1;
            }
            _ => j += 1,
        }
    }
    None
}

/// Finds the last complete Markdown link `[label](url)` on a single line (skipping inline code
/// spans), returning `(start_byte, end_byte, label, url)`.
pub(crate) fn find_last_markdown_link(line: &str) -> Option<(usize, usize, String, String)> {
    let mut last = None;
    let mut i = 0;
    while i < line.len() {
        let rest = &line[i..];
        if rest.starts_with('`')
            && let Some(end) = rest[1..].find('`')
        {
            i += 1 + end + 1;
            continue;
        }
        if let Some((label, url, consumed)) = scan_markdown_link(rest) {
            if is_allowed_link_target(url) {
                last = Some((i, i + consumed, label.to_owned(), url.to_owned()));
            }
            i += consumed;
            continue;
        }
        let ch = rest.chars().next().unwrap();
        i += ch.len_utf8();
    }
    last
}

/// Finds the Markdown link `[label](url)` containing `cursor_utf16` (inclusive bounds), skipping
/// inline code spans. Returns `(start_byte, end_byte, label, url)`.
pub(crate) fn find_markdown_link_at_utf16(
    line: &str,
    cursor_utf16: usize,
) -> Option<(usize, usize, String, String)> {
    let mut i = 0;
    while i < line.len() {
        let rest = &line[i..];
        if rest.starts_with('`')
            && let Some(end) = rest[1..].find('`')
        {
            i += 1 + end + 1;
            continue;
        }
        if let Some((label, url, consumed)) = scan_markdown_link(rest) {
            let start_u16 = line[..i].encode_utf16().count();
            let end_u16 = start_u16 + rest[..consumed].encode_utf16().count();
            if cursor_utf16 >= start_u16 && cursor_utf16 <= end_u16 && is_allowed_link_target(url) {
                return Some((i, i + consumed, label.to_owned(), url.to_owned()));
            }
            i += consumed;
            continue;
        }
        let ch = rest.chars().next().unwrap();
        i += ch.len_utf8();
    }
    None
}

/// Finds a plain URL or email span in `line` containing `cursor_utf16`, skipping existing Markdown
/// links and inline code spans. Returns `(start_byte, end_byte, text)`.
pub(crate) fn find_plain_autolink_at_utf16(
    line: &str,
    cursor_utf16: usize,
) -> Option<(usize, usize, String)> {
    let mut i = 0;
    while i < line.len() {
        let rest = &line[i..];
        if let Some((_, _, consumed)) = scan_markdown_link(rest) {
            i += consumed;
            continue;
        }
        if rest.starts_with('`')
            && let Some(end) = rest[1..].find('`')
        {
            i += 1 + end + 1;
            continue;
        }
        let url_m = url_matcher_re().find(rest);
        let email_m = email_matcher_re().find(rest);
        let next = match (url_m, email_m) {
            (Some(u), Some(e)) => {
                if u.start() <= e.start() {
                    Some(u)
                } else {
                    Some(e)
                }
            }
            (Some(u), None) => Some(u),
            (None, Some(e)) => Some(e),
            (None, None) => None,
        };
        if let Some(m) = next
            && m.start() == 0
        {
            let raw = m.as_str();
            let start_u16 = line[..i].encode_utf16().count();
            let end_u16 = start_u16 + raw.encode_utf16().count();
            if cursor_utf16 >= start_u16 && cursor_utf16 <= end_u16 {
                return Some((i, i + m.end(), raw.to_owned()));
            }
            i += m.end();
            continue;
        }
        let ch = rest.chars().next().unwrap();
        i += ch.len_utf8();
    }
    None
}

/// Collects text contents of any `autolink` nodes marked `isUnlinked: true` in a Lexical state JSON.
pub(crate) fn collect_unlinked_autolink_texts(node: &Value, out: &mut Vec<String>) {
    if let Some(root) = node.get("root") {
        collect_unlinked_autolink_texts(root, out);
    }
    if is_unlinked_autolink_node(node) {
        let text = serialize_plain_text(node);
        if !text.is_empty() {
            out.push(text);
        }
        return;
    }
    if let Some(children) = node.get("children").and_then(Value::as_array) {
        for child in children {
            collect_unlinked_autolink_texts(child, out);
        }
    }
}

/// Unwraps refused links (those failing `is_allowed_link_target`) into plain children and marks
/// refused autolinks as unlinked with an empty URL, matching upstream `refusedLinksExtension`.
pub(crate) fn unwrap_refused_links_in_value(node: &mut Value) {
    if let Some(root) = node.get_mut("root") {
        unwrap_refused_links_in_value(root);
    }
    if let Some(children) = node.get_mut("children").and_then(Value::as_array_mut) {
        let mut next_children = Vec::with_capacity(children.len());
        for mut child in children.drain(..) {
            let kind = child
                .get("type")
                .and_then(Value::as_str)
                .unwrap_or("")
                .to_owned();
            match kind.as_str() {
                "link" => {
                    unwrap_refused_links_in_value(&mut child);
                    let url = child.get("url").and_then(Value::as_str).unwrap_or("");
                    if is_allowed_link_target(url) {
                        next_children.push(child);
                    } else if let Some(inner) =
                        child.get_mut("children").and_then(Value::as_array_mut)
                    {
                        next_children.append(inner);
                    }
                }
                "autolink" => {
                    unwrap_refused_links_in_value(&mut child);
                    let url = child.get("url").and_then(Value::as_str).unwrap_or("");
                    let already_unlinked = is_unlinked_autolink_node(&child);
                    if already_unlinked || !is_allowed_link_target(url) {
                        if let Some(obj) = child.as_object_mut() {
                            obj.insert("isUnlinked".into(), json!(true));
                            obj.insert("url".into(), json!(""));
                        }
                    }
                    next_children.push(child);
                }
                _ => {
                    unwrap_refused_links_in_value(&mut child);
                    next_children.push(child);
                }
            }
        }
        *children = next_children;
    }
}

struct TableGridSlot<'a> {
    cell: &'a Value,
    is_origin: bool,
}

/// Lays out a Lexical `table` node onto its grid, bounding spans so a huge span stays cheap and
/// matching upstream `markdownTable.ts`'s `$tableGrid`.
fn table_grid<'a>(table: &'a Value) -> (Vec<Vec<Option<TableGridSlot<'a>>>>, usize) {
    let rows: Vec<&Value> = table
        .get("children")
        .and_then(Value::as_array)
        .map(|arr| {
            arr.iter()
                .filter(|r| {
                    matches!(r.get("type").and_then(Value::as_str), Some("tablerow") | None)
                        && r.get("children").and_then(Value::as_array).is_some()
                })
                .collect()
        })
        .unwrap_or_default();
    let cells_of: Vec<Vec<&Value>> = rows
        .iter()
        .map(|row| {
            row.get("children")
                .and_then(Value::as_array)
                .map(|arr| {
                    arr.iter()
                        .filter(|c| {
                            matches!(
                                c.get("type").and_then(Value::as_str),
                                Some("tablecell") | None
                            )
                        })
                        .collect()
                })
                .unwrap_or_default()
        })
        .collect();
    let max_cells = cells_of.iter().map(Vec::len).max().unwrap_or(0);
    let width = MAX_TABLE_SPAN + max_cells;
    let mut grid: Vec<Vec<Option<TableGridSlot<'a>>>> = (0..rows.len()).map(|_| Vec::new()).collect();

    for (row_index, cells) in cells_of.iter().enumerate() {
        let mut column = 0usize;
        for (cell_index, cell) in cells.iter().enumerate() {
            while grid[row_index].get(column).is_some_and(Option::is_some) {
                column += 1;
            }
            let later_cells = cells.len() - cell_index - 1;
            let max_col_span = width.saturating_sub(column).saturating_sub(later_cells).max(1);
            let col_span = table_span_of(cell.get("colSpan")).min(max_col_span).max(1);
            let row_span = table_span_of(cell.get("rowSpan"))
                .min(rows.len() - row_index)
                .max(1);
            for row_offset in 0..row_span {
                let target_row = &mut grid[row_index + row_offset];
                let needed = column + col_span;
                if target_row.len() < needed {
                    target_row.resize_with(needed, || None);
                }
                for col_offset in 0..col_span {
                    target_row[column + col_offset] = Some(TableGridSlot {
                        cell,
                        is_origin: row_offset == 0 && col_offset == 0,
                    });
                }
            }
            column += col_span;
        }
    }

    let columns = grid.iter().map(Vec::len).max().unwrap_or(0);
    (grid, columns)
}

fn empty_table_cell(header_state: u64) -> Value {
    json!({
        "type": "tablecell",
        "headerState": header_state,
        "colSpan": 1,
        "rowSpan": 1,
        "children": [{
            "type": "paragraph",
            "direction": "ltr",
            "format": "",
            "indent": 0,
            "version": 1,
            "children": []
        }],
        "direction": "ltr",
        "format": "",
        "indent": 0,
        "version": 1
    })
}

/// Splits merged cells (`colSpan > 1` or `rowSpan > 1`) into single cells when `has_cell_merge` is
/// `false`. Leaves tables untouched when `has_cell_merge` is `true`.
pub(crate) fn split_merged_table_cells_in_value(node: &mut Value) {
    if let Some(root) = node.get_mut("root") {
        split_merged_table_cells_in_value(root);
    }
    let is_table = node.get("type").and_then(Value::as_str) == Some("table");
    if is_table {
        let (grid, columns) = table_grid(node);
        if columns > 0 {
            let existing_rows = node
                .get("children")
                .and_then(Value::as_array)
                .cloned()
                .unwrap_or_default();
            let new_rows: Vec<Value> = grid
                .into_iter()
                .enumerate()
                .map(|(row_idx, row_slots)| {
                    let cells: Vec<Value> = (0..columns)
                        .map(|col_idx| match row_slots.get(col_idx).and_then(Option::as_ref) {
                            Some(slot) if slot.is_origin => {
                                let mut cell = slot.cell.clone();
                                if let Some(obj) = cell.as_object_mut() {
                                    obj.insert("colSpan".into(), json!(1));
                                    obj.insert("rowSpan".into(), json!(1));
                                }
                                cell
                            }
                            Some(slot) => {
                                let header_state = slot
                                    .cell
                                    .get("headerState")
                                    .and_then(Value::as_u64)
                                    .unwrap_or(0);
                                empty_table_cell(header_state)
                            }
                            None => empty_table_cell(0),
                        })
                        .collect();
                    let mut row_val = existing_rows
                        .get(row_idx)
                        .cloned()
                        .unwrap_or_else(|| {
                            json!({
                                "type": "tablerow",
                                "direction": "ltr",
                                "format": "",
                                "indent": 0,
                                "version": 1
                            })
                        });
                    if let Some(obj) = row_val.as_object_mut() {
                        obj.insert("children".into(), Value::Array(cells));
                    }
                    row_val
                })
                .collect();
            if let Some(obj) = node.as_object_mut() {
                obj.insert("children".into(), Value::Array(new_rows));
            }
        }
    }
    if let Some(children) = node.get_mut("children").and_then(Value::as_array_mut) {
        for child in children {
            split_merged_table_cells_in_value(child);
        }
    }
}

fn table_delimiter_for_format(format: &str) -> &'static str {
    match format {
        "left" => ":---",
        "right" => "---:",
        "center" => ":---:",
        _ => "---",
    }
}

fn find_closing_delimiter(s: &str, delim: &str) -> Option<usize> {
    let mut pos = 0;
    while let Some(idx) = s[pos..].find(delim) {
        let abs = pos + idx;
        // Skip single `*` match that is actually part of `**`
        if delim == "*" && s[abs..].starts_with("**") {
            pos = abs + 2;
            continue;
        }
        return Some(abs);
    }
    None
}

fn parse_inline_nodes_recursive(
    input: &str,
    active_format: u64,
    default_open_in_new_tab: bool,
    per_link_attrs: Option<&HashMap<String, AutoLinkAttributes>>,
) -> Vec<Value> {
    let mut nodes = Vec::new();
    let mut plain = String::new();
    let bytes = input.as_bytes();
    let mut i = 0;

    let flush_plain = |plain: &mut String, nodes: &mut Vec<Value>| {
        if !plain.is_empty() {
            nodes.push(text_node(plain, active_format));
            plain.clear();
        }
    };

    while i < bytes.len() {
        let rest = &input[i..];

        if let Some((label, url, consumed)) = scan_markdown_link(rest)
            && !url.is_empty()
        {
            if !is_allowed_link_target(url) {
                plain.push_str(&rest[..consumed]);
                i += consumed;
                continue;
            }
            flush_plain(&mut plain, &mut nodes);
            let link_children = parse_inline_nodes_recursive(
                label,
                active_format,
                default_open_in_new_tab,
                per_link_attrs,
            );
            nodes.push(link_node_with_attrs(
                url,
                if link_children.is_empty() {
                    vec![text_node(label, active_format)]
                } else {
                    link_children
                },
                default_open_in_new_tab,
                per_link_attrs,
            ));
            i += consumed;
            continue;
        }

        if rest.starts_with("<u>")
            && let Some(end) = rest[3..].find("</u>")
        {
            flush_plain(&mut plain, &mut nodes);
            nodes.extend(parse_inline_nodes_recursive(
                &rest[3..3 + end],
                active_format | FORMAT_UNDERLINE,
                default_open_in_new_tab,
                per_link_attrs,
            ));
            i += 3 + end + 4;
            continue;
        }

        if rest.starts_with("***")
            && let Some(end) = rest[3..].find("***")
            && end > 0
        {
            flush_plain(&mut plain, &mut nodes);
            nodes.extend(parse_inline_nodes_recursive(
                &rest[3..3 + end],
                active_format | FORMAT_BOLD | FORMAT_ITALIC,
                default_open_in_new_tab,
                per_link_attrs,
            ));
            i += 3 + end + 3;
            continue;
        }

        if rest.starts_with("**")
            && let Some(end) = rest[2..].find("**")
            && end > 0
        {
            flush_plain(&mut plain, &mut nodes);
            nodes.extend(parse_inline_nodes_recursive(
                &rest[2..2 + end],
                active_format | FORMAT_BOLD,
                default_open_in_new_tab,
                per_link_attrs,
            ));
            i += 2 + end + 2;
            continue;
        }

        if rest.starts_with("~~")
            && let Some(end) = rest[2..].find("~~")
            && end > 0
        {
            flush_plain(&mut plain, &mut nodes);
            nodes.extend(parse_inline_nodes_recursive(
                &rest[2..2 + end],
                active_format | FORMAT_STRIKETHROUGH,
                default_open_in_new_tab,
                per_link_attrs,
            ));
            i += 2 + end + 2;
            continue;
        }

        if rest.starts_with('`')
            && let Some(end) = rest[1..].find('`')
            && end > 0
        {
            flush_plain(&mut plain, &mut nodes);
            nodes.push(text_node(&rest[1..1 + end], active_format | FORMAT_CODE));
            i += 1 + end + 1;
            continue;
        }

        if rest.starts_with('*')
            && !rest.starts_with("**")
            && let Some(end) = find_closing_delimiter(&rest[1..], "*")
            && end > 0
        {
            flush_plain(&mut plain, &mut nodes);
            nodes.extend(parse_inline_nodes_recursive(
                &rest[1..1 + end],
                active_format | FORMAT_ITALIC,
                default_open_in_new_tab,
                per_link_attrs,
            ));
            i += 1 + end + 1;
            continue;
        }

        let ch = rest.chars().next().unwrap();
        plain.push(ch);
        i += ch.len_utf8();
    }

    flush_plain(&mut plain, &mut nodes);
    nodes
}

fn parse_table_row_cells(line: &str) -> Option<Vec<String>> {
    let trimmed = line.trim();
    if !trimmed.contains('|') {
        return None;
    }
    let mut inner = trimmed;
    if let Some(rest) = inner.strip_prefix('|') {
        inner = rest;
    }
    // Strip unescaped trailing `|`
    if inner.ends_with('|') && !inner.ends_with("\\|") {
        inner = &inner[..inner.len() - 1];
    }
    let mut cells = Vec::new();
    let mut current = String::new();
    let mut chars = inner.chars().peekable();
    while let Some(ch) = chars.next() {
        if ch == '\\' && chars.peek() == Some(&'|') {
            chars.next();
            current.push('|');
        } else if ch == '|' {
            cells.push(current.trim().to_owned());
            current.clear();
        } else {
            current.push(ch);
        }
    }
    cells.push(current.trim().to_owned());
    if cells.is_empty() {
        None
    } else {
        Some(cells)
    }
}

fn is_table_separator_line(line: &str) -> bool {
    let Some(cells) = parse_table_row_cells(line) else {
        return false;
    };
    !cells.is_empty()
        && cells.iter().all(|cell| {
            let trimmed = cell.trim();
            let stripped = trimmed
                .strip_prefix(':')
                .unwrap_or(trimmed)
                .strip_suffix(':')
                .unwrap_or(trimmed.strip_prefix(':').unwrap_or(trimmed));
            stripped.len() >= 3 && stripped.chars().all(|c| c == '-')
        })
}

fn parse_task_item(line: &str) -> Option<(bool, &str)> {
    let rest = line.strip_prefix("- ").or_else(|| line.strip_prefix("* "))?;
    if let Some(body) = rest
        .strip_prefix("[x] ")
        .or_else(|| rest.strip_prefix("[X] "))
    {
        Some((true, body))
    } else if let Some(body) = rest.strip_prefix("[ ] ") {
        Some((false, body))
    } else {
        None
    }
}

pub fn markdown_to_editor_state_json(markdown: &str) -> String {
    markdown_to_editor_state_json_with_options(markdown, true)
}

pub fn markdown_to_editor_state_json_with_options(
    markdown: &str,
    open_in_new_tab: bool,
) -> String {
    markdown_to_editor_state_json_with_link_attrs(markdown, open_in_new_tab, None, true)
}

/// Converts Markdown (or plain text when `parse_markdown_shortcuts` is `false`) to Lexical JSON,
/// applying optional per-URL link attributes so toolbar links, auto-links, and custom matchers
/// preserve independent `target`/`rel` values.
pub(crate) fn markdown_to_editor_state_json_with_link_attrs(
    markdown: &str,
    open_in_new_tab: bool,
    per_link_attrs: Option<&HashMap<String, AutoLinkAttributes>>,
    parse_markdown_shortcuts: bool,
) -> String {
    markdown_to_editor_state_json_with_features(
        markdown,
        open_in_new_tab,
        per_link_attrs,
        parse_markdown_shortcuts,
        true,
        true,
    )
}

pub(crate) fn markdown_to_editor_state_json_with_features(
    markdown: &str,
    open_in_new_tab: bool,
    per_link_attrs: Option<&HashMap<String, AutoLinkAttributes>>,
    parse_markdown_shortcuts: bool,
    parse_lists: bool,
    parse_tables: bool,
) -> String {
    if !parse_markdown_shortcuts {
        let mut blocks: Vec<Value> = Vec::new();
        for line in markdown.split('\n') {
            let children = if line.is_empty() {
                Vec::new()
            } else {
                vec![text_node(line, 0)]
            };
            blocks.push(json!({
                "children": children,
                "direction": "ltr",
                "format": "",
                "indent": 0,
                "type": "paragraph",
                "version": 1
            }));
        }
        if blocks.is_empty() {
            return empty_editor_state_json();
        }
        return json!({
            "root": {
                "children": blocks,
                "direction": "ltr",
                "format": "",
                "indent": 0,
                "type": "root",
                "version": 1
            }
        })
        .to_string();
    }

    let parse_inline = |text: &str| {
        parse_inline_nodes_recursive(text, 0, open_in_new_tab, per_link_attrs)
    };

    let lines: Vec<&str> = markdown.lines().collect();
    let mut blocks: Vec<Value> = Vec::new();
    let mut i = 0;

    while i < lines.len() {
        let line = lines[i];
        let trimmed = line.trim();

        if trimmed.is_empty() {
            i += 1;
            continue;
        }

        if let Some(fence_rest) = trimmed.strip_prefix("```") {
            let lang = fence_rest.trim();
            i += 1;
            let mut code_lines = Vec::new();
            while i < lines.len() && !lines[i].trim().starts_with("```") {
                code_lines.push(lines[i]);
                i += 1;
            }
            if i < lines.len() {
                i += 1;
            }
            let code_text = code_lines.join("\n");
            let mut obj = Map::new();
            obj.insert("type".into(), json!("code"));
            obj.insert(
                "language".into(),
                if lang.is_empty() {
                    Value::Null
                } else {
                    json!(lang)
                },
            );
            obj.insert("children".into(), json!([text_node(&code_text, 0)]));
            obj.insert("direction".into(), json!("ltr"));
            obj.insert("format".into(), json!(""));
            obj.insert("indent".into(), json!(0));
            obj.insert("version".into(), json!(1));
            blocks.push(Value::Object(obj));
            continue;
        }

        if trimmed == "---" || trimmed == "***" || trimmed == "___" {
            blocks.push(json!({
                "type": "horizontalrule",
                "version": 1
            }));
            i += 1;
            continue;
        }

        // GFM pipe table: header row followed by separator row
        if parse_tables
            && i + 1 < lines.len()
            && is_table_separator_line(lines[i + 1])
            && let Some(header_cells) = parse_table_row_cells(trimmed)
        {
            let mut table_rows = Vec::new();
            let make_row = |cells: &[String], header_state: u32| {
                let row_cells: Vec<Value> = cells
                    .iter()
                    .map(|cell| {
                        json!({
                            "type": "tablecell",
                            "headerState": header_state,
                            "colSpan": 1,
                            "rowSpan": 1,
                            "children": [{
                                "type": "paragraph",
                                "direction": "ltr",
                                "format": "",
                                "indent": 0,
                                "version": 1,
                                "children": parse_inline(cell)
                            }],
                            "direction": "ltr",
                            "format": "",
                            "indent": 0,
                            "version": 1
                        })
                    })
                    .collect();
                json!({
                    "type": "tablerow",
                    "children": row_cells,
                    "direction": "ltr",
                    "format": "",
                    "indent": 0,
                    "version": 1
                })
            };
            table_rows.push(make_row(&header_cells, 1));
            i += 2;
            while i < lines.len() {
                let row_line = lines[i].trim();
                if row_line.is_empty() {
                    break;
                }
                let Some(body_cells) = parse_table_row_cells(row_line) else {
                    break;
                };
                table_rows.push(make_row(&body_cells, 0));
                i += 1;
            }
            blocks.push(json!({
                "type": "table",
                "children": table_rows,
                "direction": "ltr",
                "format": "",
                "indent": 0,
                "version": 1
            }));
            continue;
        }

        if let Some((tag, content)) = parse_heading_line(trimmed) {
            blocks.push(json!({
                "children": parse_inline(content),
                "direction": "ltr",
                "format": "",
                "indent": 0,
                "tag": tag,
                "type": "heading",
                "version": 1
            }));
            i += 1;
            continue;
        }

        if trimmed.starts_with("> ") || trimmed == ">" {
            let mut quote_lines = Vec::new();
            while i < lines.len() {
                let t = lines[i].trim();
                if let Some(rest) = t.strip_prefix("> ") {
                    quote_lines.push(rest);
                } else if t == ">" {
                    quote_lines.push("");
                } else {
                    break;
                }
                i += 1;
            }
            let joined = quote_lines.join("\n");
            blocks.push(json!({
                "children": parse_inline(&joined),
                "direction": "ltr",
                "format": "",
                "indent": 0,
                "type": "quote",
                "version": 1
            }));
            continue;
        }

        if parse_lists && classify_list_line(line).is_some() {
            let base_indent = leading_indent(line);
            let list_node = parse_nested_list(&lines, &mut i, base_indent, &parse_inline);
            blocks.push(list_node);
            continue;
        }

        blocks.push(json!({
            "children": parse_inline(line),
            "direction": "ltr",
            "format": "",
            "indent": 0,
            "type": "paragraph",
            "version": 1
        }));
        i += 1;
    }

    if blocks.is_empty() {
        return empty_editor_state_json();
    }

    json!({
        "root": {
            "children": blocks,
            "direction": "ltr",
            "format": "",
            "indent": 0,
            "type": "root",
            "version": 1
        }
    })
    .to_string()
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum MdListKind {
    Check,
    Bullet,
    Number,
}

fn leading_indent(line: &str) -> usize {
    let mut cols = 0;
    for ch in line.chars() {
        match ch {
            ' ' => cols += 1,
            '\t' => cols += 2,
            _ => break,
        }
    }
    cols
}

fn classify_list_line(line: &str) -> Option<(MdListKind, Option<bool>, &str)> {
    let t = line.trim_start();
    if let Some((checked, body)) = parse_task_item(t) {
        return Some((MdListKind::Check, Some(checked), body));
    }
    if let Some(body) = t.strip_prefix("- ").or_else(|| t.strip_prefix("* ")) {
        return Some((MdListKind::Bullet, None, body));
    }
    if let Some(body) = parse_ordered_item(t) {
        return Some((MdListKind::Number, None, body));
    }
    None
}

fn parse_nested_list<F: Fn(&str) -> Vec<Value>>(
    lines: &[&str],
    i: &mut usize,
    base_indent: usize,
    parse_inline: &F,
) -> Value {
    let (list_kind, _, _) = classify_list_line(lines[*i]).expect("list line");
    let (list_type, tag) = match list_kind {
        MdListKind::Check => ("check", "ul"),
        MdListKind::Bullet => ("bullet", "ul"),
        MdListKind::Number => ("number", "ol"),
    };
    let mut items: Vec<Value> = Vec::new();
    let mut value_idx = 1usize;

    while *i < lines.len() {
        let line = lines[*i];
        if line.trim().is_empty() {
            break;
        }
        let indent = leading_indent(line);
        if indent < base_indent {
            break;
        }
        if indent > base_indent {
            if classify_list_line(line).is_some() {
                let nested = parse_nested_list(lines, i, indent, parse_inline);
                if let Some(last_item) = items.last_mut()
                    && let Some(children) = last_item.get_mut("children").and_then(Value::as_array_mut)
                {
                    children.push(nested);
                } else {
                    items.push(json!({
                        "children": [nested],
                        "direction": "ltr",
                        "format": "",
                        "indent": 0,
                        "type": "listitem",
                        "value": value_idx,
                        "version": 1
                    }));
                    value_idx += 1;
                }
                continue;
            }
            break;
        }
        let Some((kind, checked, body)) = classify_list_line(line) else {
            break;
        };
        if kind != list_kind {
            break;
        }
        let mut item = Map::new();
        if let Some(chk) = checked {
            item.insert("checked".into(), json!(chk));
        }
        item.insert("children".into(), json!(parse_inline(body)));
        item.insert("direction".into(), json!("ltr"));
        item.insert("format".into(), json!(""));
        item.insert("indent".into(), json!(0));
        item.insert("type".into(), json!("listitem"));
        item.insert("value".into(), json!(value_idx));
        item.insert("version".into(), json!(1));
        items.push(Value::Object(item));
        value_idx += 1;
        *i += 1;
    }

    json!({
        "children": items,
        "direction": "ltr",
        "format": "",
        "indent": 0,
        "listType": list_type,
        "start": 1,
        "tag": tag,
        "type": "list",
        "version": 1
    })
}

fn parse_heading_line(line: &str) -> Option<(&'static str, &str)> {
    if let Some(rest) = line.strip_prefix("###### ") {
        Some(("h6", rest))
    } else if let Some(rest) = line.strip_prefix("##### ") {
        Some(("h5", rest))
    } else if let Some(rest) = line.strip_prefix("#### ") {
        Some(("h4", rest))
    } else if let Some(rest) = line.strip_prefix("### ") {
        Some(("h3", rest))
    } else if let Some(rest) = line.strip_prefix("## ") {
        Some(("h2", rest))
    } else if let Some(rest) = line.strip_prefix("# ") {
        Some(("h1", rest))
    } else {
        None
    }
}

fn parse_ordered_item(line: &str) -> Option<&str> {
    let dot = line.find(". ")?;
    if dot > 0 && line[..dot].chars().all(|c| c.is_ascii_digit()) {
        Some(&line[dot + 2..])
    } else {
        None
    }
}

fn serialize_inline(node: &Value) -> String {
    let kind = node.get("type").and_then(Value::as_str).unwrap_or("");
    match kind {
        "text" | "code-highlight" => {
            let text = node.get("text").and_then(Value::as_str).unwrap_or("");
            let fmt = node.get("format").and_then(Value::as_u64).unwrap_or(0);
            if text.is_empty() {
                return String::new();
            }
            let mut out = text.to_owned();
            if fmt & FORMAT_CODE != 0 {
                out = format!("`{out}`");
            }
            if fmt & FORMAT_BOLD != 0 {
                out = format!("**{out}**");
            }
            if fmt & FORMAT_ITALIC != 0 {
                out = format!("*{out}*");
            }
            if fmt & FORMAT_STRIKETHROUGH != 0 {
                out = format!("~~{out}~~");
            }
            if fmt & FORMAT_UNDERLINE != 0 {
                out = format!("<u>{out}</u>");
            }
            out
        }
        "tab" => node
            .get("text")
            .and_then(Value::as_str)
            .unwrap_or("\t")
            .to_owned(),
        "linebreak" => "\n".to_owned(),
        "link" | "autolink" => {
            if is_unlinked_autolink_node(node) {
                return serialize_children_inline(node);
            }
            let url = node.get("url").and_then(Value::as_str).unwrap_or("");
            let Some(safe) = sanitize_link_target(url) else {
                return serialize_children_inline(node);
            };
            let label = serialize_children_inline(node);
            if label.is_empty() {
                format!("[{safe}]({safe})")
            } else {
                format!("[{label}]({safe})")
            }
        }
        "list" => String::new(),
        _ => serialize_children_inline(node),
    }
}

fn serialize_children_inline(node: &Value) -> String {
    node.get("children")
        .and_then(Value::as_array)
        .map(|arr| arr.iter().map(serialize_inline).collect::<Vec<_>>().join(""))
        .unwrap_or_default()
}

pub(crate) fn serialize_plain_text(node: &Value) -> String {
    let kind = node.get("type").and_then(Value::as_str).unwrap_or("");
    match kind {
        "text" | "code-highlight" => node
            .get("text")
            .and_then(Value::as_str)
            .unwrap_or("")
            .to_owned(),
        "tab" => node
            .get("text")
            .and_then(Value::as_str)
            .unwrap_or("\t")
            .to_owned(),
        "linebreak" => "\n".to_owned(),
        "list" => node
            .get("children")
            .and_then(Value::as_array)
            .map(|arr| {
                arr.iter()
                    .map(serialize_plain_text)
                    .filter(|s| !s.is_empty())
                    .collect::<Vec<_>>()
                    .join("\n")
            })
            .unwrap_or_default(),
        "listitem" => {
            let mut parts = Vec::new();
            let mut inline_buf = String::new();
            if let Some(arr) = node.get("children").and_then(Value::as_array) {
                for child in arr {
                    if child.get("type").and_then(Value::as_str) == Some("list") {
                        if !inline_buf.is_empty() {
                            parts.push(std::mem::take(&mut inline_buf));
                        }
                        let sub = serialize_plain_text(child);
                        if !sub.is_empty() {
                            parts.push(sub);
                        }
                    } else {
                        inline_buf.push_str(&serialize_plain_text(child));
                    }
                }
            }
            if !inline_buf.is_empty() {
                parts.push(inline_buf);
            }
            parts.join("\n")
        }
        "quote" | "tablecell" => {
            let children = node.get("children").and_then(Value::as_array);
            let Some(arr) = children else {
                return String::new();
            };
            let has_blocks = arr.iter().any(|ch| {
                matches!(
                    ch.get("type").and_then(Value::as_str),
                    Some("paragraph" | "heading" | "list" | "quote" | "code" | "table")
                )
            });
            if has_blocks {
                arr.iter()
                    .map(serialize_plain_text)
                    .collect::<Vec<_>>()
                    .join("\n")
            } else {
                arr.iter()
                    .map(serialize_plain_text)
                    .collect::<Vec<_>>()
                    .join("")
            }
        }
        "table" => node
            .get("children")
            .and_then(Value::as_array)
            .map(|arr| {
                arr.iter()
                    .map(serialize_plain_text)
                    .collect::<Vec<_>>()
                    .join("\n")
            })
            .unwrap_or_default(),
        "tablerow" => node
            .get("children")
            .and_then(Value::as_array)
            .map(|arr| {
                arr.iter()
                    .map(serialize_plain_text)
                    .collect::<Vec<_>>()
                    .join("\t")
            })
            .unwrap_or_default(),
        _ => node
            .get("children")
            .and_then(Value::as_array)
            .map(|arr| arr.iter().map(serialize_plain_text).collect::<Vec<_>>().join(""))
            .unwrap_or_default(),
    }
}

/// Strictly parses and validates a serialized Lexical editor state JSON string.
pub fn parse_editor_state_json(editor_state_json: &str) -> Result<Value, String> {
    let val: Value = serde_json::from_str(editor_state_json)
        .map_err(|err| format!("Invalid serialized editor state JSON: {err}"))?;
    let root = val
        .get("root")
        .ok_or_else(|| "Editor state JSON is missing `root`".to_owned())?;
    if root.get("type").and_then(Value::as_str) != Some("root") {
        return Err("Editor state `root.type` must be `root`".to_owned());
    }
    if root.get("children").and_then(Value::as_array).is_none() {
        return Err("Editor state `root.children` must be an array".to_owned());
    }
    Ok(val)
}

pub fn editor_state_json_to_markdown_strict(editor_state_json: &str) -> Result<String, String> {
    let val = parse_editor_state_json(editor_state_json)?;
    let children = val["root"]["children"]
        .as_array()
        .expect("validated root.children");

    let mut blocks = Vec::new();
    for child in children {
        let kind = child.get("type").and_then(Value::as_str).unwrap_or("");
        match kind {
            "heading" => {
                let prefix = match child.get("tag").and_then(Value::as_str).unwrap_or("h1") {
                    "h1" => "#",
                    "h2" => "##",
                    "h3" => "###",
                    "h4" => "####",
                    "h5" => "#####",
                    _ => "######",
                };
                blocks.push(format!("{prefix} {}", serialize_children_inline(child)));
            }
            "quote" => {
                let body = serialize_quote_markdown_body(child);
                let quoted = body
                    .split('\n')
                    .map(|l| if l.is_empty() { ">".to_owned() } else { format!("> {l}") })
                    .collect::<Vec<_>>()
                    .join("\n");
                blocks.push(quoted);
            }
            "code" => {
                let lang = child
                    .get("language")
                    .and_then(Value::as_str)
                    .unwrap_or("");
                let code = serialize_plain_text(child);
                blocks.push(format!("```{lang}\n{code}\n```"));
            }
            "list" => {
                blocks.push(serialize_list_markdown(child, 0));
            }
            "table" => {
                let (grid, columns) = table_grid(child);
                if !grid.is_empty() && columns > 0 {
                    let mut md_rows = Vec::with_capacity(grid.len() + 1);
                    for (row_index, row) in grid.iter().enumerate() {
                        let cells: Vec<String> = (0..columns)
                            .map(|col| match row.get(col).and_then(Option::as_ref) {
                                Some(slot) if slot.is_origin => {
                                    serialize_tablecell_markdown(slot.cell).replace('|', "\\|")
                                }
                                _ => String::new(),
                            })
                            .collect();
                        md_rows.push(format!("| {} |", cells.join(" | ")));
                        if row_index == 0 {
                            let delims: Vec<&str> = (0..columns)
                                .map(|col| match row.get(col).and_then(Option::as_ref) {
                                    Some(slot) if slot.is_origin => {
                                        let fmt = slot
                                            .cell
                                            .get("format")
                                            .and_then(Value::as_str)
                                            .unwrap_or("");
                                        table_delimiter_for_format(fmt)
                                    }
                                    _ => "---",
                                })
                                .collect();
                            md_rows.push(format!("| {} |", delims.join(" | ")));
                        }
                    }
                    blocks.push(md_rows.join("\n"));
                }
            }
            "horizontalrule" => blocks.push("---".to_owned()),
            _ => {
                let text = serialize_children_inline(child);
                if !text.is_empty() || children.len() == 1 {
                    blocks.push(text);
                }
            }
        }
    }
    Ok(blocks.join("\n\n"))
}

fn has_block_children(node: &Value) -> bool {
    node.get("children")
        .and_then(Value::as_array)
        .is_some_and(|arr| {
            arr.iter().any(|ch| {
                matches!(
                    ch.get("type").and_then(Value::as_str),
                    Some("paragraph" | "heading" | "list" | "quote" | "code" | "table")
                )
            })
        })
}

fn serialize_quote_markdown_body(node: &Value) -> String {
    if !has_block_children(node) {
        return serialize_children_inline(node);
    }
    node.get("children")
        .and_then(Value::as_array)
        .map(|arr| {
            arr.iter()
                .map(|ch| {
                    if ch.get("type").and_then(Value::as_str) == Some("list") {
                        serialize_list_markdown(ch, 0)
                    } else {
                        serialize_children_inline(ch)
                    }
                })
                .collect::<Vec<_>>()
                .join("\n")
        })
        .unwrap_or_default()
}

fn serialize_tablecell_markdown(cell: &Value) -> String {
    let Some(arr) = cell.get("children").and_then(Value::as_array) else {
        return String::new();
    };
    if arr.len() > 1 && has_block_children(cell) {
        arr.iter()
            .map(serialize_children_inline)
            .collect::<Vec<_>>()
            .join("<br>")
    } else {
        serialize_children_inline(cell)
    }
}

fn serialize_list_markdown(list: &Value, depth: usize) -> String {
    let list_type = list
        .get("listType")
        .and_then(Value::as_str)
        .unwrap_or("bullet");
    let start = list.get("start").and_then(Value::as_u64).unwrap_or(1);
    let indent = "  ".repeat(depth);
    let mut lines = Vec::new();
    let mut counter = start;
    if let Some(arr) = list.get("children").and_then(Value::as_array) {
        for item in arr {
            let item_children = item.get("children").and_then(Value::as_array);
            let mut inline_text = String::new();
            let mut nested_lists = Vec::new();
            if let Some(children) = item_children {
                for ch in children {
                    if ch.get("type").and_then(Value::as_str) == Some("list") {
                        nested_lists.push(ch);
                    } else {
                        inline_text.push_str(&serialize_inline(ch));
                    }
                }
            }
            if !inline_text.is_empty() || nested_lists.is_empty() {
                let prefix = match list_type {
                    "number" => {
                        let p = format!("{counter}. ");
                        counter += 1;
                        p
                    }
                    "check" => {
                        let checked = item
                            .get("checked")
                            .and_then(Value::as_bool)
                            .unwrap_or(false);
                        if checked { "- [x] " } else { "- [ ] " }.to_owned()
                    }
                    _ => "- ".to_owned(),
                };
                lines.push(format!("{indent}{prefix}{inline_text}"));
            }
            for nested in nested_lists {
                let sub = serialize_list_markdown(nested, depth + 1);
                if !sub.is_empty() {
                    lines.push(sub);
                }
            }
        }
    }
    lines.join("\n")
}

fn escape_html(raw: &str) -> String {
    let mut out = String::with_capacity(raw.len());
    for ch in raw.chars() {
        match ch {
            '&' => out.push_str("&amp;"),
            '<' => out.push_str("&lt;"),
            '>' => out.push_str("&gt;"),
            '"' => out.push_str("&quot;"),
            '\'' => out.push_str("&#39;"),
            other => out.push(other),
        }
    }
    out
}

fn serialize_inline_html(node: &Value) -> String {
    let kind = node.get("type").and_then(Value::as_str).unwrap_or("");
    match kind {
        "text" | "code-highlight" => {
            let text = node.get("text").and_then(Value::as_str).unwrap_or("");
            let fmt = node.get("format").and_then(Value::as_u64).unwrap_or(0);
            if text.is_empty() {
                return String::new();
            }
            let mut out = escape_html(text);
            if fmt & FORMAT_CODE != 0 {
                out = format!("<code>{out}</code>");
            }
            if fmt & FORMAT_BOLD != 0 {
                out = format!("<strong>{out}</strong>");
            }
            if fmt & FORMAT_ITALIC != 0 {
                out = format!("<em>{out}</em>");
            }
            if fmt & FORMAT_UNDERLINE != 0 {
                out = format!("<u>{out}</u>");
            }
            if fmt & FORMAT_STRIKETHROUGH != 0 {
                out = format!("<s>{out}</s>");
            }
            out
        }
        "tab" => escape_html(node.get("text").and_then(Value::as_str).unwrap_or("\t")),
        "linebreak" => "<br>".to_owned(),
        "link" | "autolink" => {
            if is_unlinked_autolink_node(node) {
                return serialize_children_html(node);
            }
            let url = node.get("url").and_then(Value::as_str).unwrap_or("");
            let Some(safe_raw) = sanitize_link_target(url) else {
                return serialize_children_html(node);
            };
            let safe = escape_html(&safe_raw);
            let label = serialize_children_html(node);
            let target_attr = node
                .get("target")
                .and_then(Value::as_str)
                .map(|t| format!(" target=\"{}\"", escape_html(t)))
                .unwrap_or_default();
            let rel_attr = node
                .get("rel")
                .and_then(Value::as_str)
                .map(|r| format!(" rel=\"{}\"", escape_html(r)))
                .unwrap_or_default();
            format!("<a href=\"{safe}\"{target_attr}{rel_attr}>{label}</a>")
        }
        "list" => serialize_list_html(node),
        _ => serialize_children_html(node),
    }
}

fn serialize_list_html(list: &Value) -> String {
    let list_type = list
        .get("listType")
        .and_then(Value::as_str)
        .unwrap_or("bullet");
    let tag = if list_type == "number" { "ol" } else { "ul" };
    let items = list
        .get("children")
        .and_then(Value::as_array)
        .map(|arr| {
            arr.iter()
                .map(|item| {
                    let body = serialize_children_html(item);
                    if list_type == "check" {
                        let checked = item
                            .get("checked")
                            .and_then(Value::as_bool)
                            .unwrap_or(false);
                        let attr = if checked { " checked" } else { "" };
                        format!("<li><input type=\"checkbox\" disabled{attr}> {body}</li>")
                    } else {
                        format!("<li>{body}</li>")
                    }
                })
                .collect::<Vec<_>>()
                .join("")
        })
        .unwrap_or_default();
    format!("<{tag}>{items}</{tag}>")
}

fn serialize_children_html(node: &Value) -> String {
    node.get("children")
        .and_then(Value::as_array)
        .map(|arr| {
            arr.iter()
                .map(serialize_inline_html)
                .collect::<Vec<_>>()
                .join("")
        })
        .unwrap_or_default()
}

/// Serializes Lexical editor state JSON to clean HTML (used by `RichTextEditorHandle::get_html()`).
pub fn editor_state_json_to_html(editor_state_json: &str) -> Result<String, String> {
    let val = parse_editor_state_json(editor_state_json)?;
    let children = val["root"]["children"]
        .as_array()
        .expect("validated root.children");

    let mut html_blocks = Vec::new();
    for child in children {
        let kind = child.get("type").and_then(Value::as_str).unwrap_or("");
        match kind {
            "heading" => {
                let tag = match child.get("tag").and_then(Value::as_str).unwrap_or("h1") {
                    "h1" => "h1",
                    "h2" => "h2",
                    "h3" => "h3",
                    "h4" => "h4",
                    "h5" => "h5",
                    _ => "h6",
                };
                html_blocks.push(format!("<{tag}>{}</{tag}>", serialize_children_html(child)));
            }
            "quote" => {
                let inner = if has_block_children(child) {
                    child
                        .get("children")
                        .and_then(Value::as_array)
                        .map(|arr| {
                            arr.iter()
                                .map(|ch| {
                                    if ch.get("type").and_then(Value::as_str) == Some("list") {
                                        serialize_list_html(ch)
                                    } else {
                                        format!("<p>{}</p>", serialize_children_html(ch))
                                    }
                                })
                                .collect::<Vec<_>>()
                                .join("")
                        })
                        .unwrap_or_default()
                } else {
                    serialize_children_html(child)
                };
                html_blocks.push(format!("<blockquote>{inner}</blockquote>"));
            }
            "code" => {
                let lang = child.get("language").and_then(Value::as_str).unwrap_or("");
                let code = escape_html(&serialize_plain_text(child));
                if lang.is_empty() {
                    html_blocks.push(format!("<pre><code>{code}</code></pre>"));
                } else {
                    html_blocks.push(format!(
                        "<pre><code class=\"language-{}\">{code}</code></pre>",
                        escape_html(lang)
                    ));
                }
            }
            "list" => {
                html_blocks.push(serialize_list_html(child));
            }
            "table" => {
                let rows = child
                    .get("children")
                    .and_then(Value::as_array)
                    .map(|arr| {
                        arr.iter()
                            .map(|row| {
                                let cells = row
                                    .get("children")
                                    .and_then(Value::as_array)
                                    .map(|cells| {
                                        cells
                                            .iter()
                                            .map(|cell| {
                                                let is_header = cell
                                                    .get("headerState")
                                                    .and_then(Value::as_u64)
                                                    .unwrap_or(0)
                                                    > 0;
                                                let tag = if is_header { "th" } else { "td" };
                                                let col_span = table_span_of(cell.get("colSpan"));
                                                let row_span = table_span_of(cell.get("rowSpan"));
                                                let col_attr = if col_span > 1 {
                                                    format!(" colspan=\"{col_span}\"")
                                                } else {
                                                    String::new()
                                                };
                                                let row_attr = if row_span > 1 {
                                                    format!(" rowspan=\"{row_span}\"")
                                                } else {
                                                    String::new()
                                                };
                                                let cell_html = match cell
                                                    .get("children")
                                                    .and_then(Value::as_array)
                                                {
                                                    Some(arr)
                                                        if arr.len() > 1
                                                            && has_block_children(cell) =>
                                                    {
                                                        arr.iter()
                                                            .map(|ch| {
                                                                format!(
                                                                    "<p>{}</p>",
                                                                    serialize_children_html(ch)
                                                                )
                                                            })
                                                            .collect::<Vec<_>>()
                                                            .join("")
                                                    }
                                                    _ => serialize_children_html(cell),
                                                };
                                                format!("<{tag}{col_attr}{row_attr}>{cell_html}</{tag}>")
                                            })
                                            .collect::<Vec<_>>()
                                            .join("")
                                    })
                                    .unwrap_or_default();
                                format!("<tr>{cells}</tr>")
                            })
                            .collect::<Vec<_>>()
                            .join("")
                    })
                    .unwrap_or_default();
                html_blocks.push(format!("<table>{rows}</table>"));
            }
            "horizontalrule" => html_blocks.push("<hr>".to_owned()),
            _ => {
                html_blocks.push(format!("<p>{}</p>", serialize_children_html(child)));
            }
        }
    }
    Ok(html_blocks.join(""))
}

pub fn editor_state_json_to_plain_text(editor_state_json: &str) -> Result<String, String> {
    let val: Value = serde_json::from_str(editor_state_json)
        .map_err(|err| format!("Invalid serialized editor state JSON: {err}"))?;
    let children = val
        .get("root")
        .and_then(|r| r.get("children"))
        .and_then(Value::as_array)
        .ok_or_else(|| "Editor state JSON is missing `root.children`".to_owned())?;
    Ok(children
        .iter()
        .map(serialize_plain_text)
        .collect::<Vec<_>>()
        .join("\n"))
}

fn is_reference_definition_line(line: &str) -> bool {
    let t = line.trim_start();
    t.starts_with('[')
        && t[1..]
            .find("]:")
            .is_some_and(|idx| idx > 0 && !t[1..1 + idx].contains('\n'))
}

/// Convert bare URLs and email addresses outside fenced code blocks, inline code,
/// and existing Markdown links into sanitized Markdown links.
pub fn auto_link_markdown(markdown: &str) -> (String, Vec<String>) {
    let mut out_lines = Vec::new();
    let mut detected = Vec::new();
    let mut in_code_fence = false;

    for line in markdown.split('\n') {
        let trimmed = line.trim();
        if trimmed.starts_with("```") {
            in_code_fence = !in_code_fence;
            out_lines.push(line.to_owned());
            continue;
        }
        if in_code_fence || is_reference_definition_line(line) {
            out_lines.push(line.to_owned());
            continue;
        }
        let (linked, mut line_urls) = auto_link_line(line);
        detected.append(&mut line_urls);
        out_lines.push(linked);
    }

    (out_lines.join("\n"), detected)
}

/// Convert matches from custom `AutoLinkMatcher` functions outside fenced code blocks,
/// inline code, and existing Markdown links into sanitized Markdown links.
pub async fn auto_link_markdown_with_matchers(
    markdown: &str,
    matchers: &[AutoLinkMatcher],
) -> (String, Vec<String>) {
    let (linked, entries) = auto_link_markdown_with_matchers_attrs(markdown, matchers).await;
    (linked, entries.into_iter().map(|(url, _)| url).collect())
}

pub(crate) async fn auto_link_markdown_with_matchers_attrs(
    markdown: &str,
    matchers: &[AutoLinkMatcher],
) -> (String, Vec<(String, Option<AutoLinkAttributes>)>) {
    let mut out_lines = Vec::new();
    let mut detected = Vec::new();
    let mut in_code_fence = false;

    for line in markdown.split('\n') {
        let trimmed = line.trim();
        if trimmed.starts_with("```") {
            in_code_fence = !in_code_fence;
            out_lines.push(line.to_owned());
            continue;
        }
        if in_code_fence || is_reference_definition_line(line) {
            out_lines.push(line.to_owned());
            continue;
        }
        let (linked, mut line_urls) = auto_link_line_with_matchers(line, matchers).await;
        detected.append(&mut line_urls);
        out_lines.push(linked);
    }

    (out_lines.join("\n"), detected)
}

fn utf16_to_byte_offset(s: &str, utf16_offset: usize) -> Option<usize> {
    let mut seen = 0usize;
    for (byte_idx, ch) in s.char_indices() {
        if seen == utf16_offset {
            return Some(byte_idx);
        }
        seen += ch.len_utf16();
        if seen > utf16_offset {
            return None;
        }
    }
    if seen == utf16_offset {
        Some(s.len())
    } else {
        None
    }
}

fn scan_angle_autolink(rest: &str) -> Option<usize> {
    if !rest.starts_with('<') {
        return None;
    }
    let close = rest[1..].find('>')?;
    let inner = &rest[1..1 + close];
    if !inner.is_empty() && !inner.contains(char::is_whitespace) && (inner.contains("://") || inner.contains('@')) {
        Some(1 + close + 1)
    } else {
        None
    }
}

async fn auto_link_line_with_matchers(
    line: &str,
    matchers: &[AutoLinkMatcher],
) -> (String, Vec<(String, Option<AutoLinkAttributes>)>) {
    let mut out = String::with_capacity(line.len());
    let mut urls = Vec::new();
    let mut i = 0;

    while i < line.len() {
        let rest = &line[i..];

        if let Some((_, _, consumed)) = scan_markdown_link(rest) {
            out.push_str(&rest[..consumed]);
            i += consumed;
            continue;
        }

        if let Some(consumed) = scan_angle_autolink(rest) {
            out.push_str(&rest[..consumed]);
            i += consumed;
            continue;
        }

        if rest.starts_with('`')
            && let Some(end) = rest[1..].find('`')
        {
            let span_end = 1 + end + 1;
            out.push_str(&rest[..span_end]);
            i += span_end;
            continue;
        }

        let seg_end = rest.find(['[', '`', '<']).unwrap_or(rest.len());
        let segment = if seg_end == 0 {
            let ch = rest.chars().next().unwrap();
            out.push(ch);
            i += ch.len_utf8();
            continue;
        } else {
            &rest[..seg_end]
        };

        let mut cursor = 0usize;
        while cursor < segment.len() {
            let slice = &segment[cursor..];
            let mut earliest: Option<(usize, usize, String, String, Option<AutoLinkAttributes>)> =
                None;
            for matcher in matchers {
                if let Ok(Some(found)) = matcher.call(SharedString::from(slice.to_owned())).await {
                    let start_u16 = found.index as usize;
                    let len_u16 = found.length as usize;
                    if len_u16 == 0 {
                        continue;
                    }
                    let Some(start_b) = utf16_to_byte_offset(slice, start_u16) else {
                        continue;
                    };
                    let Some(end_b) = utf16_to_byte_offset(slice, start_u16 + len_u16) else {
                        continue;
                    };
                    if end_b <= start_b {
                        continue;
                    }
                    let candidate_url = found.url.to_string();
                    let Some(safe_url) = sanitize_link_target(&candidate_url) else {
                        continue;
                    };
                    let raw_text = if found.text.is_empty() {
                        slice[start_b..end_b].to_owned()
                    } else {
                        found.text.to_string()
                    };
                    if earliest.as_ref().is_none_or(|(best_s, ..)| start_b < *best_s) {
                        earliest = Some((start_b, end_b, raw_text, safe_url, found.attributes));
                    }
                }
            }
            let Some((start_b, end_b, raw_text, safe_url, attrs)) = earliest else {
                out.push_str(slice);
                break;
            };
            out.push_str(&slice[..start_b]);
            out.push_str(&format!("[{raw_text}]({safe_url})"));
            urls.push((safe_url, attrs));
            cursor += end_b;
        }

        i += seg_end;
    }

    (out, urls)
}

fn auto_link_line(line: &str) -> (String, Vec<String>) {
    let mut out = String::with_capacity(line.len());
    let mut urls = Vec::new();
    let mut i = 0;

    while i < line.len() {
        let rest = &line[i..];

        if let Some((_, _, consumed)) = scan_markdown_link(rest) {
            out.push_str(&rest[..consumed]);
            i += consumed;
            continue;
        }

        if let Some(consumed) = scan_angle_autolink(rest) {
            out.push_str(&rest[..consumed]);
            i += consumed;
            continue;
        }

        if rest.starts_with('`')
            && let Some(end) = rest[1..].find('`')
        {
            let span_end = 1 + end + 1;
            out.push_str(&rest[..span_end]);
            i += span_end;
            continue;
        }

        let seg_end = rest.find(['[', '`', '<']).unwrap_or(rest.len());
        let segment = if seg_end == 0 {
            let ch = rest.chars().next().unwrap();
            out.push(ch);
            i += ch.len_utf8();
            continue;
        } else {
            &rest[..seg_end]
        };

        let (linked_seg, mut seg_urls) = linkify_plain_segment(segment);
        urls.append(&mut seg_urls);
        out.push_str(&linked_seg);
        i += seg_end;
    }

    (out, urls)
}

/// Extracts all sanitized link target URLs currently present in Markdown links `[label](url)`.
pub(crate) fn extract_markdown_link_urls(markdown: &str) -> Vec<String> {
    let mut urls = Vec::new();
    let mut in_code_fence = false;
    for line in markdown.split('\n') {
        let trimmed = line.trim();
        if trimmed.starts_with("```") {
            in_code_fence = !in_code_fence;
            continue;
        }
        if in_code_fence {
            continue;
        }
        let mut i = 0;
        while i < line.len() {
            let rest = &line[i..];
            if rest.starts_with('`')
                && let Some(end) = rest[1..].find('`')
            {
                i += 1 + end + 1;
                continue;
            }
            if let Some((_, url, consumed)) = scan_markdown_link(rest) {
                if let Some(safe) = sanitize_link_target(url) {
                    urls.push(safe);
                }
                i += consumed;
                continue;
            }
            let ch = rest.chars().next().unwrap();
            i += ch.len_utf8();
        }
    }
    urls
}

fn linkify_plain_segment(segment: &str) -> (String, Vec<String>) {
    let mut out = String::with_capacity(segment.len());
    let mut urls = Vec::new();
    let mut cursor = 0;

    while cursor < segment.len() {
        let slice = &segment[cursor..];
        let url_m = url_matcher_re().find(slice);
        let email_m = email_matcher_re().find(slice);

        let next = match (url_m, email_m) {
            (Some(u), Some(e)) => {
                if u.start() <= e.start() {
                    Some((u, false))
                } else {
                    Some((e, true))
                }
            }
            (Some(u), None) => Some((u, false)),
            (None, Some(e)) => Some((e, true)),
            (None, None) => None,
        };

        let Some((m, is_email)) = next else {
            out.push_str(slice);
            break;
        };

        out.push_str(&slice[..m.start()]);
        let raw = m.as_str();
        let href = if is_email {
            format!("mailto:{raw}")
        } else {
            sanitize_url(raw)
        };
        if validate_url(&href) {
            out.push_str(&format!("[{raw}]({href})"));
            urls.push(href);
        } else {
            out.push_str(raw);
        }
        cursor += m.end();
    }

    (out, urls)
}

pub fn decode_initial_markdown(raw: Option<&str>) -> String {
    let Some(s) = raw else {
        return String::new();
    };
    let trimmed = s.trim();
    if trimmed.is_empty() {
        return String::new();
    }
    if trimmed.starts_with('{')
        && let Ok(md) = editor_state_json_to_markdown_strict(trimmed)
    {
        return md;
    }
    s.to_owned()
}

#[module]
pub struct RichTextFunctions;

#[module(flat)]
impl RichTextFunctions {
    pub fn markdown_to_editor_state_json(markdown: String) -> String {
        markdown_to_editor_state_json(&markdown)
    }

    pub fn editor_state_json_to_markdown(editor_state_json: String) -> String {
        editor_state_json_to_markdown_strict(&editor_state_json).unwrap_or_default()
    }

    pub fn sanitize_url(url: String) -> String {
        sanitize_url(&url)
    }

    pub fn validate_url(url: String) -> bool {
        validate_url(&url)
    }

    pub fn is_openable_url(url: String) -> bool {
        is_openable_url(&url)
    }

    pub fn display_url(url: String) -> String {
        display_url(&url)
    }

    pub fn to_link_href(entered: String) -> Option<String> {
        to_link_href(&entered)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn merged_table_doc(col_span: u64, row_span: u64) -> String {
        json!({
            "root": {
                "type": "root",
                "version": 1,
                "children": [{
                    "type": "table",
                    "version": 1,
                    "children": [
                        {
                            "type": "tablerow",
                            "version": 1,
                            "children": [
                                {
                                    "type": "tablecell",
                                    "headerState": 1,
                                    "colSpan": col_span,
                                    "rowSpan": 1,
                                    "format": "center",
                                    "version": 1,
                                    "children": [{"type": "paragraph", "children": [text_node("Merged", 0)]}]
                                },
                                {
                                    "type": "tablecell",
                                    "headerState": 1,
                                    "colSpan": 1,
                                    "rowSpan": 1,
                                    "version": 1,
                                    "children": [{"type": "paragraph", "children": [text_node("End", 0)]}]
                                }
                            ]
                        },
                        {
                            "type": "tablerow",
                            "version": 1,
                            "children": [
                                {
                                    "type": "tablecell",
                                    "headerState": 0,
                                    "colSpan": 1,
                                    "rowSpan": row_span,
                                    "version": 1,
                                    "children": [{"type": "paragraph", "children": [text_node("SpanRow", 0)]}]
                                },
                                {
                                    "type": "tablecell",
                                    "headerState": 0,
                                    "colSpan": 1,
                                    "rowSpan": 1,
                                    "version": 1,
                                    "children": [{"type": "paragraph", "children": [text_node("B2", 0)]}]
                                },
                                {
                                    "type": "tablecell",
                                    "headerState": 0,
                                    "colSpan": 1,
                                    "rowSpan": 1,
                                    "version": 1,
                                    "children": [{"type": "paragraph", "children": [text_node("B3", 0)]}]
                                }
                            ]
                        },
                        {
                            "type": "tablerow",
                            "version": 1,
                            "children": [
                                {
                                    "type": "tablecell",
                                    "headerState": 0,
                                    "colSpan": 1,
                                    "rowSpan": 1,
                                    "version": 1,
                                    "children": [{"type": "paragraph", "children": [text_node("C2", 0)]}]
                                },
                                {
                                    "type": "tablecell",
                                    "headerState": 0,
                                    "colSpan": 1,
                                    "rowSpan": 1,
                                    "version": 1,
                                    "children": [{"type": "paragraph", "children": [text_node("C3", 0)]}]
                                }
                            ]
                        }
                    ]
                }]
            }
        })
        .to_string()
    }

    #[test]
    fn merged_table_cells_round_trip_and_export_full_width_markdown() {
        let raw = merged_table_doc(2, 2);
        let parsed = parse_editor_state_json(&raw).expect("valid doc");
        let first_cell = &parsed["root"]["children"][0]["children"][0]["children"][0];
        assert_eq!(first_cell["colSpan"].as_u64(), Some(2));

        let md = editor_state_json_to_markdown_strict(&raw).expect("markdown export");
        assert_eq!(
            md,
            "| Merged |  | End |\n| :---: | --- | --- |\n| SpanRow | B2 | B3 |\n|  | C2 | C3 |"
        );

        let html = editor_state_json_to_html(&raw).expect("html export");
        assert!(html.contains("<th colspan=\"2\">Merged</th>"));
        assert!(html.contains("<td rowspan=\"2\">SpanRow</td>"));
    }

    #[test]
    fn table_span_caps_at_1000_on_export() {
        let raw = merged_table_doc(5000, 5000);
        let html = editor_state_json_to_html(&raw).expect("html export");
        assert!(html.contains("colspan=\"1000\""));
        assert!(!html.contains("colspan=\"5000\""));
        assert!(html.contains("rowspan=\"1000\""));
        assert!(!html.contains("rowspan=\"5000\""));

        let md = editor_state_json_to_markdown_strict(&raw).expect("markdown export");
        let first_line = md.lines().next().expect("header line");
        let cols = first_line.split('|').count() - 2;
        assert_eq!(cols, 1001);
        assert!(first_line.starts_with("| Merged |  |"));
        assert!(first_line.ends_with("| End |"));
    }

    #[test]
    fn split_merged_table_cells_produces_single_cells() {
        let raw = merged_table_doc(2, 2);
        let mut parsed = parse_editor_state_json(&raw).expect("valid doc");
        split_merged_table_cells_in_value(&mut parsed);
        let rows = parsed["root"]["children"][0]["children"]
            .as_array()
            .expect("rows");
        assert_eq!(rows.len(), 3);
        for row in rows {
            let cells = row["children"].as_array().expect("cells");
            assert_eq!(cells.len(), 3);
            for cell in cells {
                assert_eq!(cell["colSpan"].as_u64(), Some(1));
                assert_eq!(cell["rowSpan"].as_u64(), Some(1));
            }
        }
        assert_eq!(serialize_plain_text(&rows[0]["children"][0]), "Merged");
        assert_eq!(serialize_plain_text(&rows[0]["children"][1]), "");
        assert_eq!(serialize_plain_text(&rows[0]["children"][2]), "End");
        assert_eq!(serialize_plain_text(&rows[2]["children"][0]), "");
        assert_eq!(serialize_plain_text(&rows[2]["children"][1]), "C2");
    }

    #[test]
    fn refused_links_render_as_plain_text() {
        let md = "Bad [click](javascript:alert(1)) and [data](data:text/html,hi) and [proto](//evil.example)";
        let json_str = markdown_to_editor_state_json(md);
        let parsed: Value = serde_json::from_str(&json_str).expect("json");
        let children = parsed["root"]["children"][0]["children"]
            .as_array()
            .expect("children");
        assert!(
            children
                .iter()
                .all(|n| n.get("type").and_then(Value::as_str) != Some("link")),
            "refused links must not produce link nodes"
        );
        assert_eq!(
            editor_state_json_to_plain_text(&json_str).expect("plain"),
            md
        );

        let loaded_bad = json!({
            "root": {
                "type": "root",
                "version": 1,
                "children": [{
                    "type": "paragraph",
                    "children": [{
                        "type": "link",
                        "url": "javascript:alert(1)",
                        "children": [text_node("unsafe", 0)]
                    }]
                }]
            }
        })
        .to_string();
        assert_eq!(
            editor_state_json_to_markdown_strict(&loaded_bad).expect("md"),
            "unsafe"
        );
        assert_eq!(
            editor_state_json_to_html(&loaded_bad).expect("html"),
            "<p>unsafe</p>"
        );
    }

    #[test]
    fn unlinked_autolinks_export_as_plain_text_and_link_helpers_work() {
        let doc = json!({
            "root": {
                "type": "root",
                "version": 1,
                "children": [{
                    "type": "paragraph",
                    "children": [{
                        "type": "autolink",
                        "isUnlinked": true,
                        "url": "https://example.com",
                        "children": [text_node("https://example.com", 0)]
                    }]
                }]
            }
        });
        let raw = doc.to_string();
        assert_eq!(
            editor_state_json_to_markdown_strict(&raw).expect("md"),
            "https://example.com"
        );
        assert_eq!(
            editor_state_json_to_html(&raw).expect("html"),
            "<p>https://example.com</p>"
        );
        let mut unlinked = Vec::new();
        collect_unlinked_autolink_texts(&doc, &mut unlinked);
        assert_eq!(unlinked, vec!["https://example.com"]);

        assert!(is_openable_url("https://example.com"));
        assert!(is_openable_url("mailto:a@b.com"));
        assert!(!is_openable_url("/relative/path"));
        assert!(!is_openable_url("javascript:alert(1)"));
        assert_eq!(display_url("https://example.com/"), "example.com");
        assert_eq!(display_url("http://example.com/docs"), "example.com/docs");
        assert_eq!(to_link_href("example.com"), Some("https://example.com".to_owned()));
        assert_eq!(to_link_href("javascript:alert(1)"), None);
        assert_eq!(RICHTEXT_ICON_KEYS.len(), 15);
        assert_eq!(
            RichTextExtensionError::new("demo", "transform", None::<&str>).to_string(),
            "RichText cannot adopt Markdown plugin \"demo\": RichText does not run its transform."
        );
    }
}
