use super::{
    action_group::provide_actions,
    button::{ButtonEvent, ButtonProps, render_button_with_toggle},
};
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
    provide_actions(props.size, props.is_disabled, props.orientation, false);
    provide_context(ToggleGroup { props, cx });
    view()
        .role(AccessibilityRole::Group)
        .label(props.label)
        .accessibility_orientation(move || Some(props.orientation.get()))
        .style_with(move |s| {
            if props.orientation.get() == Axis::Horizontal {
                s.flex_row()
            } else {
                s.flex_col()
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
    optimistic: Signal<Option<bool>>,
    pending: Signal<u32>,
    revision: Signal<u64>,
    pressed: Memo<bool>,
}
impl ToggleState {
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
            let guard = event.clone();
            handler
                .call_with_after(
                    (next, event.clone()),
                    Some(Box::new(move || guard.seal_action())),
                )
                .await?;
            if event.action_prevented() {
                return Ok(());
            }
        }
        let Some(action) = self.props.pressed_change_action.get_untracked() else {
            return Ok(());
        };
        self.optimistic.set(Some(next));
        let revision = self.revision.get_untracked().wrapping_add(1);
        self.revision.set(revision);
        self.pending.update(|count| *count += 1);
        let result = action.call(next).await;
        self.pending.update(|count| *count -= 1);
        if self.revision.get_untracked() == revision {
            self.optimistic.set(None);
        }
        result.map(|_| ())
    }
}

/// A controlled button with a pressed state and optional asynchronous change action.
#[component]
pub fn ToggleButton(props: ToggleButtonProps, cx: Scope<ButtonEvent>) -> impl IntoElement {
    let group = use_context::<ToggleGroup>();
    let optimistic = signal(None);
    let pending = signal(0);
    let pressed = computed(move || {
        if let (Some(group), Some(key)) = (group, props.value.get()) {
            group
                .props
                .value
                .get()
                .is_some_and(|v| v.items().contains(&key))
        } else {
            optimistic.get().unwrap_or_else(|| props.is_pressed.get())
        }
    });
    let toggle = ToggleState {
        props,
        group,
        optimistic,
        pending,
        pressed,
        revision: signal(0),
    };
    render_button_with_toggle(
        ButtonProps {
            label: props.label,
            size: props.size,
            elevation: props.elevation,
            variant: Prop::bind(move || {
                if pressed.get() {
                    ButtonVariant::Secondary
                } else {
                    ButtonVariant::Ghost
                }
            }),
            is_disabled: props.is_disabled,
            is_loading: Prop::bind(move || props.is_loading.get() || pending.get() != 0),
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
        },
        cx,
        Some(toggle),
    )
}
