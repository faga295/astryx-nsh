use astryx_nsh::{
    FieldStatusInput, FieldStatusPlacement, InputStatusType, NodeContent, StackDirection, field,
    stack,
};
use nsh_core::{element::input, prelude::*};

pub fn scene() -> impl IntoElement {
    let email = signal(String::new());
    let control = element_ref();
    let is_invalid = move || {
        let value = email.get();
        !value.is_empty() && !value.contains('@')
    };

    view().p(px(24.)).child(
        stack()
            .direction(StackDirection::Vertical)
            .gap(3.0)
            .width(DefiniteLength::from(px(320.)))
            .child(
                field("Email")
                    .input_id("field-email")
                    .description("We will never share your email.")
                    .description_id("field-email-desc")
                    .is_required(true)
                    .status(move || {
                        is_invalid().then(|| FieldStatusInput {
                            r#type: InputStatusType::Error,
                            message: Some("Enter a valid email address.".into()),
                            message_id: Some("field-email-status".into()),
                        })
                    })
                    .status_variant(FieldStatusPlacement::Detached)
                    .on_label_press(move |_: &SharedString| control.focus())
                    .children(NodeContent::element(
                        input()
                            .element_ref(&control)
                            .native_id("field-email")
                            .label("Email")
                            .accessibility_description(move || {
                                if is_invalid() {
                                    SharedString::new_static(
                                        "We will never share your email. Enter a valid email address.",
                                    )
                                } else {
                                    SharedString::new_static("We will never share your email.")
                                }
                            })
                            .placeholder("you@example.com")
                            .h(px(32.))
                            .px(px(12.))
                            .border(px(1.))
                            .rounded(px(8.))
                            .value(email)
                            .on_change(move |next: &str| email.set(next.to_owned())),
                    )),
            ),
    )
}
