use astryx_nsh::{FieldStatusInput, InputStatusType, NodeContent, field};
use nsh_core::{element::input, prelude::*};

pub fn scene() -> impl IntoElement {
    let name = signal(String::new());
    let control = element_ref();
    let focused = signal(false);
    view()
        .child(
            field("Display name")
                .input_id("display-name")
                .description("Shown on your profile")
                .is_required(true)
                .label_tooltip("Use a name your teammates recognize")
                .status(move || {
                    (!name.get().is_empty()).then(|| FieldStatusInput {
                        message_id: None,
                        r#type: InputStatusType::Success,
                        message: Some("Ready to save".into()),
                    })
                })
                .on_label_press(move |_: &SharedString| control.focus())
                .children(NodeContent::element(
                    input()
                        .element_ref(&control)
                        .native_id("display-name")
                        .label("Display name")
                        .accessibility_description("Shown on your profile")
                        .placeholder("Your name")
                        .h(px(32.))
                        .px(px(8.))
                        .border(px(1.))
                        .rounded(px(8.))
                        .on_focus(move || focused.set(true))
                        .on_blur(move || focused.set(false))
                        .value(name)
                        .on_change(move |s: &str| name.set(s.to_owned())),
                )),
        )
        .child(text(move || {
            if focused.get() {
                "Editing display name"
            } else {
                "Profile"
            }
        }))
}
