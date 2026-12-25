use super::field::effective_rtl;
use crate::{ButtonClickHandler, IconColor, IconSize, ResizeMode, SpinnerSize, theme};
use nsh_core::{
    AccessibilityState, EdgeInsets, MouseEvent,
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

#[derive(Clone, Copy, Debug, PartialEq, Eq, PropEnum)]
pub enum ThumbnailLoading {
    Eager,
    Lazy,
}

#[derive(Clone, Debug, PartialEq, Props)]
pub struct ThumbnailProps {
    pub src: Prop<Option<ImageSrc>>,
    pub alt: Prop<Option<SharedString>>,
    pub html_loading: Prop<Option<ThumbnailLoading>>,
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
    let hovered = signal(false);
    let pressed = signal(false);
    let remove_down = signal(false);
    let remove_hover = signal(false);
    let label_text = move || {
        props
            .label
            .get()
            .filter(|s| !s.trim().is_empty())
            .unwrap_or_default()
    };
    let accessible_name = move || {
        let label = props
            .label
            .get()
            .filter(|s| !s.trim().is_empty());
        let alt = props.alt.get().filter(|s| !s.trim().is_empty());
        match (label, alt) {
            (Some(label), Some(alt)) => format!("{label}: {alt}").into(),
            (Some(label), None) => label,
            (None, Some(alt)) => alt,
            (None, None) => super::field::local("Thumbnail", "缩略图").into(),
        }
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
    let is_interactive = move || {
        props.click_handler.get().is_some()
            && !props.is_disabled.get()
            && !props.is_loading.get()
    };
    super::field::announce_busy(move || props.is_loading.get() && props.src.get().is_some());
    let overlay = theme::adaptive(
        "astryx-overlay",
        AdaptiveColor::new(
            nsh_core::color::rgb(0).opacity(0.5),
            nsh_core::color::rgb(0).opacity(0.8),
        ),
    );
    let overlay_hover = theme::adaptive(
        "astryx-overlay-hover",
        AdaptiveColor::new(
            nsh_core::color::rgb(0).opacity(13. / 255.),
            nsh_core::color::rgb(0xffffff).opacity(13. / 255.),
        ),
    );
    let overlay_pressed = theme::adaptive(
        "astryx-overlay-pressed",
        AdaptiveColor::new(
            nsh_core::color::rgb(0).opacity(26. / 255.),
            nsh_core::color::rgb(0xffffff).opacity(26. / 255.),
        ),
    );
    let photo = move || {
        let has_image = move || {
            props
                .src
                .get()
                .is_some_and(|s| !s.is_empty() && failed.get().as_ref() != Some(&s))
        };
        view()
            .size(relative(1.))
            .rounded(theme::radius_element())
            .overflow_hidden()
            .items_center()
            .justify_center()
            .bg(theme::neutral)
            .on_mouse_enter(move |_: &MouseEvent| hovered.set(true))
            .on_mouse_leave(move |_: &MouseEvent| {
                hovered.set(false);
                pressed.set(false);
            })
            .child(dynamic(move || {
                if let Some(src) = props
                    .src
                    .get()
                    .filter(|s| !s.is_empty() && failed.get().as_ref() != Some(s))
                {
                    let good = src.clone();
                    return image(src.clone())
                        .size(relative(1.))
                        .object_fit(ResizeMode::Cover)
                        .role(AccessibilityRole::Image)
                        .optional_label(props.alt)
                        .project_data("html-loading-eager", move || {
                            props.html_loading.get() == Some(ThumbnailLoading::Eager)
                        })
                        .project_data("html-loading-lazy", move || {
                            props.html_loading.get() == Some(ThumbnailLoading::Lazy)
                        })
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
                    .size(IconSize::Lg)
                    .color(IconColor::Secondary)
                    .into_element()
            }))
            .child(when(has_image, || {
                view()
                    .absolute()
                    .inset_0()
                    .rounded(theme::radius_element())
                    .border_1()
                    .border_color(theme::border())
                    .pointer_events(PointerEvents::None)
                    .accessibility_elements_hidden(true)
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
                move || {
                    view()
                        .absolute()
                        .inset_0()
                        .items_center()
                        .justify_center()
                        .rounded(theme::radius_element())
                        .bg(overlay)
                        .accessibility_elements_hidden(true)
                        .child(
                            crate::components::spinner::spinner()
                                .size(SpinnerSize::Sm)
                                .shade(crate::components::spinner::SpinnerShade::OnMedia),
                        )
                },
            ))
            .child(
                view()
                    .absolute()
                    .inset_0()
                    .rounded(theme::radius_element())
                    .bg(move || {
                        if is_interactive() && pressed.get() {
                            overlay_pressed
                        } else {
                            overlay_hover
                        }
                    })
                    .opacity(move || {
                        if is_interactive() && (hovered.get() || pressed.get()) {
                            1.0_f32
                        } else {
                            0.0
                        }
                    })
                    .pointer_events(PointerEvents::None)
                    .accessibility_elements_hidden(true)
                    .style_with(|s| theme::transition_opacity(s, theme::MotionSpec::FAST)),
            )
    };
    view()
        .role(AccessibilityRole::Group)
        .label(accessible_name)
        .element_ref(&anchor)
        .size(px(64.))
        .relative()
        .project_data("disabled", props.is_disabled)
        .on_mouse_enter(move |_: &MouseEvent| inside.set(true))
        .on_mouse_leave(move |_: &MouseEvent| inside.set(false))
        .style_when(props.is_disabled, |s| s.opacity(0.5))
        .tooltip(super::field::tip(move || {
            if props.click_handler.get().is_none() && !remove_hover.get() {
                label_text()
            } else {
                SharedString::default()
            }
        }))
        .child(dynamic(move || {
            let photo = photo();
            if props.click_handler.get().is_none() {
                return photo;
            }
            photo
                .focusable(true)
                .role(AccessibilityRole::Button)
                .label(move || {
                    SharedString::from(format!(
                        "{} {}",
                        super::field::local("Open", "打开"),
                        accessible_name()
                    ))
                })
                .disabled(move || props.is_disabled.get() || props.is_loading.get())
                .style_when(move || is_interactive(), |s| s.cursor_pointer())
                .accessibility_state(move || AccessibilityState {
                    disabled: props.is_disabled.get() || props.is_loading.get(),
                    busy: props.is_loading.get(),
                    ..Default::default()
                })
                .focus_visible(|s| {
                    s.outline(px(2.))
                        .outline_offset(px(2.))
                        .outline_color(theme::focus())
                })
                .tooltip(super::field::tip(label_text))
                .on_press_down(move || {
                    if is_interactive() && !remove_down.get_untracked() {
                        pressed.set(true);
                    }
                })
                .on_press_up(move || pressed.set(false))
                .on_press(move |p: &PressEvent| {
                    pressed.set(false);
                    if is_interactive() {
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
                    .top(px(4.))
                    .style_with(move |s| {
                        if effective_rtl() {
                            s.left(px(4.))
                        } else {
                            s.right(px(4.))
                        }
                    })
                    .size(px(20.))
                    .opacity(move || if reveal() { 1.0_f32 } else { 0. })
                    .style_with(|s| theme::transition_opacity(s, theme::MotionSpec::FAST))
                    .child(
                        view()
                            .size(px(20.))
                            .hit_slop(EdgeInsets::all(px(2.)))
                            .items_center()
                            .justify_center()
                            .rounded(px((theme::radius_element().0 - 4.).max(0.)))
                            .bg(overlay)
                            .text_color(theme::adaptive(
                                "astryx-on-dark",
                                AdaptiveColor::rgb(0xffffff, 0xffffff),
                            ))
                            .role(AccessibilityRole::Button)
                            .label(move || {
                                SharedString::from(format!(
                                    "{} {}",
                                    super::field::local("Remove", "移除"),
                                    accessible_name()
                                ))
                            })
                            .focusable(true)
                            .disabled(props.is_disabled)
                            .style_when(move || !props.is_disabled.get(), |s| s.cursor_pointer())
                            .focus_visible(|s| {
                                s.outline(px(2.))
                                    .outline_offset(px(2.))
                                    .outline_color(theme::focus())
                            })
                            .tooltip(super::field::tip(label_text))
                            .on_mouse_enter(move |_: &MouseEvent| remove_hover.set(true))
                            .on_mouse_leave(move |_: &MouseEvent| {
                                remove_hover.set(false);
                                remove_down.set(false);
                            })
                            .on_press_down(move || {
                                remove_down.set(true);
                                pressed.set(false);
                            })
                            .on_press_up(move || remove_down.set(false))
                            .on_press(move |p: &PressEvent| {
                                remove_down.set(false);
                                pressed.set(false);
                                if !props.is_disabled.get_untracked() {
                                    super::interactive_card::activate(
                                        *p,
                                        props.remove_handler.get_untracked(),
                                        None,
                                    );
                                }
                            })
                            .child(
                                crate::icon("close")
                                    .size(IconSize::Xsm)
                                    .color(IconColor::Inherit),
                            ),
                    )
            },
        ))
}
