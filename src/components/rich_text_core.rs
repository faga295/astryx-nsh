//! Serialized Lexical JSON <-> Markdown / HTML conversion, URL sanitization, and auto-linking.
use super::callback::SyncCallbackProp;
use nsh_core::prelude::*;
use regex::Regex;
use serde_json::{Map, Value, json};
use std::sync::OnceLock;

pub(crate) const FORMAT_BOLD: u64 = 1;
pub(crate) const FORMAT_ITALIC: u64 = 2;
pub(crate) const FORMAT_STRIKETHROUGH: u64 = 4;
pub(crate) const FORMAT_UNDERLINE: u64 = 8;
pub(crate) const FORMAT_CODE: u64 = 16;

/// Attributes written onto links created to open in a new tab (`target="_blank"`, `rel="noopener noreferrer"`).
pub const NEW_TAB_LINK_ATTRIBUTES: (&str, &str) = ("_blank", "noopener noreferrer");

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

fn link_node_with_new_tab(url: &str, children: Vec<Value>, open_in_new_tab: bool) -> Value {
    let (target, rel) = if open_in_new_tab {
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
        "url": sanitize_url(url),
        "version": 1
    })
}

fn parse_inline_nodes(input: &str, open_in_new_tab: bool) -> Vec<Value> {
    let mut nodes = Vec::new();
    let mut plain = String::new();
    let bytes = input.as_bytes();
    let mut i = 0;

    let flush_plain = |plain: &mut String, nodes: &mut Vec<Value>| {
        if !plain.is_empty() {
            nodes.push(text_node(plain, 0));
            plain.clear();
        }
    };

    while i < bytes.len() {
        let rest = &input[i..];

        if rest.starts_with('[')
            && let Some(close_bracket) = rest[1..].find(']')
        {
            let after_bracket = &rest[1 + close_bracket + 1..];
            if after_bracket.starts_with('(')
                && let Some(close_paren) = after_bracket[1..].find(')')
            {
                let label = &rest[1..1 + close_bracket];
                let url = &after_bracket[1..1 + close_paren];
                flush_plain(&mut plain, &mut nodes);
                nodes.push(link_node_with_new_tab(
                    url,
                    vec![text_node(label, 0)],
                    open_in_new_tab,
                ));
                i += 1 + close_bracket + 1 + 1 + close_paren + 1;
                continue;
            }
        }

        if rest.starts_with("<u>")
            && let Some(end) = rest[3..].find("</u>")
        {
            flush_plain(&mut plain, &mut nodes);
            nodes.push(text_node(&rest[3..3 + end], FORMAT_UNDERLINE));
            i += 3 + end + 4;
            continue;
        }

        if rest.starts_with("**")
            && let Some(end) = rest[2..].find("**")
            && end > 0
        {
            flush_plain(&mut plain, &mut nodes);
            nodes.push(text_node(&rest[2..2 + end], FORMAT_BOLD));
            i += 2 + end + 2;
            continue;
        }

        if rest.starts_with("~~")
            && let Some(end) = rest[2..].find("~~")
            && end > 0
        {
            flush_plain(&mut plain, &mut nodes);
            nodes.push(text_node(&rest[2..2 + end], FORMAT_STRIKETHROUGH));
            i += 2 + end + 2;
            continue;
        }

        if rest.starts_with('`')
            && let Some(end) = rest[1..].find('`')
            && end > 0
        {
            flush_plain(&mut plain, &mut nodes);
            nodes.push(text_node(&rest[1..1 + end], FORMAT_CODE));
            i += 1 + end + 1;
            continue;
        }

        if rest.starts_with('*')
            && !rest.starts_with("**")
            && let Some(end) = rest[1..].find('*')
            && end > 0
        {
            flush_plain(&mut plain, &mut nodes);
            nodes.push(text_node(&rest[1..1 + end], FORMAT_ITALIC));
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

fn parse_table_row_cells(line: &str) -> Option<Vec<&str>> {
    let trimmed = line.trim();
    if !trimmed.contains('|') {
        return None;
    }
    let inner = trimmed
        .strip_prefix('|')
        .unwrap_or(trimmed)
        .strip_suffix('|')
        .unwrap_or(trimmed.strip_prefix('|').unwrap_or(trimmed));
    let cells: Vec<&str> = inner.split('|').map(str::trim).collect();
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
        if i + 1 < lines.len()
            && is_table_separator_line(lines[i + 1])
            && let Some(header_cells) = parse_table_row_cells(trimmed)
        {
            let mut table_rows = Vec::new();
            let make_row = |cells: &[&str], header_state: u32| {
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
                                "children": parse_inline_nodes(cell, open_in_new_tab)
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
                "children": parse_inline_nodes(content, open_in_new_tab),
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
                "children": parse_inline_nodes(&joined, open_in_new_tab),
                "direction": "ltr",
                "format": "",
                "indent": 0,
                "type": "quote",
                "version": 1
            }));
            continue;
        }

        if parse_task_item(trimmed).is_some() {
            let mut items = Vec::new();
            let mut value_idx = 1;
            while i < lines.len() {
                let t = lines[i].trim();
                let Some((checked, content)) = parse_task_item(t) else {
                    break;
                };
                items.push(json!({
                    "checked": checked,
                    "children": parse_inline_nodes(content, open_in_new_tab),
                    "direction": "ltr",
                    "format": "",
                    "indent": 0,
                    "type": "listitem",
                    "value": value_idx,
                    "version": 1
                }));
                value_idx += 1;
                i += 1;
            }
            blocks.push(json!({
                "children": items,
                "direction": "ltr",
                "format": "",
                "indent": 0,
                "listType": "check",
                "start": 1,
                "tag": "ul",
                "type": "list",
                "version": 1
            }));
            continue;
        }

        if trimmed.starts_with("- ") || trimmed.starts_with("* ") {
            let mut items = Vec::new();
            let mut value_idx = 1;
            while i < lines.len() {
                let t = lines[i].trim();
                if parse_task_item(t).is_some() {
                    break;
                }
                let item_text = t.strip_prefix("- ").or_else(|| t.strip_prefix("* "));
                let Some(content) = item_text else { break };
                items.push(json!({
                    "children": parse_inline_nodes(content, open_in_new_tab),
                    "direction": "ltr",
                    "format": "",
                    "indent": 0,
                    "type": "listitem",
                    "value": value_idx,
                    "version": 1
                }));
                value_idx += 1;
                i += 1;
            }
            blocks.push(json!({
                "children": items,
                "direction": "ltr",
                "format": "",
                "indent": 0,
                "listType": "bullet",
                "start": 1,
                "tag": "ul",
                "type": "list",
                "version": 1
            }));
            continue;
        }

        if parse_ordered_item(trimmed).is_some() {
            let mut items = Vec::new();
            let mut value_idx = 1;
            while i < lines.len() {
                let t = lines[i].trim();
                let Some(content) = parse_ordered_item(t) else {
                    break;
                };
                items.push(json!({
                    "children": parse_inline_nodes(content, open_in_new_tab),
                    "direction": "ltr",
                    "format": "",
                    "indent": 0,
                    "type": "listitem",
                    "value": value_idx,
                    "version": 1
                }));
                value_idx += 1;
                i += 1;
            }
            blocks.push(json!({
                "children": items,
                "direction": "ltr",
                "format": "",
                "indent": 0,
                "listType": "number",
                "start": 1,
                "tag": "ol",
                "type": "list",
                "version": 1
            }));
            continue;
        }

        blocks.push(json!({
            "children": parse_inline_nodes(line, open_in_new_tab),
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
        "text" => {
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
        "linebreak" => "\n".to_owned(),
        "link" | "autolink" => {
            let url = node.get("url").and_then(Value::as_str).unwrap_or("");
            let safe = sanitize_url(url);
            let label = serialize_children_inline(node);
            if label.is_empty() {
                format!("[{safe}]({safe})")
            } else {
                format!("[{label}]({safe})")
            }
        }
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
        "text" => node
            .get("text")
            .and_then(Value::as_str)
            .unwrap_or("")
            .to_owned(),
        "linebreak" => "\n".to_owned(),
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
                let body = serialize_children_inline(child);
                let quoted = body
                    .lines()
                    .map(|l| format!("> {l}"))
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
                let list_type = child
                    .get("listType")
                    .and_then(Value::as_str)
                    .unwrap_or("bullet");
                let start = child.get("start").and_then(Value::as_u64).unwrap_or(1);
                let items = child
                    .get("children")
                    .and_then(Value::as_array)
                    .map(|arr| {
                        arr.iter()
                            .enumerate()
                            .map(|(idx, item)| {
                                let content = serialize_children_inline(item);
                                match list_type {
                                    "number" => format!("{}. {content}", start + idx as u64),
                                    "check" => {
                                        let checked = item
                                            .get("checked")
                                            .and_then(Value::as_bool)
                                            .unwrap_or(false);
                                        if checked {
                                            format!("- [x] {content}")
                                        } else {
                                            format!("- [ ] {content}")
                                        }
                                    }
                                    _ => format!("- {content}"),
                                }
                            })
                            .collect::<Vec<_>>()
                            .join("\n")
                    })
                    .unwrap_or_default();
                blocks.push(items);
            }
            "table" => {
                let rows = child
                    .get("children")
                    .and_then(Value::as_array)
                    .map(|arr| {
                        arr.iter()
                            .filter_map(|row| {
                                let cells = row.get("children").and_then(Value::as_array)?;
                                let texts: Vec<String> = cells
                                    .iter()
                                    .map(|cell| {
                                        serialize_children_inline(cell).replace('|', "\\|")
                                    })
                                    .collect();
                                Some(texts)
                            })
                            .collect::<Vec<_>>()
                    })
                    .unwrap_or_default();
                if let Some((first, rest)) = rows.split_first()
                    && !first.is_empty()
                {
                    let mut md_rows = Vec::with_capacity(rows.len() + 1);
                    md_rows.push(format!("| {} |", first.join(" | ")));
                    md_rows.push(format!(
                        "| {} |",
                        first.iter().map(|_| "---").collect::<Vec<_>>().join(" | ")
                    ));
                    for r in rest {
                        md_rows.push(format!("| {} |", r.join(" | ")));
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
        "text" => {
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
        "linebreak" => "<br>".to_owned(),
        "link" | "autolink" => {
            let url = node.get("url").and_then(Value::as_str).unwrap_or("");
            let safe = escape_html(&sanitize_url(url));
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
        _ => serialize_children_html(node),
    }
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
                html_blocks.push(format!(
                    "<blockquote>{}</blockquote>",
                    serialize_children_html(child)
                ));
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
                let list_type = child
                    .get("listType")
                    .and_then(Value::as_str)
                    .unwrap_or("bullet");
                let tag = if list_type == "number" { "ol" } else { "ul" };
                let items = child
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
                                    format!(
                                        "<li><input type=\"checkbox\" disabled{attr}> {body}</li>"
                                    )
                                } else {
                                    format!("<li>{body}</li>")
                                }
                            })
                            .collect::<Vec<_>>()
                            .join("")
                    })
                    .unwrap_or_default();
                html_blocks.push(format!("<{tag}>{items}</{tag}>"));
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
                                                format!(
                                                    "<{tag}>{}</{tag}>",
                                                    serialize_children_html(cell)
                                                )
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

/// Convert bare URLs and email addresses outside fenced code blocks, inline code,
/// and existing Markdown links into sanitized Markdown links.
pub fn auto_link_markdown(markdown: &str) -> (String, Vec<String>) {
    let mut out_lines = Vec::new();
    let mut detected = Vec::new();
    let mut in_code_fence = false;

    for line in markdown.lines() {
        let trimmed = line.trim();
        if trimmed.starts_with("```") {
            in_code_fence = !in_code_fence;
            out_lines.push(line.to_owned());
            continue;
        }
        if in_code_fence {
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
    let mut out_lines = Vec::new();
    let mut detected = Vec::new();
    let mut in_code_fence = false;

    for line in markdown.lines() {
        let trimmed = line.trim();
        if trimmed.starts_with("```") {
            in_code_fence = !in_code_fence;
            out_lines.push(line.to_owned());
            continue;
        }
        if in_code_fence {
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

async fn auto_link_line_with_matchers(
    line: &str,
    matchers: &[AutoLinkMatcher],
) -> (String, Vec<String>) {
    let mut out = String::with_capacity(line.len());
    let mut urls = Vec::new();
    let mut i = 0;

    while i < line.len() {
        let rest = &line[i..];

        if rest.starts_with('[')
            && let Some(cb) = rest[1..].find(']')
            && rest[1 + cb + 1..].starts_with('(')
            && let Some(cp) = rest[1 + cb + 2..].find(')')
        {
            let end = 1 + cb + 2 + cp + 1;
            out.push_str(&rest[..end]);
            i += end;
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

        let seg_end = rest.find(['[', '`']).unwrap_or(rest.len());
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
            let mut earliest: Option<(usize, usize, String, String)> = None;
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
                    if !validate_url(&candidate_url) {
                        continue;
                    }
                    let safe_url = sanitize_url(&candidate_url);
                    let raw_text = if found.text.is_empty() {
                        slice[start_b..end_b].to_owned()
                    } else {
                        found.text.to_string()
                    };
                    if earliest.as_ref().is_none_or(|(best_s, ..)| start_b < *best_s) {
                        earliest = Some((start_b, end_b, raw_text, safe_url));
                    }
                }
            }
            let Some((start_b, end_b, raw_text, safe_url)) = earliest else {
                out.push_str(slice);
                break;
            };
            out.push_str(&slice[..start_b]);
            out.push_str(&format!("[{raw_text}]({safe_url})"));
            urls.push(safe_url);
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

        if rest.starts_with('[')
            && let Some(cb) = rest[1..].find(']')
            && rest[1 + cb + 1..].starts_with('(')
            && let Some(cp) = rest[1 + cb + 2..].find(')')
        {
            let end = 1 + cb + 2 + cp + 1;
            out.push_str(&rest[..end]);
            i += end;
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

        let seg_end = rest.find(['[', '`']).unwrap_or(rest.len());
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
}
