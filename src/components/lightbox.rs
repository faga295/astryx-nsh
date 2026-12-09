use super::{collection_focus, field::local};
use crate::{ButtonSize, ButtonVariant, IconSize, NodeContent, theme};
use nsh_core::{
    element::{ImageSrc, JsHost, JsIn, JsOwned, PropError, TsTypes, layout_rtl},
    prelude::*,
};

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PropEnum)]
pub enum LightboxMediaType {
    #[default]
    Image,
    Video,
}

#[derive(Clone, Debug, PartialEq, JsObject)]
pub struct LightboxMedia {
    pub src: ImageSrc,
    pub alt: SharedString,
    pub caption: Option<NodeContent>,
    #[prop(rename = "type")]
    pub media_type: Option<LightboxMediaType>,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct LightboxMediaList(pub Vec<LightboxMedia>);

impl JsValue for LightboxMediaList {
    fn ts_type(t: &mut TsTypes) -> String {
        let m = LightboxMedia::ts_type(t);
        format!("{m} | {m}[]")
    }
    fn from_js(v: JsIn<'_>) -> Result<Self, PropError> {
        if let Ok(list) = Vec::<LightboxMedia>::from_js(v) {
            return Ok(Self(list));
        }
        LightboxMedia::from_js(v).map(|single| Self(vec![single]))
    }
    fn to_js<'a>(&self, h: &'a dyn JsHost) -> Result<JsOwned<'a>, PropError> {
        self.0.to_js(h)
    }
}

#[derive(Clone, Debug, PartialEq, Props)]
pub struct LightboxProps {
    pub is_open: Prop<bool>,
    pub media: Prop<LightboxMediaList>,
    pub index: Prop<Option<u32>>,
    #[prop(default)]
    pub default_index: Prop<u32>,
    #[prop(default)]
    pub has_zoom: Prop<bool>,
    #[prop(default)]
    pub has_auto_play: Prop<bool>,
}

#[derive(Clone, Debug, PartialEq, Event)]
pub enum LightboxEvent {
    #[args(event)]
    OpenChange(bool),
    #[args(event)]
    IndexChange(u32),
}

/// Fullscreen modal viewer for single images or multi-item galleries with keyboard navigation and zoom controls.
#[component]
pub fn Lightbox(props: LightboxProps, cx: Scope<LightboxEvent>) -> impl IntoElement {
    let announcements = super::announcements::Announcements::provide_modal(move || props.is_open.get());
    let internal_index = signal(props.default_index.get_untracked());
    let zoom = signal(1.0f32);

    let items = computed(move || props.media.get().0);
    let count = computed(move || items.get().len());
    let active_index = computed(move || {
        let len = count.get();
        if len == 0 {
            return 0;
        }
        let raw = props.index.get().unwrap_or_else(|| internal_index.get()) as usize;
        raw.min(len - 1)
    });

    effect(move || {
        let _ = (props.is_open.get(), active_index.get());
        zoom.set(1.0);
    });

    let close = move || cx.emit(LightboxEvent::OpenChange(false));

    let go_to = move |next: usize| {
        let len = count.get_untracked();
        if len == 0 {
            return;
        }
        let clamped = next.min(len - 1) as u32;
        if props.index.get_untracked().is_none() {
            internal_index.set(clamped);
        }
        cx.emit(LightboxEvent::IndexChange(clamped));
    };

    let step = move |delta: isize| {
        let len = count.get_untracked();
        if len <= 1 {
            return;
        }
        let cur = active_index.get_untracked() as isize;
        let next = (cur + delta).clamp(0, (len - 1) as isize) as usize;
        if next != active_index.get_untracked() {
            go_to(next);
        }
    };

    let adjust_zoom = move |next: f32| {
        if !props.has_zoom.get_untracked() {
            return;
        }
        zoom.set(next.clamp(1.0, 3.0));
    };

    let host = cx.__host();

    when(
        move || props.is_open.get() && count.get() > 0,
        move || {
            provide_context(super::media_theme::MediaThemeScope(computed(|| {
                Some(super::media_theme::ResolvedMediaSide::Dark)
            })));
            collection_focus::bind("left", move || step(if layout_rtl() { 1 } else { -1 }));
            collection_focus::bind("right", move || step(if layout_rtl() { -1 } else { 1 }));
            collection_focus::bind("plus", move || adjust_zoom(zoom.get_untracked() + 0.5));
            collection_focus::bind("=", move || adjust_zoom(zoom.get_untracked() + 0.5));
            collection_focus::bind("-", move || adjust_zoom(zoom.get_untracked() - 0.5));
            collection_focus::bind("0", move || adjust_zoom(1.0));

            let current = computed(move || {
                let list = items.get();
                list.get(active_index.get()).cloned()
            });
            let dialog_label = move || -> SharedString {
                current
                    .get()
                    .map(|m| m.alt)
                    .filter(|s| !s.trim().is_empty())
                    .unwrap_or_else(|| local("Media viewer", "媒体预览").into())
            };
            let is_image = computed(move || {
                current
                    .get()
                    .and_then(|m| m.media_type)
                    .unwrap_or_default()
                    == LightboxMediaType::Image
            });
            let has_prev = computed(move || active_index.get() > 0);
            let has_next = computed(move || active_index.get() + 1 < count.get());

            nsh_base::dialog()
                .animation(ModalAnimation::None)
                .label(dialog_label)
                .role(AccessibilityRole::Dialog)
                .close_on_escape(false)
                .close_on_backdrop_press(false)
                .close_on_swipe(false)
                .on_cancel(close)
                .flex_1()
                .child(
                    view()
                        .absolute()
                        .inset_0()
                        .bg(AdaptiveColor::rgb(0x111111, 0x0a0a0a).opacity(0.92))
                        .on_press(close)
                        .focusable(false),
                )
                .child(
                    view()
                        .flex_1()
                        .size_full()
                        .p(px(16.))
                        .justify_between()
                        .child(
                            view()
                                .z_index(1)
                                .flex_row()
                                .items_center()
                                .justify_between()
                                .child(when(
                                    move || count.get() > 1,
                                    move || {
                                        text(move || {
                                            format!("{} / {}", active_index.get() + 1, count.get())
                                        })
                                        .text_size(px(14.))
                                        .text_color(AdaptiveColor::rgb(0xffffff, 0xffffff))
                                    },
                                ))
                                .child(
                                    view()
                                        .flex_row()
                                        .items_center()
                                        .gap(px(8.))
                                        .child(when(
                                            move || props.has_zoom.get() && is_image.get(),
                                            move || {
                                                view()
                                                    .flex_row()
                                                    .items_center()
                                                    .gap(px(4.))
                                                    .child(
                                                        crate::button(local("Zoom out", "缩小"))
                                                            .variant(ButtonVariant::Secondary)
                                                            .size(ButtonSize::Sm)
                                                            .is_disabled(move || zoom.get() <= 1.0)
                                                            .on_click(move || {
                                                                adjust_zoom(
                                                                    zoom.get_untracked() - 0.5,
                                                                )
                                                            }),
                                                    )
                                                    .child(
                                                        text(move || {
                                                            format!(
                                                                "{}%",
                                                                (zoom.get() * 100.).round() as i32
                                                            )
                                                        })
                                                        .text_size(px(12.))
                                                        .text_color(AdaptiveColor::rgb(
                                                            0xffffff, 0xffffff,
                                                        )),
                                                    )
                                                    .child(
                                                        crate::button(local("Zoom in", "放大"))
                                                            .variant(ButtonVariant::Secondary)
                                                            .size(ButtonSize::Sm)
                                                            .is_disabled(move || zoom.get() >= 3.0)
                                                            .on_click(move || {
                                                                adjust_zoom(
                                                                    zoom.get_untracked() + 0.5,
                                                                )
                                                            }),
                                                    )
                                            },
                                        ))
                                        .child(
                                            crate::icon_button(
                                                local("Close lightbox", "关闭预览"),
                                                NodeContent::new(|| {
                                                    crate::icon("close").size(IconSize::Sm)
                                                }),
                                            )
                                            .variant(ButtonVariant::Secondary)
                                            .size(ButtonSize::Sm)
                                            .on_click(close),
                                        ),
                                ),
                        )
                        .child(
                            view()
                                .flex_1()
                                .min_h(px(0.))
                                .overflow_hidden()
                                .flex_row()
                                .items_center()
                                .justify_between()
                                .gap(px(12.))
                                .child(when(
                                    move || count.get() > 1,
                                    move || {
                                        crate::icon_button(
                                            local("Previous item", "上一项"),
                                            NodeContent::new(|| {
                                                crate::icon("chevronLeft").size(IconSize::Sm)
                                            }),
                                        )
                                        .variant(ButtonVariant::Secondary)
                                        .size(ButtonSize::Md)
                                        .is_disabled(move || !has_prev.get())
                                        .on_click(move || step(-1))
                                    },
                                ))
                                .child(
                                    view()
                                        .flex_1()
                                        .min_h(px(0.))
                                        .min_w(px(0.))
                                        .overflow_hidden()
                                        .items_center()
                                        .justify_center()
                                        .on_press(|| {})
                                        .child(dynamic(move || {
                                            let Some(media) = current.get() else {
                                                return view().into_element();
                                            };
                                            let z = zoom.get();
                                            let w = (window().width.0 * 0.7 * z).clamp(160., 1600.);
                                            let h = (window().height.0 * 0.65 * z).clamp(120., 1200.);
                                            if media.media_type.unwrap_or_default()
                                                == LightboxMediaType::Video
                                            {
                                                view()
                                                    .w(px(w))
                                                    .h(px(h))
                                                    .rounded(px(8.))
                                                    .bg(AdaptiveColor::rgb(0x181818, 0x181818))
                                                    .items_center()
                                                    .justify_center()
                                                    .role(AccessibilityRole::Image)
                                                    .label(media.alt.clone())
                                                    .child(
                                                        text(media.alt)
                                                            .text_color(theme::foreground),
                                                    )
                                                    .into_element()
                                            } else {
                                                image(media.src)
                                                    .w(px(w))
                                                    .h(px(h))
                                                    .role(AccessibilityRole::Image)
                                                    .label(media.alt)
                                                    .into_element()
                                            }
                                        })),
                                )
                                .child(when(
                                    move || count.get() > 1,
                                    move || {
                                        crate::icon_button(
                                            local("Next item", "下一项"),
                                            NodeContent::new(|| {
                                                crate::icon("chevronRight").size(IconSize::Sm)
                                            }),
                                        )
                                        .variant(ButtonVariant::Secondary)
                                        .size(ButtonSize::Md)
                                        .is_disabled(move || !has_next.get())
                                        .on_click(move || step(1))
                                    },
                                )),
                        )
                        .child(when(
                            move || current.get().and_then(|m| m.caption).is_some(),
                            move || {
                                view()
                                    .z_index(1)
                                    .items_center()
                                    .pt(px(8.))
                                    .text_color(AdaptiveColor::rgb(0xffffff, 0xffffff))
                                    .child(dynamic(move || {
                                        current
                                            .get()
                                            .and_then(|m| m.caption)
                                            .map(|c| c.render(host, "caption"))
                                    }))
                            },
                        )),
                )
                .child(announcements.region())
        },
    )
}
