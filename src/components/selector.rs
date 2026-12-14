//! Single-value selection with a searchable listbox or bottom sheet.
use super::{
    field::{
        FieldLabelIds, accent_muted, body_input_font_size, control_border, control_foreground,
        control_surface, effective_rtl, field_props, hover_inset_ring_color,
        input_group_item_class, local, secondary_icon_slot, tip,
    },
    interaction::{self, FocusRingTone, InteractiveChromeOptions},
};
use crate::{
    CallbackProp, ContentRenderer, FieldSize, FieldStatusPlacement, LayerPlacement, NodeContent,
    PopoverPresentation, SyncCallbackProp, theme,
};
use nsh_core::{
    element::{JsHost, JsIn, JsOwned, JsValue, PropError, Settles, TsTypes, input, layout_rtl},
    keymap::When,
    prelude::*,
};
use unicode_normalization::{UnicodeNormalization, char::is_combining_mark};

/// The trigger's logical side, following the surrounding layout direction.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PropEnum)]
pub enum SelectorPlacement {
    Above,
    #[default]
    Below,
    Start,
    End,
}

impl From<SelectorPlacement> for LayerPlacement {
    fn from(value: SelectorPlacement) -> Self {
        match value {
            SelectorPlacement::Above => Self::Above,
            SelectorPlacement::Below => Self::Below,
            SelectorPlacement::Start => Self::Start,
            SelectorPlacement::End => Self::End,
        }
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PropEnum)]
pub enum SelectorVariant {
    #[default]
    Input,
    Secondary,
    Ghost,
}
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PropEnum)]
pub enum SelectorIndicatorPosition {
    Start,
    #[default]
    End,
}

#[derive(Clone, Debug, Default, PartialEq, JsObject)]
pub struct SelectorOptionData {
    pub value: SharedString,
    pub label: Option<SharedString>,
    pub description: Option<NodeContent>,
    pub disabled: Option<bool>,
    pub icon: Option<NodeContent>,
    /// Reserved by upstream for multi-select rows.
    pub action: Option<NodeContent>,
}
impl SelectorOptionData {
    pub(super) fn title(&self) -> SharedString {
        self.label.clone().unwrap_or_else(|| self.value.clone())
    }
}
#[derive(Clone, Debug, PartialEq)]
pub enum SelectorItem {
    Option(SelectorOptionData),
    Divider,
    Section {
        title: Option<SharedString>,
        options: Vec<SelectorOptionData>,
    },
}
impl From<&str> for SelectorItem {
    fn from(v: &str) -> Self {
        Self::Option(SelectorOptionData {
            value: v.to_owned().into(),
            ..Default::default()
        })
    }
}
impl JsValue for SelectorItem {
    fn ts_type(types: &mut TsTypes) -> String {
        SelectorOptionData::ts_type(types);
        types.declare("SelectorDivider", |_| {
            "export interface SelectorDivider { type: 'divider'; }".into()
        });
        types.declare("SelectorSection", |_| "export interface SelectorSection { type: 'section'; title?: string; options: SelectorOptionData[]; }".into());
        types.declare("SelectorOptionType", |_| "export type SelectorOptionType = string | SelectorOptionData | SelectorDivider | SelectorSection;".into());
        types.declare("SelectorItem", |_| {
            "export type SelectorItem = SelectorOptionType;".into()
        })
    }
    fn from_js(v: JsIn<'_>) -> Result<Self, PropError> {
        if let Some(s) = v.as_string() {
            return Ok(Self::from(s.as_str()));
        }
        match v.field("type")?.get().as_string().as_deref() {
            Some("divider") => Ok(Self::Divider),
            Some("section") => Ok(Self::Section {
                title: Option::from_js(v.field("title")?.get())?,
                options: Vec::from_js(v.field("options")?.get())?,
            }),
            None => SelectorOptionData::from_js(v).map(Self::Option),
            _ => Err(v.expected("a selector option, divider or section")),
        }
    }
    fn to_js<'a>(&self, h: &'a dyn JsHost) -> Result<JsOwned<'a>, PropError> {
        if let Self::Option(o) = self {
            return o.to_js(h);
        }
        let obj = JsOwned::new(h, h.new_object()?);
        let kind = if let Self::Section { title, options } = self {
            h.set_field(obj.get().raw(), "title", title.to_js(h)?.into_raw())?;
            h.set_field(obj.get().raw(), "options", options.to_js(h)?.into_raw())?;
            "section"
        } else {
            "divider"
        };
        h.set_field(
            obj.get().raw(),
            "type",
            SharedString::from(kind).to_js(h)?.into_raw(),
        )?;
        Ok(obj)
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PropEnum)]
pub enum SelectorOptionLayout {
    #[default]
    Stacked,
    Inline,
}
#[derive(Clone, Debug, PartialEq, Props)]
pub struct SelectorOptionProps {
    /// Accessible name shown above the control.
    pub label: Prop<NodeContent>,
    /// Supporting content shown below the label.
    pub description: Prop<Option<NodeContent>>,
    /// Optional leading icon.
    pub icon: Prop<Option<NodeContent>>,
    /// Optional trailing content.
    pub end_content: Prop<Option<NodeContent>>,
    /// Arrange the label and description inline or stacked.
    #[prop(default)]
    pub layout: Prop<SelectorOptionLayout>,
}
/// Lay out an option label with supporting text, an icon and a trailing accessory.
#[component]
pub fn SelectorOption(props: SelectorOptionProps, cx: Scope<NoEvent>) -> impl IntoElement {
    view()
        .flex_row()
        .gap(px(8.))
        .items_center()
        .child(dynamic(move || {
            props
                .icon
                .get()
                .map(|i| super::icon::render_icon(&i, cx.__host(), "icon", px(16.)))
        }))
        .child(
            view()
                .flex_1()
                .min_w(px(0.))
                .style_with(move |s| {
                    if props.layout.get() == SelectorOptionLayout::Inline {
                        s.flex_row().gap(px(4.))
                    } else {
                        s.flex_col()
                    }
                })
                .child(dynamic(move || {
                    props.label.get().render(cx.__host(), "label")
                }))
                .child(NodeContent::place(
                    props.description,
                    cx.__host(),
                    "description",
                    |v| v.text_size(px(12.)).text_color(theme::secondary_foreground),
                )),
        )
        .child(NodeContent::place(
            props.end_content,
            cx.__host(),
            "end",
            |v| v,
        ))
}

field_props!(SelectorProps {
    /// Options, sections and dividers in display order.
    pub options: Prop<Vec<SelectorItem>>,
    /// Controlled value displayed by the control.
    pub value: Prop<Option<SharedString>>,
    /// Receives the proposed controlled value.
    pub on_change: Prop<Option<SyncCallbackProp<Option<SharedString>>>>,
    /// Runs after the change handler and may complete asynchronously.
    pub change_action: Prop<Option<CallbackProp<Option<SharedString>,Settles>>>,
    /// Prompt displayed while the value is empty.
    pub placeholder: Prop<Option<SharedString>>,
    /// Name included in the native event target.
    pub html_name: Prop<Option<SharedString>>,
    /// Receives the cancelable trigger press before toggling the list.
    pub on_click: Prop<Option<crate::ButtonClickHandler>>,
    /// Receives a snapshot when the control gains focus.
    pub on_focus: Prop<Option<crate::TextEntryHandler>>,
    /// Receives the key and current controlled value.
    pub on_key_down: Prop<Option<crate::TextEntryHandler>>,
    /// NSH utility classes applied to the control surface.
    pub control_class_name: Prop<Option<SharedString>>,
    /// Native style applied to the control surface.
    #[prop(default)]
    pub control_style: Prop<nsh_core::element::Style>,
    /// Select the control's height and padding.
    #[prop(default)]
    pub size: Prop<FieldSize>,
    /// Choose the input, secondary or ghost trigger appearance.
    #[prop(default)]
    pub variant: Prop<SelectorVariant>,
    /// Preserve focus and prevent changes to the value.
    #[prop(default)]
    pub is_read_only: Prop<bool>,
    /// Display a busy indicator.
    #[prop(default)]
    pub is_loading: Prop<bool>,
    /// Explanation available while the field is disabled.
    pub disabled_message: Prop<Option<SharedString>>,
    /// An icon name or native content at the beginning of the control.
    pub start_icon: Prop<Option<NodeContent>>,
    /// Render an option row using its normalized option data.
    pub render_option: Prop<Option<ContentRenderer<SelectorOptionData>>>,
    /// Render the selected option inside the trigger.
    pub render_value: Prop<Option<ContentRenderer<SelectorOptionData>>>,
    /// Place the selection mark before or after the option.
    #[prop(default)]
    pub indicator_position: Prop<SelectorIndicatorPosition>,
    /// Display a search input in the open panel.
    #[prop(default)]
    pub has_search: Prop<bool>,
    /// Show an action that clears a nonempty editable value.
    #[prop(default)]
    pub has_clear: Prop<bool>,
    /// Prompt in the search field.
    pub search_placeholder: Prop<Option<SharedString>>,
    /// Content shown when the options are empty.
    pub empty_text: Prop<Option<NodeContent>>,
    /// Content shown when no options match the query.
    pub empty_search_text: Prop<Option<NodeContent>>,
    /// Anchor side for a popover; omitting it permits selected-row alignment.
    pub placement: Prop<Option<SelectorPlacement>>,
    /// Choose an anchored popover, bottom sheet or adaptive presentation.
    #[prop(default)]
    pub presentation: Prop<PopoverPresentation>,
    /// Open initially when the control is editable.
    #[prop(default)]
    pub is_default_open: Prop<bool>,
});

#[derive(Clone, Debug, PartialEq)]
pub(super) enum Row {
    Item(SelectorOptionData),
    Heading(usize, SharedString),
    Divider(usize),
}
pub(super) fn rows(options: Vec<SelectorItem>, query: &str) -> Vec<Row> {
    let mut out = vec![];
    let query = query.to_lowercase();
    let matches =
        |o: &SelectorOptionData| query.is_empty() || o.title().to_lowercase().contains(&query);
    for (i, entry) in options.into_iter().enumerate() {
        match entry {
            SelectorItem::Option(o) if matches(&o) => out.push(Row::Item(o)),
            SelectorItem::Divider if query.is_empty() => out.push(Row::Divider(i)),
            SelectorItem::Section { title, options } => {
                let mut items = options.into_iter().filter(matches).peekable();
                if items.peek().is_some() {
                    if let Some(title) = title {
                        out.push(Row::Heading(i, title));
                    }
                    out.extend(items.map(Row::Item));
                }
            }
            _ => {}
        }
    }
    out
}
pub(super) fn options(rows: &[Row]) -> impl Iterator<Item = &SelectorOptionData> {
    rows.iter()
        .filter_map(|r| if let Row::Item(o) = r { Some(o) } else { None })
}
#[derive(Clone, Copy)]
struct Navigation {
    open: Signal<bool>,
    query: Signal<String>,
    active: Signal<Option<SharedString>>,
    rows: Memo<Vec<Row>>,
    selected: Memo<Option<SharedString>>,
    frozen: Memo<bool>,
}
impl Navigation {
    fn enabled(self) -> Vec<SharedString> {
        options(&self.rows.get())
            .filter(|o| o.disabled != Some(true))
            .map(|o| o.value.clone())
            .collect()
    }
    fn show(self, last: bool) {
        if self.frozen.get_untracked() {
            return;
        }
        self.query.set(String::new());
        let enabled = self.enabled();
        self.active.set(
            self.selected
                .get()
                .filter(|v| enabled.contains(v))
                .or_else(|| {
                    if last {
                        enabled.last().cloned()
                    } else {
                        enabled.first().cloned()
                    }
                }),
        );
        self.open.set(true);
    }
    fn step(self, key: &str) {
        if !self.open.get() {
            self.show(key == "up");
            return;
        }
        let all = self.enabled();
        if all.is_empty() {
            self.active.set(None);
            return;
        }
        let last = all.len() - 1;
        let current = self
            .active
            .get()
            .and_then(|v| all.iter().position(|x| x == &v));
        let next = match key {
            "home" => 0,
            "end" => last,
            "up" => current.map_or(0, |i| i.saturating_sub(1)),
            "down" => current.map_or(0, |i| (i + 1).min(last)),
            _ => return,
        };
        self.active.set(Some(all[next].clone()));
    }
}
pub struct SelectorApi {
    trigger: ElementRef,
}
#[methods]
impl SelectorApi {
    /// Move keyboard focus to the closed trigger.
    pub fn focus(&self) {
        self.trigger.focus();
    }
    /// Release keyboard focus.
    pub fn blur(&self) {
        self.trigger.blur();
    }
}

/// Choose a controlled value from items, sections or a searchable list.
#[component(methods=SelectorApi)]
pub fn Selector(props: SelectorProps, cx: Scope<NoEvent>) -> impl IntoElement {
    let outer_media = super::media_theme::current_media_scope();
    super::media_theme::reset_media_theme_scope();
    let owner = Owner::current();
    let input_group = use_context::<super::input_group::InputGroupState>();
    let in_group = input_group.is_some();
    let effective_size =
        computed(move || input_group.map_or_else(|| props.size.get(), |g| g.size.get()));
    let effective_disabled = computed(move || {
        props.is_disabled.get() || input_group.is_some_and(|g| g.disabled.get())
    });
    let mut field = props.field();
    field.disabled = Prop::bind(move || effective_disabled.get());
    let host = cx.__host();
    let anchor = element_ref();
    let panel = element_ref();
    let list = element_ref();
    let search = element_ref();
    cx.methods(SelectorApi { trigger: anchor });
    let width = signal(px(0.));
    let room = signal(px(320.));
    let lifecycle = super::action_lifecycle::OptimisticAction::<Option<SharedString>>::new();
    let selected = computed(move || lifecycle.value(|| props.value.get()));
    let frozen = computed(move || effective_disabled.get() || props.is_read_only.get());
    let all = computed(move || rows(props.options.get(), ""));
    let query = signal(String::new());
    let visible = computed(move || {
        if query.get().is_empty() {
            all.get()
        } else {
            rows(props.options.get(), &query.get())
        }
    });
    let open = signal(false);
    let composing = signal(false);
    let search_focused = signal(false);
    let clear_focused = signal(false);
    let nav = Navigation {
        open,
        query,
        active: signal(None),
        rows: visible,
        selected,
        frozen,
    };
    let active_ref = signal(None::<ElementRef>);
    let cover_ref = element_ref();
    let covered = signal(false);
    let focused = signal(false);
    let selected_data = computed(move || {
        selected
            .get()
            .and_then(|v| all.with(|r| options(r).find(|o| o.value == v).cloned()))
    });
    let busy = move || props.is_loading.get() || selected.get() != props.value.get();
    super::field::announce_busy(busy);
    let sheet_mode =
        super::popover::latched_sheet_open(move || open.get(), move || props.presentation.get());
    let sheet = move || sheet_mode.get();
    let close = move |restore: bool| {
        if restore && open.get_untracked() {
            anchor.focus_back(panel);
        }
        open.set(false);
        query.set(String::new());
        active_ref.set(None);
        covered.set(false);
    };
    let commit = move |v: Option<SharedString>, dismiss: bool| {
        if frozen.get() {
            return;
        }
        if let Some(value) = &v
            && !all.with(|r| options(r).any(|o| &o.value == value && o.disabled != Some(true)))
        {
            return;
        }
        let callback = props.on_change.get_untracked().map(|f| f.call(v.clone()));
        let action = props.change_action.get_untracked();
        if dismiss {
            close(true);
        }
        owner.run(|| {
            spawn(async move {
                if let Some(job) = callback
                    && let Err(err) = job.await
                {
                    eprintln!("Selector onChange: {err}");
                    return;
                }
                if let Some(f) = action {
                    if let Err(err) = lifecycle.run_action(v.clone(), f.call(v)).await {
                        eprintln!("Selector changeAction: {err}");
                    }
                }
            })
        });
    };
    let accept = move || {
        if let Some(v) = nav.active.get() {
            commit(Some(v), true);
        }
    };
    let show = move || {
        nav.show(false);
        if props.has_search.get() {
            nav.active.set(None);
        }
    };
    if props.is_default_open.get_untracked() {
        show();
    }
    // Keep the active value through option updates. If it disappears, use
    // the nearest remaining enabled option at its former position.
    let previous = stored(Vec::<SharedString>::new());
    let last_selected = stored(selected.get_untracked());
    effect(move || {
        if !open.get() {
            return;
        }
        if frozen.get() {
            close(false);
            return;
        }
        let enabled = nav.enabled();
        let old = previous.replace(enabled.clone());
        let active = nav.active.get_untracked();
        let value = selected.get();
        if last_selected.replace(value.clone()) != value
            && let Some(v) = value.filter(|v| enabled.contains(v))
        {
            nav.active.set(Some(v));
        } else if active.as_ref().is_some_and(|v| !enabled.contains(v)) {
            let index = old
                .iter()
                .position(|v| Some(v) == active.as_ref())
                .unwrap_or(0);
            let next = old[index.saturating_add(1).min(old.len())..]
                .iter()
                .chain(old[..index.min(old.len())].iter().rev())
                .find(|value| enabled.contains(value))
                .cloned();
            nav.active.set(next);
        }
    });
    effect(move || {
        if frozen.get() || composing.get() || (!focused.get() && !open.get()) {
            return;
        }
        if focused.get()
            && !open.get()
            && !props.has_search.get()
            && props.has_clear.get()
            && selected.get().is_some()
        {
            for key in ["delete", "backspace"] {
                on_key_with(
                    key,
                    KeyOptions {
                        when: When::Always,
                        ..Default::default()
                    },
                    move |_| commit(None, false),
                );
            }
        }
        for (key, step) in [
            ("up", "up"),
            ("down", "down"),
            ("home", "home"),
            ("end", "end"),
            ("pageup", "home"),
            ("pagedown", "end"),
        ] {
            if matches!(step, "home" | "end")
                && (!open.get() || (search_focused.get() && matches!(key, "home" | "end")))
            {
                continue;
            }
            on_key_with(
                key,
                KeyOptions {
                    when: When::Always,
                    repeat: true,
                    ..Default::default()
                },
                move |_| nav.step(step),
            );
        }
        if open.get() {
            for key in ["return", "space"] {
                if key == "space" && props.has_search.get() {
                    continue;
                }
                on_key_with(
                    key,
                    KeyOptions {
                        when: When::Always,
                        ..Default::default()
                    },
                    move |_| accept(),
                );
            }
            on_key_with(
                "escape",
                KeyOptions {
                    when: When::Always,
                    ..Default::default()
                },
                move |_| close(true),
            );
            for key in ["tab", "shift+tab"] {
                if !query.get().is_empty()
                    && ((search_focused.get() && key == "tab")
                        || (clear_focused.get() && key == "shift+tab"))
                {
                    continue;
                }
                on_key_with(
                    key,
                    KeyOptions {
                        when: When::Always,
                        pass_through: true,
                        ..Default::default()
                    },
                    move |_| close(false),
                );
            }
        }
    });
    let typing = stored((String::new(), None::<nsh_core::time::Instant>));
    let typeahead = move |key: &str| {
        let now = nsh_core::time::now();
        let (mut buf, last) = typing.get();
        if last.is_none_or(|last| now.duration_since(last) > std::time::Duration::from_millis(750))
        {
            buf.clear();
        }
        if (buf.is_empty() && key == " ") || key.chars().count() != 1 {
            return;
        }
        if !buf.eq_ignore_ascii_case(key) {
            buf.push_str(key);
        }
        typing.replace((buf.clone(), Some(now)));
        let fold = |s: &str| {
            s.trim_start()
                .to_lowercase()
                .nfd()
                .filter(|c| !is_combining_mark(*c))
                .map(|c| match c {
                    'đ' => 'd',
                    'ł' => 'l',
                    'ø' => 'o',
                    'ħ' => 'h',
                    'ŧ' => 't',
                    'ƀ' => 'b',
                    'ı' => 'i',
                    c => c,
                })
                .collect::<String>()
        };
        let all = all.get();
        let enabled = options(&all)
            .filter(|o| o.disabled != Some(true))
            .collect::<Vec<_>>();
        let current = if open.get() {
            nav.active.get()
        } else {
            selected.get()
        };
        let start = enabled
            .iter()
            .position(|o| Some(&o.value) == current.as_ref())
            .map_or(0, |i| i + usize::from(buf.chars().count() == 1));
        let order = enabled.iter().cycle().skip(start).take(enabled.len());
        let needle = fold(&buf);
        if let Some(o) = order
            .clone()
            .find(|o| o.title().to_lowercase().starts_with(&buf.to_lowercase()))
            .or_else(|| {
                order
                    .clone()
                    .find(|o| fold(&o.title()).starts_with(&needle))
            })
        {
            if open.get() {
                nav.active.set(Some(o.value.clone()));
            } else if current.as_ref() != Some(&o.value) {
                commit(Some(o.value.clone()), false);
                announce_for_accessibility(o.title().to_string());
            }
        }
    };
    let snapshot = move |key: Option<&KeyEvent>| {
        crate::TextEntryEvent::snapshot(
            props.html_name.get(),
            selected.get().unwrap_or_default(),
            key,
            composing.get(),
            None,
        )
    };
    let notify = move |callback: Option<crate::TextEntryHandler>, key: Option<&KeyEvent>| {
        if let Some(f) = callback {
            let task = f.call(snapshot(key));
            spawn(async move {
                if let Err(e) = task.await {
                    eprintln!("Selector event: {e}");
                }
            });
        }
    };
    let pointer_enabled = move || !effective_disabled.get() && !props.is_read_only.get();
    let is_input_variant = move || props.variant.get() == SelectorVariant::Input;
    let trigger_fill = move || match props.variant.get() {
        SelectorVariant::Ghost => interaction::transparent_fill(),
        SelectorVariant::Secondary => theme::neutral(),
        SelectorVariant::Input => control_surface(),
    };
    let trigger = interaction::interactive_cursor(
        view()
            .element_ref(&anchor)
            .flex_1()
            .min_w(px(0.))
            .flex_row()
            .items_center()
            .justify_between()
            .gap(px(8.))
            .min_h(move || {
                if in_group {
                    px(0.)
                } else {
                    let inset = if is_input_variant() { 2. } else { 0. };
                    px((effective_size.get().height().0 - inset).max(16.))
                }
            })
            .text_color(control_foreground)
            .style_when(
                move || !is_input_variant(),
                |s| s.font_weight(FontWeight::MEDIUM),
            )
            .role(move || {
                if props.has_search.get() && !props.is_read_only.get() {
                    AccessibilityRole::Button
                } else {
                    AccessibilityRole::Combobox
                }
            })
            .focusable(true)
            .project_data("disabled", effective_disabled)
            .label(move || field.name())
            .accessibility_value(move || nsh_core::AccessibilityValue {
                text: selected_data.get().map(|o| o.title().as_ref().into()),
                ..Default::default()
            })
            .optional_accessibility_description(move || {
                field.description(props.disabled_message.get(), props.is_read_only.get())
            })
            .accessibility_state(move || AccessibilityState {
                disabled: effective_disabled.get(),
                expanded: Some(open.get()),
                has_popup: !props.is_read_only.get(),
                invalid: field.invalid(),
                busy: busy(),
                ..Default::default()
            })
            .accessibility_controls(move || open.get().then_some(list))
            .accessibility_active_descendant(move || active_ref.get())
            .focus_visible(move |s| {
                if is_input_variant() {
                    s
                } else {
                    interaction::focus_ring_style(s, FocusRingTone::Accent)
                }
            })
            .on_focus(move || {
                focused.set(true);
                notify(props.on_focus.get(), None);
            })
            .on_blur(move || focused.set(false))
            .on_press(move |e: &PressEvent| {
                if effective_disabled.get() {
                    return;
                }
                let keyboard = e.clicks == 0;
                let activate = move || {
                    if !frozen.get() {
                        if open.get() {
                            if keyboard {
                                accept();
                            } else {
                                close(true);
                            }
                        } else {
                            show();
                        }
                    }
                };
                if let Some(f) = props.on_click.get() {
                    let e = crate::ButtonClickEvent::new(*e);
                    let task = e.dispatch_to(&f);
                    owner.run(|| {
                        spawn(async move {
                            if task.await.is_ok() && !e.action_prevented() {
                                activate();
                            }
                        })
                    });
                } else {
                    activate();
                }
            })
            .on_key_down(move |e: &KeyEvent| {
                if effective_disabled.get() {
                    return;
                }
                notify(props.on_key_down.get(), Some(e));
                if frozen.get()
                    || e.modifiers.cmd
                    || ((e.modifiers.ctrl || e.modifiers.alt) && !e.modifiers.alt_graph)
                    || e.key.chars().count() != 1
                {
                    return;
                }
                if props.has_search.get() {
                    if e.key != " " {
                        if !open.get() {
                            show();
                        }
                        query.update(|q| q.push_str(&e.key));
                        nav.active.set(None);
                        after_answer(move || search.focus());
                    }
                } else {
                    typeahead(&e.key);
                }
            })
            .child(when(
                move || props.start_icon.get().is_some(),
                move || {
                    secondary_icon_slot()
                        .content(props.start_icon)
                        .host(host)
                        .key_name("start")
                },
            ))
            .child(view().flex_1().min_w(px(0.)).child(dynamic(move || {
                if let Some(o) = selected_data.get() {
                    if let Some(render) = props.render_value.get() {
                        return render.render(host, "value".into(), o);
                    }
                    return text(o.title()).truncate().into_element();
                }
                text(
                    props
                        .placeholder
                        .get()
                        .unwrap_or_else(|| local("Select…", "请选择…").into()),
                )
                .truncate()
                .text_color(theme::secondary_foreground)
                .into_element()
            })))
            .child(when(busy, || {
                super::button::spinner_sized(px(14.), theme::secondary_foreground)
            }))
            .child(when(
                move || !props.is_read_only.get(),
                move || {
                    view()
                        .flex_shrink_0()
                        .items_center()
                        .justify_center()
                        .accessibility_elements_hidden(true)
                        .style_with(move |s| theme::chevron_rotation(s, open.get()))
                        .child(
                            crate::icon("chevronDown")
                                .size(crate::IconSize::Sm)
                                .color(crate::IconColor::Secondary),
                        )
                },
            )),
        pointer_enabled,
    );
    let mut select_row = interaction::interactive_cursor(
        view()
            .app_class(move || {
                let extra = in_group.then(input_group_item_class);
                match (props.control_class_name.get(), extra) {
                    (Some(c), Some(e)) => Some(format!("{c} {e}").into()),
                    (Some(c), None) => Some(c),
                    (None, Some(e)) => Some(e),
                    (None, None) => None,
                }
            })
            .inline_style(props.control_style)
            .flex_row()
            .items_center()
            .gap(px(8.))
            .px(px(12.))
            .min_h(move || {
                if in_group {
                    px(0.)
                } else {
                    effective_size.get().height()
                }
            })
            .z_index(1)
            .border(move || px(if is_input_variant() { 1. } else { 0. }))
            .border_color(move || field.status_color())
            .bg(trigger_fill)
            .text_color(control_foreground)
            .project_data("disabled", effective_disabled)
            .style_with(|s| theme::transition_surface(s, theme::MotionSpec::FAST))
            .hover(move |s| {
                if is_input_variant() {
                    s.inset_ring(move || {
                        if focused.get() || pointer_enabled() {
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
                } else {
                    s.bg(move || {
                        if pointer_enabled() {
                            theme::button_hover(trigger_fill())
                        } else {
                            trigger_fill()
                        }
                    })
                }
            })
            .active(move |s| {
                if is_input_variant() {
                    s
                } else {
                    s.bg(move || {
                        if pointer_enabled() {
                            theme::button_pressed(trigger_fill())
                        } else {
                            trigger_fill()
                        }
                    })
                    .scale(move || {
                        if pointer_enabled() && !open.get() && !reduce_motion() {
                            interaction::PRESS_SCALE_FACTOR
                        } else {
                            1.0
                        }
                    })
                }
            })
            .focus_within(move |s| {
                if is_input_variant() {
                    s.z_index(2)
                        .border_color(move || {
                            if field.status.get().is_some() {
                                field.status_color()
                            } else {
                                theme::accent()
                            }
                        })
                        .inset_ring(px(2.))
                        .inset_ring_color(accent_muted)
                } else {
                    s
                }
            })
            .opacity(move || {
                if effective_disabled.get() {
                    0.5_f32
                } else {
                    1.
                }
            })
            .tooltip(tip(move || {
                if effective_disabled.get() {
                    props.disabled_message.get().unwrap_or_default()
                } else {
                    SharedString::default()
                }
            }))
            .on_layout(move |b: &Bounds<Points>| width.set(b.size.width))
            .child(trigger)
            .child(when(
                move || props.has_clear.get() && selected.get().is_some() && !frozen.get(),
                move || {
                    interaction::interactive_chrome(
                        view()
                            .role(AccessibilityRole::Button)
                            .label(move || {
                                format!("{} {}", local("Clear", "清除"), field.label.get())
                            })
                            .focusable(true)
                            .w(px(20.))
                            .h(px(20.))
                            .flex_shrink_0()
                            .items_center()
                            .justify_center()
                            .rounded(theme::radius_inner)
                            .on_press(move |e: &PressEvent| {
                                commit(None, false);
                                if e.clicks == 0 {
                                    anchor.focus();
                                }
                            })
                            .child(
                                crate::icon("close")
                                    .size(crate::IconSize::Sm)
                                    .color(crate::IconColor::Secondary),
                            ),
                        || true,
                        interaction::transparent_fill,
                        InteractiveChromeOptions::default(),
                    )
                },
            ))
            .child(field.indicator()),
        pointer_enabled,
    );
    if in_group {
        select_row = select_row
            .min_w(px(0.))
            .w(move || field.width.get().map_or(Length::Auto, Length::from))
            .style_when(move || field.width.get().is_none(), |s| s.flex_1())
            .style_when(
                move || field.width.get().is_some(),
                |s| s.flex_shrink(1.0_f32),
            );
    } else {
        select_row = select_row
            .rounded(theme::radius_element)
            .style_when(move || !is_input_variant(), |s| s.self_start());
    }
    let content = move || {
        after_answer(move || {
            if open.get() {
                if props.has_search.get() {
                    search.focus();
                } else if sheet() {
                    list.focus();
                } else {
                    anchor.focus();
                }
            }
        });
        let list_view = scroll()
            .element_ref(&list)
            .role(AccessibilityRole::Listbox)
            .label(field.label)
            .focusable(sheet)
            .accessibility_active_descendant(move || active_ref.get())
            .min_h(px(0.))
            .flex_shrink(1.)
            .keyboard_taps(KeyboardTaps::Handled)
            .child(each(
                move || visible.get(),
                |row| match row {
                    Row::Item(o) => format!("o:{}", o.value),
                    Row::Heading(i, _) => format!("s:{i}"),
                    Row::Divider(i) => format!("d:{i}"),
                },
                move |row, _| {
                    match row.get_untracked() {
                        Row::Heading(..) => text(move || {
                            if let Row::Heading(_, s) = row.get() {
                                s
                            } else {
                                SharedString::default()
                            }
                        })
                        .p(px(6.))
                        .font_weight(FontWeight::SEMIBOLD)
                        .into_element(),
                        Row::Divider(_) => view().h(px(1.)).bg(theme::border).into_element(),
                        Row::Item(initial) => {
                            let data = computed(move || match row.get() {
                                Row::Item(o) => o,
                                _ => unreachable!(),
                            });
                            let item_ref = element_ref();
                            let highlighted =
                                move || nav.active.get().as_ref() == Some(&data.get().value);
                            let chosen = move || selected.get().as_ref() == Some(&data.get().value);
                            let mark = move || {
                                view().w(px(16.)).child(when(chosen, || {
                                    crate::icon("check").size(crate::IconSize::Sm)
                                }))
                            };
                            effect(move || {
                                if highlighted() {
                                    active_ref.set(Some(item_ref));
                                    after_answer(move || item_ref.reveal(Default::default()));
                                }
                            });
                            let opt_disabled = move || data.get().disabled == Some(true);
                            let row_view = interaction::non_focusable_option_press(
                                view()
                                    .element_ref(&item_ref)
                                    .role(AccessibilityRole::Option)
                                    .text_color(theme::portal_foreground)
                                    .label(move || data.get().title())
                                    .accessibility_state(move || AccessibilityState {
                                        selected: chosen(),
                                        disabled: opt_disabled(),
                                        ..Default::default()
                                    })
                                    .flex_row()
                                    .items_center()
                                    .gap(px(6.))
                                    .px(px(8.))
                                    .py(px(4.))
                                    .rounded(theme::radius_inner)
                                    .min_h(move || effective_size.get().height())
                                    .style_when(chosen, |s| s.font_weight(FontWeight::MEDIUM))
                                    .bg(move || {
                                        if highlighted() {
                                            theme::neutral()
                                        } else {
                                            AdaptiveColor::TRANSPARENT
                                        }
                                    })
                                    .opacity(move || if opt_disabled() { 0.5_f32 } else { 1. })
                                    .on_mouse_enter(move |_: &MouseEvent| {
                                        if !opt_disabled() {
                                            nav.active.set(Some(data.get().value));
                                        }
                                    })
                                    .child(when(
                                        move || {
                                            props.indicator_position.get()
                                                == SelectorIndicatorPosition::Start
                                        },
                                        mark,
                                    ))
                                    .child(view().flex_1().child(dynamic(move || {
                                        let o = data.get();
                                        if let Some(render) = props.render_option.get() {
                                            return render.render(
                                                host,
                                                format!("option:{}", o.value),
                                                o,
                                            );
                                        }
                                        let key = format!("option:{}", o.value);
                                        view()
                                            .flex_row()
                                            .items_center()
                                            .gap(px(6.))
                                            .child(o.icon.as_ref().map(|i| {
                                                super::icon::render_icon(
                                                    i,
                                                    host,
                                                    format!("{key}:icon"),
                                                    px(16.),
                                                )
                                            }))
                                            .child(view().child(text(o.title())).child(
                                                o.description.map(|d| {
                                                    view()
                                                        .text_size(px(12.))
                                                        .text_color(theme::secondary_foreground)
                                                        .child(d.render(
                                                            host,
                                                            format!("{key}:description"),
                                                        ))
                                                }),
                                            ))
                                            .into_element()
                                    })))
                                    .child(when(
                                        move || {
                                            props.indicator_position.get()
                                                == SelectorIndicatorPosition::End
                                        },
                                        mark,
                                    )),
                                opt_disabled,
                                move |_| commit(Some(data.get().value), true),
                            );
                            // The initial selection is the positioning anchor for this opening.
                            if selected.get_untracked().as_ref() == Some(&initial.value) {
                                view()
                                    .element_ref(&cover_ref)
                                    .on_layout(move |_: &Bounds<Points>| covered.set(true))
                                    .child(row_view)
                                    .into_element()
                            } else {
                                row_view.into_element()
                            }
                        }
                    }
                },
            ));
        view()
            .element_ref(&panel)
            .min_h(px(0.))
            .flex_shrink(1.)
            .child(when(
                move || props.has_search.get(),
                move || {
                    view()
                        .flex_row()
                        .items_center()
                        .gap(px(4.))
                        .p(px(4.))
                        .child(
                            view()
                                .flex_1()
                                .flex_row()
                                .items_center()
                                .gap(px(4.))
                                .px(px(8.))
                                .min_h(px(30.))
                                .rounded(theme::radius_inner)
                                .border_1()
                                .border_color(control_border)
                                .bg(theme::surface)
                                .child(
                                    input()
                                        .element_ref(&search)
                                        .flex_1()
                                        .min_w(px(0.))
                                        .min_h(px(28.))
                                        .text_color(theme::portal_foreground)
                                        .style_with(|s| {
                                            s.placeholder_color(theme::secondary_foreground)
                                        })
                                        .text_size(body_input_font_size)
                                        .role(AccessibilityRole::Combobox)
                                        .label(move || local("Search options", "搜索选项"))
                                        .accessibility_state(AccessibilityState {
                                            expanded: Some(true),
                                            ..Default::default()
                                        })
                                        .accessibility_controls(Some(list))
                                        .accessibility_active_descendant(move || active_ref.get())
                                        .placeholder(move || {
                                            props
                                                .search_placeholder
                                                .get()
                                                .unwrap_or_else(|| local("Search…", "搜索…").into())
                                                .to_string()
                                        })
                                        .on_composition_change(
                                            move |e: &nsh_core::element::Composition| {
                                                composing.set(e.composing)
                                            },
                                        )
                                        .on_focus(move || search_focused.set(true))
                                        .on_blur(move || {
                                            search_focused.set(false);
                                            composing.set(false);
                                        })
                                        .value(move || query.get())
                                        .on_change(move |s: &str| {
                                            query.set(s.to_owned());
                                            nav.active.set(None);
                                            active_ref.set(None);
                                            let count = visible.with(|r| options(r).count());
                                            if !s.is_empty() && count > 0 && !props.is_loading.get()
                                            {
                                                announce_for_accessibility(format!(
                                                    "{count} {}",
                                                    local("results", "条结果")
                                                ));
                                            }
                                        }),
                                )
                                .child(when(
                                    move || !query.get().is_empty(),
                                    move || {
                                        interaction::interactive_chrome(
                                            view()
                                                .role(AccessibilityRole::Button)
                                                .focusable(true)
                                                .w(px(20.))
                                                .h(px(20.))
                                                .flex_shrink_0()
                                                .items_center()
                                                .justify_center()
                                                .rounded(theme::radius_inner)
                                                .label(local("Clear search", "清除搜索"))
                                                .on_focus(move || clear_focused.set(true))
                                                .on_blur(move || clear_focused.set(false))
                                                .on_press(move || {
                                                    query.set(String::new());
                                                    search.focus();
                                                })
                                                .child(
                                                    crate::icon("close")
                                                        .size(crate::IconSize::Sm)
                                                        .color(crate::IconColor::Secondary),
                                                ),
                                            || true,
                                            interaction::transparent_fill,
                                            InteractiveChromeOptions::default(),
                                        )
                                    },
                                )),
                        )
                },
            ))
            .child(list_view)
            .child(when(
                move || visible.with(|r| options(r).next().is_none()) && !props.is_loading.get(),
                move || {
                    view()
                        .p(px(8.))
                        .accessibility_live_region(|| nsh_core::LiveRegion::Polite)
                        .child(dynamic(move || {
                            let searching = !query.get().is_empty();
                            let custom = if searching {
                                props.empty_search_text.get()
                            } else {
                                props.empty_text.get()
                            };
                            custom.map_or_else(
                                || {
                                    text(if searching {
                                        local("No results found", "无搜索结果")
                                    } else {
                                        local("No options", "没有选项")
                                    })
                                    .into_element()
                                },
                                |c| c.render(host, "empty"),
                            )
                        }))
                },
            ))
    };
    let mut parts = field;
    parts.placement = Prop::bind(move || {
        if props.variant.get() != SelectorVariant::Input
            && props.status_variant.get() == FieldStatusPlacement::Attached
        {
            FieldStatusPlacement::Detached
        } else {
            props.status_variant.get()
        }
    });
    let control_tree = view()
        .min_w(px(0.))
        .style_when(move || in_group, |s| s.flex_1())
        .child(select_row)
        .child(when(
            move || open.get() && !sheet(),
            move || {
                let entered = signal(reduce_motion());
                after_answer(move || entered.set(true));
                let motion_placement = move || match props.placement.get().unwrap_or_default() {
                    SelectorPlacement::Above => theme::LayerMotionPlacement::Above,
                    SelectorPlacement::Below => theme::LayerMotionPlacement::Below,
                    SelectorPlacement::Start => theme::LayerMotionPlacement::Start,
                    SelectorPlacement::End => theme::LayerMotionPlacement::End,
                };
                overlay()
                    .anchor(&anchor)
                    .align(Align::Start)
                    .placement(move || {
                        LayerPlacement::from(props.placement.get().unwrap_or_default())
                            .physical(layout_rtl())
                    })
                    .cover(&cover_ref, move || {
                        covered.get()
                            && props.placement.get().is_none()
                            && !props.has_search.get()
                    })
                    .min_w(move || width.get())
                    .max_w(relative(1.))
                    .max_h(move || room.get())
                    .margin(px(8.))
                    .offset(px(4.))
                    .on_position(move |p: &OverlayPosition| {
                        room.set(p.available.height.min(px(360.)))
                    })
                    .rounded(theme::radius_container)
                    .p(px(4.))
                    .border(px(1.))
                    .border_color(theme::portal_border)
                    .bg(theme::surface)
                    .text_color(theme::portal_foreground)
                    .shadow_lg()
                    .style_with(move |s| {
                        theme::layer_enter_style(
                            s,
                            entered.get(),
                            motion_placement(),
                            effective_rtl(),
                        )
                    })
                    .on_press_outside(move |_: &Point<Points>| close(false))
                    .on_cancel(move || close(true))
                    .child(super::table::layer_content(content))
            },
        ))
        .child(when(sheet, move || {
            nsh_base::sheet()
                .side(Placement::Bottom)
                .open(move || Some(open.get()))
                .accessibility_label(move || Some(field.label.get()))
                .close_on_escape(true)
                .close_on_swipe(true)
                .close_on_backdrop_press(true)
                .popup_style(|s| {
                    s.bg(theme::surface())
                        .text_color(theme::portal_foreground())
                        .rounded_t(px(16.))
                        .max_h(relative(0.85))
                })
                .on_open_change(move |e: &nsh_base::SheetEvent| {
                    if matches!(e, nsh_base::SheetEvent::OpenChange(false, _)) {
                        close(true);
                    }
                })
                .child(when(
                    move || open.get(),
                    move || super::table::layer_content(content),
                ))
        }));
    super::media_theme::restore_media_theme_scope(outer_media, move || {
        if in_group {
            control_tree.into_element()
        } else {
            parts
                .wrap_sized(
                    control_tree,
                    move || anchor.focus(),
                    None,
                    FieldLabelIds::default(),
                    host,
                    effective_size,
                )
                .into_element()
        }
    })
}
