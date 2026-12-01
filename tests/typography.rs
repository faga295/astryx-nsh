#![cfg(not(target_arch = "wasm32"))]

use astryx_nsh::{CodeColor, CodeSize, HeadingLevel, HeadingType, code, heading, visually_hidden};
use nsh_core::{
    platform::{Idiom, Os},
    prelude::*,
};
use nsh_engine::EngineConfig;
use nsh_testing::{Headless, windowed_root};

#[component]
fn TypographyScene() -> impl IntoElement {
    let display = signal(false);
    let children = signal("draft".to_owned());
    view()
        .child(
            heading(2, "Build report")
                .heading_type(move || display.get().then_some(HeadingType::Display1))
                .accessibility_level(Some(HeadingLevel::from(4))),
        )
        .child(
            view().text_size(px(22.)).child(
                code(move || children.get())
                    .size(Some(CodeSize::Inherit))
                    .color(CodeColor::Inherit),
            ),
        )
        .child(visually_hidden("Passed with warnings").test_id("context"))
        .child(astryx_nsh::button("Refresh").on_click(move || {
            display.set(true);
            children.set("ready".to_owned());
        }))
}

#[test]
fn heading_scale_and_inline_code_react_without_changing_the_outline() -> Result<(), String> {
    let mut config = EngineConfig::new(windowed_root::<TypographyScene>());
    config.environment.os = Os::MacOs;
    config.environment.idiom = Idiom::Desktop;
    let mut app = Headless::start(config).map_err(|e| e.to_string())?;
    app.wait_for("draft")?;
    let heading = "role:header[Build report]";
    assert_eq!(app.screen().accessibility_level(heading)?, Some(4));
    assert_eq!(
        app.screen().span_style("text:Build report")?.font_size,
        px(20.)
    );
    assert_eq!(app.screen().span_style("text:draft")?.font_size, px(22.));
    app.press_key("tab")?;
    app.press_key("return")?;
    app.wait_for("ready")?;
    assert_eq!(
        app.screen().span_style("text:Build report")?.font_size,
        px(42.)
    );
    assert_eq!(app.screen().accessibility_level(heading)?, Some(4));
    Ok(())
}

#[test]
fn visually_hidden_content_remains_named_and_out_of_flow() -> Result<(), String> {
    let mut config = EngineConfig::new(windowed_root::<TypographyScene>());
    config.environment.os = Os::MacOs;
    config.environment.idiom = Idiom::Desktop;
    let mut app = Headless::start(config).map_err(|e| e.to_string())?;
    app.wait_for("id:context")?;
    let screen = app.screen();
    let clip = screen
        .layout("id:context")?
        .ok_or("missing clipping box")?
        .bounds;
    assert_eq!(clip.size.width, px(1.));
    assert_eq!(clip.size.height, px(1.));
    assert_eq!(
        screen
            .accessibility(Some("role:text[Passed with warnings]"))?
            .ok_or("missing accessible content")?
            .name,
        "Passed with warnings"
    );
    Ok(())
}

#[component]
fn ClampedHeadingScene() -> impl IntoElement {
    let rich = nsh_core::element::text("Release ")
        .child(nsh_core::element::text("candidates awaiting approval").italic());
    view().pt(px(48.)).child(
        view()
            .w(px(110.))
            .child(
                heading(5, "Builds awaiting device verification")
                    .max_lines(1_u32)
                    .test_id("clamped-heading"),
            )
            .child(
                heading(3, astryx_nsh::NodeContent::element(rich))
                    .max_lines(1_u32)
                    .test_id("rich-heading"),
            ),
    )
}

#[test]
fn truncated_heading_retains_its_name_and_shows_the_full_text_on_hover() -> Result<(), String> {
    let mut config = EngineConfig::new(windowed_root::<ClampedHeadingScene>());
    config.environment.os = Os::MacOs;
    config.environment.idiom = Idiom::Desktop;
    let mut app = Headless::start(config).map_err(|e| e.to_string())?;
    for (label, id, level) in [
        ("Builds awaiting device verification", "clamped-heading", 5),
        ("Release candidates awaiting approval", "rich-heading", 3),
    ] {
        let role = format!("role:header[{label}]");
        app.wait_for(&role)?;
        let copies = |app: &Headless| {
            app.screen()
                .texts()
                .into_iter()
                .filter(|s| *s == label)
                .count()
        };
        let bounds = app
            .screen()
            .layout(&format!("id:{id}"))?
            .ok_or("heading not laid out")?
            .bounds;
        assert_eq!(bounds.size.width, px(110.));
        let before = copies(&app);
        assert_eq!(app.screen().accessibility_level(&role)?, Some(level));
        app.hover(&role)?;
        app.wait(std::time::Duration::from_millis(600))?;
        assert_eq!(copies(&app), before + 1, "{label}");
    }
    Ok(())
}
