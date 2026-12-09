use astryx_nsh::{NodeContent, field};
use nsh_core::{element::input, prelude::*};

pub fn scene() -> impl IntoElement {
    let email = signal(String::new());
    let control = element_ref();
    view().p(px(24.)).child(
        field("Email address")
            .input_id("email-input")
            .description("Use Field for controls that do not already provide field under the hood.")
            .description_id("email-help")
            .on_label_press(move |_: &SharedString| control.focus())
            .children(NodeContent::element(
                input()
                    .element_ref(&control)
                    .native_id("email-input")
                    .label("Email address")
                    .accessibility_description(
                        "Use Field for controls that do not already provide field under the hood.",
                    )
                    .placeholder("you@example.com")
                    .h(px(32.))
                    .px(px(8.))
                    .border(px(1.))
                    .rounded(px(8.))
                    .value(email)
                    .on_change(move |next: &str| email.set(next.to_owned())),
            )),
    )
}
