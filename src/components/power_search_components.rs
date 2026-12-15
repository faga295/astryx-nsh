//! Public PowerSearch token and filter-editor components.
use super::{
    Editor, PowerSearchConfig, PowerSearchEditorMode, PowerSearchField, PowerSearchFilter,
    PowerSearchFilterValue, PowerSearchOperator, PowerSearchPartialFilter,
    editor, token_text,
};
use crate::{
    ButtonSize, ButtonVariant, NodeContent, SyncCallbackProp, TokenColor, button, text, theme,
    UiAction,
};
use nsh_core::{LineHeight, prelude::*};
use std::future::Future;

fn owner_call<F>(owner: Owner, done: F, label: &'static str)
where
    F: Future<Output = Result<(), String>> + 'static,
{
    owner.run(|| {
        spawn(async move {
            if let Err(error) = done.await {
                eprintln!("{label}: {error}");
            }
        });
    });
}

#[derive(Clone, Debug, PartialEq, Props)]
pub struct PowerSearchTokenProps {
    /// The same config as the PowerSearch the token belongs to.
    pub config: Prop<PowerSearchConfig>,
    /// The filter shown by the token.
    pub filter: Prop<PowerSearchFilter>,
    /// The field definition of the filter.
    pub field: Prop<PowerSearchField>,
    /// The operator definition of the filter.
    pub operator: Prop<PowerSearchOperator>,
    /// Maximum token text length before truncation. Defaults to 40.
    #[prop(default = 40u32)]
    pub max_length: Prop<u32>,
    /// Called when the token's main action is activated.
    pub on_click: Prop<Option<UiAction>>,
    /// Called when the remove button is activated. Omit to show no remove button.
    pub on_remove: Prop<Option<UiAction>>,
    /// Disable both the activation and remove buttons.
    #[prop(default)]
    pub is_disabled: Prop<bool>,
    /// Timezone used to format date values.
    #[prop(rename = "timezoneID")]
    pub timezone_id: Prop<Option<SharedString>>,
}

/// The exported filter token, for a custom `components.Token` override.
#[component]
pub fn PowerSearchToken(props: PowerSearchTokenProps, _cx: Scope<NoEvent>) -> impl IntoElement {
    theme::enable_icon_foreground_inheritance();
    dynamic(move || {
        let field = props.field.get();
        let operator = props.operator.get();
        let filter = props.filter.get();
        let config = props.config.get();
        let timezone = props.timezone_id.get();
        let max_length = props.max_length.get();
        let operator_label = operator.title();
        let label: SharedString = if operator_label.is_empty() {
            field.label.clone()
        } else {
            format!("{}: {}", field.label, operator_label).into()
        };
        let label_len = (field.label.as_ref().encode_utf16().count()
            + operator_label.as_ref().encode_utf16().count()) as u32;
        let adjusted = max_length.saturating_sub(label_len).max(10) as usize;
        let value = token_text::value_text(
            &filter,
            &operator.value,
            timezone.as_deref(),
            adjusted,
            None,
        )
        .filter(|value| !value.is_empty())
        .map(SharedString::from);
        let full_text: SharedString = match &value {
            Some(value) => format!("{label} {value}").into(),
            None => label.clone(),
        };
        let _ = config;
        let on_click = props.on_click.get();
        let on_remove = props.on_remove.get();
        let disabled = props.is_disabled.get();
        let click_handler = on_click.map(|action| {
            crate::ButtonClickHandler::new(move |_| action.call())
        });
        let remove_handler = on_remove.map(|action| {
            crate::ButtonClickHandler::new(move |_| action.call())
        });
        super::super::token::with_token_context(
            super::super::token::TokenNamingContext {
                action_name: Prop::new(full_text.clone()),
                remove_name: Prop::new(full_text),
                description: Prop::new(None),
                action_ref: None,
                has_popup: Prop::new(false),
                expanded: Prop::new(None),
            },
            move || {
                crate::token()
                    .label(label.clone())
                    .end_content(value.clone().map(|value| {
                        NodeContent::new(move || {
                            text(value.clone())
                                .font_weight(FontWeight::BOLD)
                                .truncate()
                                .line_height(LineHeight::Points(px(20.)))
                        })
                    }))
                    .color(TokenColor::Default)
                    .is_disabled(disabled)
                    .click_handler(click_handler.clone())
                    .remove_handler(remove_handler.clone())
                    .into_element()
            },
        )
        .into_element()
    })
}

#[derive(Clone, Debug, PartialEq, Props)]
pub struct PowerSearchFilterEditorProps {
    /// The same config as the PowerSearch it edits.
    pub config: Prop<PowerSearchConfig>,
    /// The filter to edit, or a partial filter when creating one.
    pub filter: Prop<PowerSearchPartialFilter>,
    /// Whether the editor edits an existing filter or creates one.
    pub mode: Prop<PowerSearchEditorMode>,
    /// Receives the edited filter, or null when deleting an existing filter.
    pub on_save: Prop<Option<SyncCallbackProp<Option<PowerSearchFilter>>>>,
    /// Called when editing is cancelled.
    pub on_cancel: Prop<Option<UiAction>>,
    /// Label for the primary save action. Defaults to Apply.
    pub save_button_label: Prop<Option<SharedString>>,
    /// Prevent changing the field, operator and value.
    #[prop(default)]
    pub is_read_only: Prop<bool>,
    /// Timezone used to format date values.
    #[prop(rename = "timezoneID")]
    pub timezone_id: Prop<Option<SharedString>>,
}

/// Default filter editor for PowerSearch, rendered inline with field, operator,
/// value editor, and save/cancel actions.
#[component]
pub fn PowerSearchFilterEditor(
    props: PowerSearchFilterEditorProps,
    cx: Scope<NoEvent>,
) -> impl IntoElement {
    theme::enable_icon_foreground_inheritance();
    let owner = Owner::current();
    let host = cx.__host();
    let initial_filter = props.filter.get_untracked();
    let config_value = props.config.get_untracked();
    let field = config_value
        .fields
        .iter()
        .find(|field| field.key == initial_filter.field)
        .or_else(|| config_value.fields.first())
        .cloned()
        .unwrap_or_default();
    let operator = field
        .operator(initial_filter.operator.as_deref())
        .cloned()
        .or_else(|| field.operators.first().cloned())
        .unwrap_or_default();
    let initial_value = initial_filter.value.clone().map(|v| v.0).unwrap_or(serde_json::Value::Null);
    let initial_text = editor::initial_text(
        &initial_value,
        &operator,
        props.timezone_id.get_untracked().as_deref(),
    );
    let editor_state = signal(Some(Editor {
        field,
        operator,
        original: None,
    }));
    let draft = signal(initial_value);
    let text_value = signal(initial_text);
    let disabled = Prop::bind(move || props.is_read_only.get());
    let timezone = props.timezone_id;
    let candidate = move || editor::candidate(editor_state, draft, text_value, timezone);
    let save_filter = move |value: Option<PowerSearchFilter>| {
        if props.is_read_only.get_untracked() {
            return;
        }
        if let Some(callback) = props.on_save.get_untracked() {
            let done = callback.call(value);
            owner_call(owner, done, "PowerSearchFilterEditor onSave");
        }
    };
    let save = move |ed: Editor, value: serde_json::Value| {
        if props.is_read_only.get_untracked() {
            return;
        }
        save_filter(Some(PowerSearchFilter {
            field: ed.field.key.clone(),
            operator: ed.operator.key.clone(),
            value: PowerSearchFilterValue(value),
            is_read_only: None,
        }));
    };
    let cancel = move || {
        if let Some(action) = props.on_cancel.get_untracked() {
            action.call();
        }
    };
    dynamic(move || {
        let Some(current) = editor_state.get() else {
            return view().into_element();
        };
        let read_only = props.is_read_only.get();
        let is_edit = props.mode.get() == PowerSearchEditorMode::Edit;
        let selectors = editor::selectors(
            props.config,
            editor_state,
            draft,
            text_value,
            disabled,
            false,
            save,
        );
        let value_editor = editor::value_editor(
            props.config,
            editor_state,
            draft,
            text_value,
            Prop::from(10u32),
            timezone,
            host,
            crate::PopoverPresentation::Adaptive,
            disabled,
            false,
            save,
        );
        let mut footer = view()
            .flex_row()
            .items_center()
            .justify_between()
            .gap(px(8.))
            .pt(px(4.));
        let mut leading = view().flex_row().items_center().gap(px(8.));
        if is_edit && !read_only {
            leading = leading.child(
                button(move || super::super::field::local("Delete", "删除"))
                    .variant(ButtonVariant::Ghost)
                    .size(ButtonSize::Sm)
                    .on_click(move || save_filter(None)),
            );
        }
        footer = footer.child(leading).child(
            view()
                .flex_row()
                .items_center()
                .gap(px(8.))
                .child(
                    button(move || super::super::field::local("Cancel", "取消"))
                        .variant(ButtonVariant::Ghost)
                        .size(ButtonSize::Sm)
                        .on_click(move || cancel()),
                )
                .child(
                    button(move || {
                        props
                            .save_button_label
                            .get()
                            .unwrap_or_else(|| super::super::field::local("Apply", "应用").into())
                    })
                    .variant(ButtonVariant::Primary)
                    .size(ButtonSize::Sm)
                    .is_disabled(move || read_only || candidate().is_none())
                    .on_click(move || {
                        if let Some(value) = candidate()
                            && let Some(ed) = editor_state.get_untracked()
                        {
                            save(ed, value);
                        }
                    }),
                ),
        );
        let is_nested = current.operator.value.r#type.as_str() == "nested";
        let fields = if is_nested {
            view().gap(px(8.)).child(selectors).child(value_editor).into_element()
        } else {
            view()
                .gap(px(8.))
                .child(selectors)
                .child(view().gap(px(6.)).child(value_editor))
                .into_element()
        };
        view()
            .flex_col()
            .gap(px(8.))
            .w_full()
            .min_w(px(260.))
            .text_color(theme::foreground())
            .child(fields)
            .child(footer)
            .into_element()
    })
}
