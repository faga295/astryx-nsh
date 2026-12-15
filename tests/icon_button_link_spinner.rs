#![cfg(not(target_arch = "wasm32"))]

use astryx_nsh::*;
use nsh_core::{
    platform::{Idiom, Os},
    prelude::*,
};
use nsh_engine::{Bundle, EngineConfig};
use nsh_testing::{Headless, windowed_root};

#[component]
fn Actions() -> impl IntoElement {
    let clicks = signal(0);
    let count = move |n: i32| clicks.update(|value| *value += n);
    view()
        .child(icon_button("Copy", NodeContent::new(|| icon("copy"))).on_click(move || count(1)))
        .child(spinner().label(NodeContent::from("Working")))
        .child(
            link(NodeContent::from("Archive"))
                .href("/archive")
                .is_disabled(true),
        )
        .child(
            link(NodeContent::from("Guide"))
                .href("https://example.org/")
                .on_click(move |event| {
                    event.prevent_default();
                    count(10);
                }),
        )
        .child(link(NodeContent::from("Details")).on_click(move |_| count(100)))
        .child(nsh_core::element::text(move || {
            format!("Clicks {}", clicks.get())
        }))
}

#[test]
fn rust_keyboard_roles_disabled_focus_and_cancelled_navigation() -> Result<(), String> {
    let mut config = EngineConfig::new(windowed_root::<Actions>());
    config.environment.os = Os::MacOs;
    config.environment.idiom = Idiom::Desktop;
    let mut app = Headless::start(config).map_err(|e| e.to_string())?;
    app.wait_for("role:button[Copy]")?;
    assert!(
        app.screen()
            .accessibility(Some("role:progressbar[Working]"))?
            .is_some()
    );
    assert!(
        app.screen()
            .accessibility(Some("role:link[Archive]"))?
            .unwrap()
            .description
            .unwrap_or_default()
            .contains("Disabled")
    );
    app.press_key("tab")?;
    app.press_key("space")?;
    app.wait_for("Clicks 1")?;
    // Disabled links stay in Tab order, announce Disabled, and block activation.
    app.press_key("tab")?;
    app.press_key("space")?;
    app.press_key("return")?;
    assert!(app.screen().texts().contains(&"Clicks 1"));
    assert!(app.screen().opened_urls().is_empty());
    app.press_key("tab")?;
    app.press_key("space")?;
    assert!(app.screen().texts().contains(&"Clicks 1"));
    app.press_key("return")?;
    app.wait_for("Clicks 11")?;
    assert!(app.screen().opened_urls().is_empty());
    app.press_key("tab")?;
    app.press_key("space")?;
    app.wait_for("Clicks 111")
}

#[test]
fn script_props_routing_names_and_loading() -> Result<(), String> {
    let source = r#"
import {mount, signal, Text, View} from 'nsh';
import {Icon, IconButton, Spinner, Link, LinkProvider} from 'astryx-nsh/native';
mount(() => {
  const n = signal(0);
  const route = {pathname: '/messages', state: {filter: 'unread'}};
  const router = p => Text({children: p.to === route ? 'Original route object' : 'route ' + p.to + ' ' + p.target + ' ' + p.rel});
  return View({children: [
    IconButton({label:'Retry', icon: Icon({icon:'copy'}), isLoading:true,
      get isInterruptible() { return n() === 0; }, onClick:()=>n.update(v=>v+1)}),
    Spinner({label:'Please wait', 'accessibilityLabel':'Synchronizing'}),
    LinkProvider({component:router, children: [
      Link({children:'Inbox', to:route}),
      Link({children:'custom', href:'/docs', isExternalLink:true, rel:'author noopener'}),
      Link({as:'a', children:'Default', href:'https://example.org', isExternalLink:true, newTabLabel:'(external)'}),
      Link({href:'javascript:bad', children:'Invalid'})
    ]}),
    Text({get children() {return 'Clicks ' + n();}})
  ]});
});
"#;
    let mut config = EngineConfig::new(Bundle::source(source.to_owned()));
    config.ui_sets = vec![astryx_nsh::registry()];
    config.environment.os = Os::Android;
    config.environment.idiom = Idiom::Phone;
    let mut app = Headless::start(config).map_err(|e| e.to_string())?;
    app.wait_for("role:button[Retry]")?;
    assert!(
        app.screen()
            .accessibility(Some("role:button[Retry]"))?
            .unwrap()
            .busy
    );
    app.press("Retry")?;
    app.wait_for("Clicks 1")?;
    app.press("Retry")?;
    assert!(app.screen().texts().contains(&"Clicks 1"));
    app.wait_for("role:progressbar[Synchronizing]")?;
    app.wait_for("Please wait")?;
    app.wait_for("Original route object")?;
    app.wait_for("route /docs _blank author noopener noreferrer")?;
    app.wait_for("role:link[Default (external)]")?;
    assert!(
        app.screen()
            .accessibility(Some("role:link[Invalid]"))?
            .is_none()
    );
    Ok(())
}

#[component]
fn SpinnerLabels(cx: Scope<NoEvent>) -> impl IntoElement {
    let next = signal(false);
    let label = move || if next.get() { "Complete" } else { "Working" };
    view()
        .child(
            spinner()
                .size(SpinnerSize::Xl)
                .label(move || NodeContent::from(label())),
        )
        .child(
            spinner()
                .size(SpinnerSize::Sm)
                .accessibility_label("Background"),
        )
        .child(button("Finish").on_click(move || next.set(true)))
        .child(
            view().child(
                NodeContent::List(use_linkify(
                    "消息 #12 https://example.org",
                    UseLinkifyOptions {
                        patterns: &[LinkifyPattern {
                            pattern: regex::Regex::new(r"#(\d+)").unwrap(),
                            href: Box::new(|m| format!("/issues/{}", &m[1])),
                            label: Some(Box::new(|m| format!("Issue {}", &m[1]))),
                            is_external: false,
                        }],
                        has_builtins: true,
                    },
                ))
                .render(cx.__host(), "links"),
            ),
        )
}

#[test]
fn spinner_tracks_its_size_and_announces_label_changes_once() -> Result<(), String> {
    let mut app = Headless::start(EngineConfig::new(windowed_root::<SpinnerLabels>()))
        .map_err(|e| e.to_string())?;
    app.wait_for("role:progressbar[Working]")?;
    let dimensions = |name: &str| app.screen().layout(name).unwrap().unwrap().bounds.size;
    let working_size = dimensions("role:progressbar[Working]");
    assert!(
        working_size.width >= px(36.) && working_size.height == px(64.),
        "labeled XL spinner progressbar wraps 36pt ring + 8pt gap + 20pt label, got {working_size:?}"
    );
    assert_eq!(
        dimensions("role:progressbar[Background]"),
        size(px(14.), px(14.))
    );
    app.wait_for("role:link[Issue 12]")?;
    app.wait_for("role:link[https://example.org (opens in new tab)]")?;
    let spoken = |app: &Headless| {
        app.screen()
            .commands()
            .iter()
            .filter_map(|(_, c)| {
                if let nsh_core::Command::Announce(message) = c {
                    Some(message.to_owned())
                } else {
                    None
                }
            })
            .collect::<Vec<_>>()
    };
    assert!(spoken(&app).is_empty());
    app.press("role:button[Finish]")?;
    app.wait_for("role:progressbar[Complete]")?;
    assert_eq!(spoken(&app), ["Complete"]);
    Ok(())
}

mod icon_example {
    use astryx_nsh::{IconSize, NodeContent, icon, icon_button};
    use nsh_core::prelude::*;

    pub fn scene() -> impl IntoElement {
        let copies = signal(0);
        let glyph = |name| NodeContent::new(move || icon(name).size(IconSize::Sm));
        view()
            .flex_row()
            .items_center()
            .gap(px(12.))
            .child(
                icon_button("Copy", glyph("copy"))
                    .tooltip("Copy to clipboard")
                    .on_click(move || copies.update(|n| *n += 1)),
            )
            .child(icon_button("Unavailable", glyph("close")).is_disabled(true))
            .child(text(move || format!("Copies: {}", copies.get())))
    }
}

mod link_example {
    use astryx_nsh::{NodeContent, link};
    use nsh_core::prelude::*;

    pub fn scene() -> impl IntoElement {
        let status = signal("Ready");
        view()
            .gap(px(12.))
            .child(
                link(NodeContent::from("Guide"))
                    .href("/guide")
                    .has_underline(true)
                    .on_click(move |e| {
                        e.prevent_default();
                        status.set("Opened guide");
                    }),
            )
            .child(
                link(NodeContent::from("Show details"))
                    .on_click(move |_| status.set("Details shown")),
            )
            .child(
                link(NodeContent::from("Website"))
                    .href("https://example.com/")
                    .is_external_link(true),
            )
            .child(
                link(NodeContent::from("Archive"))
                    .href("/archive")
                    .is_disabled(true),
            )
            .child(text(move || status.get()))
    }
}

mod spinner_example {
    use astryx_nsh::{NodeContent, SpinnerShade, SpinnerSize, spinner};
    use nsh_core::prelude::*;

    pub fn scene() -> impl IntoElement {
        view()
            .flex_row()
            .items_center()
            .gap(px(12.))
            .child(spinner().size(SpinnerSize::Sm))
            .child(spinner().label(NodeContent::from("Syncing files")))
            .child(
                spinner()
                    .size(SpinnerSize::Lg)
                    .shade(SpinnerShade::Subtle)
                    .accessibility_label("Searching"),
            )
            .child(
                view().bg(rgb(0)).rounded(px(8.)).p(px(8.)).child(
                    spinner()
                        .size(SpinnerSize::Xl)
                        .shade(SpinnerShade::OnMedia)
                        .accessibility_label("Uploading"),
                ),
            )
    }
}

#[component]
fn Samples() -> impl IntoElement {
    view()
        .child(icon_example::scene())
        .child(link_example::scene())
        .child(spinner_example::scene())
}

#[test]
fn rust_catalog_examples_activate_and_expose_progress() -> Result<(), String> {
    let mut app = Headless::start(EngineConfig::new(windowed_root::<Samples>()))
        .map_err(|e| e.to_string())?;
    app.wait_for("role:button[Copy]")?;
    app.press("role:button[Copy]")?;
    app.wait_for("Copies: 1")?;
    app.press("role:link[Guide]")?;
    app.wait_for("Opened guide")?;
    app.press("role:button[Show details]")?;
    app.wait_for("Details shown")?;
    for label in ["Loading", "Syncing files", "Searching", "Uploading"] {
        app.wait_for(&format!("role:progressbar[{label}]"))?;
    }
    Ok(())
}
