#![cfg(not(target_arch = "wasm32"))]
use astryx_nsh::{CodeLanguageInput, SYNC_TOKENIZE_THRESHOLD, flat_tokens_to_lines, tokenize};
use nsh_core::{
    platform::{Idiom, Os},
    prelude::*,
};
use nsh_engine::{Bundle, EngineConfig};
use nsh_testing::{Headless, windowed_root};
use std::time::Duration;

mod example {
    use astryx_nsh::{CodeLanguageInput, NodeContent, button, code_block};
    use nsh_core::prelude::*;

    pub fn scene() -> impl IntoElement {
        let message = signal("Ready");
        let source = "@@ -41 +41 @@\n-let label = \"旧\";\n+let label = \"新\";\n";
        view()
            .gap(px(12.))
            .child(
                code_block(source)
                    .language(CodeLanguageInput::from("rust"))
                    .title("labels.rs")
                    .is_diff(true)
                    .has_line_numbers(true)
                    .start_line_number(40.)
                    .highlight_lines(vec![42.])
                    .is_collapsible(true)
                    .collapsible_threshold(3.)
                    .end_content(NodeContent::element(
                        button("Review").on_click(move || message.set("Reviewed")),
                    ))
                    .on_copy(move || message.set("Source copied")),
            )
            .child(text(move || message.get()))
    }
}
#[component]
fn DiffExample() -> impl IntoElement {
    example::scene()
}

#[test]
fn every_builtin_family_highlights_the_upstream_tokens_at_utf16_offsets() {
    for (lang, source, kind, range) in [
        ("js", "😀 const x = 1;", "keyword", (3, 8)),
        ("json", "{\"name\": true}", "property", (1, 7)),
        ("svg", "<path d=\"x\"/>", "attribute", (6, 7)),
        ("scss", ".red { color: red; }", "property", (7, 12)),
        ("py", "def f():", "keyword", (0, 3)),
        ("zsh", "echo hi", "keyword", (0, 4)),
        ("php", "function f()", "keyword", (0, 8)),
        ("hack", "shape()", "keyword", (0, 5)),
        ("md", "# Title", "keyword", (0, 7)),
        ("yaml", "name: \"value\"", "property", (0, 4)),
        ("c", "int main()", "keyword", (0, 3)),
        ("cpp", "namespace app", "keyword", (0, 9)),
        ("sql", "SELECT id", "keyword", (0, 6)),
        ("rs", "println!(\"text\")", "function", (0, 8)),
        ("kt", "fun main()", "keyword", (0, 3)),
        ("swift", "func go()", "keyword", (0, 4)),
        ("golang", "package main", "keyword", (0, 7)),
    ] {
        let tokens = tokenize(source, &CodeLanguageInput::from(lang)).unwrap();
        assert!(
            tokens[0]
                .iter()
                .any(|t| t.r#type.as_ref() == kind && (t.start, t.end) == range),
            "{lang}: {tokens:?}"
        );
    }
    assert!(tokenize("let x", &"unknown".into()).unwrap().is_empty());
    assert_eq!(SYNC_TOKENIZE_THRESHOLD, 2000);
    let flat = vec![astryx_nsh::SyntaxToken {
        r#type: "keyword".into(),
        start: 3,
        end: 6,
    }];
    let lines = flat_tokens_to_lines(flat, "😀\nlet\n");
    assert_eq!((lines.len(), lines[1][0].start, lines[1][0].end), (3, 0, 3));
}

#[test]
fn rust_example_preserves_focus_disclosure_and_exact_clipboard_text() -> Result<(), String> {
    let mut config = EngineConfig::new(windowed_root::<DiffExample>());
    config.environment.os = Os::MacOs;
    config.environment.idiom = Idiom::Desktop;
    let mut app = Headless::start(config).map_err(|e| e.to_string())?;
    let header = "role:button[labels.rs — rust diff]";
    app.wait_for(header)?;
    app.press_key("tab")?;
    app.press_key("space")?;
    assert_eq!(
        app.screen().accessibility(Some(header))?.unwrap().expanded,
        Some(false)
    );
    app.wait(Duration::from_millis(350))?;
    assert!(!app.screen().shows("@@ -41 +41 @@"));
    app.press("Review")?;
    app.wait_for("Reviewed")?;
    app.press("role:button[Copy code]")?;
    app.wait_for("Source copied")?;
    app.wait_for("role:button[Copied]")?;
    assert_eq!(
        app.screen().clipboard(),
        Some("@@ -41 +41 @@\n-let label = \"旧\";\n+let label = \"新\";\n")
    );
    app.press(header)?;
    app.wait_for("@@ -41 +41 @@")?;
    Ok(())
}

#[test]
fn script_exports_and_reactive_diff_consume_the_custom_language_and_legacy_override()
-> Result<(), String> {
    let js = r#"
import {mount, signal, View, Text} from 'nsh';
import {CodeBlock, Button, createCodeLanguage, tokenize, tokenizeAsync, tokenizeStreaming, flatTokensToLines, SYNC_TOKENIZE_THRESHOLD, tokenTypes} from 'astryx-nsh/native';
const seen=signal('pending'), results=signal('waiting'), legacy=signal(false), visible=signal(true);
const language=createCodeLanguage({name:'Demo',identifiers:['demo'],fileExtensions:['d'],fileNames:['DemoFile'],tokenize:(code,lang)=>{
  seen.set('callback '+JSON.stringify([code,lang]));
  return [{type:'string',start:0,end:2}];
}});
const code='--- a\n+++ b\n@@ h\n+😀x\n-yy\n';
async function check(){
  if(language[Symbol.for('@astryxdesign/core/code-language/v1')]!==true || language.painter().kind!=='tokenize') throw Error('language protocol');
  const small=tokenize('😀','js');
  const custom=tokenize('😀',language);
  const multi=flatTokensToLines([{type:'type',start:3,end:4}],'😀\na');
  const long='const x = 123;\n'.repeat(90);
  const lines=await tokenizeAsync(long,'js');
  const aborted=AbortSignal.abort();
  const partial=await tokenizeAsync(long,'js',aborted);
  if(partial.length===0||partial.length>=lines.length) throw Error('async abort');
  let delivered=0;
  await tokenizeStreaming(long,'js',()=>{delivered++},aborted);
  if(delivered!==0) throw Error('stream abort');
  const batches=[];
  await tokenizeStreaming(long,'js',(part,at)=>batches.push([part.length,at]));
  if (!tokenTypes().includes('property')||SYNC_TOKENIZE_THRESHOLD!==2000||!Array.isArray(small)||custom[0][0].end!==2||multi[1][0].start!==0||lines.length!==91||batches.length<2||batches[1][1]!==batches[0][0]||language.fileExtensions[0]!=='d'||language.fileNames[0]!=='DemoFile') throw Error('utility mismatch '+JSON.stringify([custom,lines.length,batches]));
  results.set('utilities passed');
}
mount(()=>View({children:[
  CodeBlock({code,language,isDiff:true,hasLineNumbers:true,startLineNumber:40.9,highlightLines:[43],isCollapsible:true,collapsibleThreshold:5,get hasLanguageLabel(){return visible()},get tokenizer(){return legacy()?((code,lang)=>{seen.set('override '+JSON.stringify([code,lang]));return []}):undefined}}),
  Button({label:'Override',onClick:()=>legacy.set(true)}),Button({label:'Header',onClick:()=>visible.set(!visible())}),
  Button({label:'Utilities',onClick:()=>check().catch(e=>results.set(String(e)))}),
  Text({get children(){return seen()}}),Text({get children(){return results()}})
]}));
"#;
    let mut config = EngineConfig::new(Bundle::source(js.into()));
    config.ui_sets = vec![astryx_nsh::registry()];
    let mut app = Headless::start(config).map_err(|e| e.to_string())?;
    let header = "role:button[Demo diff]";
    app.wait_for(header)?;
    app.wait_for(r#"text:callback ["\n\n\n😀x\nyy","Demo"]"#)?;
    app.press("Override")?;
    app.wait_for(r#"text:override ["\n\n\n😀x\nyy","Demo"]"#)?;
    app.press(header)?;
    app.press("Header")?;
    app.wait_for("@@ h")?;
    app.press("Header")?;
    assert_eq!(
        app.screen().accessibility(Some(header))?.unwrap().expanded,
        Some(true)
    );
    app.press("Utilities")?;
    app.wait_for("utilities passed")
}

#[test]
fn optional_languages_use_their_own_grammar_only_when_selected() {
    use astryx_nsh::code_languages::*;
    for (lang, code, word) in [
        (dockerfile(), "FROM image", "FROM"),
        (graphql(), "query Example", "query"),
        (java(), "class Example", "class"),
        (lua(), "local x", "local"),
        (objective_c(), "@interface Example", "@interface"),
        (powershell(), "function Example", "function"),
        (ruby(), "class Example", "class"),
        (thrift(), "struct Example", "struct"),
        (toml(), "key = true", "true"),
    ] {
        let name = lang.name.clone();
        assert!(
            tokenize(code, &CodeLanguageInput::Identifier(name.clone()))
                .unwrap()
                .is_empty()
        );
        let tokens = tokenize(code, &lang.into()).unwrap();
        assert!(
            tokens[0]
                .iter()
                .any(|t| code.get(t.start..t.end) == Some(word)),
            "{name}: {tokens:?}"
        );
    }
    let lines = tokenize("a\n#define KEY 3", &"cpp".into()).unwrap();
    assert_eq!(lines[1][0].r#type.as_ref(), "keyword");
    assert_eq!(lines[1][0].start, 0);
}

#[test]
fn denied_clipboard_announces_failure_and_only_calls_error() -> Result<(), String> {
    let js = r#"
import {mount, signal, Text, View} from 'nsh';
import {CodeBlock} from 'astryx-nsh/native';
mount(()=>{const outcome=signal('ready');return View({children:[CodeBlock({code:'x',
onCopy:()=>outcome.set('unexpected success'),onCopyError:error=>outcome.set('refused: '+error)}),Text({get children(){return outcome()}})]});});"#;
    let bundle =
        Bundle::source(js.into()).with_capabilities_json(Some(r#"{"clipboard":false}"#))?;
    let mut config = EngineConfig::new(bundle);
    config.ui_sets = vec![astryx_nsh::registry()];
    let mut app = Headless::start(config).map_err(|e| e.to_string())?;
    app.wait_for("role:button[Copy code]")?;
    app.press("role:button[Copy code]")?;
    app.wait_for("text:refused: Clipboard write failed")?;
    app.wait_for("role:button[Failed to copy value to clipboard.]")?;
    assert!(app.screen().clipboard().is_none());
    Ok(())
}

#[test]
fn ranges_and_spans_paint_the_same_native_theme_and_keep_file_coordinates() -> Result<(), String> {
    let js = r#"
import {mount, signal, View} from 'nsh';
import {CodeBlock,Button} from 'astryx-nsh/native';
mount(()=>{const mode=signal('ranges');return View({style:{width:180},children:[
CodeBlock({code:'+let example = 0',language:'rust',isDiff:true,hasLineNumbers:true,startLineNumber:41.9,hasCopyButton:false,isWrapped:true,
hasLanguageLabel:false,size:'sm',maxHeight:'60px',container:'section',get highlightMode(){return mode()},
syntaxTheme:{name:'example',tokens:{keyword:'light-dark(#123456,#abcdef)',variable:'#111111','added-marker':'#654321'}}}),
Button({label:'Change mode',onClick:()=>mode.set('spans')})]});});"#;
    let mut config = EngineConfig::new(Bundle::source(js.into()));
    config.ui_sets = vec![astryx_nsh::registry()];
    let mut app = Headless::start(config).map_err(|e| e.to_string())?;
    app.wait_for("text:41")?;
    for change in [false, true] {
        if change {
            app.press("Change mode")?;
        }
        let style = app.screen().span_style("text:let")?;
        assert_eq!(style.color.0, 0x123456ff);
        assert_eq!(style.font_size, px(12.));
    }
    assert!(
        app.screen()
            .accessibility(Some("role:button[Copy code]"))?
            .is_none()
    );
    Ok(())
}
