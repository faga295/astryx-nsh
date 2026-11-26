//! Astryx Neutral for Rust and NSH TSX.
mod components;
pub mod theme;

pub use components::button::{Button, ButtonElement, ButtonElevation, ButtonSize, ButtonVariant};
pub use components::checkbox::{
    CheckboxInput, CheckboxInputChange, CheckboxInputElement, CheckboxInputHandler,
    CheckboxInputSize, CheckboxInputStatus, CheckboxInputStatusKind, CheckboxInputValue,
};
pub use components::dialog::{Dialog, DialogElement};
use nsh_core::{element::IntoProp, prelude::*};

/// A labeled button, secondary and medium by default.
pub fn button<M>(label: impl IntoProp<SharedString, M>) -> ButtonElement {
    components::button::button().label(label)
}

/// A checkbox whose checked value belongs to the application.
pub fn checkbox_input<M>(label: impl IntoProp<SharedString, M>) -> CheckboxInputElement {
    components::checkbox::checkbox_input().label(label)
}

/// A modal dialog. Set open and handle dismiss in the owner.
pub fn dialog<M>(title: impl IntoProp<SharedString, M>) -> DialogElement {
    components::dialog::dialog().title(title)
}

#[native_module("astryx-nsh")]
fn native(registry: &mut Registry) {
    registry
        .register::<Button>()
        .class::<CheckboxInputChange>()
        .register::<CheckboxInput>()
        .register::<Dialog>();
}
