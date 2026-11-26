//! Astryx Neutral for Rust and NSH TSX.
mod components;
pub mod theme;

pub use components::button::{Button, ButtonElement, ButtonElevation, ButtonSize, ButtonVariant};
pub use components::checkbox::{
    CheckboxInput, CheckboxInputChange, CheckboxInputElement, CheckboxInputHandler,
    CheckboxInputSize, CheckboxInputStatus, CheckboxInputStatusKind, CheckboxInputValue,
};
pub use components::dialog::{
    Dialog, DialogElement, DialogEndContentEdgeCompensation, DialogHeader, DialogHeaderElement,
    DialogPadding, DialogPosition, DialogPurpose, DialogVariant,
};
use nsh_core::{element::IntoProp, prelude::*};

/// A labeled button, secondary and medium by default.
pub fn button<M>(label: impl IntoProp<SharedString, M>) -> ButtonElement {
    components::button::button().label(label)
}

/// A checkbox whose checked value belongs to the application.
pub fn checkbox_input<M>(label: impl IntoProp<SharedString, M>) -> CheckboxInputElement {
    components::checkbox::checkbox_input().label(label)
}

/// A controlled dialog. Set is_open and handle on_open_change in the owner.
pub fn dialog() -> DialogElement {
    components::dialog::dialog()
}

/// A heading and optional actions for a dialog.
pub fn dialog_header<M>(title: impl IntoProp<SharedString, M>) -> DialogHeaderElement {
    components::dialog::dialog_header().title(title)
}

#[native_module("astryx-nsh/native")]
fn native(registry: &mut Registry) {
    registry
        .register::<Button>()
        .class::<CheckboxInputChange>()
        .register::<CheckboxInput>()
        .register::<Dialog>()
        .register::<DialogHeader>();
}
