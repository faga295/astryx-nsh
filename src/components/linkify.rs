use crate::{NodeContent, link};
use regex::{Captures, Regex};
use std::sync::LazyLock;

/// Map a capture (including its groups) to a link destination or label.
pub struct LinkifyPattern<'a> {
    pub pattern: Regex,
    pub href: Box<dyn Fn(&Captures<'_>) -> String + 'a>,
    pub label: Option<Box<dyn Fn(&Captures<'_>) -> String + 'a>>,
    pub is_external: bool,
}

pub struct UseLinkifyOptions<'a> {
    pub patterns: &'a [LinkifyPattern<'a>],
    pub has_builtins: bool,
}

impl Default for UseLinkifyOptions<'_> {
    fn default() -> Self {
        Self {
            patterns: &[],
            has_builtins: true,
        }
    }
}

/// Turn URL, email and caller-defined matches into native Link children.
pub fn use_linkify(text: &str, options: UseLinkifyOptions<'_>) -> Vec<NodeContent> {
    static URL: LazyLock<Regex> =
        LazyLock::new(|| Regex::new(r#"https?://[^\s<>'")\]},]+"#).unwrap());
    static EMAIL: LazyLock<Regex> =
        LazyLock::new(|| Regex::new(r"[a-zA-Z0-9._%+-]+@[a-zA-Z0-9.-]+\.[a-zA-Z]{2,}").unwrap());
    let mut matches = Vec::new();
    for pattern in options.patterns {
        for captures in pattern.pattern.captures_iter(text) {
            let matched = captures.get(0).unwrap();
            if !matched.is_empty() {
                let label = pattern
                    .label
                    .as_ref()
                    .map_or_else(|| matched.as_str().to_owned(), |f| f(&captures));
                matches.push((
                    matched.range(),
                    (pattern.href)(&captures),
                    label,
                    pattern.is_external,
                ));
            }
        }
    }
    if options.has_builtins {
        for (regex, external) in [(&*URL, true), (&*EMAIL, false)] {
            for found in regex.find_iter(text) {
                let label = found.as_str();
                let url = if external {
                    label.to_owned()
                } else {
                    format!("mailto:{label}")
                };
                matches.push((found.range(), url, label.to_owned(), external));
            }
        }
    }
    matches.sort_by_key(|m| m.0.start);
    let mut nodes = Vec::new();
    let mut cursor = 0;
    for (range, href, label, external) in matches {
        if range.start < cursor {
            continue;
        }
        if cursor < range.start {
            nodes.push(NodeContent::from(&text[cursor..range.start]));
        }
        nodes.push(NodeContent::new(move || {
            link(NodeContent::from(label.clone()))
                .href(href.clone())
                .is_external_link(external)
        }));
        cursor = range.end;
    }
    if cursor < text.len() || nodes.is_empty() {
        nodes.push(NodeContent::from(&text[cursor..]));
    }
    nodes
}
