use astryx_nsh::{ButtonVariant, NodeContent, button, complex_selector, v_stack};
use nsh_core::prelude::*;

const CHOICES: [&str; 4] = [
    "Apple · Crisp",
    "Apple · Juicy",
    "Pear · Tender",
    "Peach · Peak",
];

pub fn scene() -> impl IntoElement {
    let value = signal("Apple · Juicy");
    let open = signal(false);

    view().p(px(24.0)).child(
        complex_selector()
            .label("Fruit blend")
            .description("Choose a fruit and ripeness.")
            .width(DefiniteLength::from(px(280.0)))
            .is_open_controlled(move || Some(open.get()))
            .on_open_change(move |next: &bool| open.set(*next))
            .trigger_label(move || Some(NodeContent::from(value.get())))
            .content(Some(NodeContent::new(move || {
                let mut stack = v_stack().gap(1.0);
                for choice in CHOICES {
                    stack = stack.child(
                        button(choice)
                            .variant(move || {
                                if value.get() == choice {
                                    ButtonVariant::Primary
                                } else {
                                    ButtonVariant::Ghost
                                }
                            })
                            .on_click(move || {
                                value.set(choice);
                                open.set(false);
                            }),
                    );
                }
                stack
            }))),
    )
}
