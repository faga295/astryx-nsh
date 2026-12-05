use astryx_nsh::{ButtonVariant, MediaThemeMode, button, media_theme, theme};
use nsh_core::prelude::*;

pub fn scene() -> impl IntoElement {
    let mode = signal(MediaThemeMode::Dark);
    let clicks = signal(0usize);

    view()
        .gap(px(16.))
        .child(
            view()
                .flex_row()
                .gap(px(8.))
                .child(mode_button("Dark", MediaThemeMode::Dark, mode))
                .child(mode_button("Light", MediaThemeMode::Light, mode))
                .child(mode_button("Off", MediaThemeMode::Off, mode)),
        )
        .child(
            view()
                .rounded(px(12.))
                .border(px(1.))
                .border_color(theme::border)
                .p(px(16.))
                .bg(move || match mode.get() {
                    MediaThemeMode::Dark => AdaptiveColor::rgb(0x18181b, 0x18181b),
                    MediaThemeMode::Light => AdaptiveColor::rgb(0xf4f4f5, 0xf4f4f5),
                    _ => theme::surface(),
                })
                .child(
                    media_theme().mode(move || mode.get()).child(
                        view()
                            .gap(px(12.))
                            .child(text(move || match mode.get() {
                                MediaThemeMode::Dark => "Overlay controls (dark mode)",
                                MediaThemeMode::Light => "Overlay controls (light mode)",
                                MediaThemeMode::Off => "Overlay controls (off mode)",
                                MediaThemeMode::Auto => "Overlay controls (auto mode)",
                            }))
                            .child(
                                view()
                                    .flex_row()
                                    .gap(px(8.))
                                    .child(
                                        button(move || format!("Action ({})", clicks.get()))
                                            .variant(ButtonVariant::Primary)
                                            .on_click(move || clicks.update(|n| *n += 1)),
                                    )
                                    .child(button("Details").variant(ButtonVariant::Secondary)),
                            ),
                    ),
                ),
        )
}

fn mode_button(
    label: &'static str,
    target: MediaThemeMode,
    mode: Signal<MediaThemeMode>,
) -> impl IntoElement {
    button(label)
        .variant(move || {
            if mode.get() == target {
                ButtonVariant::Primary
            } else {
                ButtonVariant::Secondary
            }
        })
        .on_click(move || mode.set(target))
}
