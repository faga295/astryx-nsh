use nsh_core::{element::desktop::window, prelude::*};

include!(concat!(env!("OUT_DIR"), "/examples.rs"));

fn example_root(title: &'static str, content: fn() -> View) -> impl IntoElement {
    #[cfg(any(target_os = "macos", target_os = "linux", target_os = "windows"))]
    {
        window()
            .id("main")
            .title(title)
            .default_size(size(px(560.), px(640.)))
            .content(content)
    }
    #[cfg(not(any(target_os = "macos", target_os = "linux", target_os = "windows")))]
    {
        let _ = title;
        content()
    }
}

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
    view()
        .flex_1()
        .gap(px(16.))
        .p(px(24.))
        .child(dialog::scene())
        .child(button::scene())
        .child(
            view()
                .flex_row()
                .gap(px(16.))
                .child(view().flex_1().child(scrollable_area::scene()))
                .child(view().flex_1().child(resize_handle::scene())),
        )
        .child(banner::scene())
        .child(popover::scene())
        .child(list::scene())
}

#[native_module("astryx-settings")]
fn native(registry: &mut Registry) {
    registry.register::<Settings>();
    register_examples(registry);
}
