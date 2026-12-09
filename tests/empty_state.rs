#![cfg(not(target_arch = "wasm32"))]

use nsh_core::{
    platform::{Idiom, Os},
    prelude::*,
};
use nsh_engine::EngineConfig;
use nsh_testing::{Headless, windowed_root};

mod example {
    use astryx_nsh::{ButtonVariant, NodeContent, button, empty_state};
    use nsh_core::prelude::*;

    pub fn scene() -> impl IntoElement {
        let filtered = signal(true);
        empty_state(move || {
            if filtered.get() {
                "No matching projects"
            } else {
                "还没有项目"
            }
        })
        .description(move || {
            let description = if filtered.get() {
                "Clear the filters to see all projects."
            } else {
                "创建项目后，它会显示在这里。"
            };
            Some(description.into())
        })
        .heading_level(2)
        .is_compact(move || !filtered.get())
        .icon(NodeContent::element(
            text("⌕")
                .text_2xl()
                .role(AccessibilityRole::Image)
                .label("Search illustration"),
        ))
        .actions(NodeContent::element(dynamic(move || {
            [
                button(move || {
                    if filtered.get() {
                        "Clear filters"
                    } else {
                        "清除筛选"
                    }
                })
                .variant(ButtonVariant::Primary)
                .on_click(move || filtered.set(false)),
                button(move || {
                    if filtered.get() {
                        "Restore filters"
                    } else {
                        "恢复筛选"
                    }
                })
                .on_click(move || filtered.set(true)),
            ]
        })))
    }
}

#[component]
fn EmptyStateScene() -> impl IntoElement {
    example::scene()
}

#[test]
fn empty_state_keeps_action_order_when_switching_to_compact() -> Result<(), String> {
    let mut config = EngineConfig::new(windowed_root::<EmptyStateScene>());
    config.environment.os = Os::MacOs;
    config.environment.idiom = Idiom::Desktop;
    let mut app = Headless::start(config).map_err(|error| format!("start EmptyState: {error}"))?;
    app.wait_for("No matching projects")?;
    app.press_key("tab")?;
    app.press_key("space")?;
    app.wait_for("还没有项目")?;
    app.press_key("tab")?;
    app.press_key("return")?;
    app.wait_for("No matching projects")
}
