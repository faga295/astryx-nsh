#![cfg(not(target_arch = "wasm32"))]
//! Behavioral regression tests for Foundation #156:
//! - Neutral theme radius tokens (`radius_inner`, `radius_element`, `radius_container`, `radius_page`, ...)
//! - Neutral motion durations, easing curves, `reduce_motion()` gating, chevron rotation, and layer enter helpers
//! - Parity baseline manifest validity against the docs catalog

use astryx_nsh::theme::{self, LayerMotionPlacement, MotionSpec};
use nsh_core::{
    element::Tokens,
    platform::{Idiom, Os},
    prelude::*,
};
use nsh_engine::EngineConfig;
use nsh_testing::{Headless, windowed_root};
use std::{collections::BTreeSet, fs, path::Path};

#[test]
fn neutral_radius_and_motion_constants_match_upstream_neutral_theme() {
    assert_eq!(theme::RADIUS_NONE, 0.0);
    assert_eq!(theme::RADIUS_INNER, 6.0);
    assert_eq!(theme::RADIUS_ELEMENT, 10.0);
    assert_eq!(theme::RADIUS_CONTAINER, 12.0);
    assert_eq!(theme::RADIUS_PAGE, 28.0);
    assert_eq!(theme::RADIUS_CHAT, 28.0);
    assert_eq!(theme::RADIUS_FULL, 9999.0);

    assert_eq!(theme::DURATION_FAST_MIN, 95.0);
    assert_eq!(theme::DURATION_FAST, 125.0);
    assert_eq!(theme::DURATION_FAST_MAX, 165.0);
    assert_eq!(theme::DURATION_MEDIUM_MIN, 225.0);
    assert_eq!(theme::DURATION_MEDIUM, 300.0);
    assert_eq!(theme::DURATION_MEDIUM_MAX, 400.0);
    assert_eq!(theme::DURATION_SLOW_MIN, 525.0);
    assert_eq!(theme::DURATION_SLOW, 700.0);
    assert_eq!(theme::DURATION_SLOW_MAX, 935.0);
    assert_eq!(theme::DURATION_EXIT, 125.0);
    assert_eq!(theme::DURATION_REDUCED_FADE, 200.0);

    assert_eq!(theme::EASE_STANDARD, [0.24, 1.0, 0.4, 1.0]);
    assert_eq!(theme::EASE_ENTRANCE, theme::EASE_STANDARD);
    assert_eq!(theme::EASE_MOVE, theme::EASE_STANDARD);
    assert_eq!(theme::EASE_EXIT, [0.3, 0.0, 0.6, 0.6]);
    assert_eq!(theme::EASE_REDUCED_FADE, [0.42, 0.0, 0.58, 1.0]);

    assert_eq!(MotionSpec::FAST.duration_ms, 125.0);
    assert_eq!(MotionSpec::FAST_MAX.duration_ms, 165.0);
    assert_eq!(MotionSpec::MEDIUM.duration_ms, 300.0);
    assert_eq!(MotionSpec::EXIT.duration_ms, 125.0);
    assert_eq!(MotionSpec::EXIT.curve, theme::EASE_EXIT);
}

#[test]
fn layer_enter_offset_mirrors_horizontal_travel_in_rtl() {
    assert_eq!(
        theme::layer_enter_offset(LayerMotionPlacement::Below, false),
        (0.0, -8.0)
    );
    assert_eq!(
        theme::layer_enter_offset(LayerMotionPlacement::Below, true),
        (0.0, -8.0)
    );
    assert_eq!(
        theme::layer_enter_offset(LayerMotionPlacement::Above, false),
        (0.0, 8.0)
    );
    assert_eq!(
        theme::layer_enter_offset(LayerMotionPlacement::End, false),
        (-8.0, 0.0)
    );
    assert_eq!(
        theme::layer_enter_offset(LayerMotionPlacement::End, true),
        (8.0, 0.0)
    );
    assert_eq!(
        theme::layer_enter_offset(LayerMotionPlacement::Start, false),
        (8.0, 0.0)
    );
    assert_eq!(
        theme::layer_enter_offset(LayerMotionPlacement::Start, true),
        (-8.0, 0.0)
    );
}

#[test]
fn theme_radius_helpers_read_defaults_and_root_token_overrides() -> Result<(), String> {
    #[component]
    fn RadiusScene() -> impl IntoElement {
        let summary = move || {
            format!(
                "none={} inner={} elem={} cont={} page={} chat={} full={}",
                theme::radius_none().0,
                theme::radius_inner().0,
                theme::radius_element().0,
                theme::radius_container().0,
                theme::radius_page().0,
                theme::radius_chat().0,
                theme::radius_full().0,
            )
        };
        view().child(text(summary))
    }

    let mut default_cfg = EngineConfig::new(windowed_root::<RadiusScene>());
    default_cfg.environment.os = Os::Linux;
    default_cfg.environment.idiom = Idiom::Desktop;
    let mut app = Headless::start(default_cfg).map_err(|e| e.to_string())?;
    app.wait_for("none=0 inner=6 elem=10 cont=12 page=28 chat=28 full=9999")?;

    let mut overrides = Tokens::default();
    overrides.set_number("astryx-radius-inner", 4.0);
    overrides.set_number("astryx-radius-element", 8.0);
    overrides.set_number("astryx-radius-page", 24.0);
    let mut override_cfg = EngineConfig::new(windowed_root::<RadiusScene>().tokens(overrides));
    override_cfg.environment.os = Os::Linux;
    override_cfg.environment.idiom = Idiom::Desktop;
    let mut overridden = Headless::start(override_cfg).map_err(|e| e.to_string())?;
    overridden.wait_for("none=0 inner=4 elem=8 cont=12 page=24 chat=28 full=9999")?;
    Ok(())
}

#[test]
fn motion_helpers_respect_reduce_motion_environment() -> Result<(), String> {
    #[component]
    fn MotionScene() -> impl IntoElement {
        let expanded = signal(false);
        let open = signal(true);
        view()
            .child(
                view()
                    .test_id("chevron")
                    .w(px(16.0))
                    .h(px(16.0))
                    .style_with(move |s| theme::chevron_rotation(s, expanded.get())),
            )
            .child(
                view()
                    .test_id("layer")
                    .w(px(120.0))
                    .h(px(60.0))
                    .style_with(move |s| {
                        theme::layer_enter_style(s, open.get(), LayerMotionPlacement::Below, false)
                    }),
            )
            .child(
                view()
                    .test_id("fade")
                    .w(px(80.0))
                    .h(px(24.0))
                    .style_with(move |s| theme::fade_enter_style(s, open.get())),
            )
            .child(
                view()
                    .test_id("colors")
                    .w(px(80.0))
                    .h(px(24.0))
                    .style_with(|s| theme::transition_colors(s, MotionSpec::MEDIUM)),
            )
            .child(text(move || {
                format!(
                    "fast={} medium={} reduced={}",
                    theme::motion_duration(theme::DURATION_FAST),
                    theme::motion_duration(theme::DURATION_MEDIUM),
                    nsh_core::element::reduce_motion(),
                )
            }))
    }

    let mut normal_cfg = EngineConfig::new(windowed_root::<MotionScene>());
    normal_cfg.environment.os = Os::Linux;
    normal_cfg.environment.idiom = Idiom::Desktop;
    normal_cfg.environment.reduce_motion = false;
    let mut normal = Headless::start(normal_cfg).map_err(|e| e.to_string())?;
    normal.wait_for("fast=125 medium=300 reduced=false")?;

    let mut reduced_cfg = EngineConfig::new(windowed_root::<MotionScene>());
    reduced_cfg.environment.os = Os::Linux;
    reduced_cfg.environment.idiom = Idiom::Desktop;
    reduced_cfg.environment.reduce_motion = true;
    let mut reduced = Headless::start(reduced_cfg).map_err(|e| e.to_string())?;
    reduced.wait_for("fast=0 medium=0 reduced=true")?;
    Ok(())
}

#[test]
fn parity_baseline_entries_reference_valid_catalog_slugs() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    let baseline: serde_json::Value = serde_json::from_str(
        &fs::read_to_string(root.join("scripts/parity-baseline.json"))
            .expect("read scripts/parity-baseline.json"),
    )
    .expect("valid JSON in scripts/parity-baseline.json");

    let catalog_slugs: BTreeSet<String> = fs::read_dir(root.join("docs/site/src/catalog"))
        .expect("read catalog dir")
        .filter_map(|entry| {
            let path = entry.ok()?.path();
            if path.extension().and_then(|e| e.to_str()) != Some("json") {
                return None;
            }
            let doc: serde_json::Value =
                serde_json::from_str(&fs::read_to_string(path).ok()?).ok()?;
            Some(doc["slug"].as_str()?.trim_matches('/').to_owned())
        })
        .collect();
    assert!(
        !catalog_slugs.is_empty(),
        "docs/site/src/catalog should contain component entries"
    );

    for key in ["darkBlackText", "noPointer", "focusableOptions"] {
        let entries = baseline[key]
            .as_array()
            .unwrap_or_else(|| panic!("missing array `{key}` in parity-baseline.json"));
        for slug_val in entries {
            let slug = slug_val.as_str().expect("string slug");
            assert!(
                catalog_slugs.contains(slug),
                "baseline `{key}` references unknown catalog slug `{slug}`"
            );
        }
    }

    assert!(
        baseline["upstreamNonHookCatalogGaps"].is_array(),
        "parity-baseline.json must track upstreamNonHookCatalogGaps"
    );
}
