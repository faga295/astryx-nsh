//! Astryx Neutral colors. Root theme entries take precedence over the defaults.
use nsh_core::prelude::*;

fn named(name: &str, light: u32, dark: u32) -> AdaptiveColor {
    adaptive(name, AdaptiveColor::rgb(light, dark))
}

pub(crate) fn adaptive(name: &str, fallback: AdaptiveColor) -> AdaptiveColor {
    nsh_core::element::tokens().color(name).unwrap_or(fallback)
}

fn media_side() -> Option<crate::components::media_theme::ResolvedMediaSide> {
    crate::components::media_theme::current_media_side()
}

pub fn accent() -> AdaptiveColor {
    use crate::components::media_theme::ResolvedMediaSide;
    match media_side() {
        Some(ResolvedMediaSide::Dark) => AdaptiveColor::rgb(0xffffff, 0xffffff),
        Some(ResolvedMediaSide::Light) => AdaptiveColor::rgb(0x111111, 0x111111),
        None => named("astryx-accent", 0x1b1b1b, 0xf1f1f1),
    }
}
pub fn on_accent() -> AdaptiveColor {
    use crate::components::media_theme::ResolvedMediaSide;
    match media_side() {
        Some(ResolvedMediaSide::Dark) => AdaptiveColor::rgb(0x111111, 0x111111),
        Some(ResolvedMediaSide::Light) => AdaptiveColor::rgb(0xffffff, 0xffffff),
        None => named("astryx-on-accent", 0xffffff, 0x111111),
    }
}
#[derive(Clone, Copy)]
pub(crate) struct ForegroundOverride(pub Option<Memo<AdaptiveColor>>);

thread_local! {
    static NODE_FOREGROUND_SLOTS: std::cell::RefCell<
        std::collections::HashMap<nsh_core::NodeId, Signal<Option<Memo<AdaptiveColor>>>>,
    > = std::cell::RefCell::new(std::collections::HashMap::new());
    static PENDING_NODE_FOREGROUNDS: std::cell::RefCell<
        std::collections::HashMap<nsh_core::NodeId, Memo<AdaptiveColor>>,
    > = std::cell::RefCell::new(std::collections::HashMap::new());
}

pub(crate) fn use_node_foreground_override(
    host: nsh_core::NodeId,
) -> impl Fn() -> Option<AdaptiveColor> + Copy + 'static {
    let initial = PENDING_NODE_FOREGROUNDS.with(|map| map.borrow().get(&host).copied());
    let slot = signal(initial);
    NODE_FOREGROUND_SLOTS.with(|map| {
        map.borrow_mut().insert(host, slot);
    });
    cleanup(move || {
        NODE_FOREGROUND_SLOTS.with(|map| {
            map.borrow_mut().remove(&host);
        });
    });
    move || slot.get().and_then(|memo| memo.try_get())
}

pub(crate) fn bind_node_foreground_override(
    content: &crate::NodeContent,
    fg: Memo<AdaptiveColor>,
) {
    fn collect(content: &crate::NodeContent, out: &mut Vec<nsh_core::NodeId>) {
        match content {
            crate::NodeContent::List(items) => {
                for item in items {
                    collect(item, out);
                }
            }
            other => {
                if let Some(id) = other.node_id() {
                    out.push(id);
                }
            }
        }
    }
    let mut ids = Vec::new();
    collect(content, &mut ids);
    if ids.is_empty() {
        return;
    }
    for &id in &ids {
        PENDING_NODE_FOREGROUNDS.with(|map| {
            map.borrow_mut().insert(id, fg);
        });
        NODE_FOREGROUND_SLOTS.with(|map| {
            if let Some(&slot) = map.borrow().get(&id) {
                let _ = slot.try_set(Some(fg));
            }
        });
    }
    cleanup(move || {
        for id in ids {
            PENDING_NODE_FOREGROUNDS.with(|map| {
                map.borrow_mut().remove(&id);
            });
            NODE_FOREGROUND_SLOTS.with(|map| {
                if let Some(&slot) = map.borrow().get(&id) {
                    let _ = slot.try_set(None);
                }
            });
        }
    });
}

pub fn foreground() -> AdaptiveColor {
    if let Some(ForegroundOverride(Some(override_color))) = use_context::<ForegroundOverride>()
        && let Some(color) = override_color.try_get()
    {
        return color;
    }
    use crate::components::media_theme::ResolvedMediaSide;
    match media_side() {
        Some(ResolvedMediaSide::Dark) => AdaptiveColor::rgb(0xffffff, 0xffffff),
        Some(ResolvedMediaSide::Light) => AdaptiveColor::rgb(0x111111, 0x111111),
        None => named("astryx-text", 0x000000, 0xffffff),
    }
}
pub(crate) fn secondary_foreground() -> AdaptiveColor {
    use crate::components::media_theme::ResolvedMediaSide;
    let base = named("astryx-text-secondary", 0x474747, 0x9e9e9e);
    match media_side() {
        Some(ResolvedMediaSide::Dark) => AdaptiveColor::new(base.dark, base.dark),
        Some(ResolvedMediaSide::Light) => AdaptiveColor::new(base.light, base.light),
        None => base,
    }
}
pub(crate) fn text_accent() -> AdaptiveColor {
    adaptive("astryx-text-accent", accent())
}
pub(crate) fn text_disabled() -> AdaptiveColor {
    named("astryx-text-disabled", 0x919191, 0x525252)
}
pub fn neutral() -> AdaptiveColor {
    use crate::components::media_theme::ResolvedMediaSide;
    let base = nsh_core::element::tokens()
        .color("astryx-neutral")
        .unwrap_or(AdaptiveColor::new(
            rgb(0).opacity(15. / 255.),
            rgb(0xffffff).opacity(26. / 255.),
        ));
    match media_side() {
        Some(ResolvedMediaSide::Dark) => AdaptiveColor::new(base.dark, base.dark),
        Some(ResolvedMediaSide::Light) => AdaptiveColor::new(base.light, base.light),
        None => base,
    }
}
pub fn danger() -> AdaptiveColor {
    named("astryx-error", 0xc9303a, 0xff705d)
}
pub fn surface() -> AdaptiveColor {
    named("astryx-surface", 0xffffff, 0x262626)
}
pub fn focus() -> AdaptiveColor {
    nsh_core::element::tokens()
        .color("astryx-focus")
        .unwrap_or_else(accent)
}
pub fn border() -> AdaptiveColor {
    use crate::components::media_theme::ResolvedMediaSide;
    let base = named("astryx-border", 0xd4d4d4, 0x525252);
    match media_side() {
        Some(ResolvedMediaSide::Dark) => AdaptiveColor::new(base.dark, base.dark),
        Some(ResolvedMediaSide::Light) => AdaptiveColor::new(base.light, base.light),
        None => base,
    }
}

pub fn on_danger() -> AdaptiveColor {
    named("astryx-on-error", 0xffffff, 0x111111)
}

pub(crate) fn danger_muted() -> AdaptiveColor {
    nsh_core::element::tokens()
        .color("astryx-error-muted")
        .unwrap_or_else(|| AdaptiveColor::new(rgb(0xffc4be), nsh_core::color::rgba(0xff98903d)))
}

pub(crate) fn on_danger_muted() -> AdaptiveColor {
    named("astryx-on-error-muted", 0x76000c, 0xffaea7)
}

pub fn info() -> AdaptiveColor {
    named("astryx-info", 0x0074e2, 0x6d9cfe)
}

pub fn on_info() -> AdaptiveColor {
    adaptive("astryx-on-info", on_accent())
}

pub(crate) fn info_muted() -> AdaptiveColor {
    nsh_core::element::tokens()
        .color("astryx-info-muted")
        .unwrap_or_else(|| AdaptiveColor::new(rgb(0xb9d7ff), nsh_core::color::rgba(0x88bcff3d)))
}

pub(crate) fn on_info_muted() -> AdaptiveColor {
    named("astryx-on-info-muted", 0x003978, 0xa1caff)
}

pub fn success() -> AdaptiveColor {
    named("astryx-success", 0x198100, 0x64af4c)
}

pub fn on_success() -> AdaptiveColor {
    adaptive("astryx-on-success", on_accent())
}

pub(crate) fn success_muted() -> AdaptiveColor {
    nsh_core::element::tokens()
        .color("astryx-success-muted")
        .unwrap_or_else(|| AdaptiveColor::new(rgb(0xbce0bb), nsh_core::color::rgba(0x90ca903d)))
}

pub(crate) fn on_success_muted() -> AdaptiveColor {
    named("astryx-on-success-muted", 0x00490b, 0x90ca90)
}

pub fn warning() -> AdaptiveColor {
    named("astryx-warning", 0xffce2f, 0xffce2f)
}

pub fn on_warning() -> AdaptiveColor {
    named("astryx-on-warning", 0x111111, 0x111111)
}

pub(crate) fn warning_muted() -> AdaptiveColor {
    nsh_core::element::tokens()
        .color("astryx-warning-muted")
        .unwrap_or_else(|| AdaptiveColor::new(rgb(0xfae19e), nsh_core::color::rgba(0xe2b6233d)))
}

pub(crate) fn on_warning_muted() -> AdaptiveColor {
    named("astryx-on-warning-muted", 0x4b3900, 0xeec448)
}

pub(crate) fn input_status_colors(
    status: crate::InputStatusType,
) -> (AdaptiveColor, AdaptiveColor) {
    match status {
        crate::InputStatusType::Error => (danger_muted(), on_danger_muted()),
        crate::InputStatusType::Warning => (warning_muted(), on_warning_muted()),
        crate::InputStatusType::Success => (success_muted(), on_success_muted()),
    }
}

pub(crate) fn button_hover(fill: AdaptiveColor) -> AdaptiveColor {
    button_overlay(fill, "astryx-overlay-hover", 13.0 / 255.0)
}

pub(crate) fn button_pressed(fill: AdaptiveColor) -> AdaptiveColor {
    button_overlay(fill, "astryx-overlay-pressed", 26.0 / 255.0)
}

pub(crate) fn button_overlay(fill: AdaptiveColor, key: &str, opacity: f32) -> AdaptiveColor {
    use nsh_core::color::Rgba;

    fn over(fill: Rgba, overlay: Rgba) -> Rgba {
        let visible_fill = fill.a * (1.0 - overlay.a);
        let alpha = overlay.a + visible_fill;
        if alpha == 0.0 {
            return fill;
        }
        Rgba {
            r: (overlay.r * overlay.a + fill.r * visible_fill) / alpha,
            g: (overlay.g * overlay.a + fill.g * visible_fill) / alpha,
            b: (overlay.b * overlay.a + fill.b * visible_fill) / alpha,
            a: alpha,
        }
    }

    let overlay = nsh_core::element::tokens()
        .color(key)
        .unwrap_or_else(|| AdaptiveColor::rgb(0, 0xffffff).opacity(opacity));
    AdaptiveColor::new(
        over(fill.light.into(), overlay.light.into()),
        over(fill.dark.into(), overlay.dark.into()),
    )
}
