#![cfg(not(target_arch = "wasm32"))]
use nsh_core::platform::{Idiom, Os};
use nsh_engine::{Bundle, EngineConfig};
use nsh_testing::Headless;

#[test]
fn javascript_transform_syntax_inline_renderers_and_code_languages_use_upstream_shapes()
-> Result<(), String> {
    let source = r#"
import {mount, signal, View, Text} from 'nsh';
import {Markdown, Button} from 'astryx-nsh/native';
const BRAND=Symbol.for('@astryxdesign/core/MarkdownPluginEntry');
function plugin(definition) {
  Object.freeze(definition);
  return Object.freeze({name:definition.name,apiVersion:1,[BRAND]:Object.freeze({kind:'@astryxdesign/core/MarkdownPluginEntry',apiVersion:1,definition})});
}
mount(()=>{
  const name=signal('Ada'), highlighted=signal(false);
  const transform=plugin({name:'greeting',apiVersion:1,transform(ast,context){
    if(context.display!=='block'||!context.isFinal||typeof context.report!=='function') throw Error('bad context');
    if(context[Symbol.for('@astryxdesign/core/markdown/protocol/transform-plugin-name/v1')]!=='greeting') throw Error('missing plugin ownership');
    if(context[Symbol.for('@astryxdesign/core/markdown/protocol/transform-has-renderer/v1')]('missing')!==false) throw Error('bad renderer ownership');
    if(context[Symbol.for('@astryxdesign/core/markdown/protocol/transform-source-unchanged/v1')]!==true) throw Error('bad source ownership');
    const visit=node=>({...node,...(node.type==='text'?{value:node.value.replace('Hello','Greeting')}:{}),...(node.children?{children:node.children.map(visit)}:{})});
    return visit(ast);
  }});
  const mention=plugin({name:'mention',apiVersion:1,parseKey:'mention/v1',syntax:{inline:[{
    startsWith:['@['],maxSpan:40,tokenize(input){
      const end=input.source.indexOf(']',input.offset)+1;
      if(!end||end>input.end)return {status:'no-match'};
      return {status:'match',end,node:{type:'extension',plugin:'mention',name:'user',display:'inline',data:{name:input.source.slice(input.offset+2,end-1)}}};
    }
  }]},renderers:{user:{render:props=>Text({children:`Token user:${props.node.data.name}`}),toText:node=>node.data.name}}});
  const inline={pattern:/@(?<name>\w+)(optional)?/dg,getEndIndex:(text,match)=>{if(match[2]!==undefined||match.indices[2]!==undefined||match.indices.groups.name[0]!==match.index+1)throw Error('match array lost optional groups or indices');return match.index+match[0].length;},render:(match,key)=>Text({children:`Inline ${match.groups.name}:${typeof key}`})};
  const grammar={name:'Grammar',identifiers:['grammar'],fileExtensions:[],fileNames:[],painter(){return {kind:'grammar',grammar:{patterns:[{type:'keyword',regex:/let\b/},{type:'number',regex:/\d+/}],defaultType:'plain'}};}};
  const language={name:'Custom',identifiers:['custom'],fileExtensions:[],fileNames:[],painter(){return {kind:'tokenize',tokenize(code,name){if(code==='let x'&&name==='Custom')highlighted.set(true);return [{type:'keyword',start:0,end:3}];}}}};
  return View({children:[
    Button({label:'Change mention',onClick:()=>name.set('Lin')}),
    Markdown({get children(){return `# Topic\n\nHello @${name()} and @[Bea]\n\n\`@Code\`\n\n\`\`\`custom\nlet x\n\`\`\``;},plugins:[transform,mention],inlinePlugins:[inline],codeLanguages:[grammar,language]}),
    Text({get children(){return highlighted()?'Tokenizer ran':'Tokenizer waiting';}})
  ]});
});
"#;
    let mut config = EngineConfig::new(Bundle::source(source.to_owned()));
    config.environment.os = Os::Android;
    config.environment.idiom = Idiom::Phone;
    config.ui_sets = vec![astryx_nsh::registry()];
    let mut app = Headless::start(config).map_err(|e| e.to_string())?;
    app.wait_for("Inline Ada:string")?;
    assert!(
        app.screen()
            .texts()
            .iter()
            .any(|text| text.contains("Greeting"))
    );
    app.wait_for("Inline Ada:string")?;
    app.wait_for("Token user:Bea")?;
    app.wait_for("Tokenizer ran")?;
    assert!(app.screen().shows("@Code"));
    assert!(!app.screen().shows("Inline Code:string"));
    app.press("Change mention")?;
    app.wait_for("Inline Lin:string")?;
    assert!(!app.screen().shows("Inline Ada:string"));
    Ok(())
}

#[test]
fn source_lines_renderer_payloads_and_heading_permalink_copy_follow_plugins() -> Result<(), String>
{
    let source = r#"
import {mount, View, Text} from 'nsh';
import {Markdown} from 'astryx-nsh/native';
const BRAND=Symbol.for('@astryxdesign/core/MarkdownPluginEntry');
function plugin(definition) {
  Object.freeze(definition);
  return Object.freeze({name:definition.name,apiVersion:1,[BRAND]:Object.freeze({kind:'@astryxdesign/core/MarkdownPluginEntry',apiVersion:1,definition})});
}
const lines=plugin({name:'source-lines',apiVersion:1,transform:root=>root,[Symbol('MarkdownSourceLines')]:true});
const headings=plugin({name:'heading-links',apiVersion:1,transform:root=>root,[Symbol.for('@astryxdesign/core/MarkdownHeadingLinksConfig')]:{headingIdPrefix:'document',permalinkBaseUrl:'https://example.com/guide'}});
const stamp=(kind,props)=>Text({children:`${kind}:${props.sourceLines?.start}-${props.sourceLines?.end}`});
mount(()=>View({children:[
  Markdown({children:'# One\n\n```rust\nlet x\n```\n\n---\n\n![Alt](https://example.com/img.png)\n\n$$\nx\n$$\n\nInline $y$',plugins:[lines,headings],components:{
    code:props=>stamp(`Code ${props.language} ${props.code}`,props),
    hr:props=>stamp('Rule',props),
    image:props=>stamp(`Image ${props.alt}`,props),
    math:props=>props.display==='block'?stamp(`Math ${props.value}`,props):Text({children:`Inline math sourceLines:${String(props.sourceLines)}`})
  }}),
  Markdown({children:'```\nplain\n```',components:{code:props=>Text({children:`Absent props:${props.language===undefined&&props.sourceLines===undefined&&!Object.hasOwn(props,'sourceLines')}`})}})
]}));
"#;
    let mut config = EngineConfig::new(Bundle::source(source.to_owned()));
    config.environment.os = Os::MacOs;
    config.environment.idiom = Idiom::Desktop;
    config.ui_sets = vec![astryx_nsh::registry()];
    let mut app = Headless::start(config).map_err(|error| error.to_string())?;
    app.wait_for("text:Code rust let x:3-5")?;
    app.wait_for("text:Rule:7-7")?;
    app.wait_for("text:Image Alt:9-9")?;
    app.wait_for("text:Math x:11-13")?;
    app.wait_for("text:Inline math sourceLines:undefined")?;
    app.wait_for("text:Absent props:true")?;
    app.press("Copy link to One")?;
    assert_eq!(
        app.screen().clipboard(),
        Some("https://example.com/guide#document--one")
    );
    Ok(())
}

#[test]
fn only_the_current_preparation_can_publish_a_document_or_plugin_error() -> Result<(), String> {
    let source = r#"
import {mount, signal, View, Text} from 'nsh';
import {Markdown, Button} from 'astryx-nsh/native';
const kind = '@astryxdesign/core/MarkdownPluginEntry';
mount(() => {
  const source = signal('Old success'), started = signal(''), errors = signal(0);
  const pending = [];
  const definition = Object.freeze({name:'delayed', apiVersion:1, transform(ast, context) {
    if (context.source === 'Current failure') throw Error('current failure');
    started.set(context.source);
    return new Promise((resolve, reject) => {
      pending.push(() => context.source === 'Old success' ? resolve(ast) : reject(Error('old failure')));
    });
  }});
  const plugin = Object.freeze({name:definition.name, apiVersion:1,
    [Symbol.for(kind)]:Object.freeze({kind, apiVersion:1, definition})});
  return View({children:[
    Markdown({get children(){return source();}, get plugins(){return source() === 'Plain' ? [] : [plugin];},
      onPluginError:() => errors.update(n => n + 1)}),
    Text({get children(){return 'Started: ' + started();}}),
    Text({get children(){return 'Errors: ' + errors();}}),
    Button({label:'Next plugin', onClick:() => source.set('Old failure')}),
    Button({label:'Use plain', onClick:() => source.set('Plain')}),
    Button({label:'Finish old work', onClick:() => pending.splice(0).forEach(finish => finish())}),
    Button({label:'Fail current input', onClick:() => source.set('Current failure')})
  ]});
});
"#;
    let mut config = EngineConfig::new(Bundle::source(source.to_owned()));
    config.ui_sets = vec![astryx_nsh::registry()];
    let mut app = Headless::start(config).map_err(|error| error.to_string())?;
    app.wait_for("text:Started: Old success")?;
    app.press("Next plugin")?;
    app.wait_for("text:Started: Old failure")?;
    app.press("Use plain")?;
    app.wait_for("text:Plain")?;
    app.press("Finish old work")?;
    assert!(app.idle(std::time::Duration::from_millis(100))?);
    assert!(app.screen().shows("Plain"));
    assert!(app.screen().shows("Errors: 0"));
    app.press("Fail current input")?;
    app.wait_for("text:Current failure")?;
    app.wait_for("text:Errors: 1")
}

#[test]
fn outline_helpers_project_root_headings_after_synchronous_transforms() -> Result<(), String> {
    let source = r#"
import {mount, Text, View} from 'nsh';
import {parseOutlineFromMarkdown, useOutlineFromMarkdown} from 'astryx-nsh/native';
const brand=Symbol.for('@astryxdesign/core/MarkdownPluginEntry');
const definition=Object.freeze({name:'heading-links',apiVersion:1,
  transform(root, context) {
    if (context.isFinal !== false) throw Error('expected streaming transform');
    return {...root, children:[...root.children, {type:'heading',depth:3,children:[{type:'text',value:'Added'}]}]};
  },
  [Symbol.for('@astryxdesign/core/MarkdownHeadingLinksConfig')]:{headingIdPrefix:'docs',permalinkBaseUrl:''}});
const plugin=Object.freeze({name:definition.name,apiVersion:1,[brand]:Object.freeze({kind:'@astryxdesign/core/MarkdownPluginEntry',apiVersion:1,definition})});
const source='> # Setup\n\n# **Setup**\n\n## Setup\n\n```\n# hidden\n```\n\n# !!!';
const list=items=>items.map(i=>i.id+'|'+i.label+'|'+i.level).join(',');
mount(()=>View({children:[
  Text({children:list(parseOutlineFromMarkdown(source))}),
  Text({children:list(useOutlineFromMarkdown(source,{plugins:[plugin],isFinal:false}))})
]}));
"#;
    let mut config = EngineConfig::new(Bundle::source(source.to_owned()));
    config.ui_sets = vec![astryx_nsh::registry()];
    let mut app = Headless::start(config).map_err(|error| error.to_string())?;
    app.wait_for("text:setup|Setup|1,setup-1|Setup|2,section|!!!|1")?;
    app.wait_for(
        "text:docs--setup-1|Setup|1,docs--setup-2|Setup|2,docs--section|!!!|1,docs--added|Added|3",
    )?;
    Ok(())
}
