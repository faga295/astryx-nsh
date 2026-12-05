#![cfg(not(target_arch = "wasm32"))]

use nsh_core::platform::{Idiom, Os};
use nsh_engine::{Bundle, EngineConfig};
use nsh_testing::Headless;

fn start(source: &str) -> Result<Headless, String> {
    let mut config = EngineConfig::new(Bundle::source(source.to_owned()));
    config.environment.os = Os::MacOs;
    config.environment.idiom = Idiom::Desktop;
    config.ui_sets = vec![astryx_nsh::registry()];
    Headless::start(config).map_err(|error| error.to_string())
}

#[test]
fn content_nodes_render_primitives_and_preserve_rich_children_when_scrolling_changes()
-> Result<(), String> {
    let mut app = start(
        r#"
import {mount, signal, View, Text as NativeText} from 'nsh';
import {Button, EmptyState, List, ListItem, Stack, StackItem, Text, Markdown} from 'astryx-nsh/native';
mount(()=>{
  const scroll=signal(false), clicks=signal(0);
  function Stateful(){
    const count=signal(0);
    return View({children:[Button({label:'Count rich child',onClick:()=>count.update(n=>n+1)}),NativeText({get children(){return `Child state ${count()}`;}})]});
  }
  return View({children:[
    EmptyState({title:'String slots',description:'String description',icon:'Decorative string',actions:['Plain action',Button({label:'Rich action',onClick:()=>clicks.update(n=>n+1)})]}),
    List({header:'List heading',children:['List raw child',ListItem({label:'List row',startContent:'Leading string',endContent:42})]}),
    Text({children:['Text raw child',false,null,7]}),
    Markdown({children:'Markdown string child'}),
    Button({label:'Toggle scroll nodes',onClick:()=>scroll.set(!scroll())}),
    Stack({height:180,get isScrollable(){return scroll();},children:['Stack raw child',StackItem({children:'Stack item raw child'}),Stateful]}),
    NativeText({get children(){return `Rich clicks ${clicks()}`;}})
  ]});
});
"#,
    )?;
    for value in [
        "String description",
        "Decorative string",
        "Plain action",
        "List raw child",
        "Leading string",
        "42",
        "Text raw child7",
        "Markdown string child",
        "Stack raw child",
        "Stack item raw child",
    ] {
        app.wait_for(value)?;
    }
    app.press("Rich action")?;
    app.wait_for("Rich clicks 1")?;
    app.press("Count rich child")?;
    app.wait_for("Child state 1")?;
    app.press("Toggle scroll nodes")?;
    app.wait_for("Stack raw child")?;
    app.wait_for("Child state 1")?;
    app.press("Toggle scroll nodes")?;
    app.wait_for("Child state 1")
}

#[test]
fn chat_and_markdown_renderers_accept_plain_text_results() -> Result<(), String> {
    let mut app = start(
        r#"
import {mount, View} from 'nsh';
import {ChatToolCalls, Markdown} from 'astryx-nsh/native';
mount(()=>View({children:[
  ChatToolCalls({calls:[{name:'String renderer call',resultDetail:'Fallback detail'}],renderStats:()=> 'Renderer stats string',renderResultDetail:()=> 'Renderer detail string'}),
  Markdown({children:'```\nsource\n```',components:{code:()=> 'Renderer code string'}}),
  Markdown({children:'@inline',inlinePlugins:[{pattern:/@inline/g,render:()=> 'Inline renderer string'}]})
]}));
"#,
    )?;
    app.wait_for("Renderer stats string")?;
    app.wait_for("Renderer code string")?;
    app.wait_for("Inline renderer string")?;
    app.press("String renderer call · Complete")?;
    app.wait_for("Renderer detail string")
}

#[test]
fn mixed_renderer_results_keep_order_live_props_state_and_cleanup() -> Result<(), String> {
    let mut app = start(
        r#"
import {mount, signal, cleanup, View, Text} from 'nsh';
import {Button, ChatToolCalls, Markdown} from 'astryx-nsh/native';
mount(()=>{
  const updated=signal(false), visible=signal(true), made=signal(0), disposed=signal(0);
  const stats=item=>{
    made.update(n=>n+1); cleanup(()=>disposed.update(n=>n+1));
    const count=signal(0);
    return ['Before stats',Button({label:'Count stats',onClick:()=>count.update(n=>n+1)}),Text({get children(){return `${({...item}).name} state ${count()}`;}}),'After stats'];
  };
  return View({children:[
    Button({label:'Refresh content props',onClick:()=>updated.set(true)}),
    Button({label:'Remove renderer host',onClick:()=>visible.set(false)}),
    View({get children(){return visible()?ChatToolCalls({get calls(){return [{key:'stable',name:updated()?'Updated':'Original'}];},renderStats:stats}):null;}}),
    Markdown({get children(){return '```\n'+(updated()?'updated':'original')+'\n```';},components:{code:props=>'Scalar '+({...props}).code.trim()}}),
    Text({get children(){return `Made ${made()} Disposed ${disposed()}`;}})
  ]});
});
"#,
    )?;
    app.wait_for("Before stats")?;
    app.wait_for("After stats")?;
    app.wait_for("Scalar original")?;
    app.press("Count stats")?;
    app.wait_for("Original state 1")?;
    app.press("Refresh content props")?;
    app.wait_for("Updated state 1")?;
    app.wait_for("Scalar updated")?;
    app.wait_for("Made 1 Disposed 0")?;
    let texts = app.screen().texts();
    assert!(
        texts.iter().position(|s| *s == "Before stats")
            < texts.iter().position(|s| *s == "After stats")
    );
    app.press("Remove renderer host")?;
    app.wait_for("Made 1 Disposed 1")
}
