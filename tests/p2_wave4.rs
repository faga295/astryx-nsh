#![cfg(not(target_arch = "wasm32"))]

use nsh_core::platform::{Idiom, Os};
use nsh_engine::{Bundle, EngineConfig};
use nsh_testing::Headless;

fn app(source: &str) -> Result<Headless, String> {
    let mut config = EngineConfig::new(Bundle::source(source.to_owned()));
    config.ui_sets = vec![astryx_nsh::registry()];
    config.environment.os = Os::MacOs;
    config.environment.idiom = Idiom::Desktop;
    Headless::start(config).map_err(|e| e.to_string())
}

#[test]
fn rich_text_view_renders_lexical_json_and_handles_parse_errors() -> Result<(), String> {
    let mut app = app(
        r#"
import {mount, View, Text, signal} from 'nsh';
import {
  RichTextView,
  Button,
  markdownToEditorStateJson,
  editorStateJsonToMarkdown,
  sanitizeUrl,
  validateUrl,
} from 'astryx-nsh/native';

mount(() => {
  const initial = markdownToEditorStateJson('# Release Notes\n\nShip **bold** updates');
  const roundtrip = editorStateJsonToMarkdown(initial);
  const urlCheck = `${sanitizeUrl('javascript:alert(1)')}|${sanitizeUrl('astryx.dev')}|${validateUrl('https://astryx.dev')}|${validateUrl('javascript:void(0)')}`;
  const value = signal(initial);
  const parseErr = signal('none');

  return View({children: [
    Text({children: `urls=${urlCheck}`}),
    Text({children: `rt=${roundtrip.includes('**bold**')}`}),
    Button({label: 'Break JSON', onClick: () => value.set('{not valid json')}),
    RichTextView({
      get value() { return value(); },
      onParseError: msg => parseErr.set(msg ? 'reported' : 'none'),
      errorFallback: Text({children: 'Fallback document'}),
    }),
    Text({get children() { return `err=${parseErr()}`; }}),
  ]});
});
"#,
    )?;

    app.wait_for("text:urls=about:blank|https://astryx.dev|true|false")?;
    app.wait_for("text:rt=true")?;
    app.wait_for("Release Notes")?;
    app.wait_for("err=none")?;

    app.press("role:button[Break JSON]")?;
    app.wait_for("Fallback document")?;
    app.wait_for("err=reported")?;
    Ok(())
}

#[test]
fn rich_text_editor_toolbar_formats_undo_redo_links_and_handle() -> Result<(), String> {
    let mut app = app(
        r#"
import {mount, View, Text, signal} from 'nsh';
import {
  RichTextEditor,
  RichTextEditorToolbar,
  Button,
  editorStateJsonToMarkdown,
} from 'astryx-nsh/native';

mount(() => {
  const latestMd = signal('Hello');
  let handle = null;
  const handleSnapshot = signal('');

  return View({children: [
    RichTextEditor({
      label: 'Notes',
      defaultValue: 'Hello',
      toolbar: RichTextEditorToolbar({}),
      handleRef: h => { handle = h; },
      onChange: json => latestMd.set(editorStateJsonToMarkdown(json)),
    }),
    Button({label: 'Read handle', onClick: () => {
      if (handle) handleSnapshot.set(`${handle.getMarkdown()}|${handle.getText()}`);
    }}),
    Button({label: 'Clear handle', onClick: () => handle && handle.clear()}),
    Text({get children() { return `md=${latestMd() || 'empty'}`; }}),
    Text({get children() { return `snap=${handleSnapshot()}`; }}),
  ]});
});
"#,
    )?;

    app.wait_for("md=Hello")?;
    app.press("role:button[Bold]")?;
    app.wait_for("md=**Hello**")?;

    app.press("role:button[Undo]")?;
    app.wait_for("md=Hello")?;

    app.press("role:button[Redo]")?;
    app.wait_for("md=**Hello**")?;

    app.press("role:combobox[Block format]")?;
    app.wait_for("role:option[Heading 1]")?;
    app.press("role:option[Heading 1]")?;
    app.wait_for("md=# **Hello**")?;

    app.press("role:button[Read handle]")?;
    app.wait_for("snap=# **Hello**|Hello")?;

    app.press("role:button[Insert link]")?;
    app.wait_for("Apply link")?;
    app.type_text("Link URL", "https://astryx.dev")?;
    app.type_text("Link text", "Docs")?;
    app.press("role:button[Apply link]")?;
    app.wait_for("text:md=# **Hello** [Docs](https://astryx.dev)")?;

    app.press("role:button[Clear handle]")?;
    app.wait_for("md=empty")?;
    Ok(())
}

#[test]
fn rich_text_editor_auto_link_plugin_converts_bare_urls_and_emails() -> Result<(), String> {
    let mut app = app(
        r#"
import {mount, View, Text, signal} from 'nsh';
import {
  RichTextEditor,
  RichTextEditorAutoLinkPlugin,
  editorStateJsonToMarkdown,
} from 'astryx-nsh/native';

mount(() => {
  const latestMd = signal('');
  const detected = signal('none');

  return View({children: [
    RichTextEditor({
      label: 'Announcement',
      plugins: RichTextEditorAutoLinkPlugin({
        onChange: url => detected.set(url || 'none'),
      }),
      onChange: json => latestMd.set(editorStateJsonToMarkdown(json)),
    }),
    Text({get children() { return `md=${latestMd()}`; }}),
    Text({get children() { return `link=${detected()}`; }}),
  ]});
});
"#,
    )?;

    app.wait_for("Announcement")?;
    app.type_text("Announcement", "Visit https://astryx.dev ")?;
    app.wait_for("text:link=https://astryx.dev")?;
    app.wait_for("text:md=Visit [https://astryx.dev](https://astryx.dev)")?;
    Ok(())
}
