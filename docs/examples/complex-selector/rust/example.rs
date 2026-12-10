use astryx_nsh::{
    ButtonSize, ButtonVariant, NodeContent, StackCrossAlignment, TextColor, TextType, button,
    complex_selector, h_stack, text, v_stack,
};
use nsh_core::prelude::*;

const FRUITS: [(&str, &str, &str); 4] = [
    ("Apple", "🍎", "Bright and balanced"),
    ("Pear", "🍐", "Soft floral sweetness"),
    ("Peach", "🍑", "Round summer flavor"),
    ("Plum", "🟣", "Jammy and tart"),
];

const RIPENESS_LEVELS: [(&str, &str); 4] = [
    ("Crisp", "C"),
    ("Tender", "T"),
    ("Juicy", "J"),
    ("Peak", "P"),
];

pub fn scene() -> impl IntoElement {
    let value = signal(("Apple", "Juicy"));
    let open = signal(false);

    view().p(px(24.0)).child(
        complex_selector()
            .label("Fruit blend")
            .description(
                "Choose a fruit and ripeness in one control. Arrow keys move across the grid.",
            )
            .width(DefiniteLength::from(px(280.0)))
            .is_open_controlled(move || Some(open.get()))
            .on_open_change(move |next: &bool| open.set(*next))
            .trigger_label(move || {
                let (fruit, ripeness) = value.get();
                Some(NodeContent::from(format!("{fruit} · {ripeness}")))
            })
            .content(Some(NodeContent::new(move || {
                let mut rows = v_stack().gap(1.0);
                for (fruit_id, emoji, description) in FRUITS {
                    let mut cells = h_stack().gap(1.0);
                    for (ripeness_id, short_label) in RIPENESS_LEVELS {
                        cells = cells.child(
                            button(short_label)
                                .size(ButtonSize::Sm)
                                .variant(move || {
                                    if value.get() == (fruit_id, ripeness_id) {
                                        ButtonVariant::Primary
                                    } else {
                                        ButtonVariant::Secondary
                                    }
                                })
                                .on_click(move || {
                                    value.set((fruit_id, ripeness_id));
                                    open.set(false);
                                }),
                        );
                    }
                    rows = rows.child(
                        h_stack()
                            .gap(2.0)
                            .v_align(Some(StackCrossAlignment::Center))
                            .child(
                                h_stack()
                                    .gap(2.0)
                                    .v_align(Some(StackCrossAlignment::Center))
                                    .width(DefiniteLength::from(px(160.0)))
                                    .child(text(emoji).text_type(TextType::Large))
                                    .child(
                                        v_stack()
                                            .child(text(fruit_id).text_type(TextType::Body))
                                            .child(
                                                text(description)
                                                    .text_type(TextType::Supporting)
                                                    .color(Some(TextColor::Secondary)),
                                            ),
                                    ),
                            )
                            .child(cells),
                    );
                }
                rows
            }))),
    )
}
