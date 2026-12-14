use nsh_core::prelude::*;
use std::collections::BTreeMap;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PropEnum)]
pub enum FormLayoutDirection {
    #[default]
    Vertical,
    Horizontal,
    #[prop(rename = "horizontal-labels")]
    HorizontalLabels,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, PropEnum)]
pub enum FormOptionality {
    Optional,
    Required,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PropEnum)]
pub enum EntryErrorBehavior {
    #[default]
    Complete,
    #[prop(rename = "blur-or-enter")]
    BlurOrEnter,
}

#[derive(Clone, Copy)]
pub(super) struct FormDefaults {
    pub optionality: Prop<Option<FormOptionality>>,
    pub entry_errors: Prop<Option<EntryErrorBehavior>>,
    direction: Prop<FormLayoutDirection>,
    widths: Signal<BTreeMap<nsh_core::NodeId, f32>>,
}

impl FormDefaults {
    pub fn beside(self) -> bool {
        self.direction.get() == FormLayoutDirection::HorizontalLabels && window().width.0 > 480.
    }
    pub fn label_width(self) -> Points {
        px(self
            .widths
            .with(|widths| widths.values().copied().fold(0.0, f32::max)))
    }
    pub fn observe_label(self, id: nsh_core::NodeId) -> impl Fn(&Bounds<Points>) {
        cleanup(move || {
            if self
                .widths
                .try_get()
                .is_some_and(|widths| widths.contains_key(&id))
            {
                self.widths.update(|widths| {
                    widths.remove(&id);
                });
            }
        });
        move |bounds| {
            let width = bounds.size.width.0;
            if self.widths.with(|widths| widths.get(&id) != Some(&width)) {
                self.widths.update(|widths| {
                    widths.insert(id, width);
                });
            }
        }
    }
}

pub(super) fn defaults() -> Option<FormDefaults> {
    use_context::<Option<FormDefaults>>().flatten()
}

#[derive(Clone, Debug, PartialEq, Props)]
pub struct FormLayoutProps {
    pub children: Prop<Children>,
    #[prop(default)]
    pub direction: Prop<FormLayoutDirection>,
    pub default_optionality: Prop<Option<FormOptionality>>,
    pub default_entry_error_behavior: Prop<Option<EntryErrorBehavior>>,
    /// NSH utility classes applied to the form layout container.
    pub class_name: Prop<Option<SharedString>>,
    /// Native style applied to the form layout container.
    #[prop(default)]
    pub style: Prop<nsh_core::element::Style>,
}

/// Arrange fields and scope their optionality and entry-error policy.
#[component]
pub fn FormLayout(props: FormLayoutProps) -> impl IntoElement {
    let defaults = FormDefaults {
        direction: props.direction,
        optionality: props.default_optionality,
        entry_errors: props.default_entry_error_behavior,
        widths: signal(BTreeMap::new()),
    };
    provide_context(Some(defaults));
    view()
        .app_class(move || {
            let base = match props.direction.get() {
                FormLayoutDirection::Horizontal => "grid grid-flow-col auto-cols-fr gap-4",
                _ if defaults.beside() => "flex-col gap-3",
                _ => "flex-col gap-4",
            };
            Some(match props.class_name.get() {
                Some(extra) if !extra.is_empty() => format!("{base} {extra}").into(),
                _ => base.into(),
            })
        })
        .inline_style(props.style)
        .child(props.children)
}

/// The nearest form's policy, including the default used outside forms.
pub fn form_entry_error_behavior() -> EntryErrorBehavior {
    defaults()
        .and_then(|form| form.entry_errors.get())
        .unwrap_or_default()
}
