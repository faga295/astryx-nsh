use astryx_nsh::{
    ButtonVariant, NodeContent, TextDirection, button, field, get_locale_direction,
    internationalization_provider,
};
use nsh_core::prelude::*;

pub fn scene() -> impl IntoElement {
    let locale = signal("en-US");

    view()
        .gap(px(16.))
        .child(
            view()
                .flex_row()
                .gap(px(8.))
                .child(locale_button("en-US", locale))
                .child(locale_button("zh-CN", locale))
                .child(locale_button("ar", locale)),
        )
        .child(
            internationalization_provider()
                .locale(move || SharedString::from(locale.get()))
                .child(
                    view()
                        .gap(px(12.))
                        .child(text(move || {
                            let tag = locale.get();
                            let dir = match get_locale_direction(tag) {
                                TextDirection::Rtl => "RTL",
                                TextDirection::Ltr => "LTR",
                            };
                            format!("Locale: {tag} ({dir})")
                        }))
                        .child(text(move || match locale.get() {
                            "zh-CN" => "欢迎，Astryx",
                            "ar" => "مرحبًا، Astryx",
                            _ => "Welcome, Astryx",
                        }))
                        .child(field("Notes").is_optional(true).children(NodeContent::new(
                            move || {
                                text(match locale.get() {
                                    "zh-CN" => "当前展示本地化文案与书写方向。",
                                    "ar" => "عرض النصوص المترجمة واتجاه الكتابة.",
                                    _ => "Showing localized labels and writing direction.",
                                })
                            },
                        ))),
                ),
        )
}

fn locale_button(tag: &'static str, locale: Signal<&'static str>) -> impl IntoElement {
    button(tag)
        .variant(move || {
            if locale.get() == tag {
                ButtonVariant::Primary
            } else {
                ButtonVariant::Secondary
            }
        })
        .on_click(move || locale.set(tag))
}
