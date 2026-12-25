use super::button::{ButtonEvent, ButtonProps, render_button_with_toggle};
use crate::{
    ButtonClickEvent, ButtonClickHandler, ButtonElevation, ButtonSize, ButtonVariant, CallbackProp,
    CollapsibleGroupType, CollapsibleValue, NodeContent, SyncCallbackProp,
};
use nsh_core::{Checked, element::Settles, geometry::Axis, prelude::*};

#[derive(Clone, Copy, Debug, PartialEq, Props)]
pub struct ToggleButtonGroupProps {
    pub label: Prop<SharedString>,
    pub children: Prop<Children>,
    #[prop(default, rename = "type")]
    pub group_type: Prop<CollapsibleGroupType>,
    pub value: Prop<Option<CollapsibleValue>>,
    pub size: Prop<Option<ButtonSize>>,
    #[prop(default)]
    pub is_disabled: Prop<bool>,
    #[prop(default = Axis::Horizontal)]
    pub orientation: Prop<Axis>,
}

#[derive(Clone, Debug, PartialEq, Event)]
pub enum ToggleButtonGroupEvent {
    #[args(event)]
    Change(Option<CollapsibleValue>),
}

#[derive(Clone, Copy)]
struct ToggleGroup {
    props: ToggleButtonGroupProps,
    cx: Scope<ToggleButtonGroupEvent>,
}
impl ToggleGroup {
    fn toggle(self, key: SharedString) {
        let mut items = self
            .props
            .value
            .get_untracked()
            .map(CollapsibleValue::items)
            .unwrap_or_default();
        let selected = items.contains(&key);
        let next = match self.props.group_type.get_untracked() {
            CollapsibleGroupType::Single => (!selected).then_some(CollapsibleValue::Single(key)),
            CollapsibleGroupType::Multiple => {
                if selected {
                    items.retain(|item| item != &key);
                } else {
                    items.push(key);
                }
                Some(CollapsibleValue::Multiple(items))
            }
        };
        self.cx.emit(ToggleButtonGroupEvent::Change(next));
    }
}

/// Control one or more pressed values in a named group.
#[component]
pub fn ToggleButtonGroup(
    props: ToggleButtonGroupProps,
    cx: Scope<ToggleButtonGroupEvent>,
) -> impl IntoElement {
    provide_context(ToggleGroup { props, cx });
    view()
        .role(AccessibilityRole::Group)
        .label(props.label)
        .gap(px(4.))
        .style_with(move |s| {
            if props.orientation.get() == Axis::Horizontal {
                s.flex_row().flex_wrap().items_center().max_w(relative(1.))
            } else {
                s.flex_col().items_stretch()
            }
        })
        .child(props.children)
}

pub type ToggleChangeHandler = SyncCallbackProp<(bool, ButtonClickEvent)>;
#[derive(Clone, Copy, Debug, PartialEq, Props)]
pub struct ToggleButtonProps {
    pub label: Prop<SharedString>,
    #[prop(default)]
    pub is_pressed: Prop<bool>,
    pub on_pressed_change: Prop<Option<ToggleChangeHandler>>,
    pub pressed_change_action: Prop<Option<CallbackProp<bool, Settles>>>,
    #[prop(rename = "onClick")]
    pub click_handler: Prop<Option<ButtonClickHandler>>,
    pub size: Prop<Option<ButtonSize>>,
    #[prop(default)]
    pub elevation: Prop<ButtonElevation>,
    #[prop(default)]
    pub is_disabled: Prop<bool>,
    #[prop(default)]
    pub is_loading: Prop<bool>,
    #[prop(default)]
    pub is_icon_only: Prop<bool>,
    pub pressed_icon: Prop<Option<NodeContent>>,
    pub icon: Prop<Option<NodeContent>>,
    pub children: Prop<Option<NodeContent>>,
    pub tooltip: Prop<Option<SharedString>>,
    pub value: Prop<Option<SharedString>>,
}

#[derive(Clone, Copy)]
pub(super) struct ToggleState {
    props: ToggleButtonProps,
    group: Option<ToggleGroup>,
    lifecycle: super::action_lifecycle::OptimisticAction<bool>,
    pressed: Memo<bool>,
}
impl ToggleState {
    pub fn is_pressed(self) -> bool {
        self.pressed.get()
    }
    pub fn checked(self) -> Checked {
        if self.pressed.get() {
            Checked::True
        } else {
            Checked::False
        }
    }
    pub fn next(self) -> bool {
        !self.pressed.get_untracked()
    }

    pub async fn request(self, next: bool, event: ButtonClickEvent) -> Result<(), String> {
        if let (Some(group), Some(key)) = (self.group, self.props.value.get_untracked()) {
            group.toggle(key);
            return Ok(());
        }
        if event.action_prevented() {
            return Ok(());
        }
        if let Some(handler) = self.props.on_pressed_change.get_untracked() {
            handler
                .call_with_after((next, event.clone()), Some(event.seal_callback()))
                .await?;
            if event.action_prevented() {
                return Ok(());
            }
        }
        let Some(action) = self.props.pressed_change_action.get_untracked() else {
            return Ok(());
        };
        self.lifecycle
            .run_action(next, action.call(next))
            .await
            .map(|_| ())
    }
}

/// A controlled button with a pressed state and optional asynchronous change action.
#[component]
pub fn ToggleButton(props: ToggleButtonProps, cx: Scope<ButtonEvent>) -> impl IntoElement {
    let group = use_context::<ToggleGroup>();
    let inherited_size = use_context::<super::action_group::ElementSizeContext>();
    let lifecycle = super::action_lifecycle::OptimisticAction::<bool>::new();
    let pressed = computed(move || {
        if let (Some(group), Some(key)) = (group, props.value.get()) {
            group
                .props
                .value
                .get()
                .is_some_and(|v| v.items().contains(&key))
        } else {
            lifecycle.value(|| props.is_pressed.get())
        }
    });
    let toggle = ToggleState {
        props,
        group,
        lifecycle,
        pressed,
    };
    render_button_with_toggle(
        ButtonProps {
            label: props.label,
            size: Prop::bind(move || {
                props
                    .size
                    .get()
                    .or_else(|| group.and_then(|g| g.props.size.get()))
                    .or_else(|| {
                        inherited_size.map(|ctx| match ctx.0.get() {
                            crate::FieldSize::Sm => ButtonSize::Sm,
                            crate::FieldSize::Md => ButtonSize::Md,
                            crate::FieldSize::Lg => ButtonSize::Lg,
                        })
                    })
            }),
            elevation: props.elevation,
            variant: Prop::new(ButtonVariant::Ghost),
            is_disabled: Prop::bind(move || {
                props.is_disabled.get() || group.is_some_and(|g| g.props.is_disabled.get())
            }),
            is_loading: Prop::bind(move || props.is_loading.get() || lifecycle.is_pending()),
            is_interruptible: true.into(),
            is_icon_only: props.is_icon_only,
            click_handler: props.click_handler,
            click_action: Default::default(),
            icon: Prop::bind(move || {
                pressed
                    .get()
                    .then(|| props.pressed_icon.get())
                    .flatten()
                    .or_else(|| props.icon.get())
            }),
            end_content: Default::default(),
            children: props.children,
            tooltip: Prop::bind(move || {
                props
                    .tooltip
                    .get()
                    .or_else(|| props.is_icon_only.get().then(|| props.label.get()))
            }),
            width: Default::default(),
            href: Default::default(),
            rel: Default::default(),
            target: Default::default(),
            link_as: Default::default(),
            aria_pressed: Default::default(),
            form: Default::default(),
        },
        cx,
        Some(toggle),
    )
}
