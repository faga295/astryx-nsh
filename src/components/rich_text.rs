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
    auto_link_markdown_with_matchers_attrs, collect_unlinked_autolink_texts,
    decode_initial_markdown, display_url, editor_state_json_to_html,
    editor_state_json_to_plain_text, empty_editor_state_json, extract_markdown_link_urls,
    find_last_markdown_link, find_markdown_link_at_utf16, find_plain_autolink_at_utf16,
    is_allowed_link_target, is_openable_url, is_unlinked_autolink_node,
    markdown_to_editor_state_json_with_features, new_tab_link_attributes,
    parse_editor_state_json, sanitize_link_target, serialize_plain_text,
    split_merged_table_cells_in_value, table_span_of, to_link_href, unwrap_refused_links_in_value,
};
use crate::{
    ButtonSize, ButtonVariant, FieldSize, FieldStatusPlacement, HeadingLevel, IconColor, IconSize,
    NodeContent, SelectorItem, SelectorOptionData, SelectorVariant, TextSize, TextWeight, button,
    divider, icon, icon_button, selector, theme, toggle_button, toolbar,
};
use nsh_core::{
    AccessibilityState, Checked, LineHeight, NodeId, PointerEvents, WebElement,
    element::{
        CaretEvent, ImageSrc, JsHost, JsIn, JsKind, JsOwned, JsValue, KeyOptions, PropError,
        Selection, TsTypes, input,
    },
    geometry::Axis,
    keymap::When,
    overlay::OverlayAnchor,
    prelude::*,
};
use serde_json::Value;
use std::{
    collections::HashMap,
    sync::{
        Arc, Mutex,
        atomic::{AtomicU64, Ordering},
    },
};
use unicode_segmentation::UnicodeSegmentation;

const DEFAULT_EDITOR_MIN_HEIGHT: f32 = 72.0;

static NEXT_ALT_F10_ID: AtomicU64 = AtomicU64::new(1);

type AltF10Handler = Arc<dyn Fn() -> bool + Send + Sync>;
type AltF10Handlers = Arc<Mutex<Vec<(u64, AltF10Handler)>>>;

fn apply_table_cell_merge(json: String, has_cell_merge: bool) -> String {
    if has_cell_merge || (!json.contains("colSpan") && !json.contains("rowSpan")) {
        return json;
    }
    if let Ok(mut doc) = parse_editor_state_json(&json) {
        split_merged_table_cells_in_value(&mut doc);
        return doc.to_string();
    }
    json
}

// =============================================================================
// Named `plugins` prop types (v0.7.34–v0.7.35)
// =============================================================================

/// Slot state for a single built-in plugin key inside named `plugins`.
#[derive(Clone, Debug, Default, PartialEq)]
pub enum NamedPluginSlot {
    /// Absent, `null`, `false`, `true`, `0`, or `""`: keeps the built-in plugin.
    #[default]
    BuiltIn,
    /// Explicit empty fragment (`<></>`) or empty slot: disables the built-in plugin.
    Disabled,
    /// Custom replacement plugin element.
    Custom(NodeContent),
}

impl NamedPluginSlot {
    pub fn is_off(&self) -> bool {
        matches!(self, Self::Disabled)
    }

    pub fn is_built_in(&self) -> bool {
        matches!(self, Self::BuiltIn)
    }

    pub fn custom(&self) -> Option<&NodeContent> {
        match self {
            Self::Custom(content) => Some(content),
            _ => None,
        }
    }

    fn from_js_entry(value: JsIn<'_>) -> Result<Self, PropError> {
        match value.kind() {
            JsKind::Undefined
            | JsKind::Null
            | JsKind::Bool
            | JsKind::String
            | JsKind::Number => Ok(Self::BuiltIn),
            JsKind::Array => {
                let items = Vec::<NodeContent>::from_js(value)?;
                if items.is_empty() {
                    Ok(Self::Disabled)
                } else {
                    Ok(Self::Custom(NodeContent::List(items)))
                }
            }
            JsKind::Object if value.host().node(value.raw()).is_none() => {
                let off_flag = value
                    .field("__astryxRichTextPluginOff")
                    .ok()
                    .and_then(|f| bool::from_js(f.get()).ok())
                    .unwrap_or(false);
                if off_flag {
                    return Ok(Self::Disabled);
                }
                if let Ok(keys) = value.keys() {
                    let only_children = keys.iter().all(|k| {
                        matches!(
                            k.as_str(),
                            "$$typeof" | "type" | "key" | "ref" | "props" | "children"
                        )
                    });
                    if only_children {
                        let is_fragment_type = value
                            .field("type")
                            .ok()
                            .is_some_and(|t| match t.get().kind() {
                                JsKind::Undefined | JsKind::Null => true,
                                JsKind::String => SharedString::from_js(t.get())
                                    .ok()
                                    .is_some_and(|s| {
                                        s.as_ref() == "Fragment" || s.as_ref() == "react.fragment"
                                    }),
                                _ => false,
                            });
                        let empty_direct = value
                            .field("children")
                            .ok()
                            .is_some_and(|c| c.get().is_nullish());
                        let empty_props = value.field("props").ok().is_some_and(|p| {
                            let p_val = p.get();
                            p_val
                                .keys()
                                .ok()
                                .is_some_and(|pk| pk.iter().all(|k| k == "children"))
                                && p_val
                                    .field("children")
                                    .ok()
                                    .is_some_and(|c| c.get().is_nullish())
                        });
                        if is_fragment_type && (empty_direct || empty_props) {
                            return Ok(Self::Disabled);
                        }
                    }
                }
                Ok(Self::BuiltIn)
            }
            JsKind::Object | JsKind::Function => NodeContent::from_js(value).map(Self::Custom),
            _ => Ok(Self::BuiltIn),
        }
    }
}

/// Named plugin configuration accepted by `RichTextEditor`'s `plugins` prop.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct RichTextEditorPlugins {
    pub history: NamedPluginSlot,
    pub list: NamedPluginSlot,
    pub link: NamedPluginSlot,
    pub markdown_shortcuts: NamedPluginSlot,
    pub table: NamedPluginSlot,
    pub tab_indentation: NamedPluginSlot,
    pub extra: Vec<(SharedString, NodeContent)>,
}

impl JsValue for RichTextEditorPlugins {
    fn ts_type(types: &mut TsTypes) -> String {
        types.declare("RichTextEditorPlugins", |_| {
            "export interface RichTextEditorPlugins { history?: JSX.Element | null | boolean; list?: JSX.Element | null | boolean; link?: JSX.Element | null | boolean; markdownShortcuts?: JSX.Element | null | boolean; table?: JSX.Element | null | boolean; tabIndentation?: JSX.Element | null | boolean; [key: string]: JSX.Element | null | boolean | undefined }".into()
        })
    }

    fn from_js(value: JsIn<'_>) -> Result<Self, PropError> {
        let mut out = Self::default();
        for key in value.keys()? {
            let field = value.field(&key)?;
            let entry_val = field.get();
            match key.as_str() {
                "history" => out.history = NamedPluginSlot::from_js_entry(entry_val)?,
                "list" => out.list = NamedPluginSlot::from_js_entry(entry_val)?,
                "link" => out.link = NamedPluginSlot::from_js_entry(entry_val)?,
                "markdownShortcuts" | "markdown_shortcuts" => {
                    out.markdown_shortcuts = NamedPluginSlot::from_js_entry(entry_val)?;
                }
                "table" => out.table = NamedPluginSlot::from_js_entry(entry_val)?,
                "tabIndentation" | "tab_indentation" => {
                    out.tab_indentation = NamedPluginSlot::from_js_entry(entry_val)?;
                }
                other => {
                    if let NamedPluginSlot::Custom(content) =
                        NamedPluginSlot::from_js_entry(entry_val)?
                    {
                        out.extra.push((other.to_owned().into(), content));
                    }
                }
            }
        }
        Ok(out)
    }

    fn to_js<'a>(&self, host: &'a dyn JsHost) -> Result<JsOwned<'a>, PropError> {
        Ok(JsOwned::new(host, host.null()))
    }
}

/// Accepts either plugin JSX slot children OR a named plugins map on `RichTextEditor`.
#[derive(Clone, Debug, Default, PartialEq)]
pub enum RichTextEditorPluginsProp {
    #[default]
    Default,
    Slot(NodeContent),
    Named(RichTextEditorPlugins),
}

impl From<NodeContent> for RichTextEditorPluginsProp {
    fn from(value: NodeContent) -> Self {
        Self::Slot(value)
    }
}

impl From<Option<NodeContent>> for RichTextEditorPluginsProp {
    fn from(value: Option<NodeContent>) -> Self {
        match value {
            Some(content) => Self::Slot(content),
            None => Self::Default,
        }
    }
}

impl From<RichTextEditorPlugins> for RichTextEditorPluginsProp {
    fn from(value: RichTextEditorPlugins) -> Self {
        Self::Named(value)
    }
}

impl JsValue for RichTextEditorPluginsProp {
    fn ts_type(t: &mut TsTypes) -> String {
        format!("JSX.Element | {}", RichTextEditorPlugins::ts_type(t))
    }

    fn from_js(value: JsIn<'_>) -> Result<Self, PropError> {
        match value.kind() {
            JsKind::Undefined | JsKind::Null => Ok(Self::Default),
            JsKind::Object if value.host().node(value.raw()).is_none() => {
                RichTextEditorPlugins::from_js(value).map(Self::Named)
            }
            _ => NodeContent::from_js(value).map(Self::Slot),
        }
    }

    fn to_js<'a>(&self, host: &'a dyn JsHost) -> Result<JsOwned<'a>, PropError> {
        match self {
            Self::Default => Ok(JsOwned::new(host, host.null())),
            Self::Slot(content) => content.to_js(host),
            Self::Named(named) => named.to_js(host),
        }
    }
}

/// Named plugin configuration accepted by `RichTextView`'s `plugins` prop.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct RichTextViewPlugins {
    pub table: NamedPluginSlot,
    pub extra: Vec<(SharedString, NodeContent)>,
}

impl JsValue for RichTextViewPlugins {
    fn ts_type(types: &mut TsTypes) -> String {
        types.declare("RichTextViewPlugins", |_| {
            "export interface RichTextViewPlugins { table?: JSX.Element | null | boolean; [key: string]: JSX.Element | null | boolean | undefined }".into()
        })
    }

    fn from_js(value: JsIn<'_>) -> Result<Self, PropError> {
        let mut out = Self::default();
        for key in value.keys()? {
            let field = value.field(&key)?;
            let entry_val = field.get();
            match key.as_str() {
                "table" => out.table = NamedPluginSlot::from_js_entry(entry_val)?,
                other => {
                    if let NamedPluginSlot::Custom(content) =
                        NamedPluginSlot::from_js_entry(entry_val)?
                    {
                        out.extra.push((other.to_owned().into(), content));
                    }
                }
            }
        }
        Ok(out)
    }

    fn to_js<'a>(&self, host: &'a dyn JsHost) -> Result<JsOwned<'a>, PropError> {
        Ok(JsOwned::new(host, host.null()))
    }
}

/// Accepts either plugin JSX slot children OR a named plugins map on `RichTextView`.
#[derive(Clone, Debug, Default, PartialEq)]
pub enum RichTextViewPluginsProp {
    #[default]
    Default,
    Slot(NodeContent),
    Named(RichTextViewPlugins),
}

impl From<NodeContent> for RichTextViewPluginsProp {
    fn from(value: NodeContent) -> Self {
        Self::Slot(value)
    }
}

impl From<Option<NodeContent>> for RichTextViewPluginsProp {
    fn from(value: Option<NodeContent>) -> Self {
        match value {
            Some(content) => Self::Slot(content),
            None => Self::Default,
        }
    }
}

impl From<RichTextViewPlugins> for RichTextViewPluginsProp {
    fn from(value: RichTextViewPlugins) -> Self {
        Self::Named(value)
    }
}

impl JsValue for RichTextViewPluginsProp {
    fn ts_type(t: &mut TsTypes) -> String {
        format!("JSX.Element | {}", RichTextViewPlugins::ts_type(t))
    }

    fn from_js(value: JsIn<'_>) -> Result<Self, PropError> {
        match value.kind() {
            JsKind::Undefined | JsKind::Null => Ok(Self::Default),
            JsKind::Object if value.host().node(value.raw()).is_none() => {
                RichTextViewPlugins::from_js(value).map(Self::Named)
            }
            _ => NodeContent::from_js(value).map(Self::Slot),
        }
    }

    fn to_js<'a>(&self, host: &'a dyn JsHost) -> Result<JsOwned<'a>, PropError> {
        match self {
            Self::Default => Ok(JsOwned::new(host, host.null())),
            Self::Slot(content) => content.to_js(host),
            Self::Named(named) => named.to_js(host),
        }
    }
}

/// Shared table configuration context populated by `RichTextEditorTablePlugin`.
#[derive(Clone, Copy)]
struct RichTextTableCtx {
    has_cell_merge: Signal<bool>,
}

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
    focused: Signal<bool>,
    has_selection_event: Signal<bool>,
    selection: Signal<(u32, u32)>,
    caret_bounds: Signal<Option<Bounds<Points>>>,
    link_selection_highlight: Signal<Option<(u32, u32)>>,
    markdown_shortcuts_enabled: Signal<bool>,
    history_enabled: Signal<bool>,
    list_plugin_enabled: Signal<bool>,
    link_plugin_enabled: Signal<bool>,
    table_plugin_enabled: Signal<bool>,
    unlinked_autolinks: Signal<Vec<SharedString>>,
    table_has_cell_merge: Signal<bool>,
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
    alt_f10_handler: AltF10Handlers,
    editor_ref: ElementRef,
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
        let shortcuts = self.markdown_shortcuts_enabled.get_untracked();
        let lists_on = self.list_plugin_enabled.get_untracked();
        let tables_on = self.table_plugin_enabled.get_untracked();
        let has_cell_merge = self.table_has_cell_merge.get_untracked();
        let attrs_guard = self.link_attrs.lock().ok();
        let json = markdown_to_editor_state_json_with_features(
            md,
            default_new_tab,
            attrs_guard.as_deref(),
            shortcuts,
            lists_on,
            tables_on,
        );
        apply_table_cell_merge(json, has_cell_merge)
    }

    fn restore_editor_focus(&self, sel: Option<(u32, u32)>) {
        (self.focus_editor)();
        if let Some((start, end)) = sel {
            self.editor_ref.set_selection(start, end);
        }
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
        if record_history && self.history_enabled.get_untracked() {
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
        let unlinked = self.unlinked_autolinks.get_untracked();
        let skip_unlinked = |url: &str| {
            unlinked.iter().any(|item| {
                let s = item.as_ref();
                s == url
                    || format!("https://{s}") == url
                    || format!("mailto:{s}") == url
                    || display_url(url) == display_url(s)
            })
        };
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
                let unlinked_now = ctx.unlinked_autolinks.get_untracked();
                let filtered_entries: Vec<_> = entries
                    .into_iter()
                    .filter(|(url, _)| {
                        !unlinked_now.iter().any(|item| {
                            let s = item.as_ref();
                            s == url.as_str()
                                || format!("https://{s}") == url.as_str()
                                || format!("mailto:{s}") == url.as_str()
                                || display_url(url) == display_url(s)
                        })
                    })
                    .collect();
                if filtered_entries.is_empty() {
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
                        for (url, attrs_opt) in filtered_entries {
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
        let kept_urls: Vec<String> = urls
            .into_iter()
            .filter(|url| !skip_unlinked(url))
            .collect();
        if linked != current.as_ref() && !kept_urls.is_empty() {
            let mut next_urls = self.auto_link_urls.get_untracked();
            let default_attrs = if open_in_new_tab {
                new_tab_link_attributes()
            } else {
                AutoLinkAttributes::default()
            };
            for url in kept_urls {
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
        let (line_start, line_end, _) = self.active_line_with_cursor(true);
        current[line_start..line_end].to_owned()
    }

    /// Returns `(line_start_byte, line_end_byte, cursor_utf16_in_line)` for the active caret.
    fn active_line_with_cursor(&self, tracked: bool) -> (usize, usize, Option<usize>) {
        let current = if tracked {
            self.markdown.get()
        } else {
            self.markdown.get_untracked()
        };
        let has_sel = if tracked {
            self.has_selection_event.get()
        } else {
            self.has_selection_event.get_untracked()
        };
        if !has_sel {
            let line_start = current.rfind('\n').map_or(0, |idx| idx + 1);
            return (line_start, current.len(), None);
        }
        let sel = if tracked {
            self.selection.get()
        } else {
            self.selection.get_untracked()
        };
        let target_u16 = sel.0 as usize;
        let mut seen_u16 = 0usize;
        let mut line_start = 0usize;
        for segment in current.split_inclusive('\n') {
            let has_nl = segment.ends_with('\n');
            let content_len = if has_nl {
                segment.len() - 1
            } else {
                segment.len()
            };
            let content = &segment[..content_len];
            let seg_u16 = content.encode_utf16().count();
            if target_u16 <= seen_u16 + seg_u16 || !has_nl {
                return (
                    line_start,
                    line_start + content_len,
                    Some(target_u16.saturating_sub(seen_u16).min(seg_u16)),
                );
            }
            seen_u16 += seg_u16 + 1;
            line_start += segment.len();
        }
        (0, current.len(), Some(0))
    }

    /// Returns the currently selected substring, or `None` when collapsed.
    fn selected_text(&self, tracked: bool) -> Option<String> {
        let has_sel = if tracked {
            self.has_selection_event.get()
        } else {
            self.has_selection_event.get_untracked()
        };
        if !has_sel {
            return None;
        }
        let (start_u16, end_u16) = if tracked {
            self.selection.get()
        } else {
            self.selection.get_untracked()
        };
        if end_u16 <= start_u16 {
            return None;
        }
        let current = if tracked {
            self.markdown.get()
        } else {
            self.markdown.get_untracked()
        };
        let start_b = utf16_offset_to_byte(&current, start_u16 as usize)?;
        let end_b = utf16_offset_to_byte(&current, end_u16 as usize)?;
        (end_b > start_b).then(|| current[start_b..end_b].to_owned())
    }

    fn active_link_span(&self, tracked: bool) -> Option<(usize, usize, String, String)> {
        let current = if tracked {
            self.markdown.get()
        } else {
            self.markdown.get_untracked()
        };
        let (line_start, line_end, cursor_opt) = self.active_line_with_cursor(tracked);
        let line = &current[line_start..line_end];
        let found = match cursor_opt {
            Some(cursor_u16) => find_markdown_link_at_utf16(line, cursor_u16),
            None => find_last_markdown_link(line),
        }?;
        let (s, e, label, url) = found;
        if !is_allowed_link_target(&url) {
            return None;
        }
        Some((line_start + s, line_start + e, label, url))
    }

    fn active_plain_autolink_span(&self) -> Option<(usize, usize, String)> {
        let current = self.markdown.get_untracked();
        let (line_start, line_end, cursor_opt) = self.active_line_with_cursor(false);
        let cursor_u16 = cursor_opt?;
        let line = &current[line_start..line_end];
        let (s, e, text) = find_plain_autolink_at_utf16(line, cursor_u16)?;
        Some((line_start + s, line_start + e, text))
    }

    fn active_block_kind(&self) -> BlockFormatKind {
        let line = self.active_line();
        let trimmed = line.trim_start();
        let list_enabled = self.list_plugin_enabled.get();
        if trimmed.starts_with("### ") {
            BlockFormatKind::H3
        } else if trimmed.starts_with("## ") {
            BlockFormatKind::H2
        } else if trimmed.starts_with("# ") {
            BlockFormatKind::H1
        } else if trimmed.starts_with("> ") || trimmed == ">" {
            BlockFormatKind::Quote
        } else if list_enabled && (trimmed.starts_with("- ") || trimmed.starts_with("* ")) {
            BlockFormatKind::Bullet
        } else if list_enabled
            && let Some(dot) = trimmed.find(". ")
            && dot > 0
            && trimmed[..dot].chars().all(|c| c.is_ascii_digit())
        {
            BlockFormatKind::Number
        } else {
            BlockFormatKind::Paragraph
        }
    }

    fn has_active_inline(&self, kind: InlineFormatKind) -> bool {
        if self.has_selection_event.get() {
            let (raw_start, raw_end) = self.selection.get();
            let (start_u16, end_u16) = (raw_start.min(raw_end), raw_start.max(raw_end));
            if start_u16 != end_u16 {
                let current = self.markdown.get();
                if let (Some(start_b), Some(end_b)) = (
                    utf16_offset_to_byte(&current, start_u16 as usize),
                    utf16_offset_to_byte(&current, end_u16 as usize),
                ) && end_b > start_b
                {
                    let selected = &current[start_b..end_b];
                    return has_inline_wrapper(selected.trim(), kind)
                        || has_surrounding_inline_wrapper(&current, start_b, end_b, kind);
                }
            }
        }
        let line = self.active_line();
        let (_, body) = split_block_prefix(&line);
        let stripped = body.trim();
        if stripped.is_empty() {
            return false;
        }
        has_inline_wrapper(stripped, kind)
    }

    fn active_link_parts(&self) -> Option<(String, String)> {
        let (_, _, label, url) = self.active_link_span(false)?;
        Some((label, url))
    }

    fn has_active_link(&self) -> bool {
        self.active_link_span(true).is_some()
    }

    fn toggle_inline(&self, kind: InlineFormatKind) {
        if !self.is_editable() {
            return;
        }
        let (open, close, sample) = inline_delimiters(kind);
        let current = self.markdown.get_untracked();
        if self.has_selection_event.get_untracked() {
            let (raw_start, raw_end) = self.selection.get_untracked();
            let (start_u16, end_u16) = (raw_start.min(raw_end), raw_start.max(raw_end));
            if start_u16 != end_u16
                && let (Some(start_b), Some(end_b)) = (
                    utf16_offset_to_byte(&current, start_u16 as usize),
                    utf16_offset_to_byte(&current, end_u16 as usize),
                )
                && end_b > start_b
            {
                let selected = &current[start_b..end_b];
                let (replace_start, replace_end, replacement, next_sel_start_b, next_sel_end_b) =
                    if has_surrounding_inline_wrapper(&current, start_b, end_b, kind) {
                        let rs = start_b - open.len();
                        let re = end_b + close.len();
                        (rs, re, selected.to_owned(), rs, rs + selected.len())
                    } else if has_inline_wrapper(selected, kind) {
                        let unwrapped = unwrap_inline_wrapper(selected, kind);
                        let ulen = unwrapped.len();
                        (start_b, end_b, unwrapped, start_b, start_b + ulen)
                    } else {
                        let wrapped = format!("{open}{selected}{close}");
                        let ns = start_b + open.len();
                        (start_b, end_b, wrapped, ns, ns + selected.len())
                    };
                let mut next = current.to_string();
                next.replace_range(replace_start..replace_end, &replacement);
                let next_start_u16 = next[..next_sel_start_b].encode_utf16().count() as u32;
                let next_end_u16 = next[..next_sel_end_b].encode_utf16().count() as u32;
                self.commit_markdown(next, true);
                self.selection.set((next_start_u16, next_end_u16));
                self.editor_ref.set_selection(next_start_u16, next_end_u16);
                return;
            }
        }
        let trimmed = current.trim_end();
        let mut next_collapsed_sel = None;
        let next = if trimmed.is_empty() {
            format!("{open}{sample}{close}")
        } else {
            let (line_start, line_end, _) = self.active_line_with_cursor(false);
            let line = &current[line_start..line_end];
            let (prefix, body) = split_block_prefix(line);
            let t = body.trim();
            let updated_body = if t.is_empty() {
                format!("{open}{sample}{close}")
            } else if has_inline_wrapper(t, kind) {
                unwrap_inline_wrapper(t, kind)
            } else {
                format!("{open}{t}{close}")
            };
            let updated = format!("{prefix}{updated_body}");
            if self.has_selection_event.get_untracked() {
                let line_start_u16 = current[..line_start].encode_utf16().count() as u32;
                let line_end_u16 = line_start_u16 + updated.encode_utf16().count() as u32;
                let (cur_s, _) = self.selection.get_untracked();
                let clamped = cur_s.min(line_end_u16);
                if clamped != cur_s {
                    next_collapsed_sel = Some((clamped, clamped));
                }
            }
            let mut out = current.to_string();
            out.replace_range(line_start..line_end, &updated);
            out
        };
        self.commit_markdown(next, true);
        if let Some((ns, ne)) = next_collapsed_sel {
            self.selection.set((ns, ne));
            self.editor_ref.set_selection(ns, ne);
        }
    }

    fn apply_block(&self, kind: BlockFormatKind) {
        if !self.is_editable() {
            return;
        }
        if !self.list_plugin_enabled.get_untracked()
            && matches!(kind, BlockFormatKind::Bullet | BlockFormatKind::Number)
        {
            return;
        }
        let current = self.markdown.get_untracked();
        let (line_start, line_end, _) = self.active_line_with_cursor(false);
        let line = &current[line_start..line_end];
        let (old_prefix, stripped) = split_block_prefix(line);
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
        let updated = format!("{prefix}{stripped}");
        let mut next = current.to_string();
        next.replace_range(line_start..line_end, &updated);
        let next_sel = if self.has_selection_event.get_untracked() {
            let (raw_s, raw_e) = self.selection.get_untracked();
            let line_start_u16 = current[..line_start].encode_utf16().count() as isize;
            let delta_u16 =
                prefix.encode_utf16().count() as isize - old_prefix.encode_utf16().count() as isize;
            let shift = |pos: u32| -> u32 {
                let p = pos as isize;
                if p >= line_start_u16 {
                    (p + delta_u16).max(line_start_u16) as u32
                } else {
                    pos
                }
            };
            Some((shift(raw_s), shift(raw_e)))
        } else {
            None
        };
        self.commit_markdown(next, true);
        if let Some((ns, ne)) = next_sel {
            self.selection.set((ns, ne));
            self.editor_ref.set_selection(ns, ne);
        }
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
            if let Some((start, end, existing_label, _existing_url)) = self.active_link_span(false)
            {
                let next_label = if label.trim().is_empty() {
                    existing_label
                } else {
                    label.trim().to_owned()
                };
                let mut next = current.to_string();
                next.replace_range(start..end, &format!("[{next_label}]({safe})"));
                self.commit_markdown(next, true);
                return true;
            }
        }

        // Applying a URL while caret is inside an unlinked auto-link links that auto-link's text.
        if !replace_existing
            && self.selected_text(false).is_none()
            && let Some((start, end, auto_text)) = self.active_plain_autolink_span()
        {
            let next_label = if label.trim().is_empty() {
                auto_text.clone()
            } else {
                label.trim().to_owned()
            };
            let mut next = current.to_string();
            next.replace_range(start..end, &format!("[{next_label}]({safe})"));
            self.unlinked_autolinks
                .update(|items| items.retain(|u| u.as_ref() != auto_text.as_str()));
            self.commit_markdown(next, true);
            return true;
        }

        // Applying a URL over a non-empty selection links the selected text.
        if !replace_existing
            && let Some(sel_text) = self.selected_text(false)
            && !sel_text.trim().is_empty()
        {
            let (start_u16, end_u16) = self.selection.get_untracked();
            if let (Some(start_b), Some(end_b)) = (
                utf16_offset_to_byte(&current, start_u16 as usize),
                utf16_offset_to_byte(&current, end_u16 as usize),
            ) {
                let next_label = if label.trim().is_empty() {
                    sel_text.clone()
                } else {
                    label.trim().to_owned()
                };
                let mut next = current.to_string();
                next.replace_range(start_b..end_b, &format!("[{next_label}]({safe})"));
                self.unlinked_autolinks
                    .update(|items| items.retain(|u| u.as_ref() != sel_text.as_str()));
                self.commit_markdown(next, true);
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
        if let Some((start, end, label, url)) = self.active_link_span(false) {
            if label == url
                || label == display_url(&url)
                || label.contains('@')
                || label.starts_with("www.")
            {
                let key: SharedString = label.clone().into();
                self.unlinked_autolinks.update(|items| {
                    if !items.iter().any(|existing| existing == &key) {
                        items.push(key);
                    }
                });
            }
            let mut next = current.to_string();
            next.replace_range(start..end, &label);
            self.commit_markdown(next, true);
        }
    }

    fn undo(&self) {
        if !self.is_editable() || !self.history_enabled.get_untracked() {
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
        if !self.is_editable() || !self.history_enabled.get_untracked() {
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

fn utf16_offset_to_byte(text: &str, utf16_offset: usize) -> Option<usize> {
    let mut seen = 0usize;
    for (byte_idx, ch) in text.char_indices() {
        if seen == utf16_offset {
            return Some(byte_idx);
        }
        seen += ch.len_utf16();
        if seen > utf16_offset {
            return None;
        }
    }
    (seen == utf16_offset).then_some(text.len())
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

fn inline_delimiters(kind: InlineFormatKind) -> (&'static str, &'static str, &'static str) {
    match kind {
        InlineFormatKind::Bold => ("**", "**", "bold"),
        InlineFormatKind::Italic => ("*", "*", "italic"),
        InlineFormatKind::Underline => ("<u>", "</u>", "underlined"),
        InlineFormatKind::Strikethrough => ("~~", "~~", "strikethrough"),
        InlineFormatKind::Code => ("`", "`", "code"),
    }
}

fn has_surrounding_inline_wrapper(
    text: &str,
    start_b: usize,
    end_b: usize,
    kind: InlineFormatKind,
) -> bool {
    let before = &text[..start_b];
    let after = &text[end_b..];
    match kind {
        InlineFormatKind::Bold => {
            let lead = before.bytes().rev().take_while(|&b| b == b'*').count();
            let trail = after.bytes().take_while(|&b| b == b'*').count();
            lead >= 2 && trail >= 2
        }
        InlineFormatKind::Italic => {
            let lead = before.bytes().rev().take_while(|&b| b == b'*').count();
            let trail = after.bytes().take_while(|&b| b == b'*').count();
            lead % 2 == 1 && trail % 2 == 1
        }
        InlineFormatKind::Underline => before.ends_with("<u>") && after.starts_with("</u>"),
        InlineFormatKind::Strikethrough => before.ends_with("~~") && after.starts_with("~~"),
        InlineFormatKind::Code => before.ends_with('`') && after.starts_with('`'),
    }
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
            if is_unlinked_autolink_node(node) || !is_allowed_link_target(raw_url) {
                return text("").children(children).into_element();
            }
            let Some(safe_str) = sanitize_link_target(raw_url) else {
                return text("").children(children).into_element();
            };
            let is_disabled =
                use_context::<RichTextEditorCtx>().is_some_and(|ctx| ctx.is_disabled.get());
            let safe_url: SharedString = safe_str.into();
            let target_attr = node
                .get("target")
                .and_then(Value::as_str)
                .map(ToOwned::to_owned);
            let href = safe_url.clone();
            view()
                .role(AccessibilityRole::Link)
                .focusable(!is_disabled)
                .when(!is_disabled, |el| el.__link_href(Some(safe_url.clone())))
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
                .cursor(if is_disabled {
                    Cursor::Default
                } else {
                    Cursor::Pointer
                })
                .focus_visible(|s| interaction::focus_ring_style(s, FocusRingTone::Accent))
                .when(!is_disabled, |el| {
                    el.on_press(move || {
                        let url = href.clone();
                        spawn(async move {
                            if nsh_core::open_url::check_url(&url).is_ok() {
                                let _ = open_url(url.to_string()).await;
                            }
                        });
                    })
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
    table_plugin_enabled: bool,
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
                        .map(|ch| {
                            render_lexical_block(
                                ch,
                                code_languages,
                                plugins,
                                table_plugin_enabled,
                                host,
                            )
                        }),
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
        "table" if !table_plugin_enabled => text(serialize_plain_text(node))
            .selectable(true)
            .text_size(px(14.))
            .line_height(LineHeight::Points(px(20.)))
            .text_color(theme::foreground)
            .into_element(),
        "table" => {
            let rows = node
                .get("children")
                .and_then(Value::as_array)
                .cloned()
                .unwrap_or_default();
            let col_count = rows
                .iter()
                .filter_map(|r| r.get("children").and_then(Value::as_array))
                .map(|cells| {
                    cells
                        .iter()
                        .map(|c| table_span_of(c.get("colSpan")))
                        .sum::<usize>()
                })
                .max()
                .unwrap_or(0);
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
                                    let col_span = table_span_of(cell.get("colSpan"));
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
                                        .flex_grow(col_span as f32)
                                        .basis(px(0.))
                                        .min_w(px(96.0 * col_span as f32))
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
    table_plugin_enabled: bool,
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
                .map(|blk| {
                    render_lexical_block(blk, code_languages, plugins, table_plugin_enabled, host)
                }),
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
    #[prop(default)]
    pub plugins: Prop<RichTextViewPluginsProp>,
    pub namespace: Prop<Option<SharedString>>,
    pub class_name: Prop<Option<SharedString>>,
    #[prop(default)]
    pub style: Prop<nsh_core::element::Style>,
}

#[component]
pub fn RichTextView(props: RichTextViewProps, cx: Scope<RichTextViewEvent>) -> impl IntoElement {
    let host = cx.__host();
    let last_reported = signal(Option::<SharedString>::None);
    let table_has_cell_merge = signal(true);
    provide_context(RichTextTableCtx {
        has_cell_merge: table_has_cell_merge,
    });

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
            let has_cell_merge = table_has_cell_merge.get();
            let table_plugin_enabled = !matches!(
                props.plugins.get(),
                RichTextViewPluginsProp::Named(ref named) if named.table.is_off()
            );
            match parsed.get() {
                Ok(mut doc) => {
                    unwrap_refused_links_in_value(&mut doc);
                    if !has_cell_merge {
                        split_merged_table_cells_in_value(&mut doc);
                    }
                    render_lexical_document(&doc, langs_opt, &plugins, table_plugin_enabled, host)
                }
                Err(_) => match props.error_fallback.get() {
                    Some(fallback) => fallback.render(host, "fallback"),
                    None => view().into_element(),
                },
            }
        }))
        .child(dynamic(move || {
            match props.plugins.get() {
                RichTextViewPluginsProp::Default => None,
                RichTextViewPluginsProp::Slot(p) => {
                    Some(view().h(px(0.)).w(px(0.)).child(p.render(host, "plugins")))
                }
                RichTextViewPluginsProp::Named(named) => {
                    let mut container = view().h(px(0.)).w(px(0.));
                    if let Some(table_plugin) = named.table.custom() {
                        container = container
                            .child(table_plugin.clone().with_host(host).render(host, "table"));
                    }
                    for (key, extra) in named.extra {
                        container = container.child(
                            extra
                                .with_host(host)
                                .render(host, &format!("plugin:{key}")),
                        );
                    }
                    Some(container)
                }
            }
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
        #[prop(default)]
        pub plugins: Prop<RichTextEditorPluginsProp>,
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
    let has_selection_event = signal(false);
    let selection = signal((0_u32, 0_u32));
    let caret_bounds = signal(Option::<Bounds<Points>>::None);
    let link_selection_highlight = signal(Option::<(u32, u32)>::None);
    let table_has_cell_merge = signal(true);
    provide_context(RichTextTableCtx {
        has_cell_merge: table_has_cell_merge,
    });

    let unlinked_autolinks = signal(Vec::<SharedString>::new());
    let markdown_shortcuts_enabled = signal(true);
    let history_enabled = signal(true);
    let list_plugin_enabled = signal(true);
    let link_plugin_enabled = signal(true);
    let table_plugin_enabled = signal(true);
    let synced_history_slot = signal(NamedPluginSlot::BuiltIn);

    let effective_shortcuts = move || match props.plugins.get() {
        RichTextEditorPluginsProp::Named(ref named) => match named.markdown_shortcuts {
            NamedPluginSlot::BuiltIn => props.has_markdown_shortcuts.get(),
            NamedPluginSlot::Disabled | NamedPluginSlot::Custom(_) => false,
        },
        _ => props.has_markdown_shortcuts.get(),
    };

    let effective_shortcuts_untracked = move || match props.plugins.get_untracked() {
        RichTextEditorPluginsProp::Named(ref named) => match named.markdown_shortcuts {
            NamedPluginSlot::BuiltIn => props.has_markdown_shortcuts.get_untracked(),
            NamedPluginSlot::Disabled | NamedPluginSlot::Custom(_) => false,
        },
        _ => props.has_markdown_shortcuts.get_untracked(),
    };

    let decode_external = move |raw: &str| -> String {
        let trimmed = raw.trim();
        if trimmed.starts_with('{')
            && let Ok(val) = parse_editor_state_json(trimmed)
        {
            let mut found_unlinked = Vec::new();
            collect_unlinked_autolink_texts(&val, &mut found_unlinked);
            unlinked_autolinks.set(found_unlinked.into_iter().map(Into::into).collect());
        }
        if !effective_shortcuts_untracked()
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
    let alt_f10_handler: AltF10Handlers = Arc::new(Mutex::new(Vec::new()));

    // Sync named plugin flags and clear Undo/Redo whenever the `history` slot changes.
    effect(move || {
        let plugins = props.plugins.get();
        let (
            next_history_on,
            next_history_slot,
            next_list_on,
            next_link_on,
            next_table_on,
            next_shortcuts_on,
        ) = match &plugins {
            RichTextEditorPluginsProp::Named(named) => {
                let history_on = named.history.is_built_in();
                let history_slot = named.history.clone();
                let list_on = !named.list.is_off();
                let link_on = !named.link.is_off();
                let table_on = !named.table.is_off();
                let shortcuts_on = match named.markdown_shortcuts {
                    NamedPluginSlot::BuiltIn => props.has_markdown_shortcuts.get(),
                    NamedPluginSlot::Disabled | NamedPluginSlot::Custom(_) => false,
                };
                (
                    history_on,
                    history_slot,
                    list_on,
                    link_on,
                    table_on,
                    shortcuts_on,
                )
            }
            _ => (
                true,
                NamedPluginSlot::BuiltIn,
                true,
                true,
                true,
                props.has_markdown_shortcuts.get(),
            ),
        };
        if synced_history_slot.get_untracked() != next_history_slot {
            synced_history_slot.set(next_history_slot);
            undo_stack.update(|s| s.clear());
            redo_stack.update(|s| s.clear());
        }
        history_enabled.set(next_history_on);
        list_plugin_enabled.set(next_list_on);
        link_plugin_enabled.set(next_link_on);
        table_plugin_enabled.set(next_table_on);
        markdown_shortcuts_enabled.set(next_shortcuts_on);
    });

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
            let shortcuts = markdown_shortcuts_enabled.get();
            let lists_on = list_plugin_enabled.get();
            let tables_on = table_plugin_enabled.get();
            let has_cell_merge = table_has_cell_merge.get();
            let attrs_guard = attrs_map.lock().ok();
            let json = apply_table_cell_merge(
                markdown_to_editor_state_json_with_features(
                &md,
                default_new_tab,
                attrs_guard.as_deref(),
                shortcuts,
                    lists_on,
                    tables_on,
                ),
                has_cell_merge,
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
        focused,
        has_selection_event,
        selection,
        caret_bounds,
        link_selection_highlight,
        markdown_shortcuts_enabled,
        history_enabled,
        list_plugin_enabled,
        link_plugin_enabled,
        table_plugin_enabled,
        unlinked_autolinks,
        table_has_cell_merge,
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
        alt_f10_handler: alt_f10_handler.clone(),
        editor_ref,
        emit_change: emit_change.clone(),
        focus_editor: focus_fn.clone(),
    };
    provide_context(ctx.clone());

    // Bind Cmd/Ctrl+K via keymap (`When::Always`, `for_focus: true`) so it fires even while the
    // native multiline input has keyboard focus on both Web and native/Headless hosts.
    {
        let shortcut_ref = link_shortcut_handler.clone();
        let alt_f10_ref = alt_f10_handler.clone();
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
            let f10 = alt_f10_ref.clone();
            on_key_with("alt+f10", opts, move |_| {
                if let Ok(guard) = f10.lock() {
                    for (_, handler) in guard.iter().rev() {
                        if handler() {
                            break;
                        }
                    }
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
            } else if field.status.get().is_some() {
                field.status_color()
            } else {
                theme::border_control()
            }
        })
        .inset_ring(move || if focused.get() { px(2.) } else { px(0.) })
        .inset_ring_color(accent_muted)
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
                        // Keep disabled RichTextEditor in the Tab order (`DisabledTabStop::Focusable`),
                        // announced as disabled via accessibility state + description, drawing the
                        // field focus ring on keyboard focus while refusing all input via readonly.
                        .focusable(true)
                        .project_data("disabled", props.is_disabled)
                        .style_when(move || props.is_disabled.get(), |s| s.cursor(Cursor::Default))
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
                        .on_selection_change(move |sel: &Selection| {
                            has_selection_event.set(true);
                            selection.set((sel.start, sel.end));
                        })
                        .on_caret_move(move |ev: &CaretEvent| {
                            let has_box = ev.page_bounds.size.width > px(0.)
                                || ev.page_bounds.size.height > px(0.);
                            caret_bounds.set(has_box.then_some(ev.page_bounds));
                        })
                        .on_key_down({
                            let alt_f10 = alt_f10_handler.clone();
                            move |ev: &KeyEvent| {
                                if ev.key.eq_ignore_ascii_case("f10")
                                    && ev.modifiers.alt
                                    && !ev.modifiers.ctrl
                                    && !ev.modifiers.cmd
                                    && !ev.modifiers.shift
                                    && let Ok(guard) = alt_f10.lock()
                                {
                                    for (_, handler) in guard.iter().rev() {
                                        if handler() {
                                            break;
                                        }
                                    }
                                }
                            }
                        })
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
                                let _lists_on = list_plugin_enabled.get();
                                let _tables_on = table_plugin_enabled.get();
                                let has_cell_merge = table_has_cell_merge.get();
                                SharedString::from(apply_table_cell_merge(
                                    ctx_p.to_editor_json(&md),
                                    has_cell_merge,
                                ))
                            }),
                    )
            },
        ))
        .child(dynamic(move || {
            match props.plugins.get() {
                RichTextEditorPluginsProp::Default => None,
                RichTextEditorPluginsProp::Slot(p) => {
                    Some(view().h(px(0.)).w(px(0.)).child(p.render(host, "plugins")))
                }
                RichTextEditorPluginsProp::Named(named) => {
                    let mut container = view().h(px(0.)).w(px(0.));
                    for (slot_key, slot) in [
                        ("history", &named.history),
                        ("list", &named.list),
                        ("link", &named.link),
                        ("markdownShortcuts", &named.markdown_shortcuts),
                        ("table", &named.table),
                        ("tabIndentation", &named.tab_indentation),
                    ] {
                        if let Some(custom) = slot.custom() {
                            container = container.child(
                                custom
                                    .clone()
                                    .with_host(host)
                                    .render(host, slot_key),
                            );
                        }
                    }
                    for (key, extra) in named.extra {
                        container = container.child(
                            extra
                                .with_host(host)
                                .render(host, &format!("plugin:{key}")),
                        );
                    }
                    Some(container)
                }
            }
        }));

    let plain_char_count = computed(move || {
        let md = markdown.get();
        let _ver = link_attrs_version.get();
        let _shortcuts = effective_shortcuts();
        let _lists_on = list_plugin_enabled.get();
        let _tables_on = table_plugin_enabled.get();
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
    let saved_link_sel = signal(Option::<(u32, u32)>::None);
    let link_anchor_ref = element_ref();
    let link_url_input_ref = element_ref();
    let link_is_open = move || props.has_link.get() && link_open.get();
    let link_presence = theme::LayerPresence::new(link_is_open, theme::DURATION_EXIT, false);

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
                editor.link_selection_highlight.set(None);
                editor.restore_editor_focus(saved_link_sel.get_untracked());
            } else {
                let sel_snap = editor
                    .has_selection_event
                    .get_untracked()
                    .then(|| editor.selection.get_untracked());
                saved_link_sel.set(sel_snap);
                if let Some((existing_label, existing_url)) = editor.active_link_parts() {
                    link_url.set(existing_url.into());
                    link_label.set(existing_label.into());
                    link_editing_existing.set(true);
                } else {
                    link_url.set(SharedString::default());
                    link_label.set(SharedString::default());
                    link_editing_existing.set(false);
                }
                editor.link_selection_highlight.set(sel_snap);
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
                .is_none_or(|c| !c.history_enabled.get() || c.undo_stack.with(|s| s.is_empty()))
        }
    };

    let can_redo_disabled = {
        let td = toolbar_disabled.clone();
        let ctx = ctx.clone();
        move || {
            td() || ctx
                .as_ref()
                .is_none_or(|c| !c.history_enabled.get() || c.redo_stack.with(|s| s.is_empty()))
        }
    };

    let current_block = {
        let ctx = ctx.clone();
        move || {
            ctx.as_ref()
                .map_or(BlockFormatKind::Paragraph, |c| c.active_block_kind())
        }
    };

    let ctx_opts = ctx.clone();
    let block_options = move || {
        let list_enabled = ctx_opts
            .as_ref()
            .is_none_or(|c| c.list_plugin_enabled.get());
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
        if list_enabled {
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
        }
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
        let block_options = block_options.clone();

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
                    let opts = block_options.clone();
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
                            .options(opts)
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
            move || link_presence.rendered.get(),
            move || {
                let closing =
                    super::anchored_overlay::presence_closing(link_presence, link_is_open);
                let c_apply = ctx_popover.clone();
                let c_apply_url = ctx_popover.clone();
                let c_apply_lbl = ctx_popover.clone();
                let c_rem = ctx_popover.clone();
                let c_cancel = ctx_popover.clone();
                let c_escape = ctx_popover.clone();
                let c_outside = ctx_popover.clone();

                let submit_link = move |editor_opt: &Option<RichTextEditorCtx>| {
                    let url = link_url.get_untracked();
                    let label = link_label.get_untracked();
                    if let Some(editor) = editor_opt {
                        if link_editing_existing.get_untracked() && url.trim().is_empty() {
                            editor.remove_last_link();
                            link_url.set(SharedString::default());
                            link_label.set(SharedString::default());
                            link_error.set(false);
                            link_open.set(false);
                            editor.link_selection_highlight.set(None);
                            editor.restore_editor_focus(saved_link_sel.get_untracked());
                            return;
                        }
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
                            editor.link_selection_highlight.set(None);
                            editor.restore_editor_focus(saved_link_sel.get_untracked());
                        } else {
                            link_error.set(true);
                        }
                    }
                };

                super::anchored_overlay::AnchoredOverlay::new(
                    super::anchored_overlay::AnchorSource::Content(link_anchor_ref),
                    closing,
                )
                    .placement(Placement::Bottom)
                    .align(Align::Start)
                    .offset(px(6.))
                    .build()
                    .on_cancel(move || {
                        link_open.set(false);
                        if let Some(editor) = &c_escape {
                            editor.link_selection_highlight.set(None);
                            editor.restore_editor_focus(saved_link_sel.get_untracked());
                        }
                    })
                    .on_press_outside(move |_: &Point<Points>| {
                        link_open.set(false);
                        if let Some(editor) = &c_outside {
                            editor.link_selection_highlight.set(None);
                            editor.restore_editor_focus(saved_link_sel.get_untracked());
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
                            .style_with(move |s| {
                                theme::layer_enter_style(
                                    s,
                                    link_presence.entered.get(),
                                    theme::LayerMotionPlacement::Below,
                                    effective_rtl(),
                                )
                            })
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
                                    .child(when(
                                        move || link_editing_existing.get(),
                                        move || {
                                            let c_rem = c_rem.clone();
                                            button(local("Remove", "移除"))
                                                .size(ButtonSize::Sm)
                                                .variant(ButtonVariant::Ghost)
                                                .on_click(move || {
                                                    if let Some(editor) = &c_rem {
                                                        editor.remove_last_link();
                                                        editor.link_selection_highlight.set(None);
                                                        editor.restore_editor_focus(
                                                            saved_link_sel.get_untracked(),
                                                        );
                                                    }
                                                    link_open.set(false);
                                                })
                                        },
                                    ))
                                    .child(
                                        button(local("Cancel", "取消"))
                                            .size(ButtonSize::Sm)
                                            .variant(ButtonVariant::Ghost)
                                            .on_click(move || {
                                                link_open.set(false);
                                                if let Some(editor) = &c_cancel {
                                                    editor.link_selection_highlight.set(None);
                                                    editor.restore_editor_focus(
                                                        saved_link_sel.get_untracked(),
                                                    );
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

// =============================================================================
// RichTextEditorTablePlugin (v0.7.34–v0.7.35)
// =============================================================================

#[derive(Clone, Debug, PartialEq, Props)]
pub struct RichTextEditorTablePluginProps {
    /// Whether tables keep merged cells (`colSpan` / `rowSpan`). When `false`, merged cells split
    /// into single cells when displayed.
    #[prop(default = true)]
    pub has_cell_merge: Prop<bool>,
}

#[component]
pub fn RichTextEditorTablePlugin(props: RichTextEditorTablePluginProps) -> impl IntoElement {
    if let Some(table_ctx) = use_context::<RichTextTableCtx>() {
        effect(move || {
            table_ctx.has_cell_merge.set(props.has_cell_merge.get());
        });
        cleanup(move || {
            table_ctx.has_cell_merge.set(true);
        });
    }

    view().w(px(0.)).h(px(0.))
}

// =============================================================================
// RichTextEditorLinkPopoverPlugin (v0.7.34–v0.7.35)
// =============================================================================

#[derive(Clone, Debug, PartialEq, Props)]
pub struct RichTextEditorLinkPopoverPluginProps {
    /// Whether edited links write `target="_blank"` and `rel="noopener noreferrer"`.
    #[prop(default = true)]
    pub has_new_tab_links: Prop<bool>,
    pub class_name: Prop<Option<SharedString>>,
    #[prop(default)]
    pub style: Prop<nsh_core::element::Style>,
}

fn unlink_svg_markup() -> &'static str {
    r#"<svg xmlns="http://www.w3.org/2000/svg" width="16" height="16" viewBox="0 0 24 24" fill="none"><path d="M18 13l2-2a5 5 0 0 0-7-7l-2 2M6 11l-2 2a5 5 0 0 0 7 7l2-2M8 2v3M2 8h3M16 22v-3M22 16h-3" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"/></svg>"#
}

fn unlink_glyph() -> AnyElement {
    svg(ImageSrc::svg_markup(unlink_svg_markup()))
        .size(px(16.))
        .flex_shrink_0()
        .accessibility_elements_hidden(true)
        .into_element()
}

#[component]
pub fn RichTextEditorLinkPopoverPlugin(
    props: RichTextEditorLinkPopoverPluginProps,
) -> impl IntoElement {
    let ctx = use_context::<RichTextEditorCtx>();
    let editing = signal(false);
    let edit_url = signal(SharedString::default());
    let edit_error = signal(false);
    let dismissed_key = signal(Option::<(usize, usize, SharedString)>::None);
    let popover_focused = signal(false);
    let kept_open = signal(false);
    let saved_sel = signal(Option::<(u32, u32)>::None);
    let popover_ref = element_ref();
    let url_input_ref = element_ref();
    popover_ref.on_focus_in(move || popover_focused.set(true));
    popover_ref.on_focus_out(move || popover_focused.set(false));

    let current_link = {
        let ctx = ctx.clone();
        computed(move || {
            let editor = ctx.as_ref()?;
            if !editor.is_editable_tracked() || !editor.link_plugin_enabled.get() {
                return None;
            }
            if editor.has_selection_event.get() {
                let (start, end) = editor.selection.get();
                if start != end {
                    return None;
                }
            }
            let (s, e, label, url) = editor.active_link_span(true)?;
            if !is_allowed_link_target(&url) {
                return None;
            }
            Some((s, e, SharedString::from(label), SharedString::from(url)))
        })
    };
    let last_link = stored(None::<(usize, usize, SharedString, SharedString)>);

    // Clear dismissal once the caret leaves that link.
    {
        let ctx_eff = ctx.clone();
        effect(move || {
            let active = current_link.get().map(|(s, e, _, u)| (s, e, u));
            if active != dismissed_key.get_untracked() {
                if active.is_none() || dismissed_key.get_untracked().is_some() {
                    dismissed_key.set(None);
                }
                if editing.get_untracked() && active.is_none() {
                    editing.set(false);
                    edit_error.set(false);
                    if let Some(editor) = &ctx_eff {
                        editor.link_selection_highlight.set(None);
                    }
                }
            }
        });
    }

    if let Some(editor) = ctx.clone() {
        effect(move || {
            if current_link.get().is_none() {
                kept_open.set(false);
                return;
            }
            if editor.focused.get() || popover_focused.get() || editing.get() {
                kept_open.set(true);
            } else if kept_open.get_untracked() {
                let ed = editor.clone();
                after_answer(move || {
                    if !ed.focused.get_untracked()
                        && !popover_focused.get_untracked()
                        && !editing.get_untracked()
                    {
                        kept_open.try_set(false);
                    }
                });
            }
        });
    }

    let is_visible = {
        let ctx = ctx.clone();
        move || {
            let Some(editor) = ctx.as_ref() else {
                return false;
            };
            let Some((s, e, _, url)) = current_link.get() else {
                return false;
            };
            let key = (s, e, url);
            if dismissed_key.get().as_ref() == Some(&key) && !editing.get() {
                return false;
            }
            editing.get() || editor.focused.get() || popover_focused.get() || kept_open.get()
        }
    };
    let is_visible_memo = {
        let is_visible = is_visible.clone();
        computed(is_visible)
    };
    let popover_is_open = move || is_visible_memo.get();
    let popover_presence =
        theme::LayerPresence::new(popover_is_open, theme::DURATION_EXIT, false);

    if let Some(editor) = ctx.clone() {
        let is_vis_key = is_visible.clone();
        let reg_id = NEXT_ALT_F10_ID.fetch_add(1, Ordering::Relaxed);
        let alt_handler: AltF10Handler = Arc::new(move || {
            if is_vis_key() {
                popover_focused.set(true);
                if editing.get_untracked() {
                    url_input_ref.focus();
                } else {
                    popover_ref.focus();
                }
                true
            } else {
                false
            }
        });
        if let Ok(mut guard) = editor.alt_f10_handler.lock() {
            guard.push((reg_id, alt_handler));
        }
        cleanup(move || {
            if let Ok(mut guard) = editor.alt_f10_handler.lock() {
                guard.retain(|(id, _)| *id != reg_id);
            }
        });
    }

    let ctx_overlay = ctx.clone();
    fn popover_label() -> SharedString {
        super::i18n::translate_key("@astryx.richTextEditor.linkPopover.label", "Link", "链接")
    }
    fn open_label() -> SharedString {
        super::i18n::translate_key(
            "@astryx.richTextEditor.linkPopover.openInNewTab",
            "Open in new tab",
            "在新标签页中打开",
        )
    }
    fn edit_label() -> SharedString {
        super::i18n::translate_key(
            "@astryx.richTextEditor.linkPopover.edit",
            "Edit link",
            "编辑链接",
        )
    }

    view().w(px(0.)).h(px(0.)).child(when(move || popover_presence.rendered.get(), move || {
        cleanup(move || {
            popover_focused.try_set(false);
            kept_open.try_set(false);
        });
        let Some(editor) = ctx_overlay.clone() else {
            return view().into_element();
        };
        let e_cancel = editor.clone();
        let e_outside = editor.clone();
        let e_key = editor.clone();
        let e_apply = editor.clone();
        let e_apply_input = editor.clone();
        let e_remove = editor.clone();
        let e_remove_form = editor.clone();
        let e_cancel_form = editor.clone();
        let e_edit_start = editor.clone();
        let anchor_ref = editor.editor_ref;
        let caret_bounds_sig = editor.caret_bounds;

        let dismiss = move |ed: &RichTextEditorCtx| {
            if editing.get_untracked() {
                editing.set(false);
                edit_error.set(false);
                ed.link_selection_highlight.set(None);
            } else if let Some((s, e, _, url)) = current_link.get_untracked() {
                dismissed_key.set(Some((s, e, url)));
            }
            popover_focused.set(false);
            kept_open.set(false);
            ed.restore_editor_focus(saved_sel.get_untracked());
        };

        let apply_edit = move |ed: &RichTextEditorCtx| {
            let entered = edit_url.get_untracked();
            if entered.trim().is_empty() {
                ed.remove_last_link();
                editing.set(false);
                edit_error.set(false);
                ed.link_selection_highlight.set(None);
                ed.restore_editor_focus(saved_sel.get_untracked());
                return;
            }
            let Some(href) = to_link_href(&entered) else {
                edit_error.set(true);
                url_input_ref.focus();
                return;
            };
            if ed.insert_or_update_link(&href, "", props.has_new_tab_links.get_untracked(), true) {
                editing.set(false);
                edit_error.set(false);
                ed.link_selection_highlight.set(None);
                ed.restore_editor_focus(saved_sel.get_untracked());
            } else {
                edit_error.set(true);
                url_input_ref.focus();
            }
        };

        let closing =
            super::anchored_overlay::presence_closing(popover_presence, popover_is_open);
        super::anchored_overlay::AnchoredOverlay::new(
            super::anchored_overlay::AnchorSource::dynamic(move || match caret_bounds_sig.get() {
                Some(b) => OverlayAnchor::Bounds(b),
                None => anchor_ref
                    .node()
                    .map_or(OverlayAnchor::None, OverlayAnchor::Node),
            }),
            closing,
        )
            .placement(Placement::Bottom)
            .align(Align::Start)
            .offset(px(4.))
            .build()
            .on_cancel(move || dismiss(&e_cancel))
            .on_press_outside(move |_: &Point<Points>| dismiss(&e_outside))
            .child(super::table::layer_content(move || {
                let e_key = e_key.clone();
                let e_apply = e_apply.clone();
                let e_apply_input = e_apply_input.clone();
                let e_remove = e_remove.clone();
                let e_remove_form = e_remove_form.clone();
                let e_cancel_form = e_cancel_form.clone();
                let e_edit_start = e_edit_start.clone();
                view()
                    .element_ref(&popover_ref)
                    .focusable(true)
                    .app_class(props.class_name)
                    .inline_style(props.style)
                    .role(AccessibilityRole::Group)
                    .label(popover_label)
                    .bg(theme::surface)
                    .text_color(theme::portal_foreground)
                    .border_1()
                    .border_color(theme::portal_border)
                    .rounded(theme::radius_container)
                    .p(px(8.))
                    .max_w(px(400.))
                    .style_with(move |s| {
                        theme::layer_enter_style(
                            s,
                            popover_presence.entered.get(),
                            theme::LayerMotionPlacement::Below,
                            effective_rtl(),
                        )
                    })
                    .focus_visible(|s| interaction::focus_ring_style(s, FocusRingTone::Accent))
                    .on_key_down(move |ev: &KeyEvent| {
                        if ev.key == "Escape" {
                            dismiss(&e_key);
                        }
                    })
                    .child(dynamic(move || {
                        let link = if let Some(l) = current_link.get() {
                            last_link.replace(Some(l.clone()));
                            l
                        } else if let Some(l) = last_link.with(|l| l.clone()) {
                            l
                        } else {
                            return view().into_element();
                        };
                        let (_, _, _, url_shared) = link;
                        let url_str = url_shared.to_string();
                        if editing.get() {
                            let e_apply = e_apply.clone();
                            let e_apply_input = e_apply_input.clone();
                            let e_remove_form = e_remove_form.clone();
                            let e_cancel_form = e_cancel_form.clone();
                            let e_input_focus = e_apply.clone();
                            view()
                                .flex_col()
                                .gap(px(4.))
                                .w(px(320.))
                                .child(
                                    view()
                                        .flex_row()
                                        .items_center()
                                        .gap(px(4.))
                                        .child(
                                            input()
                                                .element_ref(&url_input_ref)
                                                .flex_1()
                                                .min_w(px(0.))
                                                .label(local("Link URL", "链接地址"))
                                                .placeholder(local(
                                                    "https://example.com",
                                                    "https://example.com",
                                                ))
                                                .value(move || edit_url.get().to_string())
                                                .h(px(28.))
                                                .px(px(8.))
                                                .rounded(theme::radius_inner)
                                                .border_1()
                                                .border_color(move || {
                                                    if edit_error.get() {
                                                        theme::danger()
                                                    } else {
                                                        theme::portal_border()
                                                    }
                                                })
                                                .text_color(theme::portal_foreground)
                                                .on_focus(move || {
                                                    popover_focused.set(true);
                                                    e_input_focus
                                                        .link_selection_highlight
                                                        .set(saved_sel.get_untracked());
                                                })
                                                .on_change(move |next: &str| {
                                                    edit_url.set(next.to_owned().into());
                                                    edit_error.set(false);
                                                })
                                                .on_submit(move |_: &str| {
                                                    apply_edit(&e_apply_input)
                                                }),
                                        )
                                        .child(
                                            icon_button(
                                                local("Update link", "更新链接"),
                                                NodeContent::new(|| {
                                                    icon("check")
                                                        .size(IconSize::Sm)
                                                        .color(IconColor::Inherit)
                                                }),
                                            )
                                            .variant(ButtonVariant::Ghost)
                                            .size(Some(ButtonSize::Sm))
                                            .on_click(move || apply_edit(&e_apply)),
                                        )
                                        .child(
                                            icon_button(
                                                local("Remove link", "移除链接"),
                                                NodeContent::new(unlink_glyph),
                                            )
                                            .variant(ButtonVariant::Ghost)
                                            .size(Some(ButtonSize::Sm))
                                            .on_click(move || {
                                                e_remove_form.remove_last_link();
                                                editing.set(false);
                                                edit_error.set(false);
                                                e_remove_form.link_selection_highlight.set(None);
                                                e_remove_form.restore_editor_focus(
                                                    saved_sel.get_untracked(),
                                                );
                                            }),
                                        )
                                        .child(
                                            icon_button(
                                                local("Cancel", "取消"),
                                                NodeContent::new(|| {
                                                    icon("close")
                                                        .size(IconSize::Sm)
                                                        .color(IconColor::Inherit)
                                                }),
                                            )
                                            .variant(ButtonVariant::Ghost)
                                            .size(Some(ButtonSize::Sm))
                                            .on_click(move || {
                                                editing.set(false);
                                                edit_error.set(false);
                                                e_cancel_form.link_selection_highlight.set(None);
                                                e_cancel_form.restore_editor_focus(
                                                    saved_sel.get_untracked(),
                                                );
                                            }),
                                        ),
                                )
                                .child(when(
                                    move || edit_error.get(),
                                    || {
                                        text(local(
                                            "Enter a valid http, https, mailto, or tel URL",
                                            "请输入有效的链接地址",
                                        ))
                                        .size(px(12.))
                                        .text_color(theme::danger)
                                    },
                                ))
                                .into_element()
                        } else {
                            let openable = is_openable_url(&url_str);
                            let shown_url = display_url(&url_str);
                            let href_open_1: SharedString = url_str.clone().into();
                            let href_open_2: SharedString = url_str.clone().into();
                            let url_for_edit: SharedString = url_str.into();
                            let e_remove = e_remove.clone();
                            let e_edit_start = e_edit_start.clone();
                            view()
                                .flex_row()
                                .items_center()
                                .gap(px(4.))
                                .child(if openable {
                                    view()
                                        .role(AccessibilityRole::Link)
                                        .focusable(true)
                                        .cursor(Cursor::Pointer)
                                        .min_w(px(0.))
                                        .flex_1()
                                        .focus_visible(|s| {
                                            interaction::focus_ring_style(s, FocusRingTone::Accent)
                                        })
                                        .on_press(move || {
                                            let u = href_open_1.clone();
                                            spawn(async move {
                                                if nsh_core::open_url::check_url(&u).is_ok() {
                                                    let _ = open_url(u.to_string()).await;
                                                }
                                            });
                                        })
                                        .child(
                                            text(shown_url)
                                                .underline()
                                                .text_color(theme::accent),
                                        )
                                        .into_element()
                                } else {
                                    text(shown_url)
                                        .text_color(theme::portal_foreground)
                                        .into_element()
                                })
                                .when(openable, |row| {
                                    row.child(
                                        icon_button(
                                            open_label,
                                            NodeContent::new(|| {
                                                icon("externalLink")
                                                    .size(IconSize::Sm)
                                                    .color(IconColor::Inherit)
                                            }),
                                        )
                                        .variant(ButtonVariant::Ghost)
                                        .size(Some(ButtonSize::Sm))
                                        .tooltip(move || Some(open_label()))
                                        .on_click(move || {
                                            let u = href_open_2.clone();
                                            spawn(async move {
                                                if nsh_core::open_url::check_url(&u).is_ok() {
                                                    let _ = open_url(u.to_string()).await;
                                                }
                                            });
                                        }),
                                    )
                                })
                                .child(
                                    icon_button(
                                        edit_label,
                                        NodeContent::new(|| {
                                            icon("edit")
                                                .size(IconSize::Sm)
                                                .color(IconColor::Inherit)
                                        }),
                                    )
                                    .variant(ButtonVariant::Ghost)
                                    .size(Some(ButtonSize::Sm))
                                    .tooltip(move || Some(edit_label()))
                                    .on_click(move || {
                                        let sel = e_edit_start
                                            .has_selection_event
                                            .get_untracked()
                                            .then(|| e_edit_start.selection.get_untracked());
                                        saved_sel.set(sel);
                                        e_edit_start.link_selection_highlight.set(sel);
                                        edit_url.set(url_for_edit.clone());
                                        edit_error.set(false);
                                        editing.set(true);
                                        after_answer(move || url_input_ref.focus());
                                    }),
                                )
                                .child(
                                    icon_button(
                                        local("Remove link", "移除链接"),
                                        NodeContent::new(unlink_glyph),
                                    )
                                    .variant(ButtonVariant::Ghost)
                                    .size(Some(ButtonSize::Sm))
                                    .tooltip(Some(SharedString::from(local(
                                        "Remove link",
                                        "移除链接",
                                    ))))
                                    .on_click(move || {
                                        e_remove.remove_last_link();
                                        e_remove.link_selection_highlight.set(None);
                                        e_remove.restore_editor_focus(saved_sel.get_untracked());
                                    }),
                                )
                                .into_element()
                        }
                    }))
            }))
            .into_element()
    }))
}

// =============================================================================
// RichTextEditorSelectionToolbar (v0.7.34–v0.7.35)
// =============================================================================

#[derive(Clone, Debug, PartialEq, Props)]
pub struct RichTextEditorSelectionToolbarProps {
    /// Whether links created from this toolbar open in a new tab.
    #[prop(default = true)]
    pub has_new_tab_links: Prop<bool>,
    pub class_name: Prop<Option<SharedString>>,
    #[prop(default)]
    pub style: Prop<nsh_core::element::Style>,
}

#[component]
pub fn RichTextEditorSelectionToolbar(
    props: RichTextEditorSelectionToolbarProps,
) -> impl IntoElement {
    let ctx = use_context::<RichTextEditorCtx>();
    let toolbar_focused = signal(false);
    let kept_open = signal(false);
    let link_open = signal(false);
    let link_presence =
        theme::LayerPresence::new(move || link_open.get(), theme::DURATION_EXIT, false);
    let link_url = signal(SharedString::default());
    let link_error = signal(false);
    let saved_sel = signal(Option::<(u32, u32)>::None);
    let surface_ref = element_ref();
    let link_anchor_ref = element_ref();
    let link_input_ref = element_ref();
    surface_ref.on_focus_in(move || toolbar_focused.set(true));
    surface_ref.on_focus_out(move || toolbar_focused.set(false));

    if let Some(editor) = ctx.clone() {
        effect(move || {
            let has_text_sel = editor.is_editable_tracked()
                && editor
                    .selected_text(true)
                    .is_some_and(|s| !s.trim().is_empty());
            if !has_text_sel {
                kept_open.set(false);
                return;
            }
            if editor.focused.get() || toolbar_focused.get() || link_open.get() {
                kept_open.set(true);
            } else if kept_open.get_untracked() {
                let ed = editor.clone();
                after_answer(move || {
                    if !ed.focused.get_untracked()
                        && !toolbar_focused.get_untracked()
                        && !link_open.get_untracked()
                    {
                        kept_open.try_set(false);
                    }
                });
            }
        });
    }

    let is_shown = {
        let ctx = ctx.clone();
        move || {
            let Some(editor) = ctx.as_ref() else {
                return false;
            };
            if !editor.is_editable_tracked() {
                return false;
            }
            let has_text_sel = editor
                .selected_text(true)
                .is_some_and(|s| !s.trim().is_empty());
            has_text_sel
                && (editor.focused.get()
                    || toolbar_focused.get()
                    || link_open.get()
                    || kept_open.get())
        }
    };
    let is_shown_memo = {
        let is_shown = is_shown.clone();
        computed(is_shown)
    };
    let toolbar_is_open = move || is_shown_memo.get();
    let toolbar_presence =
        theme::LayerPresence::new(toolbar_is_open, theme::DURATION_EXIT, false);

    if let Some(editor) = ctx.clone() {
        let is_shown_key = is_shown.clone();
        let reg_id = NEXT_ALT_F10_ID.fetch_add(1, Ordering::Relaxed);
        let alt_handler: AltF10Handler = Arc::new(move || {
            if is_shown_key() {
                toolbar_focused.set(true);
                surface_ref.focus();
                true
            } else {
                false
            }
        });
        if let Ok(mut guard) = editor.alt_f10_handler.lock() {
            guard.push((reg_id, alt_handler));
        }
        cleanup(move || {
            if let Ok(mut guard) = editor.alt_f10_handler.lock() {
                guard.retain(|(id, _)| *id != reg_id);
            }
        });
    }

    let toolbar_label = move || {
        super::i18n::translate_key(
            "@astryx.richTextEditor.selectionToolbar.label",
            "Selected text",
            "所选文本",
        )
    };

    let ctx_overlay = ctx.clone();

    view().w(px(0.)).h(px(0.)).child(when(move || toolbar_presence.rendered.get(), move || {
        cleanup(move || {
            toolbar_focused.try_set(false);
            kept_open.try_set(false);
        });
        let Some(editor) = ctx_overlay.clone() else {
            return view().into_element();
        };
        let e_key = editor.clone();
        let e_inline = editor.clone();
        let e_link_check = editor.clone();
        let e_link_open = editor.clone();
        let e_link_active = editor.clone();
        let e_popover = editor.clone();
        let anchor_ref = editor.editor_ref;
        let caret_bounds_sig = editor.caret_bounds;

        let return_to_editor = move |ed: &RichTextEditorCtx| {
            link_open.set(false);
            link_error.set(false);
            toolbar_focused.set(false);
            kept_open.set(false);
            ed.link_selection_highlight.set(None);
            ed.restore_editor_focus(saved_sel.get_untracked());
        };

        let actions = NodeContent::new(move || {
            let mut row = view().flex_row().items_center().gap(px(4.));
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
                (
                    "code",
                    local("Inline code", "行内代码"),
                    InlineFormatKind::Code,
                ),
            ] {
                let c_press = e_inline.clone();
                let c_active = e_inline.clone();
                row = row.child(
                    toggle_button()
                        .label(label)
                        .icon(Some(NodeContent::new(move || {
                            toolbar_glyph(icon_name, false)
                        })))
                        .size(Some(ButtonSize::Sm))
                        .is_icon_only(true)
                        .is_pressed(move || c_active.has_active_inline(kind))
                        .on_pressed_change(SyncCallbackProp::sync(
                            move |(_next, _ev): (bool, crate::ButtonClickEvent)| {
                                c_press.toggle_inline(kind);
                            },
                        )),
                );
            }
            row = row.child(when(
                {
                    let ed = e_link_check.clone();
                    move || ed.link_plugin_enabled.get()
                },
                {
                    let ed_open = e_link_open.clone();
                    let ed_active = e_link_active.clone();
                    move || {
                        let ed_open = ed_open.clone();
                        let ed_active = ed_active.clone();
                        view().element_ref(&link_anchor_ref).child(
                            toggle_button()
                                .label(local("Insert link", "插入链接"))
                                .icon(Some(NodeContent::new(|| toolbar_glyph("link", false))))
                                .size(Some(ButtonSize::Sm))
                                .is_icon_only(true)
                                .is_pressed(move || link_open.get() || ed_active.has_active_link())
                                .on_pressed_change(SyncCallbackProp::sync(
                                    move |(_next, _ev): (bool, crate::ButtonClickEvent)| {
                                        let sel = ed_open.selection.get_untracked();
                                        saved_sel.set(Some(sel));
                                        ed_open.link_selection_highlight.set(Some(sel));
                                        if let Some((_, existing_url)) = ed_open.active_link_parts()
                                        {
                                            link_url.set(existing_url.into());
                                        } else {
                                            link_url.set(SharedString::default());
                                        }
                                        link_error.set(false);
                                        link_open.set(true);
                                        after_answer(move || link_input_ref.focus());
                                    },
                                )),
                        )
                    }
                },
            ));
            row.into_element()
        });

        let closing =
            super::anchored_overlay::presence_closing(toolbar_presence, toolbar_is_open);
        super::anchored_overlay::AnchoredOverlay::new(
            super::anchored_overlay::AnchorSource::dynamic(move || match caret_bounds_sig.get() {
                Some(b) => OverlayAnchor::Bounds(b),
                None => anchor_ref
                    .node()
                    .map_or(OverlayAnchor::None, OverlayAnchor::Node),
            }),
            closing,
        )
            .placement(Placement::Top)
            .align(Align::Center)
            .offset(px(8.))
            .build()
            .on_press_outside(move |_: &Point<Points>| {
                kept_open.set(false);
                toolbar_focused.set(false);
            })
            .child(super::table::layer_content(move || {
                let e_key = e_key.clone();
                let e_popover = e_popover.clone();
                view()
                    .element_ref(&surface_ref)
                    .focusable(true)
                    .app_class(props.class_name)
                    .inline_style(props.style)
                    .bg(theme::surface)
                    .text_color(theme::portal_foreground)
                    .border_1()
                    .border_color(theme::portal_border)
                    .rounded(theme::radius_container)
                    .p(px(2.))
                    .style_with(move |s| {
                        theme::layer_enter_style(
                            s,
                            toolbar_presence.entered.get(),
                            theme::LayerMotionPlacement::Above,
                            effective_rtl(),
                        )
                    })
                    .focus_visible(|s| interaction::focus_ring_style(s, FocusRingTone::Accent))
                    .on_key_down(move |ev: &KeyEvent| {
                        if ev.key == "Escape" {
                            return_to_editor(&e_key);
                        }
                    })
                    .child(
                        toolbar()
                            .label(toolbar_label)
                            .size(Some(ButtonSize::Sm))
                            .start_content(Some(actions.clone())),
                    )
                    .child(when(
                        move || link_presence.rendered.get(),
                        move || {
                            let link_closing = super::anchored_overlay::presence_closing(
                                link_presence,
                                move || link_open.get(),
                            );
                            let e_apply = e_popover.clone();
                            let e_submit = e_popover.clone();
                            let e_cancel = e_popover.clone();
                            let e_outside = e_popover.clone();
                            let submit = move |ed: &RichTextEditorCtx| {
                                let raw = link_url.get_untracked();
                                let Some(href) = to_link_href(&raw) else {
                                    link_error.set(true);
                                    link_input_ref.focus();
                                    return;
                                };
                                let is_existing = ed.active_link_parts().is_some();
                                if ed.insert_or_update_link(
                                    &href,
                                    "",
                                    props.has_new_tab_links.get_untracked(),
                                    is_existing,
                                ) {
                                    return_to_editor(ed);
                                } else {
                                    link_error.set(true);
                                    link_input_ref.focus();
                                }
                            };
                            super::anchored_overlay::AnchoredOverlay::new(
                                super::anchored_overlay::AnchorSource::Content(link_anchor_ref),
                                link_closing,
                            )
                                .placement(Placement::Bottom)
                                .align(Align::Start)
                                .offset(px(6.))
                                .build()
                                .on_cancel(move || return_to_editor(&e_cancel))
                                .on_press_outside(move |_: &Point<Points>| {
                                    return_to_editor(&e_outside)
                                })
                                .child(super::table::layer_content(move || {
                                    let e_apply = e_apply.clone();
                                    let e_submit = e_submit.clone();
                                    view()
                                        .role(AccessibilityRole::Dialog)
                                        .label(local("Insert link", "插入链接"))
                                        .bg(theme::surface)
                                        .text_color(theme::portal_foreground)
                                        .border_1()
                                        .border_color(theme::portal_border)
                                        .rounded(theme::radius_container)
                                        .p(px(8.))
                                        .gap(px(4.))
                                        .w(px(260.))
                                        .style_with(move |s| {
                                            theme::layer_enter_style(
                                                s,
                                                link_presence.entered.get(),
                                                theme::LayerMotionPlacement::Below,
                                                effective_rtl(),
                                            )
                                        })
                                        .child(
                                            view()
                                                .flex_row()
                                                .items_center()
                                                .gap(px(4.))
                                                .child(
                                                    input()
                                                        .element_ref(&link_input_ref)
                                                        .flex_1()
                                                        .min_w(px(0.))
                                                        .label(local("Link URL", "链接地址"))
                                                        .placeholder(local(
                                                            "https://example.com",
                                                            "https://example.com",
                                                        ))
                                                        .value(move || link_url.get().to_string())
                                                        .h(px(28.))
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
                                                        .on_change(move |next: &str| {
                                                            link_url.set(next.to_owned().into());
                                                            link_error.set(false);
                                                        })
                                                        .on_submit(move |_: &str| {
                                                            submit(&e_submit)
                                                        }),
                                                )
                                                .child(
                                                    icon_button(
                                                        local("Apply link", "应用链接"),
                                                        NodeContent::new(|| {
                                                            icon("check")
                                                                .size(IconSize::Sm)
                                                                .color(IconColor::Inherit)
                                                        }),
                                                    )
                                                    .variant(ButtonVariant::Ghost)
                                                    .size(Some(ButtonSize::Sm))
                                                    .on_click(move || submit(&e_apply)),
                                                ),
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
                                }))
                        },
                    ))
            }))
            .into_element()
    }))
}
