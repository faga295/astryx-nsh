use crate::theme;
use nsh_core::prelude::*;

#[derive(Debug, Clone, PartialEq, Props)]
pub struct DialogProps {
    /// Heading and accessible name of the modal.
    pub title: Prop<SharedString>,
    /// Mount the modal while true.
    pub open: Prop<bool>,
    /// Controls or other content to create on each opening.
    #[prop(lazy)]
    pub children: Prop<Children>,
}

#[derive(Debug, Clone, PartialEq, Event)]
pub enum DialogEvent {
    /// Escape or a backdrop press asks the owner to close the dialog.
    Dismiss,
}

/// A controlled native modal with a centered Neutral surface.
#[component]
pub fn Dialog(props: DialogProps, cx: Scope<DialogEvent>) -> impl IntoElement {
    when(props.open, move || {
        let backdrop = view()
            .absolute()
            .inset_0()
            .bg(AdaptiveColor::rgb(0, 0).opacity(0.45))
            .on_press(move || cx.emit(DialogEvent::Dismiss))
            .focusable(false);
        let card = view()
            .w(px(400.))
            .max_w(relative(1.0))
            .rounded(px(12.))
            .p(px(24.))
            .gap(px(16.))
            .bg(theme::surface)
            .text_color(theme::foreground)
            .child(
                text(props.title)
                    .text_size(px(20.))
                    .font_weight(FontWeight::SEMIBOLD),
            )
            .child(props.children);
        nsh_base::dialog()
            .animation(ModalAnimation::None)
            .label(props.title)
            .on_cancel(move || cx.emit(DialogEvent::Dismiss))
            .flex_1()
            .items_center()
            .justify_center()
            .p(px(16.))
            .child(backdrop)
            .child(card)
    })
}
