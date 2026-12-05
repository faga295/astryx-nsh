use astryx_nsh::number_input;
use nsh_core::prelude::*;

pub fn scene() -> impl IntoElement {
    let copies = signal(Some(2.));
    number_input()
        .label("Copies")
        .min(1.)
        .max(99.)
        .value(copies)
        .has_clear(true)
        .has_number_steppers(true)
        .is_integer_only(true)
        .on_change(move |n: &Option<f64>| copies.set(*n))
}
