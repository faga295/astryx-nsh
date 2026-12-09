use super::chat::words;
use crate::{
    ButtonSize, ButtonVariant, DropdownMenuButtonProps, DropdownMenuOption,
    DropdownMenuPresentation, LayerPlacement, NodeContent, dropdown_menu, icon,
};
use nsh_core::prelude::*;

#[derive(Clone, Debug, PartialEq, Props)]
pub struct MoreMenuProps {
    /// Actions, separators and nested sections in display order.
    pub items: Prop<Vec<DropdownMenuOption>>,
    /// Trigger name and tooltip. Defaults to the localized “More options”.
    pub label: Prop<Option<SharedString>>,
    #[prop(default = ButtonVariant::Ghost)]
    pub variant: Prop<ButtonVariant>,
    #[prop(default)]
    pub size: Prop<ButtonSize>,
    pub icon: Prop<Option<NodeContent>>,
    #[prop(default)]
    pub is_disabled: Prop<bool>,
    #[prop(default)]
    pub placement: Prop<LayerPlacement>,
    pub alignment: Prop<Option<Align>>,
    pub presentation: Prop<Option<DropdownMenuPresentation>>,
    /// Supply a value to own visibility and accept changes through onOpenChange.
    pub is_menu_open: Prop<Option<bool>>,
}

#[derive(Clone, Debug, PartialEq, Event)]
pub enum MoreMenuEvent {
    #[args(event)]
    OpenChange(bool),
}

/// An icon-only overflow menu with the same interaction model as DropdownMenu.
#[component]
pub fn MoreMenu(props: MoreMenuProps, cx: Scope<MoreMenuEvent>) -> impl IntoElement {
    let host = cx.__host();
    let fallback = NodeContent::new(|| icon("moreHorizontal"));
    dropdown_menu()
        .button(move || {
            let label = props
                .label
                .get()
                .unwrap_or_else(|| words("More options", "更多选项").into());
            Some(DropdownMenuButtonProps {
                tooltip: Some(label.clone()),
                label,
                variant: props.variant.get(),
                size: props.size.get(),
                is_disabled: props.is_disabled.get(),
                is_icon_only: true,
                icon: Some(
                    props
                        .icon
                        .get()
                        .map(|content| content.with_host(host))
                        .unwrap_or_else(|| fallback.clone()),
                ),
                ..Default::default()
            })
        })
        .items(move || {
            Some(
                props
                    .items
                    .get()
                    .into_iter()
                    .map(|item| item.with_host(host))
                    .collect(),
            )
        })
        .has_chevron(false)
        .placement(props.placement)
        .alignment(props.alignment)
        .presentation(props.presentation)
        .is_menu_open(props.is_menu_open)
        .on_open_change(move |open: &bool| cx.emit(MoreMenuEvent::OpenChange(*open)))
}
