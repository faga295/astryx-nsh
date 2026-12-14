use super::{card::card_surface, chat::slot};
use crate::{
    ButtonClickEvent, ButtonClickHandler, ButtonElevation, CardVariant, CodeBlockLength,
    NodeContent, SpacingStep, theme,
};
use nsh_core::{AccessibilityState, Checked, element::open_url, open_url::check_url, prelude::*};

macro_rules! card_props {
    ($name:ident, $($extra:tt)*) => {
        #[derive(Debug, Clone, PartialEq, Props)]
        pub struct $name {
            pub label: Prop<SharedString>,
            pub children: Prop<Option<NodeContent>>,
            pub padding: Prop<Option<SpacingStep>>,
            #[prop(default)] pub variant: Prop<CardVariant>,
            #[prop(default)] pub elevation: Prop<ButtonElevation>,
            pub width: Prop<Option<CodeBlockLength>>,
            pub height: Prop<Option<CodeBlockLength>>,
            pub max_width: Prop<Option<CodeBlockLength>>,
            #[prop(default)] pub is_disabled: Prop<bool>,
            $($extra)*
        }
        impl $name {
            fn surface(&self) -> View {
                let host_ref = element_ref();
                let layout_tick = signal(0_u64);
                let (root, padding) = card_surface(
                    self.padding,
                    self.variant,
                    self.elevation,
                    self.children,
                    host_ref,
                    layout_tick,
                    signal(0.),
                    true,
                );
                let (width,height,max_width)=(self.width,self.height,self.max_width);
                let disabled=self.is_disabled;
                root.element_ref(&host_ref)
                    .on_layout(move |_: &Bounds<Points>| layout_tick.update(|n| *n += 1))
                    .label(self.label)
                    .focusable(true)
                    .disabled(disabled)
                    .ps(move || padding.inline_start.get())
                    .pe(move || padding.inline_end.get())
                    .pt(move || padding.effective_block_start.get())
                    .pb(move || padding.effective_block_end.get())
                    .style_with(move |mut s|{
                        if let Some(v)=width.get().and_then(|v|v.length()){s=s.w(v);}
                        if let Some(v)=height.get().and_then(|v|v.length()){s=s.h(v);}
                        if let Some(v)=max_width.get().and_then(|v|v.length()){s=s.max_w(v);}
                        s
                    })
                    .style_when(move ||!disabled.get(),|s|s.cursor_pointer())
                    .style_when(disabled, |s|s.opacity(0.5))
                    .focus_visible(|s|s.outline(px(2.)).outline_color(theme::focus))
            }
        }
    }
}

card_props!(SelectableCardProps, pub is_selected: Prop<bool>,);
#[derive(Debug, Clone, PartialEq, Event)]
pub enum SelectableCardEvent {
    #[args(event)]
    Change(bool),
}

#[component]
pub fn SelectableCard(
    props: SelectableCardProps,
    cx: Scope<SelectableCardEvent>,
) -> impl IntoElement {
    props
        .surface()
        .role(AccessibilityRole::Checkbox)
        .accessibility_state(move || AccessibilityState {
            checked: Some(if props.is_selected.get() {
                Checked::True
            } else {
                Checked::False
            }),
            disabled: props.is_disabled.get(),
            ..Default::default()
        })
        .style_when(props.is_selected, |s| {
            s.border_color(theme::accent)
                .inset_ring(px(2.))
                .inset_ring_color(theme::accent)
        })
        .on_press(move || {
            if !props.is_disabled.get_untracked() {
                cx.emit(SelectableCardEvent::Change(
                    !props.is_selected.get_untracked(),
                ));
            }
        })
        .child(slot(props.children, cx.__host(), "children"))
}

card_props!(ClickableCardProps,
    pub href: Prop<Option<SharedString>>,
    pub target: Prop<Option<SharedString>>,
    #[prop(rename="onClick")] pub click_handler: Prop<Option<ButtonClickHandler>>,
);

#[component]
pub fn ClickableCard(props: ClickableCardProps, cx: Scope<NoEvent>) -> impl IntoElement {
    let destination = computed(move || props.href.get().filter(|v| super::valid_destination(v)));
    props
        .surface()
        .role(move || {
            if destination.get().is_some() {
                AccessibilityRole::Link
            } else {
                AccessibilityRole::Button
            }
        })
        .accessibility_state(move || AccessibilityState {
            disabled: props.is_disabled.get(),
            ..Default::default()
        })
        .__link_href(move || {
            if props.is_disabled.get() {
                None
            } else {
                destination.get()
            }
        })
        .on_press(move |press: &PressEvent| {
            if props.is_disabled.get_untracked() {
                return;
            }
            activate(
                *press,
                props.click_handler.get_untracked(),
                destination.get_untracked(),
            );
        })
        .child(slot(props.children, cx.__host(), "children"))
}

pub(super) fn activate(
    press: PressEvent,
    handler: Option<ButtonClickHandler>,
    href: Option<SharedString>,
) {
    let event = ButtonClickEvent::new(press);
    let handler = handler.map(|h| event.dispatch_to(&h));
    spawn(async move {
        if let Some(handler) = handler
            && handler.await.is_err()
        {
            return;
        }
        if !event.action_prevented()
            && let Some(href) = href
            && check_url(&href).is_ok()
        {
            drop(open_url(href.to_string()));
        }
    });
}
