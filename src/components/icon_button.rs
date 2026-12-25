use super::button::{render_button, *};
use crate::{CallbackProp, NodeContent};
use nsh_core::{element::Settles, prelude::*};

#[derive(Debug, Clone, PartialEq, Props)]
pub struct IconButtonProps {
    /// Accessible name for the icon-only control.
    pub label: Prop<SharedString>,
    /// Visual priority. Defaults to secondary.
    #[prop(default)]
    pub variant: Prop<ButtonVariant>,
    /// Control height. Defaults to md.
    pub size: Prop<Option<ButtonSize>>,
    /// Resting shadow. Defaults to none.
    #[prop(default)]
    pub elevation: Prop<ButtonElevation>,
    /// Dim the button, suppress activation and skip it during Tab traversal.
    #[prop(default)]
    pub is_disabled: Prop<bool>,
    /// Show a spinner and keep the current focus. Prevent repeat activation by default.
    #[prop(default)]
    pub is_loading: Prop<bool>,
    /// Receives the native click event; preventDefault skips clickAction.
    #[prop(rename = "onClick")]
    pub click_handler: Prop<Option<ButtonClickHandler>>,
    /// Run an action after onClick with the same event until its promise settles.
    pub click_action: Prop<Option<CallbackProp<ButtonClickEvent, Settles>>>,
    /// Allow another activation while loading. The caller owns the in-flight action.
    #[prop(default)]
    pub is_interruptible: Prop<bool>,
    /// Decorative icon. Pass a native Icon, custom JSX, or text.
    pub icon: Prop<NodeContent>,
    /// Width in points or a percentage of the parent. Omit for content width.
    pub width: Prop<Option<DefiniteLength>>,
    /// A hint shown on hover or keyboard focus.
    pub tooltip: Prop<Option<SharedString>>,
    /// Custom router for an enabled link. Overrides the nearest LinkProvider.
    #[prop(rename = "as")]
    pub link_as: Prop<Option<crate::LinkComponentType>>,
    /// Browsing-context hint forwarded to a custom router.
    pub target: Prop<Option<SharedString>>,
    /// Link relationship tokens forwarded to a custom router.
    pub rel: Prop<Option<SharedString>>,
    /// A link destination. Handle local routes in `onClick`.
    pub href: Prop<Option<SharedString>>,
    /// Caller-supplied toggle state (`"true"`, `"false"`, or `"mixed"`).
    pub aria_pressed: Prop<Option<SharedString>>,
    /// Associates the button with a form element by ID.
    pub form: Prop<Option<SharedString>>,
}

/// Square Button with a required decorative icon and accessible label.
#[component]
pub fn IconButton(props: IconButtonProps, cx: Scope<ButtonEvent>) -> impl IntoElement {
    render_button(
        ButtonProps {
            label: props.label,
            variant: props.variant,
            size: props.size,
            elevation: props.elevation,
            is_disabled: props.is_disabled,
            is_loading: props.is_loading,
            click_handler: props.click_handler,
            click_action: props.click_action,
            is_interruptible: props.is_interruptible,
            is_icon_only: true.into(),
            icon: Prop::bind(move || Some(props.icon.get())),
            end_content: Default::default(),
            children: Default::default(),
            width: props.width,
            tooltip: props.tooltip,
            href: props.href,
            link_as: props.link_as,
            target: props.target,
            rel: props.rel,
            aria_pressed: props.aria_pressed,
            form: props.form,
        },
        cx,
    )
}

impl IconButtonElement {
    pub fn on_click(self, handler: impl Fn() + 'static) -> Self {
        self.click_handler(ButtonClickHandler::new(move |_| handler()))
    }

    pub fn on_click_event(self, handler: impl Fn(ButtonClickEvent) + 'static) -> Self {
        self.click_handler(ButtonClickHandler::new(handler))
    }
}
