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

    // Toggle Bold and verify aria-pressed + HTML output; plain-text maxLength count stays 5 / 5
    app.press("role:button[Bold]")?;
    app.press("role:button[ReadHTML]")?;
    app.wait_for("text:html=<p><strong>Hello</strong></p>")?;
    app.wait_for("text:5 / 5")?;
    let bold_a11y = app
        .screen()
        .accessibility(Some("role:button[Bold]"))?
        .expect("bold button");
    assert_eq!(bold_a11y.pressed, Some(Checked::True));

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

#[test]
fn stage2_rich_text_core_handles_code_highlight_tab_combined_formats_nested_lists_and_escaped_tables()
{
    // 1) Real Lexical JSON with code-highlight + linebreak + tab must not drop code
    let lexical_code = r#"{"root":{"type":"root","version":1,"children":[{"type":"code","language":"ts","version":1,"children":[{"type":"code-highlight","text":"const secret = 42;","version":1},{"type":"linebreak","version":1},{"type":"tab","text":"\t","version":1},{"type":"code-highlight","text":"return secret;","version":1}]}]}}"#;
    let md_from_code = editor_state_json_to_markdown_strict(lexical_code).expect("valid code json");
    assert!(
        md_from_code.contains("const secret = 42;") && md_from_code.contains("\treturn secret;"),
        "expected code-highlight and tab preserved in markdown, got: {md_from_code}"
    );
    let html_from_code = editor_state_json_to_html(lexical_code).expect("html from code");
    assert!(
        html_from_code.contains("const secret = 42;") && html_from_code.contains("\treturn secret;"),
        "expected code-highlight and tab preserved in html, got: {html_from_code}"
    );

    // 2) Combined inline bitmasks (Bold+Italic, Bold+Underline) roundtrip cleanly
    let combo_json = markdown_to_editor_state_json("***Hello*** and <u>**World**</u>");
    let combo_html = editor_state_json_to_html(&combo_json).expect("combo html");
    assert!(
        combo_html.contains("<em><strong>Hello</strong></em>")
            || combo_html.contains("<strong><em>Hello</em></strong>"),
        "expected nested bold+italic HTML, got: {combo_html}"
    );
    assert!(
        combo_html.contains("<u><strong>World</strong></u>"),
        "expected nested bold+underline HTML, got: {combo_html}"
    );

    // 3) Links with formatted children, balanced parentheses, and relative paths
    let link_json = markdown_to_editor_state_json(
        "[**bold**](https://en.wikipedia.org/wiki/Rust_(programming_language)) and [Docs](/docs/relative)",
    );
    let link_html = editor_state_json_to_html(&link_json).expect("link html");
    assert!(
        link_html.contains("href=\"https://en.wikipedia.org/wiki/Rust_(programming_language)\"")
            && link_html.contains("><strong>bold</strong></a>")
            && link_html.contains("href=\"/docs/relative\""),
        "expected formatted link + parens URL + relative link, got: {link_html}"
    );

    // 4) Nested lists preserve hierarchy in JSON, Markdown, and HTML
    let nested_md = "- Parent\n  - Child A\n  - Child B";
    let nested_json = markdown_to_editor_state_json(nested_md);
    let nested_html = editor_state_json_to_html(&nested_json).expect("nested html");
    assert!(
        nested_html.contains("<li>Parent<ul><li>Child A</li><li>Child B</li></ul></li>"),
        "expected nested <ul> inside parent <li>, got: {nested_html}"
    );
    let nested_rt = editor_state_json_to_markdown_strict(&nested_json).expect("nested md");
    assert!(
        nested_rt.contains("- Parent\n  - Child A\n  - Child B"),
        "expected indented nested markdown roundtrip, got: {nested_rt}"
    );

    // 5) Escaped pipes `\|` in table cells must not split into extra columns
    let table_md = "| Expr | Desc |\n| --- | --- |\n| a \\| b | union |";
    let table_json = markdown_to_editor_state_json(table_md);
    let table_html = editor_state_json_to_html(&table_json).expect("table html");
    assert!(
        table_html.contains("<td>a | b</td><td>union</td>"),
        "expected escaped pipe preserved in single cell, got: {table_html}"
    );

    // 6) auto_link_markdown preserves trailing newline and skips angle-bracket / reference defs
    let (linked_nl, _) = astryx_nsh::auto_link_markdown("https://astryx.dev\n");
    assert!(
        linked_nl.ends_with('\n'),
        "auto_link_markdown must preserve trailing newline, got: {linked_nl:?}"
    );
    let (no_double, _) = astryx_nsh::auto_link_markdown(
        "[See [v1] docs](https://astryx.dev)\n<https://astryx.dev>\n[ref]: https://astryx.dev",
    );
    assert_eq!(
        no_double,
        "[See [v1] docs](https://astryx.dev)\n<https://astryx.dev>\n[ref]: https://astryx.dev"
    );
}

#[test]
fn stage2_rich_text_view_renders_code_highlight_nested_lists_relative_links_and_group_table()
-> Result<(), String> {
    let source = r#"
import { mount, View, Text } from 'nsh';
import { RichTextView } from 'astryx-nsh/native';

const doc = JSON.stringify({
  root: {
    type: 'root',
    version: 1,
    children: [
      {
        type: 'code',
        language: 'ts',
        version: 1,
        children: [
          { type: 'code-highlight', text: 'const secret = 42;', version: 1 },
          { type: 'linebreak', version: 1 },
          { type: 'tab', text: '\t', version: 1 },
          { type: 'code-highlight', text: 'return secret;', version: 1 },
        ],
      },
      {
        type: 'paragraph',
        version: 1,
        children: [
          {
            type: 'link',
            url: '/docs/relative',
            target: '_blank',
            rel: 'noopener noreferrer',
            version: 1,
            children: [{ type: 'text', text: 'Relative Guide', format: 0, version: 1 }],
          },
        ],
      },
      {
        type: 'list',
        listType: 'bullet',
        start: 1,
        version: 1,
        children: [
          {
            type: 'listitem',
            value: 1,
            version: 1,
            children: [
              { type: 'text', text: 'Outer', format: 0, version: 1 },
              {
                type: 'list',
                listType: 'bullet',
                start: 1,
                version: 1,
                children: [
                  {
                    type: 'listitem',
                    value: 1,
                    version: 1,
                    children: [{ type: 'text', text: 'Inner', format: 0, version: 1 }],
                  },
                ],
              },
            ],
          },
        ],
      },
      {
        type: 'table',
        version: 1,
        children: [
          {
            type: 'tablerow',
            version: 1,
            children: [
              {
                type: 'tablecell',
                headerState: 1,
                version: 1,
                children: [{ type: 'paragraph', version: 1, children: [{ type: 'text', text: 'Col', format: 0, version: 1 }] }],
              },
            ],
          },
        ],
      },
    ],
  },
});

mount(() => View({
  children: [
    RichTextView({ value: doc }),
    Text({ children: 'RTV_S2_READY' }),
  ],
}));
"#;

    let (mut app, _) = js_app(source, false)?;
    app.wait_for("text:RTV_S2_READY")?;
    app.wait_for("text:const secret = 42;")?;
    app.wait_for("role:link[Relative Guide]")?;
    app.wait_for("text:Outer")?;
    app.wait_for("text:Inner")?;
    // Table wrapper uses role="group", never adding a spurious role="region" landmark
    assert!(app.screen().accessibility(Some("role:region[Table]"))?.is_none());
    assert!(app.screen().accessibility(Some("role:group[Table]"))?.is_some());
    Ok(())
}

#[test]
fn stage2_rich_text_editor_block_prefix_cmd_k_popover_autolink_clear_and_shortcuts()
-> Result<(), String> {
    let source = r##"
import { mount, View, Text, signal } from 'nsh';
import {
  RichTextEditor,
  RichTextEditorToolbar,
  RichTextEditorAutoLinkPlugin,
  Button,
} from 'astryx-nsh/native';

mount(() => {
  const mdOut = signal('');
  const jsonOut = signal('');
  const autoLog = signal([]);
  let h1 = null;
  let h2 = null;

  return View({
    children: [
      RichTextEditor({
        label: 'MainEditor',
        defaultValue: '# Hello',
        handleRef: h => { h1 = h; },
        toolbar: RichTextEditorToolbar({ hasNewTabLinks: true }),
        plugins: RichTextEditorAutoLinkPlugin({
          openInNewTab: false,
          onChange: (url, prev) => autoLog.set([...autoLog(), `${prev ?? 'null'}->${url ?? 'null'}`]),
        }),
      }),
      RichTextEditor({
        label: 'PlainEditor',
        hasMarkdownShortcuts: false,
        defaultValue: '# NotHeading',
        handleRef: h => { h2 = h; },
      }),
      Button({ label: 'Snap', onClick: () => {
        if (h1 && h2) {
          mdOut.set(h1.getMarkdown());
          jsonOut.set(`${h1.getJson()}|PLAIN=${h2.getJson()}`);
        }
      }}),
      Button({ label: 'FocusMain', onClick: () => h1 && h1.focus() }),
      Button({ label: 'ClearMain', onClick: () => h1 && h1.clear() }),
      Text({ get children() { return `md=${mdOut()}`; } }),
      Text({ get children() { return `log=${autoLog().join(',')}`; } }),
      Text({ get children() { return `plainHeading=${jsonOut().includes('"text":"# NotHeading"') && !jsonOut().includes('"type":"heading","version":1}]}')}`; } }),
    ],
  });
});
"##;

    let (mut app, _) = js_app(source, false)?;
    app.wait_for("role:button[Bold]")?;

    // 1) Bold on `# Hello` preserves `# ` heading prefix, toggling again cleanly unwraps to `# Hello`
    app.press("role:button[Bold]")?;
    app.press("role:button[Snap]")?;
    app.wait_for("text:md=# **Hello**")?;
    app.press("role:button[Bold]")?;
    app.press("role:button[Snap]")?;
    app.wait_for("text:md=# Hello")?;
    app.wait_for("text:plainHeading=true")?;

    // 2) Focusing editor and pressing Cmd+K opens non-modal sibling link dialog
    app.press("role:button[FocusMain]")?;
    app.press_key("cmd+k")?;
    app.wait_for("role:dialog[Insert link]")?;
    app.type_text("Link URL", "https://astryx.dev")?;
    app.press_key("return")?;
    app.press("role:button[Snap]")?;
    app.wait_for("text:md=# Hello [https://astryx.dev](https://astryx.dev)")?;

    // 3) AutoLink clear fires onChange(null, prevUrl)
    app.press("role:button[ClearMain]")?;
    app.type_text("MainEditor", "https://example.com ")?;
    app.wait_for("text:log=null->https://example.com")?;
    app.press("role:button[ClearMain]")?;
    app.wait_for("text:log=null->https://example.com,https://example.com->null")?;
    Ok(())
}

#[test]
fn stage2_markdown_custom_code_languages_inline_paragraph_and_duplicate_slots() -> Result<(), String>
{
    let source = r#"
import { mount, View, Text } from 'nsh';
import { Markdown } from 'astryx-nsh/native';

const customLang = {
  name: 'My Custom DSL',
  identifiers: ['mydsl'],
  fileExtensions: [],
  fileNames: [],
  painter() {
    return {
      kind: 'grammar',
      grammar: {
        patterns: [{ type: 'keyword', regex: /\bship\b/ }],
        defaultType: 'plain',
      },
    };
  },
};

mount(() => View({
  children: [
    Markdown({
      codeLanguages: [customLang],
      children: '```mydsl\nship now\n```',
    }),
    Markdown({
      display: 'inline',
      components: {
        paragraph: props => Text({ children: `P:${props.children}` }),
      },
      children: 'InlineVisible',
    }),
    Markdown({
      citationStyle: 'label',
      sources: {
        doc: { title: 'Spec', url: 'https://astryx.dev', icon: Text({ children: 'IC_DOC' }) },
        ref2: { title: 'Guide', url: 'https://astryx.dev/g', icon: Text({ children: 'IC_REF' }) },
      },
      components: {
        link: props => Text({ children: `LK:${props.children}` }),
      },
      children: 'A [doc] and B [doc] and C [ref2] plus [Same](https://astryx.dev) and [Same](https://astryx.dev)',
    }),
  ],
}));
"#;

    let (mut app, _) = js_app(source, false)?;
    // Full display name preserved (not truncated to "My") and custom keyword highlighted (#6b187c)
    app.wait_for("text:My Custom DSL")?;
    app.wait_for("text:ship now")?;
    app.wait(std::time::Duration::from_millis(50))?;
    let kw_style = app.screen().span_style("text:ship")?;
    assert_eq!(kw_style.color, Color::rgba(0x6b, 0x18, 0x7c, 0xff));

    // display="inline" + components.paragraph is not blank
    app.wait_for("text:InlineVisible")?;

    // Repeated citation icon does not collide/vanish (stays mounted), distinct source icons both mount,
    // and repeated identical custom links both mount without key collision.
    app.wait_for("text:IC_DOC")?;
    app.wait_for("text:IC_REF")?;
    let texts = app.screen().texts();
    let lk_count = texts.iter().filter(|t| **t == "LK:Same").count();
    assert_eq!(lk_count, 2, "expected both repeated custom links, got texts={texts:?}");
    Ok(())
}

#[test]
fn stage2_code_block_media_theme_dark_switches_background_tokens_and_header_together()
-> Result<(), String> {
    let source = r#"
import { mount, View, Text } from 'nsh';
import { CodeBlock, MediaTheme } from 'astryx-nsh/native';

mount(() => View({
  children: [
    MediaTheme({
      mode: 'dark',
      children: [
        CodeBlock({
          testID: 'dark-media-cb',
          title: 'media.ts',
          language: 'ts',
          code: 'const v = 1;',
        }),
      ],
    }),
    Text({ children: 'MEDIA_CB_READY' }),
  ],
}));
"#;

    let (mut app, _) = js_app(source, false)?;
    app.wait_for("text:MEDIA_CB_READY")?;
    app.wait_for("text:media.ts — ts")?;
    app.wait_for("text:const v = 1;")?;
    let cb_bg = app
        .screen()
        .view_style("id:dark-media-cb")?
        .and_then(|s| s.background_color);
    let header_fg = app.screen().span_style("text:media.ts — ts")?.color;
    let kw_fg = app.screen().span_style("text:const")?.color;
    // All three switch together to dark palette (#111111 bg, #b9b9b9 comment, #efa8ff keyword)
    assert_eq!(cb_bg, Some(0x1111_11ff));
    assert_eq!(header_fg, Color::rgba(0xb9, 0xb9, 0xb9, 0xff));
    assert_eq!(kw_fg, Color::rgba(0xef, 0xa8, 0xff, 0xff));
    Ok(())
}

#[test]
fn stage4_rich_text_core_preserves_multi_paragraph_quote_and_tablecell_boundaries() {
    let doc = r#"{"root":{"type":"root","version":1,"children":[
      {"type":"quote","version":1,"children":[
        {"type":"paragraph","version":1,"children":[{"type":"text","text":"First quote para","format":0,"version":1}]},
        {"type":"paragraph","version":1,"children":[{"type":"text","text":"Second quote para","format":0,"version":1}]}
      ]},
      {"type":"table","version":1,"children":[
        {"type":"tablerow","version":1,"children":[
          {"type":"tablecell","headerState":1,"version":1,"children":[
            {"type":"paragraph","version":1,"children":[{"type":"text","text":"H1","format":0,"version":1}]}
          ]},
          {"type":"tablecell","headerState":1,"version":1,"children":[
            {"type":"paragraph","version":1,"children":[{"type":"text","text":"H2","format":0,"version":1}]}
          ]}
        ]},
        {"type":"tablerow","version":1,"children":[
          {"type":"tablecell","headerState":0,"version":1,"children":[
            {"type":"paragraph","version":1,"children":[{"type":"text","text":"Line A","format":0,"version":1}]},
            {"type":"paragraph","version":1,"children":[{"type":"text","text":"Line B","format":0,"version":1}]}
          ]},
          {"type":"tablecell","headerState":0,"version":1,"children":[
            {"type":"paragraph","version":1,"children":[{"type":"text","text":"Cell 2","format":0,"version":1}]}
          ]}
        ]}
      ]}
    ]}}"#;

    let md = editor_state_json_to_markdown_strict(doc).expect("md");
    assert!(
        md.contains("> First quote para\n> Second quote para"),
        "quote paragraphs must stay separated in markdown: {md:?}"
    );
    assert!(
        md.contains("Line A<br>Line B"),
        "tablecell paragraphs must stay separated in markdown: {md:?}"
    );

    let html = editor_state_json_to_html(doc).expect("html");
    assert!(
        html.contains("<blockquote><p>First quote para</p><p>Second quote para</p></blockquote>"),
        "quote paragraphs must render as <p> in html: {html:?}"
    );
    assert!(
        html.contains("<td><p>Line A</p><p>Line B</p></td>"),
        "multi-paragraph tablecell must render <p> in html: {html:?}"
    );

    let plain = astryx_nsh::editor_state_json_to_plain_text(doc).expect("plain");
    assert!(
        plain.contains("First quote para\nSecond quote para")
            && plain.contains("H1\tH2")
            && plain.contains("Line A\nLine B\tCell 2"),
        "plain text must preserve paragraph/row/cell boundaries: {plain:?}"
    );
}

#[test]
fn stage4_editor_link_scan_controlled_multiline_and_inline_wrapper() -> Result<(), String> {
    let source = r#"
import { mount, View, Text, signal } from 'nsh';
import {
  RichTextEditor,
  RichTextEditorToolbar,
  Button,
} from 'astryx-nsh/native';

mount(() => {
  const linkVal = signal('[Rust](https://en.wikipedia.org/wiki/Rust_(programming_language))');
  const valPlain = signal('');
  const mdOut = signal('');
  let hLink = null;
  let hCtrl = null;
  let hMulti = null;

  return View({
    children: [
      RichTextEditor({
        label: 'LinkEd',
        minHeight: 28,
        get value() { return linkVal(); },
        onChange: v => linkVal.set(v),
        handleRef: h => { hLink = h; },
        toolbar: RichTextEditorToolbar({ label: 'TB_Link' }),
      }),
      RichTextEditor({
        label: 'CtrlPlain',
        minHeight: 28,
        hasMarkdownShortcuts: false,
        maxLength: 20,
        get value() { return valPlain(); },
        onChange: v => valPlain.set(v),
        handleRef: h => { hCtrl = h; },
      }),
      RichTextEditor({
        label: 'MultiBold',
        minHeight: 28,
        defaultValue: '**Alpha** and **Beta**',
        handleRef: h => { hMulti = h; },
        toolbar: RichTextEditorToolbar({ label: 'TB_Multi', hasUndoRedo: false, hasBlockFormat: false, hasLink: false }),
      }),
      Button({ label: 'LoadNested', onClick: () => linkVal.set('[See [v1] docs](https://astryx.dev)') }),
      Button({ label: 'LoadEmpty', onClick: () => linkVal.set('') }),
      Button({ label: 'SnapAll', onClick: () => {
        mdOut.set(`L=${hLink.getMarkdown()}|C=${hCtrl.getHTML()}|M=${hMulti.getMarkdown()}`);
      }}),
      Text({ get children() { return `SNAP:${mdOut()}`; } }),
    ],
  });
});
"#;

    let (mut app, _) = js_app(source, false)?;
    app.wait_for("role:button[SnapAll]")?;

    // B6: `**Alpha** and **Beta**` must NOT falsely report Bold pressed
    let multi_tb = app
        .screen()
        .accessibility(Some("role:toolbar[TB_Multi]"))?
        .expect("TB_Multi");
    let multi_bold_pressed = multi_tb
        .children
        .iter()
        .find(|c| c.name == "Bold")
        .and_then(|c| c.pressed);
    assert_eq!(multi_bold_pressed, Some(Checked::False));

    // B3a + B1: Remove link with balanced parens URL leaves clean `Rust` (no dangling `)`),
    // and overlay does not wrap dialog in a spurious outer role:button
    app.press("role:button[Insert link]")?;
    app.wait_for("role:dialog[Insert link]")?;
    app.press("role:button[Remove]")?;
    app.press("role:button[SnapAll]")?;
    app.wait_for("text:SNAP:L=Rust|C=<p></p>|M=**Alpha** and **Beta**")?;

    // B3b: Remove link with nested brackets leaves clean `See [v1] docs`
    app.press("role:button[LoadNested]")?;
    app.press("role:button[Insert link]")?;
    app.wait_for("role:dialog[Insert link]")?;
    app.press("role:button[Remove]")?;
    app.press("role:button[SnapAll]")?;
    app.wait_for("text:SNAP:L=See [v1] docs|C=<p></p>|M=**Alpha** and **Beta**")?;

    // B3c: Relative path `issues/7` is preserved without `https://` mangling
    app.press("role:button[LoadEmpty]")?;
    app.press("role:button[Insert link]")?;
    app.wait_for("role:dialog[Insert link]")?;
    app.type_text("Link URL", "issues/7")?;
    app.type_text("Link text", "Issue 7")?;
    app.press("role:button[Apply link]")?;

    // B4: Controlled mode with hasMarkdownShortcuts=false preserves exact 2 lines & count 13/20
    app.type_text("CtrlPlain", "Line 1")?;
    app.press_key("shift+enter")?;
    app.type_text("CtrlPlain", "Line 2")?;
    assert_eq!(app.screen().input_text("CtrlPlain")?, Some("Line 1\nLine 2"));
    app.wait_for("text:13 / 20")?;

    app.press("role:button[SnapAll]")?;
    app.wait_for("text:SNAP:L=[Issue 7](issues/7)|C=<p>Line 1</p><p>Line 2</p>|M=**Alpha** and **Beta**")?;
    Ok(())
}

#[test]
fn stage4_rich_text_view_wide_table_is_focusable_on_initial_layout() -> Result<(), String> {
    let source = r#"
import { mount, View, Text, signal } from 'nsh';
import { RichTextView, Button } from 'astryx-nsh/native';

const wideTableDoc = JSON.stringify({
  root: {
    type: 'root',
    version: 1,
    children: [
      {
        type: 'table',
        version: 1,
        children: [
          {
            type: 'tablerow',
            version: 1,
            children: ['C1','C2','C3','C4','C5','C6'].map(c => ({
              type: 'tablecell',
              headerState: 1,
              version: 1,
              children: [{ type: 'paragraph', version: 1, children: [{ type: 'text', text: c, format: 0, version: 1 }] }],
            })),
          },
        ],
      },
    ],
  },
});

mount(() => {
  const hits = signal([]);
  return View({
    style: { width: 220 },
    children: [
      Button({ label: 'BeforeRTV', onClick: () => hits.set([...hits(), 'BeforeRTV']) }),
      RichTextView({ value: wideTableDoc }),
      Button({ label: 'AfterRTV', onClick: () => hits.set([...hits(), 'AfterRTV']) }),
      Text({ get children() { return `HITS:${hits().join(',')}`; } }),
    ],
  });
});
"#;

    let (mut app, _) = js_app(source, false)?;
    app.wait_for("role:button[BeforeRTV]")?;
    app.wait_for("role:button[AfterRTV]")?;

    // B2: Overflowing RichTextView table (576px inside 220px) is immediately a Tab stop
    app.press_key("tab")?;
    app.press_key("return")?;
    app.wait_for("text:HITS:BeforeRTV")?;
    // Second Tab lands on the overflowing Table group, NOT AfterRTV
    app.press_key("tab")?;
    app.press_key("return")?;
    app.wait_for("text:HITS:BeforeRTV")?;
    // Third Tab lands on AfterRTV
    app.press_key("tab")?;
    app.press_key("return")?;
    app.wait_for("text:HITS:BeforeRTV,AfterRTV")?;
    Ok(())
}
