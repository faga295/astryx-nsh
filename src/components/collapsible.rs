use super::{
    avatar::is_rtl,
    chat::slot,
    interaction::{self, DisabledTabStop, FocusRingTone},
};
use crate::{ChatDensity, IconColor, IconSize, NodeContent, icon, theme};
use nsh_core::{
    AccessibilityState, LineHeight,
    element::{
        JsHost, JsIn, JsOwned, JsValue, LayoutTransition, PropError, Spring, TsTypes,
        reduce_motion,
    },
    prelude::*,
};

#[derive(Clone, Copy, Debug, Default, PartialEq, PropEnum)]
pub enum ChevronPosition {
    Start,
    #[default]
    End,
}
#[derive(Clone, Copy, Debug, Default, PartialEq, PropEnum)]
pub enum CollapsibleGroupType {
    #[default]
    Single,
    Multiple,
}

#[derive(Clone, Debug, PartialEq)]
pub enum CollapsibleValue {
    Single(SharedString),
    Multiple(Vec<SharedString>),
}
impl CollapsibleValue {
    pub(super) fn items(self) -> Vec<SharedString> {
        match self {
            Self::Single(s) if s.is_empty() => vec![],
            Self::Single(s) => vec![s],
            Self::Multiple(v) => v,
        }
    }
}
impl JsValue for CollapsibleValue {
    fn ts_type(_: &mut TsTypes) -> String {
        "string | string[]".into()
    }
    fn from_js(v: JsIn<'_>) -> Result<Self, PropError> {
        if let Some(s) = v.as_string() {
            Ok(Self::Single(s.into()))
        } else {
            Vec::<SharedString>::from_js(v).map(Self::Multiple)
        }
    }
    fn to_js<'a>(&self, h: &'a dyn JsHost) -> Result<JsOwned<'a>, PropError> {
        match self {
            Self::Single(s) => s.to_js(h),
            Self::Multiple(v) => v.to_js(h),
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct CollapsibleGroupProps {
    #[prop(default, rename = "type")]
    pub group_type: Prop<CollapsibleGroupType>,
    pub default_value: Prop<Option<CollapsibleValue>>,
    pub value: Prop<Option<CollapsibleValue>>,
    #[prop(default)]
    pub has_dividers: Prop<bool>,
    pub density: Prop<Option<ChatDensity>>,
    pub chevron_position: Prop<Option<ChevronPosition>>,
    pub children: Prop<NodeContent>,
}
#[derive(Debug, Clone, PartialEq, Event)]
pub enum CollapsibleGroupEvent {
    #[args(event)]
    Change(CollapsibleValue),
}
#[derive(Clone, Copy)]
struct GroupPresentation {
    has_dividers: Prop<bool>,
    density: Prop<Option<ChatDensity>>,
    chevron_position: Prop<Option<ChevronPosition>>,
}

#[derive(Clone, Copy)]
struct Group {
    selected: Memo<Vec<SharedString>>,
    props: CollapsibleGroupProps,
    own: Signal<Vec<SharedString>>,
    cx: Scope<CollapsibleGroupEvent>,
}
impl Group {
    fn toggle(self, key: SharedString) {
        let mut values = self.selected.get_untracked();
        let multiple = self.props.group_type.get_untracked() == CollapsibleGroupType::Multiple;
        if values.contains(&key) {
            values.retain(|v| v != &key);
        } else {
            if !multiple {
                values.clear();
            }
            values.push(key);
        }
        if self.props.value.get_untracked().is_none() {
            self.own.set(values.clone());
        }
        let next = if multiple {
            CollapsibleValue::Multiple(values)
        } else {
            CollapsibleValue::Single(values.into_iter().next().unwrap_or_default())
        };
        self.cx.emit(CollapsibleGroupEvent::Change(next));
    }
}

#[component]
pub fn CollapsibleGroup(
    props: CollapsibleGroupProps,
    cx: Scope<CollapsibleGroupEvent>,
) -> impl IntoElement {
    let own = signal(
        props
            .default_value
            .get_untracked()
            .map(CollapsibleValue::items)
            .unwrap_or_default(),
    );
    let selected = computed(move || {
        props
            .value
            .get()
            .map(CollapsibleValue::items)
            .unwrap_or_else(|| own.get())
    });
    provide_context(Group {
        own,
        selected,
        props,
        cx,
    });
    provide_context(Some(GroupPresentation {
        has_dividers: props.has_dividers,
        density: props.density,
        chevron_position: props.chevron_position,
    }));
    view().child(dynamic(move || {
        props.children.get().render(cx.__host(), "children")
    }))
}

#[derive(Clone, Debug, PartialEq, Props)]
pub struct CollapsibleProps {
    pub trigger: Prop<NodeContent>,
    pub children: Prop<Option<NodeContent>>,
    #[prop(default = true)]
    pub default_is_open: Prop<bool>,
    pub is_open: Prop<Option<bool>>,
    #[prop(default)]
    pub is_disabled: Prop<bool>,
    /// Native spring used to animate changes in the panel's layout.
    pub animated_layout: Prop<Option<Spring>>,
    pub chevron_position: Prop<Option<ChevronPosition>>,
    /// Identifier within a CollapsibleGroup.
    pub value: Prop<Option<SharedString>>,
}
#[derive(Debug, Clone, PartialEq, Event)]
pub enum CollapsibleEvent {
    #[args(event)]
    OpenChange(bool),
}

#[component]
pub fn Collapsible(props: CollapsibleProps, cx: Scope<CollapsibleEvent>) -> impl IntoElement {
    let group = use_context::<Group>();
    let presentation = use_context::<Option<GroupPresentation>>().flatten();
    // Reset presentation context on this Collapsible's Owner so nested Collapsible
    // children (both Rust and TSX slots) do not inherit outer group dividers, density,
    // or chevronPosition (matching upstream Collapsible.tsx:604-608).
    provide_context(None::<GroupPresentation>);

    let own = signal(props.default_is_open.get_untracked());
    let open = computed(move || {
        if let (Some(group), Some(key)) = (group, props.value.get()) {
            group.selected.get().contains(&key)
        } else {
            props.is_open.get().unwrap_or_else(|| own.get())
        }
    });
    let start = move || {
        props
            .chevron_position
            .get()
            .or_else(|| presentation.and_then(|p| p.chevron_position.get()))
            .unwrap_or_default()
            == ChevronPosition::Start
    };
    let gap = move || {
        presentation
            .and_then(|p| {
                p.density
                    .get()
                    .or_else(|| p.has_dividers.get().then_some(ChatDensity::Balanced))
            })
            .map_or(px(0.), |density| density.spacing(4., 8., 12.))
    };
    let trigger = element_ref();
    let panel = element_ref();
    let focused = signal(false);
    panel.on_focus_in(move || focused.set(true));
    panel.on_focus_out(move || focused.set(false));
    let previous = stored(open.get_untracked());
    effect(move || {
        let shown = open.get();
        if previous.replace(shown) != shown {
            if !shown && focused.get_untracked() {
                trigger.focus_back(panel);
            }
            if let Some(spring) = props.animated_layout.get()
                && !reduce_motion()
            {
                panel.animate_layout(LayoutTransition::spring(spring));
            }
        }
    });

    let trigger_view = interaction::guarded_press(
        interaction::apply_disabled_contract(
            view()
                .element_ref(&trigger)
                .focusable(true)
                .role(AccessibilityRole::Button)
                .accessibility_controls(Some(panel))
                .accessibility_state(move || AccessibilityState {
                    expanded: Some(open.get()),
                    ..Default::default()
                })
                .optional_label(move || {
                    super::text::scalar_text(&props.trigger.get()).map(Into::into)
                })
                .flex_row()
                .items_center()
                .w_full()
                .py(gap)
                .gap(px(8.))
                .text_size(px(17.))
                .line_height(LineHeight::Multiple(1.4118))
                .font_weight(FontWeight::SEMIBOLD)
                .text_color(theme::foreground)
                .style_with(move |s| if start() { s.flex_row_reverse() } else { s })
                .style_when(move || props.is_disabled.get(), |s| s.opacity(0.5))
                .active(move |s| {
                    s.bg(move || {
                        if props.is_disabled.get() {
                            interaction::transparent_fill()
                        } else {
                            theme::button_pressed(interaction::transparent_fill())
                        }
                    })
                })
                .focus_visible(|s| interaction::focus_ring_style(s, FocusRingTone::Accent)),
            move || props.is_disabled.get(),
            DisabledTabStop::SkipTabOrder,
        ),
        move || props.is_disabled.get(),
        move |_| {
            if let (Some(group), Some(key)) = (group, props.value.get_untracked()) {
                group.toggle(key);
                return;
            }
            let next = !open.get_untracked();
            if props.is_open.get_untracked().is_none() {
                own.set(next);
            }
            cx.emit(CollapsibleEvent::OpenChange(next));
        },
    )
    .child(view().flex_1().child(dynamic(move || {
        props.trigger.get().render(cx.__host(), "trigger")
    })))
    .child(
        view()
            .size(px(17.))
            .flex_shrink_0()
            .items_center()
            .justify_center()
            .text_color(theme::icon_secondary)
            .accessibility_elements_hidden(true)
            .style_with(move |s| {
                let expanded = open.get();
                if start() {
                    let rtl = is_rtl();
                    let base = theme::transition_transform(s, theme::MotionSpec::FAST);
                    let mirrored = if rtl { base.scale_x(-1.0) } else { base };
                    // NSH composes rotation before scale; reverse the turn for a mirrored glyph.
                    mirrored.rotate(deg(if expanded {
                        if rtl { -90.0 } else { 90.0 }
                    } else {
                        0.0
                    }))
                } else {
                    theme::chevron_rotation(s, expanded)
                }
            })
            .child(
                icon(move || {
                    if start() {
                        "chevronRight"
                    } else {
                        "chevronDown"
                    }
                })
                .size(IconSize::Sm)
                .color(IconColor::Secondary),
            ),
    );

    view()
        .w_full()
        .text_color(theme::foreground)
        .app_class(move || {
            presentation
                .filter(|p| p.has_dividers.get())
                .map(|_| SharedString::new_static("border-t first:border-t-0"))
        })
        .border_color(theme::border)
        .child(trigger_view)
        .child(
            view()
                .element_ref(&panel)
                .pt(px(4.))
                .pb(gap)
                .text_size(px(14.))
                .line_height(LineHeight::Multiple(20. / 14.))
                .font_weight(FontWeight::NORMAL)
                .text_color(theme::foreground)
                .style_when(move || !open.get(), |s| s.hidden())
                .accessibility_elements_hidden(move || !open.get())
                .child(slot(props.children, cx.__host(), "children")),
        )
}
