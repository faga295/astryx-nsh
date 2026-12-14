#![cfg(not(target_arch = "wasm32"))]

use astryx_nsh::{
    CitationSource, CitationVariant, MarkdownBlockquoteProps, MarkdownComponents,
    MarkdownHeadingProps, MarkdownLinkProps, MarkdownParagraphProps, MarkdownRenderer,
    MarkdownSource, MarkdownSources, NEW_TAB_LINK_ATTRIBUTES, citation, default_link_matchers,
    editor_state_json_to_html, editor_state_json_to_markdown_strict, markdown,
    markdown_to_editor_state_json, markdown_to_editor_state_json_with_options,
    new_tab_link_attributes,
};
use nsh_core::{
    Checked, Color, MountItem, NodeId, ViewStyle,
    platform::{ColorScheme, Idiom, Os},
    prelude::*,
};
use nsh_engine::{Bundle, EngineConfig};
use nsh_testing::{Headless, windowed_root};
use std::{
    collections::HashMap,
    sync::{Arc, Mutex},
};

fn js_app(source: &str, dark: bool) -> Result<(Headless, Arc<Mutex<HashMap<NodeId, ViewStyle>>>), String> {
    let mut config = EngineConfig::new(Bundle::source(source.to_owned()));
    config.ui_sets = vec![astryx_nsh::registry()];
    config.environment.os = Os::MacOs;
    config.environment.idiom = Idiom::Desktop;
    config.environment.color_scheme = if dark {
        ColorScheme::Dark
    } else {
        ColorScheme::Light
    };
    let mut app = Headless::start(config).map_err(|e| e.to_string())?;
    let styles: Arc<Mutex<HashMap<NodeId, ViewStyle>>> = Arc::new(Mutex::new(HashMap::new()));
    let captured = styles.clone();
    app.observe(move |_, batch| {
        let mut map = captured.lock().unwrap();
        for item in &batch.items {
            if let MountItem::ViewStyle { id, style } = item {
                map.insert(*id, (**style).clone());
            }
        }
    });
    Ok((app, styles))
}

#[test]
fn citation_number_pill_and_label_variant_match_upstream_tokens() -> Result<(), String> {
    #[component]
    fn CitationScene() -> impl IntoElement {
        view()
            .gap(px(8.))
            .child(
                citation()
                    .source(CitationSource {
                        title: Some("TypeScript Handbook".into()),
                        url: Some("https://typescriptlang.org".into()),
                        ..Default::default()
                    })
                    .number(1)
                    .variant(CitationVariant::Number)
                    .test_id("cit-num"),
            )
            .child(
                citation()
                    .source(CitationSource {
                        title: Some("GitHub".into()),
                        url: Some("https://github.com".into()),
                        icon: Some(astryx_nsh::NodeContent::element(
                            astryx_nsh::icon("code").size(astryx_nsh::IconSize::Xsm),
                        )),
                        ..Default::default()
                    })
                    .number(2)
                    .variant(CitationVariant::Label)
                    .test_id("cit-label-icon"),
            )
            .child(
                citation()
                    .source(CitationSource {
                        title: Some("Internal note".into()),
                        ..Default::default()
                    })
                    .number(3)
                    .variant(CitationVariant::Label)
                    .test_id("cit-inert"),
            )
    }

    for dark in [false, true] {
        let mut config = EngineConfig::new(windowed_root::<CitationScene>());
        config.environment.color_scheme = if dark {
        ColorScheme::Dark
    } else {
        ColorScheme::Light
    };
        let mut app = Headless::start(config).map_err(|e| e.to_string())?;
        app.wait_for("role:link[Citation 1, TypeScript Handbook]")?;
        app.wait_for("role:link[Citation 2, GitHub]")?;
        app.wait_for("role:group[Citation 3, Internal note]")?;

        let num_a11y = app
            .screen()
            .accessibility(Some("role:link[Citation 1, TypeScript Handbook]"))?
            .expect("number citation a11y");
        assert!(
            num_a11y
                .label
                .as_deref()
                .unwrap_or_default()
                .contains("TypeScript Handbook")
        );

        let inert_a11y = app
            .screen()
            .accessibility(Some("role:group[Citation 3, Internal note]"))?
            .expect("inert citation a11y");
        assert_eq!(inert_a11y.role, Some(AccessibilityRole::Group));
    }
    Ok(())
}

#[test]
fn code_block_uses_syntax_comment_color_on_header_chevron_and_copy_icon() -> Result<(), String> {
    let source = r#"
import { mount, View, Text } from 'nsh';
import { CodeBlock, SyntaxTheme, Button } from 'astryx-nsh/native';

const oneDark = {
  name: 'one-dark-pro',
  tokens: {
    background: '#282c34',
    comment: '#5c6370',
    variable: '#abb2bf',
    keyword: '#c678dd',
  },
};

mount(() => View({
  children: [
    SyntaxTheme({
      theme: oneDark,
      children: CodeBlock({
        testID: 'themed-cb',
        code: 'const a = 1;\nconst b = 2;\nconst c = 3;',
        language: 'ts',
        title: 'sample.ts',
        isCollapsible: true,
        collapsibleThreshold: 2,
      }),
    }),
    CodeBlock({
      testID: 'headerless-cb',
      code: 'echo hello',
      hasLanguageLabel: false,
      hasCopyButton: true,
    }),
    Text({ children: 'CB_READY' }),
  ],
}));
"#;

    let (mut app, _) = js_app(source, false)?;
    app.wait_for("text:CB_READY")?;
    let header_btn = "role:button[sample.ts — ts]";
    app.wait_for(header_btn)?;
    assert_eq!(
        app.screen().accessibility(Some(header_btn))?.unwrap().expanded,
        Some(true)
    );
    app.press(header_btn)?;
    assert_eq!(
        app.screen().accessibility(Some(header_btn))?.unwrap().expanded,
        Some(false)
    );
    app.press(header_btn)?;
    assert_eq!(
        app.screen().accessibility(Some(header_btn))?.unwrap().expanded,
        Some(true)
    );
    // Verify title text span receives oneDarkPro comment color #5c6370
    let title_style = app.screen().span_style("text:sample.ts — ts")?;
    assert_eq!(title_style.color, Color::rgba(0x5c, 0x63, 0x70, 0xff));
    Ok(())
}

#[test]
fn markdown_delegates_code_block_citations_headings_lists_and_all_custom_renderers()
-> Result<(), String> {
    #[component]
    fn CustomRenderersScene() -> impl IntoElement {
        let mut sources_map = std::collections::BTreeMap::new();
        sources_map.insert(
            "doc".to_owned(),
            MarkdownSource {
                title: Some("Spec".into()),
                url: Some("https://example.com/spec".into()),
                ..Default::default()
            },
        );
        view()
            .w_full()
            .child(
                markdown(
                    "# Main Heading\n\n## Sub Heading\n\n- Alpha item\n- Beta item\n\nSee [doc] and `inline_fn()`.\n\n```rust\nlet answer = 42;\n```",
                )
                .sources(Some(MarkdownSources(sources_map)))
                .citation_style(astryx_nsh::MarkdownCitationStyle::Number),
            )
            .child(
                markdown("# Custom H\n\nCustom P with [Custom L](https://example.com/l)\n\n> Custom Q")
                    .components(MarkdownComponents {
                        heading: Some(MarkdownRenderer::new(|p: &MarkdownHeadingProps| {
                            view()
                                .flex_row()
                                .child(text("HEAD:"))
                                .child(p.children.render(nsh_core::NodeId::default(), "h"))
                                .into_element()
                        })),
                        paragraph: Some(MarkdownRenderer::new(|p: &MarkdownParagraphProps| {
                            view()
                                .flex_row()
                                .child(text("PARA:"))
                                .child(p.children.render(nsh_core::NodeId::default(), "p"))
                                .into_element()
                        })),
                        link: Some(MarkdownRenderer::new(|p: &MarkdownLinkProps| {
                            view()
                                .flex_row()
                                .child(text(format!("LINK:{}:", p.href)))
                                .child(p.children.render(nsh_core::NodeId::default(), "l"))
                                .into_element()
                        })),
                        blockquote: Some(MarkdownRenderer::new(|p: &MarkdownBlockquoteProps| {
                            view()
                                .flex_row()
                                .child(text("QUOTE:"))
                                .child(p.children.render(nsh_core::NodeId::default(), "q"))
                                .into_element()
                        })),
                        ..Default::default()
                    }),
            )
    }

    let mut app = Headless::start(EngineConfig::new(windowed_root::<CustomRenderersScene>()))
        .map_err(|e| e.to_string())?;
    // Headings use Astryx scale: H1 = 24px, H2 = 20px
    app.wait_for("role:header[Main Heading]")?;
    let h1 = app.screen().span_style("text:Main Heading")?;
    let h2 = app.screen().span_style("text:Sub Heading")?;
    assert_eq!(h1.font_size, px(24.));
    assert_eq!(h2.font_size, px(20.));

    // Citation delegates to Citation component with accessible name "Citation 1, Spec"
    app.wait_for("role:link[Citation 1, Spec]")?;

    // Fenced code block delegates to CodeBlock with icon-only Copy button and Copied state
    app.wait_for("role:button[Copy code]")?;
    app.press("role:button[Copy code]")?;
    app.wait_for("role:button[Copied]")?;

    // All 4 new custom renderers execute and project rich children
    app.wait_for("text:HEAD:")?;
    app.wait_for("text:Custom H")?;
    app.wait_for("text:PARA:")?;
    app.wait_for("text:LINK:https://example.com/l:")?;
    app.wait_for("text:Custom L")?;
    app.wait_for("text:QUOTE:")?;
    app.wait_for("text:Custom Q")?;
    Ok(())
}

#[test]
fn markdown_js_custom_renderers_for_link_heading_paragraph_and_blockquote() -> Result<(), String> {
    let source = r#"
import { mount, View, Text } from 'nsh';
import { Markdown } from 'astryx-nsh/native';

mount(() => View({
  children: [
    Markdown({
      children: '# Heading One\n\nParagraph text\n\n> Quoted block',
      components: {
        heading: props => Text({ children: `JS_H${props.level}:${props.children}` }),
        paragraph: props => Text({ children: `JS_P:${props.children}` }),
        blockquote: props => Text({ children: `JS_BQ:${props.children}` }),
      },
    }),
    Markdown({
      children: 'Visit [Astryx](https://astryx.dev)',
      components: {
        link: props => Text({ children: `JS_LINK:${props.href}:${props.children}` }),
      },
    }),
  ],
}));
"#;

    let (mut app, _) = js_app(source, false)?;
    app.wait_for("text:JS_H1:Heading One")?;
    app.wait_for("text:JS_P:Paragraph text")?;
    app.wait_for("text:JS_BQ:Quoted block")?;
    app.wait_for("text:JS_LINK:https://astryx.dev:Astryx")?;
    Ok(())
}

#[test]
fn rich_text_core_preserves_tables_task_lists_html_and_new_tab_attributes() {
    assert_eq!(NEW_TAB_LINK_ATTRIBUTES, ("_blank", "noopener noreferrer"));
    let attrs = new_tab_link_attributes();
    assert_eq!(attrs.target.as_deref(), Some("_blank"));
    assert_eq!(attrs.rel.as_deref(), Some("noopener noreferrer"));
    assert_eq!(default_link_matchers().len(), 2);

    let md = "# Spec\n\n- [x] Done\n- [ ] Todo\n\n| ColA | ColB |\n| --- | --- |\n| 1 | 2 |\n\n<u>Under</u> and [Site](https://astryx.dev)";
    let json_new_tab = markdown_to_editor_state_json(md);
    assert!(json_new_tab.contains("\"listType\":\"check\""));
    assert!(json_new_tab.contains("\"type\":\"table\""));
    assert!(json_new_tab.contains("\"target\":\"_blank\""));

    let roundtrip = editor_state_json_to_markdown_strict(&json_new_tab).expect("valid json");
    assert!(roundtrip.contains("- [x] Done"));
    assert!(roundtrip.contains("- [ ] Todo"));
    assert!(roundtrip.contains("| ColA | ColB |"));
    assert!(roundtrip.contains("| 1 | 2 |"));

    let html = editor_state_json_to_html(&json_new_tab).expect("html");
    assert!(html.contains("<h1>Spec</h1>"));
    assert!(html.contains("<table>"));
    assert!(html.contains("<th>ColA</th>"));
    assert!(html.contains("<u>Under</u>"));
    assert!(html.contains("type=\"checkbox\""));
    assert!(html.contains("target=\"_blank\""));

    let json_same_tab = markdown_to_editor_state_json_with_options("[Same](https://astryx.dev)", false);
    assert!(json_same_tab.contains("\"target\":null"));
    assert!(json_same_tab.contains("\"rel\":null"));
}

#[test]
fn rich_text_view_renders_tables_tasks_underline_without_region_landmark() -> Result<(), String> {
    let source = r#"
import { mount, View, Text } from 'nsh';
import { RichTextView, markdownToEditorStateJson } from 'astryx-nsh/native';

const doc = markdownToEditorStateJson(
  '## Checklist\n\n- [x] Ship parity\n- [ ] Celebrate\n\n| Key | Val |\n| --- | --- |\n| Wave | 3C |\n\n<u>Emphasized</u>'
);

mount(() => View({
  children: [
    RichTextView({
      value: doc,
      namespace: 'custom-view',
    }),
    Text({ children: 'RTV_READY' }),
  ],
}));
"#;

    let (mut app, _) = js_app(source, false)?;
    app.wait_for("text:RTV_READY")?;
    app.wait_for("role:header[Checklist]")?;
    app.wait_for("role:checkbox[Ship parity]")?;
    app.wait_for("role:checkbox[Celebrate]")?;
    app.wait_for("role:columnheader[Key]")?;
    app.wait_for("role:cell[3C]")?;
    app.wait_for("text:Emphasized")?;
    // Must NOT emit literal <u> tags or spurious "Rich text document" region landmark
    assert!(!app.screen().shows("<u>"));
    assert!(
        app.screen()
            .accessibility(Some("role:region[Rich text document]"))?
            .is_none()
    );
    Ok(())
}

#[test]
fn rich_text_editor_toolbar_roving_aria_pressed_html_handle_and_autolink_matchers()
-> Result<(), String> {
    let source = r#"
import { mount, View, Text, signal } from 'nsh';
import {
  RichTextEditor,
  RichTextEditorToolbar,
  RichTextEditorAutoLinkPlugin,
  Button,
} from 'astryx-nsh/native';

mount(() => {
  const htmlOut = signal('');
  const showUndo = signal(true);
  const autoEvents = signal('');
  let handle = null;

  const bugMatcher = text => {
    const m = /BUG-(\d+)/.exec(text);
    if (!m) return null;
    return {
      index: m.index,
      length: m[0].length,
      text: m[0],
      url: `https://bugs.example.com/${m[1]}`,
    };
  };

  return View({
    children: [
      RichTextEditor({
        label: 'Spec Editor',
        defaultValue: 'Hello',
        maxLength: 5,
        status: { type: 'error', message: 'Check length' },
        handleRef: h => { handle = h; },
        toolbar: RichTextEditorToolbar({
          label: 'Custom formatting',
          get hasUndoRedo() { return showUndo(); },
          headingLevels: ['h1', 'h2'],
          endContent: Button({ label: 'CustomEnd', onClick: () => {} }),
        }),
        plugins: RichTextEditorAutoLinkPlugin({
          openInNewTab: false,
          matchers: [bugMatcher],
          onChange: (url, prevUrl) => autoEvents.set(`${prevUrl ?? 'null'}->${url ?? 'null'}`),
        }),
      }),
      Button({
        label: 'ReadHTML',
        onClick: () => { if (handle) htmlOut.set(handle.getHTML()); },
      }),
      Button({
        label: 'ToggleUndo',
        onClick: () => showUndo.set(!showUndo()),
      }),
      Text({ get children() { return `html=${htmlOut()}`; } }),
      Text({ get children() { return `auto=${autoEvents()}`; } }),
    ],
  });
});
"#;

    let (mut app, _) = js_app(source, false)?;
    app.wait_for("role:toolbar[Custom formatting]")?;
    app.wait_for("role:button[CustomEnd]")?;
    app.wait_for("role:button[Undo]")?;
    app.wait_for("text:5 / 5")?;

    // Toggle Bold and verify aria-pressed + HTML output
    app.press("role:button[Bold]")?;
    app.wait_for("text:9 / 5")?;
    let bold_a11y = app
        .screen()
        .accessibility(Some("role:button[Bold]"))?
        .expect("bold button");
    assert_eq!(bold_a11y.pressed, Some(Checked::True));

    app.press("role:button[ReadHTML]")?;
    app.wait_for("text:html=<p><strong>Hello</strong></p>")?;

    // Reactive visibility flag hides Undo button
    app.press("role:button[ToggleUndo]")?;
    assert!(
        app.screen()
            .accessibility(Some("role:button[Undo]"))?
            .is_none()
    );

    // Custom matcher converts BUG-42 and passes (url, prevUrl) to onChange
    app.type_text("Spec Editor", "See BUG-42 ")?;
    app.wait_for("text:auto=null->https://bugs.example.com/42")?;
    Ok(())
}
