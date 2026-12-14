#![cfg(not(target_arch = "wasm32"))]

use std::time::Duration;

use astryx_nsh::{TextTruncateTooltip, TextWrap, text};
use nsh_core::{
    platform::{Idiom, Os},
    prelude::*,
};
use nsh_engine::EngineConfig;
use nsh_testing::{Headless, windowed_root};

mod example {
    use astryx_nsh::{
        TextAs, TextDisplay, TextTruncateTooltip, TextType, TextWeight, button, text,
    };
    use nsh_core::prelude::*;

    pub fn scene() -> impl IntoElement {
        let expanded = signal(false);
        let bold_total = signal(false);
        view()
            .gap(px(12.0))
            .child(
                text("Workspace activity")
                    .text_as(TextAs::H2)
                    .text_type(TextType::Display3),
            )
            .child(text("Session summary").text_type(TextType::Supporting))
            .child(
                button(move || {
                    if expanded.get() {
                        "Show fewer lines"
                    } else {
                        "Show all lines"
                    }
                })
                .on_click(move || expanded.update(|value| *value = !*value)),
            )
            .child(
                view().w(px(240.0)).max_w(relative(1.0)).child(
                    text("The agent reviewed the workspace, updated three files, and ran the checks. 它已完成检查。")
                        .test_id("summary")
                        .max_lines(move || if expanded.get() { 0_u32 } else { 1 }),
                ),
            )
            .child(
                button("Toggle bold total")
                    .on_click(move || bold_total.update(|value| *value = !*value)),
            )
            .child(
                text("12 / 24")
                    .text_type(TextType::Code)
                    .weight(move || {
                        Some(if bold_total.get() {
                            TextWeight::Bold
                        } else {
                            TextWeight::Normal
                        })
                    })
                    .has_tabular_numbers(true),
            )
            .child(
                view()
                    .w(px(240.0))
                    .items_start()
                    .child(text("Inline").test_id("inline"))
                    .child(text("Block").display(TextDisplay::Block).test_id("block"))
                    .child(
                        text("Nested ")
                            .text_type(TextType::Supporting)
                            .test_id("rich")
                            .child(
                                text("emphasis")
                                    .text_type(TextType::Inherit)
                                    .weight(Some(TextWeight::Bold))
                                    .test_id("rich-emphasis"),
                            ),
                    )
                    .child(
                        text("First line\nSecond line\nThird line")
                            .max_lines(2_u32)
                            .has_capsize(true)
                            .has_truncate_tooltip(TextTruncateTooltip::Disabled)
                            .test_id("capsize"),
                    )
                    .child(
                        text("First line\nSecond line\nThird line")
                            .max_lines(2_u32)
                            .has_truncate_tooltip(TextTruncateTooltip::Disabled)
                            .test_id("two-lines"),
                    ),
            )
    }
}

#[component]
fn TextScene() -> impl IntoElement {
    example::scene()
}

#[test]
fn text_composes_spans_and_capsize_overrides_a_multiline_clamp() -> Result<(), String> {
    let mut config = EngineConfig::new(windowed_root::<TextScene>());
    config.environment.os = Os::MacOs;
    config.environment.idiom = Idiom::Desktop;
    let mut app = Headless::start(config).map_err(|error| format!("start Text: {error}"))?;
    app.wait_for("id:capsize")?;
    let bounds = |selector| {
        app.screen()
            .layout(selector)?
            .map(|layout| layout.bounds)
            .ok_or_else(|| format!("missing layout for {selector}"))
    };
    assert!(bounds("id:inline")?.size.width < bounds("id:block")?.size.width);
    assert!(bounds("id:capsize")?.size.height > bounds("id:two-lines")?.size.height);
    let heading = app
        .screen()
        .accessibility(Some("role:header[Workspace activity]"))?;
    assert_eq!(heading.and_then(|node| node.level), Some(2));
    assert!(app.screen().shows("Nested emphasis"));
    Ok(())
}

#[test]
fn plain_truncation_reveals_full_content_on_hover() -> Result<(), String> {
    let mut config = EngineConfig::new(windowed_root::<TextScene>());
    config.environment.os = Os::MacOs;
    config.environment.idiom = Idiom::Desktop;
    let mut app = Headless::start(config).map_err(|error| format!("start Text: {error}"))?;
    let summary =
        "The agent reviewed the workspace, updated three files, and ran the checks. 它已完成检查。";
    let count = |app: &Headless| {
        app.screen()
            .texts()
            .into_iter()
            .filter(|text| *text == summary)
            .count()
    };
    app.wait_for("id:summary")?;
    let before = count(&app);
    app.hover("id:summary")?;
    app.wait(Duration::from_millis(600))?;
    assert_eq!(count(&app), before + 1);
    app.hover("Show all lines")?;
    assert_eq!(count(&app), before);
    Ok(())
}

#[component]
fn WrapScene() -> impl IntoElement {
    let message = "The last words must wrap across several lines here.";
    view()
        .w(px(100.0))
        .child(
            text(message)
                .text_wrap(Some(TextWrap::Wrap))
                .test_id("wrap"),
        )
        .child(
            text(message)
                .text_wrap(Some(TextWrap::Nowrap))
                .test_id("nowrap"),
        )
        .child(
            text(message)
                .max_lines(1_u32)
                .has_capsize(true)
                .has_truncate_tooltip(TextTruncateTooltip::Disabled)
                .test_id("one-line-capsize"),
        )
}

#[test]
fn text_wrap_and_one_line_capsize_keep_their_own_rules() -> Result<(), String> {
    let mut app = Headless::start(EngineConfig::new(windowed_root::<WrapScene>()))
        .map_err(|error| format!("start Text: {error}"))?;
    app.wait_for("id:one-line-capsize")?;
    let height = |selector| {
        app.screen()
            .layout(selector)?
            .map(|layout| layout.bounds.size.height)
            .ok_or_else(|| format!("missing layout for {selector}"))
    };
    assert!(height("id:wrap")? > height("id:nowrap")?);
    assert!(height("id:one-line-capsize")? <= height("id:nowrap")?);
    Ok(())
}
