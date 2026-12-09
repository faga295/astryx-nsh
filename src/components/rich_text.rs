//! Rich text viewer, editor, formatting toolbar, and auto-link plugin.
use super::callback::UiCommand;
use super::control_ref::ControlRef;
use super::field::{FieldLabelIds, field_props, local};
use super::rich_text_core::{
    auto_link_markdown, decode_initial_markdown, editor_state_json_to_markdown_strict,
    editor_state_json_to_plain_text, empty_editor_state_json, markdown_to_editor_state_json,
    sanitize_url, validate_url,
};
use crate::{
    ButtonSize, ButtonVariant, FieldSize, LayerPlacement, NodeContent, TextColor, TextSize,
    TextWeight, theme,
};
use nsh_core::{element::input, prelude::*};
use std::sync::{Arc, Mutex};
use unicode_segmentation::UnicodeSegmentation;

#[derive(Clone, Debug, Default)]
struct RichTextSnapshot {
    markdown: String,
    json: String,
    text: String,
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

#[derive(Clone)]
struct RichTextEditorCtx {
    markdown: Signal<SharedString>,
    undo_stack: Signal<Vec<SharedString>>,
    redo_stack: Signal<Vec<SharedString>>,
    is_disabled: Prop<bool>,
    is_read_only: Prop<bool>,
    auto_link_enabled: Signal<bool>,
    auto_link_urls: Signal<Vec<SharedString>>,
    auto_link_listener: Arc<Mutex<Option<Arc<dyn Fn(Option<SharedString>) + Send + Sync>>>>,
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
        let json: SharedString = markdown_to_editor_state_json(&next_shared).into();
        (self.emit_change)(json);
    }

    fn apply_auto_link(&self, only_after_boundary: bool) {
        if !self.auto_link_enabled.get_untracked() || !self.is_editable() {
            return;
        }
        let current = self.markdown.get_untracked();
        if only_after_boundary && !current.ends_with([' ', '\n', '\t']) {
            return;
        }
        let (linked, urls) = auto_link_markdown(&current);
        if linked != current.as_ref() {
            let next_urls: Vec<SharedString> = urls.into_iter().map(Into::into).collect();
            let last_url = next_urls.last().cloned();
            self.auto_link_urls.set(next_urls);
            self.commit_markdown(linked, true);
            if let Ok(guard) = self.auto_link_listener.lock()
                && let Some(listener) = guard.as_ref()
            {
                listener(last_url);
            }
        }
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
            let mut lines: Vec<&str> = current.lines().collect();
            if let Some(last) = lines.last_mut() {
                let t = last.trim();
                let is_wrapped = match kind {
                    InlineFormatKind::Italic => {
                        let triple = t.starts_with("***") && t.ends_with("***") && t.len() >= 6;
                        let single_only = t.starts_with('*')
                            && t.ends_with('*')
                            && !(t.starts_with("**") && t.ends_with("**"))
                            && t.len() >= 2;
                        triple || single_only
                    }
                    _ => {
                        t.starts_with(open)
                            && t.ends_with(close)
                            && t.len() >= open.len() + close.len()
                    }
                };
                let updated = if is_wrapped {
                    t[open.len()..t.len() - close.len()].to_owned()
                } else {
                    format!("{open}{t}{close}")
                };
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
            current.lines().map(ToOwned::to_owned).collect()
        };
        if let Some(last) = lines.last_mut() {
            let stripped = strip_block_prefix(last);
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

    fn insert_link(&self, url: &str, label: &str) -> bool {
        if !self.is_editable() || !validate_url(url) {
            return false;
        }
        let safe = sanitize_url(url);
        let text_label = if label.trim().is_empty() {
            safe.as_str()
        } else {
            label.trim()
        };
        let snippet = format!("[{text_label}]({safe})");
        let current = self.markdown.get_untracked();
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
            let json: SharedString = markdown_to_editor_state_json(&prev).into();
            (self.emit_change)(json);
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
            let json: SharedString = markdown_to_editor_state_json(&next).into();
            (self.emit_change)(json);
        }
    }
}

fn strip_block_prefix(line: &str) -> &str {
    let trimmed = line.trim_start();
    if let Some(rest) = trimmed
        .strip_prefix("### ")
        .or_else(|| trimmed.strip_prefix("## "))
        .or_else(|| trimmed.strip_prefix("# "))
        .or_else(|| trimmed.strip_prefix("> "))
        .or_else(|| trimmed.strip_prefix("- "))
        .or_else(|| trimmed.strip_prefix("* "))
    {
        return rest;
    }
    if let Some(dot) = trimmed.find(". ")
        && dot > 0
        && trimmed[..dot].chars().all(|c| c.is_ascii_digit())
    {
        return &trimmed[dot + 2..];
    }
    trimmed
}

#[derive(Clone, Debug, Event)]
pub enum RichTextViewEvent {
    #[args(event)]
    ParseError(SharedString),
}

#[derive(Clone, Debug, PartialEq, Props)]
pub struct RichTextViewProps {
    pub value: Prop<SharedString>,
    pub error_fallback: Prop<Option<NodeContent>>,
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
        editor_state_json_to_markdown_strict(&raw)
    });

    effect(move || {
        let raw = props.value.get();
        match editor_state_json_to_markdown_strict(&raw) {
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

    view()
        .role(AccessibilityRole::Region)
        .label(local("Rich text document", "富文本文档"))
        .app_class(props.class_name)
        .inline_style(props.style)
        .w_full()
        .child(dynamic(move || match parsed.get() {
            Ok(md) => crate::markdown(SharedString::from(md)).into_element(),
            Err(_) => match props.error_fallback.get() {
                Some(fallback) => fallback.render(host, "fallback"),
                None => view().into_element(),
            },
        }))
}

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

    let initial_md = decode_initial_markdown(
        props
            .value
            .get_untracked()
            .or_else(|| props.default_value.get_untracked())
            .as_deref(),
    );
    let markdown = signal(SharedString::from(initial_md));
    let undo_stack = signal(Vec::<SharedString>::new());
    let redo_stack = signal(Vec::<SharedString>::new());
    let auto_link_enabled = signal(false);
    let auto_link_urls = signal(Vec::<SharedString>::new());
    let auto_link_listener = Arc::new(Mutex::new(
        Option::<Arc<dyn Fn(Option<SharedString>) + Send + Sync>>::None,
    ));

    effect(move || {
        if let Some(ext) = props.value.get() {
            let decoded = decode_initial_markdown(Some(&ext));
            if markdown.get_untracked().as_ref() != decoded.as_str() {
                markdown.set(decoded.into());
            }
        }
    });

    let snapshot = Arc::new(Mutex::new(RichTextSnapshot::default()));
    {
        let snap = snapshot.clone();
        effect(move || {
            let md = markdown.get();
            let json = markdown_to_editor_state_json(&md);
            let plain = editor_state_json_to_plain_text(&json).unwrap_or_else(|_| md.to_string());
            if let Ok(mut guard) = snap.lock() {
                guard.markdown = md.to_string();
                guard.json = json;
                guard.text = plain;
            }
        });
    }

    let emit_change: Arc<dyn Fn(SharedString) + Send + Sync> = Arc::new(move |json| {
        cx.emit(RichTextEditorEvent::Change(json));
    });

    let focus_fn: Arc<dyn Fn() + Send + Sync> = {
        let r = editor_ref.clone();
        Arc::new(move || {
            if !props.is_disabled.get_untracked() && !props.is_read_only.get_untracked() {
                r.focus();
            }
        })
    };

    let ctx = RichTextEditorCtx {
        markdown,
        undo_stack,
        redo_stack,
        is_disabled: props.is_disabled,
        is_read_only: props.is_read_only,
        auto_link_enabled,
        auto_link_urls,
        auto_link_listener,
        emit_change: emit_change.clone(),
        focus_editor: focus_fn.clone(),
    };
    provide_context(ctx.clone());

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

    let padding_y = move || match props.size.get() {
        FieldSize::Sm => px(6.),
        FieldSize::Md => px(8.),
        FieldSize::Lg => px(12.),
    };

    let editor_min_h = move || match props.min_height.get() {
        Some(len) => Length::from(len),
        None => Length::from(px(84.)),
    };

    let ctx_change = ctx.clone();
    let ctx_blur = ctx.clone();

    let frame = view()
        .rounded(px(6.))
        .border_1()
        .border_color(move || {
            if focused.get() && !field.invalid() {
                theme::focus()
            } else {
                field.status_color()
            }
        })
        .bg(move || {
            if props.is_disabled.get() {
                theme::neutral()
            } else {
                theme::surface()
            }
        })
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
                .px(px(10.))
                .py(padding_y)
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
                            field.description(None, props.is_read_only.get())
                        })
                        .disabled(props.is_disabled)
                        .readonly(move || props.is_disabled.get() || props.is_read_only.get())
                        .min_h(editor_min_h)
                        .w_full()
                        .text_color(move || {
                            if props.is_disabled.get() {
                                theme::text_disabled()
                            } else {
                                theme::foreground()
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
                            let capped = if let Some(limit) = props.max_length.get_untracked() {
                                next.graphemes(true).take(limit as usize).collect::<String>()
                            } else {
                                next.to_owned()
                            };
                            ctx_change.commit_markdown(capped, true);
                            ctx_change.apply_auto_link(true);
                        })
                        .on_blur(move || {
                            focused.set(false);
                            ctx_blur.apply_auto_link(false);
                        }),
                ),
        )
        .child(when(
            move || props.show_preview.get(),
            move || {
                view()
                    .border_t(px(1.))
                    .border_color(theme::border)
                    .px(px(10.))
                    .py(px(8.))
                    .child(crate::markdown(move || {
                        let md = markdown.get();
                        if md.is_empty() {
                            SharedString::default()
                        } else {
                            md
                        }
                    }))
            },
        ))
        .child(when(
            move || props.max_length.get().is_some(),
            move || {
                view()
                    .flex_row()
                    .justify_end()
                    .px(px(10.))
                    .pb(px(6.))
                    .child(
                        crate::text(move || {
                            let limit = props.max_length.get().unwrap_or(0);
                            let count = markdown.get().graphemes(true).count();
                            format!("{count} / {limit}")
                        })
                        .size(TextSize::Small)
                        .color(TextColor::Secondary),
                    )
            },
        ))
        .child(dynamic(move || {
            props
                .plugins
                .get()
                .map(|p| view().h(px(0.)).w(px(0.)).child(p.render(host, "plugins")))
        }));

    field.wrap(frame, focus_entry, None, FieldLabelIds::default(), host)
}

#[derive(Clone, Debug, PartialEq, Props)]
pub struct RichTextEditorToolbarProps {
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
    pub class_name: Prop<Option<SharedString>>,
    #[prop(default)]
    pub style: Prop<nsh_core::element::Style>,
}

#[component]
pub fn RichTextEditorToolbar(props: RichTextEditorToolbarProps) -> impl IntoElement {
    let ctx = use_context::<RichTextEditorCtx>();
    let link_open = signal(false);
    let link_url = signal(SharedString::default());
    let link_label = signal(SharedString::default());
    let link_error = signal(false);

    let toolbar_disabled = {
        let ctx = ctx.clone();
        move || {
            props.is_disabled.get()
                || ctx
                    .as_ref()
                    .is_some_and(|c| !c.is_editable_tracked())
        }
    };

    let toolbar_btn = |content: AnyElement,
                       aria_label: &'static str,
                       disabled_fn: Arc<dyn Fn() -> bool + Send + Sync>,
                       on_click: Arc<dyn Fn() + Send + Sync>| {
        let d1 = disabled_fn.clone();
        let d2 = disabled_fn.clone();
        let d3 = disabled_fn.clone();
        let d4 = disabled_fn.clone();
        view()
            .role(AccessibilityRole::Button)
            .focusable(move || !d1())
            .label(aria_label)
            .accessibility_state(move || AccessibilityState {
                disabled: d2(),
                ..Default::default()
            })
            .px(px(7.))
            .h(px(26.))
            .rounded(px(4.))
            .items_center()
            .justify_center()
            .text_color(move || {
                if d4() {
                    theme::text_disabled()
                } else {
                    theme::foreground()
                }
            })
            .hover(move |h| if !d3() { h.bg(theme::neutral) } else { h })
            .focus(|s| s.border_2().border_color(theme::focus))
            .on_press(move || {
                if !disabled_fn() {
                    on_click();
                }
            })
            .child(content)
    };

    let format_btn = |glyph: &'static str,
                      aria_label: &'static str,
                      disabled_fn: Arc<dyn Fn() -> bool + Send + Sync>,
                      on_click: Arc<dyn Fn() + Send + Sync>| {
        toolbar_btn(
            crate::text(glyph)
                .size(TextSize::Small)
                .weight(TextWeight::Semibold)
                .into_element(),
            aria_label,
            disabled_fn,
            on_click,
        )
    };

    let base_disabled: Arc<dyn Fn() -> bool + Send + Sync> = {
        let td = toolbar_disabled.clone();
        Arc::new(move || td())
    };

    let can_undo_disabled: Arc<dyn Fn() -> bool + Send + Sync> = {
        let td = toolbar_disabled.clone();
        let ctx = ctx.clone();
        Arc::new(move || {
            td() || ctx
                .as_ref()
                .map_or(true, |c| c.undo_stack.with(|s| s.is_empty()))
        })
    };

    let can_redo_disabled: Arc<dyn Fn() -> bool + Send + Sync> = {
        let td = toolbar_disabled.clone();
        let ctx = ctx.clone();
        Arc::new(move || {
            td() || ctx
                .as_ref()
                .map_or(true, |c| c.redo_stack.with(|s| s.is_empty()))
        })
    };

    let mut row = view()
        .role(AccessibilityRole::Group)
        .label(local("Formatting toolbar", "格式工具栏"))
        .app_class(props.class_name)
        .inline_style(props.style)
        .flex_row()
        .flex_wrap()
        .items_center()
        .gap(px(4.))
        .px(px(6.))
        .py(px(4.));

    if props.has_undo_redo.get_untracked() {
        let c1 = ctx.clone();
        let c2 = ctx.clone();
        row = row
            .child(toolbar_btn(
                crate::icon("undo").size(crate::IconSize::Sm).into_element(),
                local("Undo", "撤销"),
                can_undo_disabled,
                Arc::new(move || {
                    if let Some(c) = &c1 {
                        c.undo();
                    }
                }),
            ))
            .child(toolbar_btn(
                crate::icon("redo").size(crate::IconSize::Sm).into_element(),
                local("Redo", "重做"),
                can_redo_disabled,
                Arc::new(move || {
                    if let Some(c) = &c2 {
                        c.redo();
                    }
                }),
            ));
    }

    if props.has_inline_format.get_untracked() {
        for (glyph, label, kind) in [
            ("B", local("Bold", "加粗"), InlineFormatKind::Bold),
            ("I", local("Italic", "斜体"), InlineFormatKind::Italic),
            ("U", local("Underline", "下划线"), InlineFormatKind::Underline),
            (
                "S",
                local("Strikethrough", "删除线"),
                InlineFormatKind::Strikethrough,
            ),
            ("<>", local("Inline code", "行内代码"), InlineFormatKind::Code),
        ] {
            let c = ctx.clone();
            row = row.child(format_btn(
                glyph,
                label,
                base_disabled.clone(),
                Arc::new(move || {
                    if let Some(editor) = &c {
                        editor.toggle_inline(kind);
                    }
                }),
            ));
        }
    }

    if props.has_block_format.get_untracked() {
        for (glyph, label, kind) in [
            ("P", local("Paragraph", "正文"), BlockFormatKind::Paragraph),
            ("H1", local("Heading 1", "一级标题"), BlockFormatKind::H1),
            ("H2", local("Heading 2", "二级标题"), BlockFormatKind::H2),
            ("H3", local("Heading 3", "三级标题"), BlockFormatKind::H3),
            ("❝", local("Quote", "引用"), BlockFormatKind::Quote),
            ("•", local("Bullet list", "无序列表"), BlockFormatKind::Bullet),
            ("1.", local("Numbered list", "有序列表"), BlockFormatKind::Number),
        ] {
            let c = ctx.clone();
            row = row.child(format_btn(
                glyph,
                label,
                base_disabled.clone(),
                Arc::new(move || {
                    if let Some(editor) = &c {
                        editor.apply_block(kind);
                    }
                }),
            ));
        }
    }

    if props.has_link.get_untracked() {
        let link_ctx = ctx.clone();
        let link_btn_disabled = base_disabled.clone();
        let link_trigger = view()
            .role(AccessibilityRole::Button)
            .focusable(move || !link_btn_disabled())
            .label(local("Insert link", "插入链接"))
            .accessibility_state({
                let d = base_disabled.clone();
                move || AccessibilityState {
                    expanded: Some(link_open.get()),
                    disabled: d(),
                    ..Default::default()
                }
            })
            .px(px(7.))
            .h(px(26.))
            .rounded(px(4.))
            .items_center()
            .justify_center()
            .hover({
                let d = base_disabled.clone();
                move |h| if !d() { h.bg(theme::neutral) } else { h }
            })
            .on_press({
                let d = base_disabled.clone();
                move || {
                    if !d() {
                        link_error.set(false);
                        link_open.set(!link_open.get_untracked());
                    }
                }
            })
            .child(
                crate::text(local("Link", "链接"))
                    .size(TextSize::Small)
                    .weight(TextWeight::Semibold),
            );

        let link_popover = crate::popover()
            .is_enabled(false)
            .is_open(move || Some(link_open.get()))
            .placement(LayerPlacement::Below)
            .on_open_change(move |next: &bool| link_open.set(*next))
            .content(move || {
                let c = link_ctx.clone();
                NodeContent::element(
                    view()
                        .bg(theme::surface)
                        .rounded(px(8.))
                        .p(px(10.))
                        .gap(px(8.))
                        .w(px(240.))
                        .child(
                            input()
                                .label(local("Link URL", "链接地址"))
                                .placeholder(local("https://example.com", "https://example.com"))
                                .value(move || link_url.get().to_string())
                                .h(px(30.))
                                .px(px(8.))
                                .rounded(px(6.))
                                .border_1()
                                .border_color(move || {
                                    if link_error.get() {
                                        theme::danger()
                                    } else {
                                        theme::border()
                                    }
                                })
                                .text_color(theme::foreground)
                                .on_change(move |s: &str| {
                                    link_url.set(s.to_owned().into());
                                    link_error.set(false);
                                }),
                        )
                        .child(
                            input()
                                .label(local("Link text", "链接文本"))
                                .placeholder(local("Optional label", "可选显示文本"))
                                .value(move || link_label.get().to_string())
                                .h(px(30.))
                                .px(px(8.))
                                .rounded(px(6.))
                                .border_1()
                                .border_color(theme::border)
                                .text_color(theme::foreground)
                                .on_change(move |s: &str| {
                                    link_label.set(s.to_owned().into());
                                }),
                        )
                        .child(when(
                            move || link_error.get(),
                            || {
                                text(local("Enter a valid http, https, mailto, or tel URL", "请输入有效的链接地址"))
                                    .size(px(12.))
                                    .text_color(theme::danger)
                            },
                        ))
                        .child(
                            view()
                                .flex_row()
                                .justify_end()
                                .gap(px(6.))
                                .child(
                                    crate::button(local("Apply link", "应用链接"))
                                        .size(ButtonSize::Sm)
                                        .variant(ButtonVariant::Primary)
                                        .on_click(move || {
                                            let url = link_url.get_untracked();
                                            let label = link_label.get_untracked();
                                            if let Some(editor) = &c {
                                                if editor.insert_link(&url, &label) {
                                                    link_url.set(SharedString::default());
                                                    link_label.set(SharedString::default());
                                                    link_error.set(false);
                                                    link_open.set(false);
                                                } else {
                                                    link_error.set(true);
                                                }
                                            }
                                        }),
                                ),
                        ),
                )
            })
            .child(link_trigger);

        row = row.child(link_popover);
    }

    row
}

#[derive(Clone, Debug, Event)]
pub enum RichTextEditorAutoLinkPluginEvent {
    #[args(event)]
    Change(Option<SharedString>),
}

#[derive(Clone, Debug, PartialEq, Props)]
pub struct RichTextEditorAutoLinkPluginProps {
    #[prop(default = true)]
    pub is_enabled: Prop<bool>,
    #[prop(default = true)]
    pub open_in_new_tab: Prop<bool>,
}

#[component]
pub fn RichTextEditorAutoLinkPlugin(
    props: RichTextEditorAutoLinkPluginProps,
    cx: Scope<RichTextEditorAutoLinkPluginEvent>,
) -> impl IntoElement {
    let ctx = use_context::<RichTextEditorCtx>();

    if let Some(editor) = ctx {
        let listener: Arc<dyn Fn(Option<SharedString>) + Send + Sync> = Arc::new(move |url| {
            cx.emit(RichTextEditorAutoLinkPluginEvent::Change(url));
        });
        let e1 = editor.clone();
        effect(move || {
            let enabled = props.is_enabled.get();
            e1.auto_link_enabled.set(enabled);
            if let Ok(mut guard) = e1.auto_link_listener.lock() {
                *guard = enabled.then(|| listener.clone());
            }
        });
        cleanup(move || {
            editor.auto_link_enabled.set(false);
            if let Ok(mut guard) = editor.auto_link_listener.lock() {
                *guard = None;
            }
        });
    }

    view().w(px(0.)).h(px(0.))
}
