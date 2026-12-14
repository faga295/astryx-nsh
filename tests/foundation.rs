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

#[test]
fn scripts_check_rejects_extra_args_and_handles_empty_parity_args_on_bash_3_2() {
    use std::process::Command;

    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    let check_script = root.join("scripts/check");

    // Extra args on --staged / --full must fail with exit code 2 rather than silently dropping them.
    for args in [&["--staged", "--parity"][..], &["--full", "--parity"][..]] {
        let output = Command::new("/bin/bash")
            .arg(&check_script)
            .args(args)
            .current_dir(root)
            .output()
            .expect("run scripts/check");
        assert_eq!(
            output.status.code(),
            Some(2),
            "expected exit 2 for {:?}, got {:?}: {}",
            args,
            output.status.code(),
            String::from_utf8_lossy(&output.stderr)
        );
    }

    // Exercise the exact Bash 3.2 arg parser + empty parity_args branch from scripts/check.
    let script_body = fs::read_to_string(&check_script).expect("read scripts/check");
    let lines: Vec<&str> = script_body.lines().collect();
    let esac_idx = lines
        .iter()
        .position(|line| line.trim() == "esac")
        .expect("case block in scripts/check");
    let parity_idx = lines
        .iter()
        .position(|line| line.trim() == r#"if [[ "$mode" == "parity" ]]; then"#)
        .expect("parity block in scripts/check");
    let mut snippet_lines: Vec<String> =
        lines[..=esac_idx].iter().map(|l| (*l).to_owned()).collect();
    for line in &lines[parity_idx..] {
        snippet_lines.push(line.replace("./scripts/parity-check", "echo WOULD_RUN_PARITY"));
    }
    let snippet = snippet_lines.join("\n");
    let output = Command::new("/bin/bash")
        .args(["-s", "--", "--parity"])
        .current_dir(root)
        .stdin(std::process::Stdio::piped())
        .stdout(std::process::Stdio::piped())
        .stderr(std::process::Stdio::piped())
        .spawn()
        .and_then(|mut child| {
            use std::io::Write;
            child
                .stdin
                .take()
                .expect("stdin")
                .write_all(snippet.as_bytes())?;
            child.wait_with_output()
        })
        .expect("run bash 3.2 parity snippet");
    assert!(
        output.status.success(),
        "Bash 3.2 empty parity_args branch failed: {}",
        String::from_utf8_lossy(&output.stderr)
    );
    assert!(
        String::from_utf8_lossy(&output.stdout).contains("WOULD_RUN_PARITY"),
        "expected parity-check invocation on stdout"
    );
}

#[test]
fn parity_check_handles_external_or_relative_dist_and_upstream_tsx_components() {
    use std::process::Command;

    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    let script = root.join("scripts/parity_check.py");
    let unique = format!(
        "astryx-parity-test-{}-{}",
        std::process::id(),
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .expect("clock")
            .as_nanos()
    );
    let tmp = std::env::temp_dir().join(unique);
    fs::create_dir_all(&tmp).expect("create temp dir");

    // 1) External empty --dist must fail cleanly with structured error, not ValueError traceback.
    let empty_dist = tmp.join("empty-dist");
    fs::create_dir_all(&empty_dist).expect("create empty dist");
    let out = Command::new("python3")
        .arg(&script)
        .args([
            "--dist",
            empty_dist.to_str().unwrap(),
            "--components",
            "button",
        ])
        .current_dir(root)
        .output()
        .expect("run parity_check.py with external empty dist");
    let stderr = String::from_utf8_lossy(&out.stderr);
    assert!(!out.status.success());
    assert!(
        !stderr.contains("Traceback") && !stderr.contains("ValueError"),
        "unexpected traceback on external --dist: {stderr}"
    );
    assert!(
        stderr.contains("missing built docs page"),
        "expected missing built docs page error, got: {stderr}"
    );

    // 2) Upstream discovery must include top-level PascalCase .tsx files in packages/richtext/src
    // and refuse to corrupt baseline when --upstream is invalid.
    let fake_upstream = tmp.join("upstream");
    fs::create_dir_all(fake_upstream.join("packages/core/src/NewCoreControl")).expect("core dir");
    fs::create_dir_all(fake_upstream.join("packages/richtext/src")).expect("richtext dir");
    fs::write(
        fake_upstream.join("packages/richtext/src/NewRichTextControl.tsx"),
        "export const NewRichTextControl = () => null;\n",
    )
    .expect("richtext tsx");
    fs::write(
        fake_upstream.join("packages/richtext/src/NewRichTextControl.test.tsx"),
        "export {};\n",
    )
    .expect("richtext test tsx");

    let py_check = Command::new("python3")
        .args([
            "-B",
            "-c",
            "import pathlib, sys; sys.path.insert(0, sys.argv[1]); import parity_check as pc; comps, errs = pc.discover_upstream_components(pathlib.Path(sys.argv[2])); assert not errs, errs; assert 'NewCoreControl' in comps, comps; assert 'NewRichTextControl' in comps, comps; assert 'NewRichTextControl.test' not in comps, comps",
            root.join("scripts").to_str().unwrap(),
            fake_upstream.to_str().unwrap(),
        ])
        .output()
        .expect("verify discover_upstream_components");
    assert!(
        py_check.status.success(),
        "discover_upstream_components failed: {}",
        String::from_utf8_lossy(&py_check.stderr)
    );

    let _ = fs::remove_dir_all(&tmp);
}

#[test]
fn parity_probe_distinguishes_focusable_disabled_and_single_axis_clip() {
    use std::process::Command;

    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    let script = r#"
import os, sys
sys.path.insert(0, sys.argv[1])
import parity_check as pc

try:
    from playwright.sync_api import sync_playwright
except ModuleNotFoundError:
    sys.exit(0)

HTML = """<!doctype html>
<html data-mode="dark">
<head><meta charset="utf-8"></head>
<body style="background: rgb(18, 18, 18); color: rgb(240, 240, 240); margin: 0; padding: 20px;">
  <div id="status" data-state="ready"></div>
  <div id="error" hidden></div>
  <div id="stage" style="position: relative; width: 600px; height: 300px;">
    <div id="dis-en" role="button" tabindex="0"
         aria-label="Deploy"
         aria-description="Disabled. Action is disabled by policy"
         style="cursor: default; width: 140px; height: 32px; color: inherit;">Deploy</div>
    <div id="dis-zh" role="button" tabindex="0"
         aria-label="导出"
         aria-description="已禁用. 管理员禁用了此操作"
         style="cursor: default; width: 140px; height: 32px; color: inherit;">导出</div>
    <div id="enabled-broken" role="button" tabindex="0"
         aria-label="Show archive"
         aria-description="Disabled accounts appear in archive"
         style="cursor: default; width: 140px; height: 32px; color: inherit;">Show archive</div>
    <div id="non-btn-group" role="group"
         style="cursor: default; width: 140px; height: 32px; color: inherit;">Container</div>
    <div id="x-clip-only" style="position: relative; width: 200px; height: 20px; overflow-x: clip; overflow-y: visible;">
      <span id="visible-black-text" style="position: absolute; top: 28px; left: 0; color: rgb(0, 0, 0);">Visible black text on dark bg</span>
    </div>
    <div id="sr-only" style="position: relative; width: 1px; height: 1px; overflow: hidden;">
      <span style="color: rgb(0, 0, 0);">Screen reader only</span>
    </div>
  </div>
</body>
</html>"""

with sync_playwright() as pw:
    browser = pw.chromium.launch(executable_path=os.environ.get("CHROMIUM") or None)
    page = browser.new_page(viewport={"width": 800, "height": 600})
    page.set_content(HTML)
    probe = page.evaluate(pc.PROBE_JS)
    browser.close()

assert [x["text"] for x in probe["noPointer"]] == ["Show archive"], probe["noPointer"]
assert [x["text"] for x in probe["darkBlackText"]] == ["Visible black text on dark bg"], probe["darkBlackText"]
assert probe["focusableOptions"] == [], probe["focusableOptions"]
"#;

    let output = Command::new("python3")
        .args(["-B", "-c", script, root.join("scripts").to_str().unwrap()])
        .current_dir(root)
        .output()
        .expect("run parity PROBE_JS Chromium regression check");
    assert!(
        output.status.success(),
        "parity PROBE_JS regression check failed:\nstdout: {}\nstderr: {}",
        String::from_utf8_lossy(&output.stdout),
        String::from_utf8_lossy(&output.stderr)
    );
}
