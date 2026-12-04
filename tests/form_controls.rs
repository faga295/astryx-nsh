#![cfg(not(target_arch = "wasm32"))]
use nsh_engine::{Bundle, EngineConfig};
use nsh_testing::Headless;

fn app(source: &str) -> Result<Headless, String> {
    let mut config = EngineConfig::new(Bundle::source(source.to_owned()));
    config.ui_sets = vec![astryx_nsh::registry()];
    Headless::start(config).map_err(|err| err.to_string())
}

#[test]
fn entry_composition_controlled_changes_clear_and_cancellation() -> Result<(), String> {
    let mut a = app(r#"
    import {mount, View, Text, signal} from 'nsh';
    import {TextInput} from 'astryx-nsh/native';
    mount(()=>{
        const value=signal(''), submitted=signal(''), actions=signal(0);
        return View({children:[
            TextInput({label:'Search projects',type:'search',htmlName:'q',hasClear:true,
                get value(){return value()},onChange(v,e){
                    if(e.target.value!==v || e.target.name!=='q')throw Error('incorrect target');
                    e.preventDefault();value.set(v)
                },changeAction(){actions.update(n=>n+1)},onEnter(){submitted.set(value())}}),
            Text({get children(){return 'Query='+value()+'; submitted='+submitted()+'; actions='+actions()}})
        ]})
    });
    "#)?;
    let input = "role:search[Search projects]";
    a.wait_for(input)?;
    a.compose(input, "ni")?;
    assert!(a.screen().shows("Query=; submitted=; actions=0"));
    a.type_text(input, "你")?;
    a.wait_for("Query=你; submitted=; actions=0")?;
    a.submit(input)?;
    a.wait_for("Query=你; submitted=你; actions=0")?;
    a.press("role:button[Clear Search projects]")?;
    a.wait_for("Query=; submitted=你; actions=0")
}

#[test]
fn textarea_counts_graphemes_separately_from_utf16_edit_limit() -> Result<(), String> {
    let mut a = app(r#"
    import {mount, View, Text,signal} from 'nsh';
    import {TextArea} from 'astryx-nsh/native';
    mount(()=>{const value=signal('');return View({children:[
        TextArea({label:'Notes',placeholder:'Draft',maxLength:1,htmlMaxLength:5,get value(){return value()},
            onChange(v){value.set(v)},onPaste(e){if(e.clipboardData.getData('text/plain')!==e.text)throw Error('clipboard snapshot');
                if(e.text==='cancel' && e.clipboardData.files[0]?.bytes[0]===42)e.preventDefault()}}),
        Text({get children(){return 'Stored='+value()}})
    ]})});
    "#)?;
    a.wait_for("0/1")?;
    let input = "role:textbox[Notes]";
    let mut paste = nsh_core::PasteEvent::default();
    paste.text = "cancel".into();
    paste.files.push(nsh_core::PastedFile::new(
        "a.bin",
        "application/octet-stream",
        vec![42],
    ));
    a.paste(input, &paste)?;
    assert_eq!(a.screen().input_text(input)?, Some(""));
    paste.files.clear();
    paste.text = "🇨🇳a!".into();
    a.paste(input, &paste)?;
    a.wait_for("Stored=🇨🇳a")?;
    a.wait_for("2/1")?;
    assert_eq!(a.screen().input_text(input)?, Some("🇨🇳a"));
    a.type_text(input, "x")?;
    assert_eq!(a.screen().input_text(input)?, Some("🇨🇳a"));
    Ok(())
}

#[test]
fn selector_filters_sections_selects_by_keyboard_and_clears_to_null() -> Result<(), String> {
    let mut a = app(r#"
    import {mount,View,Text,signal} from 'nsh';
    import {Selector} from 'astryx-nsh/native';
    mount(()=>{const selected=signal(null);return View({children:[
      Selector({label:'Team',hasSearch:true,hasClear:true,searchPlaceholder:'Filter teams',
        options:['Design',{type:'divider'},{type:'section',title:'Engineering',options:[
          {value:'web',label:'Web',description:'Browser experience'},
          {value:'mobile',label:'Mobile',disabled:true}]}],
        get value(){return selected()},onChange(v){selected.set(v)}}),
      Text({get children(){return 'Selected='+(selected()===null?'none':selected())}})
    ]})});
    "#)?;
    let trigger = "role:button[Team]";
    a.wait_for(trigger)?;
    a.press(trigger)?;
    a.wait_for("Engineering")?;
    a.type_text("role:combobox[Search options]", "we")?;
    a.wait_for_gone("text:Design", std::time::Duration::from_secs(3))?;
    a.press_key("return")?;
    a.wait_for("role:listbox[Team]")?;
    a.press_key("down")?;
    a.press_key("return")?;
    a.wait_for("Selected=web")?;
    a.wait_for_gone("role:listbox[Team]", std::time::Duration::from_secs(3))?;
    a.press("role:button[Clear Team]")?;
    a.wait_for("Selected=none")
}

#[test]
fn optimistic_inputs_settle_back_to_the_owner_value() -> Result<(), String> {
    let mut app = app(r#"
    import {mount, View, Text, signal} from 'nsh';
    import {Button, TextInput, Selector} from 'astryx-nsh/native';
    mount(() => {
        const completions = [];
        const changes = signal('');
        const hold = () => new Promise(resolve => completions.push(resolve));
        return View({children: [
            TextInput({label:'Draft', value:'', changeAction:hold}),
            Selector({label:'Choose', options:['One','Two'], value:'One',
                onChange(value){ changes.set(value) },
                changeAction(value){ if(changes() !== value) throw Error('callback order'); return hold() }}),
            Button({label:'Finish',onClick(){for(const resolve of completions.splice(0)) resolve()}}),
            Text({get children(){return 'Change='+changes()}})
        ]});
    });
    "#)?;
    let input = "role:textbox[Draft]";
    app.wait_for(input)?;
    app.type_text(input, "draft")?;
    assert_eq!(app.screen().input_text(input)?, Some("draft"));
    app.press("role:button[Finish]")?;
    assert_eq!(app.screen().input_text(input)?, Some(""));
    app.press("role:combobox[Choose]")?;
    app.press("role:option[Two]")?;
    app.wait_for("Change=Two")?;
    app.wait_for("text:Two")?;
    app.press("role:button[Finish]")?;
    app.wait_for("text:One")
}
