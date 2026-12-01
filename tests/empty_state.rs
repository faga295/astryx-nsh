#![cfg(not(target_arch = "wasm32"))]

use nsh_core::{
    platform::{Idiom, Os},
    prelude::*,
};
use nsh_engine::EngineConfig;
use nsh_testing::{Headless, windowed_root};

#[path = "../docs/examples/empty-state/rust/example.rs"]
mod example;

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
