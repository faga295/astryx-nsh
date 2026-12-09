use crate::{ButtonClickHandler, SpinnerSize, theme};
use nsh_core::{
    AccessibilityState, MouseEvent,
    element::{ImageSrc, idiom},
    platform::Idiom,
    prelude::*,
};

#[derive(Clone, Copy, Debug, PartialEq, Default, PropEnum)]
pub enum ThumbnailRemoveOn {
    #[default]
    Hover,
    Always,
}
#[derive(Clone, Debug, PartialEq, Props)]
pub struct ThumbnailProps {
    pub src: Prop<Option<ImageSrc>>,
    pub alt: Prop<Option<SharedString>>,
    pub label: Prop<Option<SharedString>>,
    #[prop(rename = "onClick")]
    pub click_handler: Prop<Option<ButtonClickHandler>>,
    #[prop(rename = "onRemove")]
    pub remove_handler: Prop<Option<ButtonClickHandler>>,
    #[prop(default)]
    pub is_loading: Prop<bool>,
    #[prop(default)]
    pub is_disabled: Prop<bool>,
    #[prop(default)]
    pub show_remove_on: Prop<ThumbnailRemoveOn>,
}

/// A named 64-point preview with independently operable open and remove buttons.
#[component]
pub fn Thumbnail(props: ThumbnailProps) -> impl IntoElement {
    let failed = signal(None::<ImageSrc>);
    let loaded = signal(None::<ImageSrc>);
    let name = move || {
        props
            .label
            .get()
            .or_else(|| props.alt.get())
            .filter(|s| !s.trim().is_empty())
            .unwrap_or_else(|| super::field::local("Thumbnail", "缩略图").into())
    };
    let inside = signal(false);
    let focus = signal(false);
    let anchor = element_ref();
    anchor.on_focus_in(move || focus.set(true));
    anchor.on_focus_out(move || focus.set(false));
    let reveal = move || {
        props.show_remove_on.get() == ThumbnailRemoveOn::Always
            || inside.get()
            || focus.get()
            || matches!(idiom(), Idiom::Pad | Idiom::Phone)
    };
    super::field::announce_busy(move || props.is_loading.get() && props.src.get().is_some());
    let photo = move || {
        view()
            .size(relative(1.))
            .rounded(px(8.))
            .overflow_hidden()
            .items_center()
            .justify_center()
            .bg(theme::neutral)
            .child(dynamic(move || {
                if let Some(src) = props
                    .src
                    .get()
                    .filter(|s| !s.is_empty() && failed.get().as_ref() != Some(s))
                {
                    let good = src.clone();
                    return image(src.clone())
                        .size(relative(1.))
                        .role(AccessibilityRole::Image)
                        .optional_label(props.alt)
                        .accessibility_elements_hidden(move || {
                            props.alt.get().is_none_or(|s| s.is_empty())
                        })
                        .on_load(
                            move |_: &nsh_core::geometry::Size<
                                nsh_core::geometry::DevicePixels,
                            >| loaded.set(Some(good.clone())),
                        )
                        .on_error(move |_: &str| failed.set(Some(src.clone())))
                        .into_element();
                }
                crate::icon("image")
                    .size(crate::IconSize::Lg)
                    .into_element()
            }))
            .child(when(
                move || {
                    let src = props.src.get().filter(|s| !s.is_empty());
                    (props.is_loading.get() && src.is_none())
                        || (src.is_some() && failed.get() != src && loaded.get() != src)
                },
                || crate::skeleton().absolute().inset_0(),
            ))
            .child(when(
                move || props.is_loading.get() && props.src.get().is_some(),
                || {
                    view()
                        .absolute()
                        .inset_0()
                        .items_center()
                        .justify_center()
                        .bg(AdaptiveColor::rgb(0, 0).opacity(0.45))
                        .accessibility_elements_hidden(true)
                        .child(crate::components::spinner::spinner().size(SpinnerSize::Sm))
                },
            ))
    };
    view()
        .role(AccessibilityRole::Group)
        .label(name)
        .element_ref(&anchor)
        .size(px(64.))
        .relative()
        .self_start()
        .on_mouse_enter(move |_: &MouseEvent| inside.set(true))
        .on_mouse_leave(move |_: &MouseEvent| inside.set(false))
        .style_when(props.is_disabled, |s| s.opacity(0.5))
        .tooltip(super::field::tip(move || {
            props.label.get().unwrap_or_default()
        }))
        .child(dynamic(move || {
            let photo = photo();
            if props.click_handler.get().is_none() {
                return photo;
            }
            photo
                .focusable(true)
                .role(AccessibilityRole::Button)
                .label(name)
                .disabled(props.is_disabled)
                .accessibility_state(move || AccessibilityState {
                    busy: props.is_loading.get(),
                    ..Default::default()
                })
                .focus_visible(|s| s.outline(px(2.)).outline_color(theme::focus))
                .on_press(move |p: &PressEvent| {
                    if !props.is_disabled.get_untracked() {
                        super::interactive_card::activate(
                            *p,
                            props.click_handler.get_untracked(),
                            None,
                        );
                    }
                })
        }))
        .child(when(
            move || props.remove_handler.get().is_some(),
            move || {
                view()
                    .absolute()
                    .right(px(2.))
                    .top(px(2.))
                    .size(px(22.))
                    .opacity(move || if reveal() { 1.0_f32 } else { 0. })
                    .child(
                        crate::icon_button(
                            move || format!("{} {}", super::field::local("Remove", "移除"), name()),
                            crate::NodeContent::new(|| {
                                crate::icon("close").size(crate::IconSize::Sm)
                            }),
                        )
                        .size(crate::ButtonSize::Sm)
                        .is_disabled(props.is_disabled)
                        .click_handler(props.remove_handler),
                    )
            },
        ))
}
