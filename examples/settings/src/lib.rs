mod banner;
mod button;
mod checkbox;
mod dialog;
mod empty_state;
mod popover;
mod resize_handle;
mod scrollable_area;

pub use empty_state::EmptyStateExample;
use nsh_core::{element::desktop::window, prelude::*};

/// A local Rust screen that consumes the public Astryx constructors.
#[component]
pub fn Settings() -> impl IntoElement {
    window()
        .id("main")
        .title("Astryx Settings")
        .default_size(size(px(760.), px(888.)))
        .content(settings_screen)
}

fn settings_screen() -> impl IntoElement {
    let open = signal(false);
    let draft = signal(false);
    let saved = signal(false);
    view()
        .flex_1()
        .gap(px(16.))
        .p(px(24.))
        .child(astryx_nsh::button("Settings").on_click(move || {
            draft.set(saved.get());
            open.set(true);
        }))
        .child(text(move || {
            if saved.get() {
                "Notifications on"
            } else {
                "Notifications off"
            }
        }))
        .child(dialog::preferences(open, draft, saved))
        .child(button::counter())
        .child(
            view()
                .flex_row()
                .gap(px(16.))
                .child(view().flex_1().child(scrollable_area::example()))
                .child(view().flex_1().child(resize_handle::split_panes())),
        )
        .child(banner::notice())
        .child(popover::project_filters())
}

#[native_module("astryx-settings")]
fn native(registry: &mut Registry) {
    registry
        .register::<Settings>()
        .register::<EmptyStateExample>();
}
