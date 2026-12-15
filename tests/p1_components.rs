#![cfg(not(target_arch = "wasm32"))]

use nsh_core::platform::{Idiom, Os};
use nsh_engine::{Bundle, EngineConfig};
use nsh_testing::Headless;

fn app(source: &str, os: Os) -> Result<Headless, String> {
    let mut config = EngineConfig::new(Bundle::source(source.to_owned()));
    config.ui_sets = vec![astryx_nsh::registry()];
    config.environment.os = os;
    config.environment.idiom = Idiom::Desktop;
    Headless::start(config).map_err(|e| e.to_string())
}

#[test]
fn overflow_menu_uses_controlled_visibility_and_restores_keyboard_focus() -> Result<(), String> {
    let mut app = app(
        r#"
import {mount, View, Text, signal} from 'nsh';
import {MoreMenu} from 'astryx-nsh/native';
mount(() => {
  const open = signal(false), last = signal('Ready');
  return View({children: [
    MoreMenu({label: 'File actions', get isMenuOpen() {return open()}, onOpenChange: next => open.set(next),
      items: [{label: 'Rename', onClick: () => last.set('Renamed')}, {label: 'Copy', onClick: () => last.set('Copied')}] }),
    Text({get children() {return last()}})
  ]});
});
"#,
        Os::MacOs,
    )?;
    let trigger = "role:button[File actions]";
    app.wait_for(trigger)?;
    app.press_key("tab")?;
    app.press_key("up")?;
    app.wait_for("role:menuitem[Copy]")?;
    app.press_key("return")?;
    app.wait_for("Copied")?;
    app.press_key("down")?;
    app.wait_for("role:menuitem[Rename]")?;
    app.press_key("escape")?;
    assert!(!app.screen().shows("role:menuitem[Rename]"));
    Ok(())
}

#[test]
fn shortcut_names_follow_the_host_and_update_after_rebinding() -> Result<(), String> {
    for (os, modifier) in [(Os::MacOs, "Command"), (Os::Windows, "Control")] {
        let mut app = app(
            r#"
import {mount, View, signal} from 'nsh';
import {Kbd, Button} from 'astryx-nsh/native';
mount(() => {
  const keys = signal('mod+plus');
  return View({children: [Kbd({get keys(){return keys()}}),
    Button({label: 'Rebind', onClick: () => keys.set(' shift + Return ')})]});
});
"#,
            os,
        )?;
        app.wait_for(&format!("role:image[{modifier} + Plus]"))?;
        app.press("role:button[Rebind]")?;
        app.wait_for("role:image[Shift + Enter]")?;
    }
    Ok(())
}

#[test]
fn switch_requests_boolean_changes_and_keeps_the_controlled_value() -> Result<(), String> {
    let mut app = app(
        r#"
import {mount, Text, View, signal} from 'nsh';
import {Switch} from 'astryx-nsh/native';
mount(()=>{
  const requests = signal(0), checked = signal(false);
  return View({children: [
    Switch({label:'Sync',get value(){return checked()}, onChange:(next,e)=>{
      if(e.target.checked===next){requests.set(requests()+1); if(requests()>1) checked.set(next)}
    }}),
    Text({get children(){return 'Requests '+requests()}})
  ]});
});
"#,
        Os::MacOs,
    )?;
    let toggle = "role:switch[Sync]";
    app.wait_for(toggle)?;
    app.press_key("tab")?;
    app.press_key("space")?;
    app.wait_for("Requests 1")?;
    assert_eq!(
        app.screen().accessibility(Some(toggle))?.unwrap().checked,
        Some(nsh_core::Checked::False)
    );
    app.press_key("space")?;
    app.wait_for("Requests 2")?;
    assert_eq!(
        app.screen().accessibility(Some(toggle))?.unwrap().checked,
        Some(nsh_core::Checked::True)
    );
    Ok(())
}

#[test]
fn responsive_grid_caps_columns_and_sizes_implicit_rows() -> Result<(), String> {
    let mut app = app(
        r#"
import {mount,View} from 'nsh';
import {Grid,GridSpan} from 'astryx-nsh/native';
mount(()=>Grid({width:300,columns:{minWidth:60,max:2},rowHeight:32,columnGap:2,children:[
  View({testID:'first'}),View({testID:'second'}),GridSpan({columns:'full',testID:'wide',children:'Foot'})
]}));
"#,
        Os::MacOs,
    )?;
    app.wait_for("Foot")?;
    let screen = app.screen();
    let bounds = |id: &str| {
        screen
            .layout(id)?
            .map(|l| l.bounds)
            .ok_or_else(|| format!("Missing {id}"))
    };
    let first = bounds("id:first")?;
    let second = bounds("id:second")?;
    let wide = bounds("id:wide")?;
    assert_eq!(first.origin.y, second.origin.y);
    assert_eq!(first.size.height.0, 32.);
    assert!((first.size.width.0 - 146.).abs() < 1.);
    assert_eq!(wide.size.width.0, 300.);
    assert!(wide.origin.y > first.origin.y);
    Ok(())
}

#[test]
fn grouped_disclosures_replace_the_open_value_and_standalone_starts_open() -> Result<(), String> {
    let mut app = app(
        r#"
import { mount, signal, Text, View } from 'nsh';
import { Collapsible, CollapsibleGroup } from 'astryx-nsh/native';
mount(() => {
  const selected = signal('first');
  const item = (value, trigger) => Collapsible({value, trigger, children: Text({children:value+' content'})});
  return View({children: [
    CollapsibleGroup({get value(){return selected()}, onChange:next=>selected.set(next), children:[item('first','First'), item('second','Second')]}),
    Collapsible({trigger:'Standalone',children:'Standalone content'})
  ]});
});
"#,
        Os::MacOs,
    )?;
    app.wait_for("Standalone content")?;
    app.wait_for("first content")?;
    app.press_key("tab")?;
    app.press_key("tab")?;
    app.press_key("space")?;
    app.wait_for("second content")?;
    assert_eq!(
        app.screen()
            .accessibility(Some("role:button[First]"))?
            .unwrap()
            .expanded,
        Some(false)
    );
    app.press("role:button[Second]")?;
    assert_eq!(
        app.screen()
            .accessibility(Some("role:button[Second]"))?
            .unwrap()
            .expanded,
        Some(false)
    );
    Ok(())
}

#[test]
fn overlay_obeys_the_owner_and_info_tip_pins_then_dismisses() -> Result<(), String> {
    let mut app = app(
        r#"
import { mount, signal, View } from 'nsh';
import { Button, Overlay, InfoTip } from 'astryx-nsh/native';
mount(() => {
  const open = signal(false);
  return View({children:[
    Overlay({get isOpen(){return open()}, content:'Review annotation', children:'Photo'}),
    Button({label:'Annotate',onClick:()=>open.set(!open())}),
    InfoTip({label:'About review', content:'Visible to editors'})
  ]});
});
"#,
        Os::MacOs,
    )?;
    app.wait_for("Photo")?;
    assert!(
        app.screen().accessibility(Some("text:Review annotation"))?.is_none(),
        "Controlled Overlay with isOpen=false keeps surface mounted & accessibility-hidden"
    );
    app.press("role:button[Annotate]")?;
    app.wait_for("Review annotation")?;
    assert!(
        app.screen().accessibility(Some("text:Review annotation"))?.is_some(),
        "Controlled Overlay with isOpen=true exposes content"
    );
    app.press("role:button[Annotate]")?;
    app.wait(std::time::Duration::from_millis(60))?;
    assert!(
        app.screen().accessibility(Some("text:Review annotation"))?.is_none(),
        "Controlled Overlay back to isOpen=false hides content from accessibility"
    );
    let tip = "role:button[About review]";
    app.press(tip)?;
    app.wait_for("Visible to editors")?;
    assert_eq!(
        app.screen().accessibility(Some(tip))?.unwrap().expanded,
        Some(true)
    );
    app.press_key("escape")?;
    assert_eq!(
        app.screen().accessibility(Some(tip))?.unwrap().expanded,
        Some(false)
    );
    Ok(())
}

#[test]
fn interactive_cards_keep_nested_actions_independent() -> Result<(), String> {
    let mut app = app(
        r#"
import {mount, signal, Text, View} from 'nsh';
import {Button, ClickableCard, SelectableCard} from 'astryx-nsh/native';
mount(() => {
  const selected = signal(false), presses = signal(0), inner = signal(0);
  return View({children:[
    ClickableCard({label:'Outer',onClick:()=>presses.set(presses()+1),
      children:Button({label:'Inner',onClick:()=>inner.set(inner()+1)})}),
    SelectableCard({label:'Subscribe',get isSelected(){return selected()},onChange:next=>selected.set(next),children:'Weekly report'}),
    SelectableCard({label:'Locked',isDisabled:true,isSelected:true,onChange:()=>presses.set(99)}),
    Text({get children(){return 'Counts '+presses()+'/'+inner()}})
  ]});
});
"#,
        Os::MacOs,
    )?;
    app.wait_for("Counts 0/0")?;
    app.press_key("tab")?;
    app.press_key("return")?;
    app.wait_for("Counts 1/0")?;
    app.press_key("tab")?;
    app.press_key("return")?;
    app.wait_for("Counts 1/1")?;
    app.press_key("tab")?;
    app.press_key("space")?;
    let selection = "role:checkbox[Subscribe]";
    assert_eq!(
        app.screen()
            .accessibility(Some(selection))?
            .unwrap()
            .checked,
        Some(nsh_core::Checked::True)
    );
    // Disabled SelectableCard retains its Tab stop (DisabledTabStop::Focusable) with
    // an explicit "Disabled" accessibility description and blocks activation.
    let locked_a11y = app
        .screen()
        .accessibility(Some("role:checkbox[Locked]"))?
        .unwrap();
    assert!(
        locked_a11y.disabled
            || locked_a11y
                .description
                .as_deref()
                .is_some_and(|d| d.contains("Disabled")),
        "Locked SelectableCard should expose disabled status, got {locked_a11y:?}"
    );
    app.press_key("tab")?;
    app.press_key("space")?;
    app.wait_for("Counts 1/1")?;
    Ok(())
}

#[test]
fn radio_list_arrows_skip_disabled_choices_and_wrap() -> Result<(), String> {
    let mut app = app(
        r#"
import { mount, signal } from 'nsh';
import { RadioList, RadioListItem } from 'astryx-nsh/native';
mount(() => {
  const value=signal('email');
  return RadioList({label:'Delivery',get value(){return value()},onChange:next=>value.set(next),children:[
    RadioListItem({value:'email',label:'Email'}),
    RadioListItem({value:'fax',label:'Fax',isDisabled:true}),
    RadioListItem({value:'sms',label:'Text message'})
  ]});
});
"#,
        Os::MacOs,
    )?;
    app.wait_for("role:radiogroup[Delivery]")?;
    app.press_key("tab")?;
    app.press_key("right")?;
    assert_eq!(
        app.screen()
            .accessibility(Some("role:radio[Text message]"))?
            .unwrap()
            .checked,
        Some(nsh_core::Checked::True)
    );
    app.press_key("right")?;
    assert_eq!(
        app.screen()
            .accessibility(Some("role:radio[Email]"))?
            .unwrap()
            .checked,
        Some(nsh_core::Checked::True)
    );
    Ok(())
}

#[test]
fn previews_open_on_focus_and_request_dismissal_when_controlled() -> Result<(), String> {
    let mut app = app(
        r#"
import {mount,View,signal} from 'nsh';
import {Tooltip,HoverCard,Button} from 'astryx-nsh/native';
mount(()=>{
  const open=signal(false);
  return View({children:[
    Tooltip({content:'Tooltip text',children:Button({label:'First'})}),
    HoverCard({label:'Details',content:'Preview contents',get isOpen(){return open()},
      onOpenChange:next=>open.set(next),children:Button({label:'Second'})})
  ]});
});
"#,
        Os::MacOs,
    )?;
    app.wait_for("role:button[First]")?;
    app.press_key("tab")?;
    app.wait_for("Tooltip text")?;
    app.press_key("escape")?;
    app.wait_for_gone("Tooltip text", std::time::Duration::from_secs(2))?;
    app.press_key("tab")?;
    app.wait_for("role:dialog[Details]")?;
    app.press_key("escape")?;
    app.wait_for_gone("Preview contents", std::time::Duration::from_secs(2))?;
    Ok(())
}

#[test]
fn file_input_delivers_a_readable_file_and_clear_returns_null() -> Result<(), String> {
    use nsh_core::{ImageData, picker::PickedFile};
    let mut app = app(
        r#"
import {mount,signal,View,Text} from 'nsh';
import {FileInput} from 'astryx-nsh/native';
mount(()=>{
  const file=signal(null), contents=signal('Waiting');
  return View({children:[
    FileInput({label:'Attachment',get value(){return file()},accept:'.txt',onChange:async next=>{
      file.set(next); contents.set(next ? next.name+' '+next.size+' '+await next.text() : 'Cleared')
    }}),
    Text({get children(){return contents()}})
  ]});
});
"#,
        Os::MacOs,
    )?;
    app.answer_picks_myself();
    app.wait_for("role:button[Attachment]")?;
    app.press("role:button[Attachment]")?;
    app.answer_pick(vec![PickedFile::new(
        "report.txt",
        "text/plain",
        ImageData::new(b"Ready".to_vec()),
    )])?;
    app.wait_for("report.txt 5 Ready")?;
    app.press("role:button[Clear Attachment]")?;
    app.wait_for("Cleared")?;
    app.press("role:button[Attachment]")?;
    app.answer_pick(vec![PickedFile::new(
        "other.png",
        "image/png",
        ImageData::new(vec![1, 2]),
    )])?;
    app.wait_for("other.png · File type not accepted")?;
    Ok(())
}

#[test]
fn milestones_use_the_same_scale_as_the_formatted_value() -> Result<(), String> {
    let mut app = app(
        r#"
import {mount,signal,View} from 'nsh';
import {ProgressBar,Button} from 'astryx-nsh/native';
mount(()=>{
  const busy=signal(false);
  return View({children:[
    ProgressBar({label:'Transfer',value:9,max:8,hasValueLabel:true,formatValueLabel:(v,m)=>v+' of '+m,
      marks:[{value:4,label:'Halfway'}],get isIndeterminate(){return busy()}}),
    Button({label:'Restart',onClick:()=>busy.set(true)})
  ]});
});
"#,
        Os::MacOs,
    )?;
    app.wait_for("8 of 8")?;
    app.wait_for("role:image[Halfway]")?;
    app.press("role:button[Restart]")?;
    assert!(!app.screen().shows("role:image[Halfway]"));
    assert!(!app.screen().shows("8 of 8"));
    Ok(())
}

#[test]
fn action_groups_share_one_tab_stop_and_skip_disabled_buttons() -> Result<(), String> {
    let mut app = app(
        r#"
import { mount, View, Text, signal } from 'nsh';
import { ButtonGroup, Button } from 'astryx-nsh/native';
mount(() => {
  const result = signal('');
  const item = (label, isDisabled = false) => Button({label, isDisabled, onClick: () => result.set(label + ' activated')});
  return View({children: [
    ButtonGroup({label: 'Edit', children: [item('First'), item('Middle', true), item('Last')]}),
    item('Outside'), Text({get children(){return result()}})
  ]});
});
"#,
        Os::MacOs,
    )?;
    app.wait_for("role:button[First]")?;
    app.press_key("tab")?;
    app.press_key("right")?;
    app.press_key("space")?;
    app.wait_for("Last activated")?;
    app.press_key("home")?;
    app.press_key("space")?;
    app.wait_for("First activated")?;
    app.press_key("tab")?;
    app.press_key("space")?;
    app.wait_for("Outside activated")?;
    Ok(())
}

#[test]
fn form_layout_shadows_defaults_and_exempts_binary_answers() -> Result<(), String> {
    let mut app = app(
        r#"
import {mount} from 'nsh';
import { FormLayout, TextInput, Switch } from 'astryx-nsh/native';
mount(() => FormLayout({direction:'horizontal-labels', defaultOptionality:'required', children:[
    TextInput({label:'Name', value:''}),
    TextInput({label:'Handle', value:'', isOptional:true}),
    Switch({label:'Updates', value:false}),
    FormLayout({children:TextInput({label:'Inner', value:'', isRequired:true})})
]}));
"#,
        Os::MacOs,
    )?;
    app.wait_for("role:textbox[Name]")?;
    app.wait_for("role:textbox[Handle · Optional]")?;
    app.wait_for("role:textbox[Inner · Required]")?;
    let screen = app.screen();
    let name = screen.accessibility(Some("role:textbox[Name]"))?.unwrap();
    assert_eq!(name.description.as_deref(), Some("Required"));
    let toggle = screen.accessibility(Some("role:switch[Updates]"))?.unwrap();
    assert!(!toggle.description.unwrap_or_default().contains("Required"));
    Ok(())
}

#[test]
fn toggle_click_cancellation_and_group_deselection() -> Result<(), String> {
    let mut app = app(
        r#"
import {mount, View, Text, signal} from 'nsh';
import {ToggleButton, ToggleButtonGroup} from 'astryx-nsh/native';
mount(() => {
  const checks = signal(0), bold = signal(false), selected = signal('left');
  return View({children:[
    ToggleButton({label:'Bold',get isPressed(){return bold()},
      onClick:e=>{checks.set(checks()+1);if(checks()===1)e.preventDefault()},
      onPressedChange:(next,e)=>{if(!e.defaultPrevented)bold.set(next)}}),
    ToggleButtonGroup({label:'Align',get value(){return selected()},onChange:v=>selected.set(v),
      children:[ToggleButton({label:'Left',value:'left'}),ToggleButton({label:'Right',value:'right'})]}),
    Text({get children(){return String(selected())}})
  ]});
});
"#,
        Os::MacOs,
    )?;
    let bold = "role:button[Bold]";
    app.wait_for(bold)?;
    app.press(bold)?;
    assert_eq!(
        app.screen().accessibility(Some(bold))?.unwrap().pressed,
        Some(nsh_core::Checked::False)
    );
    app.press(bold)?;
    assert_eq!(
        app.screen().accessibility(Some(bold))?.unwrap().pressed,
        Some(nsh_core::Checked::True)
    );
    app.press("role:button[Left]")?;
    app.wait_for("null")?;
    app.press("role:button[Right]")?;
    app.wait_for("right")?;
    Ok(())
}

#[test]
fn breadcrumbs_mark_the_last_link_and_prefer_the_sibling_menu() -> Result<(), String> {
    let mut app = app(
        r#"
import { mount } from 'nsh';
import { Breadcrumbs, BreadcrumbItem } from 'astryx-nsh/native';
mount(()=>Breadcrumbs({children:[
    BreadcrumbItem({href:'/', children:'Home'}),
    BreadcrumbItem({href:'/ignored', menu:[{label:'Other project'}], children:'Projects'}),
    BreadcrumbItem({href:'/here', children:'Editor'})
]}));
"#,
        Os::MacOs,
    )?;
    app.wait_for("role:navigation[Breadcrumb]")?;
    let screen = app.screen();
    assert_eq!(
        screen.accessibility_state("role:link[Editor]")?.current,
        Some(nsh_core::AccessibilityCurrent::Page)
    );
    assert_eq!(screen.accessibility_state("role:link[Home]")?.current, None);
    app.press("role:button[Projects]")?;
    app.wait_for("role:menuitem[Other project]")?;
    Ok(())
}

#[test]
fn number_draft_clamps_on_commit_reports_fraction_and_steps_from_bounds() -> Result<(), String> {
    let mut app = app(
        r#"
import { mount, Text, View, signal } from 'nsh';
import { NumberInput } from 'astryx-nsh/native';
mount(()=>{
  const number=signal(null), report=signal('');
  return View({children:[
    NumberInput({label:'Copies', get value(){return number()}, min:2, max:12, isIntegerOnly:true, hasClear:true,
      hasNumberSteppers:true, onChange:n=>number.set(n), onEntryErrorChange:e=>report.set(e?.kind || 'valid')}),
    Text({get children(){return 'committed '+number()}}), Text({get children(){return report()}})
  ]});
});
"#,
        Os::MacOs,
    )?;
    let input = "role:spinbutton[Copies]";
    app.wait_for(input)?;
    app.type_text(input, "1.5")?;
    app.press_key("return")?;
    app.wait_for("fractional")?;
    app.wait_for("committed null")?;
    app.clear(input)?;
    app.type_text(input, "999")?;
    app.press_key("return")?;
    app.wait_for("committed 12")?;
    app.press("role:button[Decrement Copies]")?;
    app.wait_for("committed 11")?;
    app.press("role:button[Clear Copies]")?;
    app.wait_for("committed null")?;
    Ok(())
}

#[test]
fn required_drawer_waits_for_an_explicit_action() -> Result<(), String> {
    let mut app = app(
        r#"
import {mount, View, signal} from 'nsh';
import {Button, Drawer} from 'astryx-nsh/native';
mount(()=>{
    const open = signal(true);
    return View({children:[Button({label:'Launch',onClick:()=>open.set(true)}),
        Drawer({label:'Confirm setup',purpose:'required',get isOpen(){return open()},onOpenChange:n=>open.set(n),
        children:Button({label:'Done',onClick:()=>open.set(false)})})]});
});
"#,
        Os::MacOs,
    )?;
    app.wait_for("role:button[Done]")?;
    app.press_key("escape")?;
    app.wait_for("role:button[Done]")?;
    app.press("role:button[Done]")?;
    app.wait_for_gone("Done", std::time::Duration::from_secs(2))?;
    app.press("role:button[Launch]")?;
    app.wait_for("role:button[Done]")?;
    Ok(())
}

#[test]
fn bulk_toolbar_exposes_full_count_and_clears_external_selection() -> Result<(), String> {
    let mut app = app(
        r#"
import {mount, View, Text, signal} from 'nsh';
import {TableSelectionToolbar} from 'astryx-nsh/native';
mount(()=>{
 const count=signal(3);
 return View({children:[TableSelectionToolbar({get selection(){return {hasSelection:count()>0,selectedCount:count(),clearSelection:()=>count.set(0)}},
   renderSelectionLabel:n=>'Selected rows '+n}),Text({get children(){return 'Total '+count()}})]});
});
"#,
        Os::MacOs,
    )?;
    app.wait_for("role:toolbar[Bulk actions]")?;
    app.wait_for("Selected rows 3")?;
    app.press("role:button[Unselect All]")?;
    app.wait_for("Total 0")?;
    assert!(!app.screen().matches("role:toolbar[Bulk actions]")?);
    Ok(())
}

#[test]
fn typeahead_preserves_result_identity_and_rejects_obsolete_search_replies() -> Result<(), String> {
    let mut app = app(
        r#"
import {mount, View, Text, signal} from 'nsh';
import {Typeahead} from 'astryx-nsh/native';
mount(()=>{
 const selected=signal(null), calls=signal(''), item={id:'2',label:'Two',extra:'original'};
 let old;
 const source={bootstrap(){return []},search(query,ctx){
    if(query==='a') return new Promise(resolve=>{old=resolve});
    if(query==='ab'){old?.([{id:'late',label:'Old result'}]);ctx.update([item]);}
    return [item];
 }};
 return View({children:[Typeahead({label:'Find project',searchSource:source,debounceMs:0,get value(){return selected()},
   onChange:n=>{selected.set(n);calls.set(n===item?'Original object':n===null?'Cleared':'Wrong object')}}),
   Text({get children(){return calls()}})]});
});
"#,
        Os::MacOs,
    )?;
    let input = "role:combobox[Find project]";
    app.wait_for(input)?;
    app.type_text(input, "a")?;
    app.type_text(input, "b")?;
    app.wait_for("role:option[Two]")?;
    assert!(!app.screen().matches("role:option[Old result]")?);
    app.press_key("return")?;
    app.wait_for("Original object")?;
    app.press("role:button[Clear Find project]")?;
    app.wait_for("Cleared")?;
    Ok(())
}

#[test]
fn toast_reports_the_dismissal_reason_once_per_timer_key() -> Result<(), String> {
    let mut app = app(
        r#"
import {mount, Text, View, signal} from 'nsh';
import {Button, Toast} from 'astryx-nsh/native';
mount(()=>{
 const timeout=signal(false), received=signal('');
 return View({children:[Button({label:'Restart',onClick:()=>timeout.set(true)}),
 Toast({type:'info',body:'Changes saved',get isAutoHide(){return timeout()},autoHideDuration:20,gestureDirection:1,
   get timerKey(){return timeout()?'second':'first'},onDismiss:r=>received.set(received()+' '+r)}),
 Text({get children(){return 'Reasons'+received()}})]});
});
"#,
        Os::MacOs,
    )?;
    app.wait_for("Changes saved")?;
    app.press("role:button[Dismiss notification]")?;
    app.wait_for("Reasons manual")?;
    app.press("role:button[Dismiss notification]")?;
    app.press("role:button[Restart]")?;
    app.wait_for("Reasons manual auto")?;
    Ok(())
}

#[test]
fn palette_groups_results_and_runs_the_highlighted_command() -> Result<(), String> {
    let mut app = app(
        r#"
import {mount, Text, View, signal} from 'nsh';
import {CommandPalette} from 'astryx-nsh/native';
mount(()=>{
 const open=signal(true), result=signal(''), group={group:'Files'};
 const items=[{id:'help',label:'Help'},{id:'save',label:'Save',auxiliaryData:group},{id:'open',label:'Open',auxiliaryData:group}];
 return View({children:[CommandPalette({get isOpen(){return open()},onOpenChange:n=>open.set(n),searchSource:{bootstrap:()=>items,search:()=>items},
   renderItem:(item,selected)=>item.label+(selected?' selected':' command'), onValueChange:v=>result.set(v)}),
 Text({get children(){return 'ran '+result()}})]});
});
"#,
        Os::MacOs,
    )?;
    app.wait_for("Save command")?;
    app.wait_for("role:group[Files]")?;
    app.press("role:combobox[Search commands]")?;
    app.press_key("down")?;
    app.press_key("down")?;
    app.press_key("return")?;
    app.wait_for("ran open")?;
    assert!(!app.screen().matches("role:option")?);
    Ok(())
}

#[test]
fn multi_selector_filters_bulk_changes_and_reports_created_values() -> Result<(), String> {
    let mut app = app(
        r#"
import {mount, signal, Text, View} from 'nsh';
import {MultiSelector} from 'astryx-nsh/native';
mount(() => {
  const value=signal(['Locked']), change=signal('');
  return View({children:[
    MultiSelector({label:'Teams',options:[{value:'Locked',disabled:true},'Design','Development','Sales'],get value(){return value()},
      hasSearch:true,hasCreate:true,hasSelectAll:true,onChange:(next,detail)=>{value.set(next); change.set((detail?.type||'select')+' '+next.join(','))}}),
    Text({get children(){return change()}})
  ]});
});
"#,
        Os::MacOs,
    )?;
    app.wait_for("role:combobox[Teams]")?;
    app.press("role:combobox[Teams]")?;
    app.wait_for("role:option[Sales]")?;
    app.type_text("role:combobox[Search]", "De")?;
    app.press("role:option[Select all]")?;
    app.wait_for("select Locked,Design,Development")?;
    assert!(!app.screen().matches("role:option[Sales]")?);
    app.press("role:option[Select all]")?;
    app.wait_for("select Locked")?;
    app.press("role:option[Create “De”]")?;
    app.wait_for("create Locked,De")?;
    app.wait_for("role:option[Sales]")?;
    Ok(())
}

#[test]
fn timestamps_resolve_named_zones_dst_and_epoch_units() -> Result<(), String> {
    let mut app = app(
        r#"
import {mount,View} from 'nsh';
import {Timestamp} from 'astryx-nsh/native';
mount(()=>View({children:[
  Timestamp({value:'2026-03-08T09:59:59Z',timezoneID:'America/Los_Angeles',format:'system_date_time'}),
  Timestamp({value:'2026-03-08T10:00:00Z',timezoneID:'America/Los_Angeles',format:'system_date_time'}),
  Timestamp({value:1700000000,timezoneID:'Asia/Shanghai',format:'system_time'}),
  Timestamp({value:1700000000000,format:'unix_seconds'}),
  Timestamp({value:'2026-01-25T12:00:00Z',timezoneID:'UTC',format:'date_long'}),
  Timestamp({value:'invalid',format:'date'})
]}));
"#,
        Os::MacOs,
    )?;
    for reading in [
        "2026-03-08 01:59:59",
        "2026-03-08 03:00:00",
        "06:13:20",
        "1700000000",
        "January 25, 2026",
    ] {
        app.wait_for(reading)?;
    }
    Ok(())
}

#[test]
fn overflow_list_reports_original_indexes_then_empty_after_growing() -> Result<(), String> {
    let mut app = app(
        r#"
import {mount, Text, View, signal} from 'nsh';
import {OverflowList,Button} from 'astryx-nsh/native';
mount(()=>{
  const cap=signal(2),log=signal('waiting');
  return View({children:[OverflowList({get maxVisibleItems(){return cap()},collapseFrom:'start',
    children:['one','two','three','four'], overflowRenderer:items=>'hidden '+items.length,
    onOverflowChange:items=>log.set('indices '+JSON.stringify(items.map(x=>x.index)))}),
    Button({label:'Grow',onClick:()=>cap.set(4)}),
    Text({get children(){return log()}})]});
});
"#,
        Os::MacOs,
    )?;
    app.wait_for("indices [0,1]")?;
    app.wait_for("hidden 2")?;
    app.press("role:button[Grow]")?;
    app.wait_for("indices []")?;
    Ok(())
}

#[test]
fn tokenizer_returns_original_items_and_supports_custom_remove_and_creation() -> Result<(), String>
{
    let mut app = app(
        r#"
import {mount,View,Text,signal} from 'nsh';
import {Tokenizer,Button} from 'astryx-nsh/native';
mount(()=>{
 const saved={id:'design-team',label:'Design'}, values=signal([]), last=signal('');
 return View({children:[
   Tokenizer({label:'Tags',get value(){return values()},searchSource:{bootstrap:()=>[saved],search:()=>[]},debounceMs:0,
     hasEntriesOnFocus:true,hasCreate:true,maxEntries:1,
     renderToken:(item,remove)=>Button({label:'Remove tag '+item.label,onClick:()=>remove()}),
     onChange:(next,change)=>{values.set(next);last.set(change.type+' '+change.item.label+' '+(change.item===saved))}}),
   Text({get children(){return last()}})
 ]});
});
"#,
        Os::MacOs,
    )?;
    let input = "role:combobox[Tags]";
    app.wait_for(input)?;
    app.press_key("tab")?;
    app.wait_for("role:option[Design]")?;
    app.press_key("return")?;
    app.wait_for("add Design true")?;
    app.press("role:button[Remove tag Design]")?;
    app.wait_for("remove Design true")?;
    app.type_text(input, "New")?;
    app.wait_for(r#"role:option[Create "New"]"#)?;
    app.press_key("return")?;
    app.wait_for("create New false")?;
    Ok(())
}

#[test]
fn tokenizer_focus_choices_keep_the_next_loaded_row_until_the_last_pick() -> Result<(), String> {
    let mut app = app(
        r#"
import {mount, View, Text, signal} from 'nsh';
import {Tokenizer} from 'astryx-nsh/native';
mount(() => {
    const selected = signal([]), trace = signal('');
    const log = value => trace.update(old => old + ' ' + value);
    const source = {
        bootstrap() { log('load'); return ['Maple','Oak','Pine'].map(id => ({id,label:id})); },
        search() { return []; },
        cancel() { log('cancel'); }
    };
    return View({children: [
        Tokenizer({label:'Trees', get value(){ return selected(); }, searchSource:source,
            presentation:'popover', hasEntriesOnFocus:true, onChange(items, change) {
                log(change.item.id);
                selected.set(items);
            }}),
        Text({get children() { return 'Trace' + trace(); }})
    ]});
});
"#,
        Os::MacOs,
    )?;
    app.wait_for("role:combobox[Trees]")?;
    app.press_key("tab")?;
    app.wait_for("role:option[Oak]")?;
    app.press("role:option[Oak]")?;
    app.wait_for("text:Trace load Oak cancel")?;
    app.press_key("return")?;
    app.wait_for("text:Trace load Oak cancel Pine cancel")?;
    app.press_key("return")?;
    app.wait_for("text:Trace load Oak cancel Pine cancel cancel Maple cancel cancel")
}

#[test]
fn source_replacement_keeps_the_highlight_and_reloads_on_reopen() -> Result<(), String> {
    let mut app = app(
        r#"
import {mount, View, Text, signal} from 'nsh';
import {BaseTypeahead} from 'astryx-nsh/native';
mount(() => {
    const other = signal(false), reads = signal(''), chosen = signal('');
    const directory = name => ({search(){ return []; }, bootstrap(){
        reads.update(log => log + name);
        return ['One','Two'].map(id => ({id, label:name + id}));
    }});
    const a = directory('A'), b = directory('B');
    return View({children:[
        View({onMouseEnter:()=>other.set(true), children:Text({children:'Replace source'})}),
        BaseTypeahead({label:'People', value:null, hasEntriesOnFocus:true,
            get searchSource(){return other() ? b : a;}, onChange:item=>chosen.set(item.label)}),
        Text({get children(){ return 'Reads ' + reads(); }}),
        Text({get children(){ return 'Chosen ' + chosen(); }})
    ]});
});
"#,
        Os::MacOs,
    )?;
    let field = "role:combobox[People]";
    app.wait_for(field)?;
    app.type_text(field, "")?;
    app.wait_for("role:option[ATwo]")?;
    app.press_key("end")?;
    app.hover("text:Replace source")?;
    app.wait_for("text:Reads A")?;
    app.press_key("return")?;
    app.wait_for("text:Chosen ATwo")?;
    app.press_key("down")?;
    app.wait_for("role:option[BOne]")?;
    app.wait_for("text:Reads AB")
}

#[test]
fn tokenizer_reloads_external_commits_only_while_the_focus_list_is_open() -> Result<(), String> {
    let mut app = app(
        r#"
import {mount, View, Text, signal} from 'nsh';
import {Tokenizer} from 'astryx-nsh/native';
mount(() => {
    const alice = {id:'a', label:'Alice'}, bob = {id:'b', label:'Bob'};
    const value = signal([alice]), calls = signal(0);
    const source = {search(){return [];}, bootstrap(){
        calls.update(n => n + 1);
        return [alice,bob,{id:'reply',label:'Read ' + calls()}];
    }};
    const commit = item => View({onMouseEnter:() => value.set([item]),children:Text({children:'Choose ' + item.label})});
    return View({children:[commit(alice),commit(bob),
        Tokenizer({label:'Members', get value(){return value();}, searchSource:source,
            hasEntriesOnFocus:true, presentation:'popover'}),
        Text({get children(){return 'Calls ' + calls();}})
    ]});
});
"#,
        Os::MacOs,
    )?;
    app.wait_for("role:combobox[Members]")?;
    app.type_text("role:combobox[Members]", "")?;
    app.wait_for("role:option[Read 1]")?;
    app.hover("text:Choose Bob")?;
    app.wait_for("role:option[Read 2]")?;
    app.wait_for("role:option[Alice]")?;
    assert!(!app.screen().matches("role:option[Bob]")?);
    app.press_key("escape")?;
    app.hover("text:Choose Alice")?;
    app.wait_for("text:Calls 2")?;
    assert!(!app.screen().matches("role:listbox")?);
    app.press_key("down")?;
    app.wait_for("role:option[Read 3]")
}

#[test]
fn side_nav_collapse_preserves_accessible_icon_destinations() -> Result<(), String> {
    let mut app = app(
        r#"
import {mount} from 'nsh';
import {SideNav,SideNavSection,SideNavItem} from 'astryx-nsh/native';
mount(()=>SideNav({collapsible:true, children:SideNavSection({title:'Browse',children:[
  SideNavItem({label:'Inbox',isSelected:true,href:'/inbox',icon:'home'}),
  SideNavItem({label:'Archives',href:'/archive'})]})}));
"#,
        Os::MacOs,
    )?;
    app.wait_for("role:link[Archives]")?;
    app.press("role:button[Collapse navigation]")?;
    app.wait_for("role:button[Expand navigation]")?;
    app.wait_for("role:link[Inbox]")?;
    assert!(!app.screen().matches("role:link[Archives]")?);
    app.press("role:button[Expand navigation]")?;
    app.wait_for("role:link[Archives]")?;
    Ok(())
}

#[test]
fn data_tables_preserve_column_order_and_supply_the_original_record() -> Result<(), String> {
    let mut app = app(
        r#"
import {mount,View,Text,signal} from 'nsh';
import {Table,Button} from 'astryx-nsh/native';
mount(()=>{
  const row={id:'a',title:'Alpha',extra:{stage:4}}, items=signal([row]), keyObserved=signal('');
  return View({children:[Table({label:'Projects',idKey:r=>{keyObserved.set(r===row?'Original key read':'Wrong key');return r.id},get data(){return items()},emptyState:'No projects',
      columns:[{key:'title',header:'Title'},{key:'extra',header:'Stage',renderCell:r=>r===row?'Stage '+r.extra.stage:'Lost identity'}]}),
    Text({get children(){return keyObserved()}}), Button({label:'Clear',onClick:()=>items.set([])})]});
});
"#,
        Os::MacOs,
    )?;
    app.wait_for("role:table[Projects]")?;
    app.wait_for("Original key read")?;
    app.wait_for("Alpha")?;
    app.wait_for("Stage 4")?;
    app.press("role:button[Clear]")?;
    app.wait_for("No projects")?;
    assert!(!app.screen().shows("Stage 4"));
    Ok(())
}

#[test]
fn power_search_adds_edits_and_clears_only_editable_filters() -> Result<(), String> {
    let mut app = app(
        r#"
import {mount,Text,View,signal} from 'nsh';
import {PowerSearch} from 'astryx-nsh/native';
mount(()=>{
 const filters=signal([{field:'state',operator:'open',value:{type:'empty'},isReadOnly:true}]), last=signal('');
 const config={name:'records',fields:[{key:'state',label:'State',operators:[{key:'open',label:'is open',value:{type:'empty'}}]},
 {key:'name',label:'Name',operators:[{key:'matches',label:'matches',value:{type:'string'}}]}]};
 return View({children:[PowerSearch({label:'Filter records',config,get filters(){return filters()},
 onChange:(next,change,index)=>{filters.set(next);last.set((change+' '+index+' '+next.length+' '+(next[index]?.value?.value||'')).trim())}}),Text({get children(){return last()}})]});
});
"#,
        Os::MacOs,
    )?;
    app.wait_for("role:combobox[Filter records]")?;
    app.type_text("role:combobox[Filter records]", "Name")?;
    app.wait_for("role:option[Name]")?;
    app.press_key("return")?;
    app.wait_for("role:textbox[Value]")?;
    app.type_text("role:textbox[Value]", "alpha")?;
    app.press("role:button[Apply]")?;
    app.wait_for("add 1 2 alpha")?;
    app.press("role:button[Name: matches alpha]")?;
    app.wait_for("role:textbox[Value]")?;
    app.type_text("role:textbox[Value]", "beta")?;
    app.press("role:button[Apply]")?;
    app.wait_for("edit 1 2 alphabeta")?;
    app.press("role:button[Clear all]")?;
    app.wait_for("State: is open")?;
    app.wait_for("remove 1 1")?;
    Ok(())
}

#[test]
fn search_handles_open_close_focus_and_detach() -> Result<(), String> {
    let mut app = app(
        r#"
import {mount,View,Text,signal} from 'nsh';
import {Button,Tokenizer,Typeahead,PowerSearch} from 'astryx-nsh/native';
const single={current:null},power={current:null};
let multi=null;
const source={bootstrap:()=>[{id:'a',label:'Answer'}],search:()=>[]};
mount(()=>{
 const visible=signal(true), status=signal('Ready');
 return View({children:[
  Typeahead({label:'Single',searchSource:source,handleRef:single,hasEntriesOnFocus:true,debounceMs:0}),
  Tokenizer({label:'Multi',value:[],searchSource:source,handleRef:h=>multi=h,hasEntriesOnFocus:true,debounceMs:0}),
  View({get children(){return visible() ? PowerSearch({label:'Filters',filters:[],config:{name:'records',fields:[]},
    handleRef:power,onFocus:()=>status.set('Power focused'),onBlur:()=>status.set('Power blurred')}) : null}}),
  Button({label:'Open single',onClick:()=>single.current.open()}),
  Button({label:'Close single',onClick:()=>single.current.close()}),
  Button({label:'Open multi',onClick:()=>multi.open()}),
  Button({label:'Close multi',onClick:()=>multi.close()}),
  Button({label:'Focus power',onClick:()=>power.current.focusTypeahead()}),
  Button({label:'Blur power',onClick:()=>power.current.blurTypeahead()}),
  Button({label:'Unmount power',onClick:()=>visible.set(false)}),
  Button({label:'Inspect ref',onClick:()=>status.set(power.current === null ? 'Detached' : 'Still attached')}),
  Text({get children(){return status()}})]});
});
"#,
        Os::MacOs,
    )?;
    app.wait_for("role:button[Open single]")?;
    for kind in ["single", "multi"] {
        app.press(&format!("role:button[Open {kind}]"))?;
        app.wait_for("role:option[Answer]")?;
        app.press(&format!("role:button[Close {kind}]"))?;
        app.wait_until(
            "suggestions to close",
            std::time::Duration::from_secs(2),
            |s| !s.shows("role:option[Answer]"),
        )?;
    }
    app.press("role:button[Focus power]")?;
    app.wait_for("Power focused")?;
    app.press("role:button[Blur power]")?;
    app.wait_for("Power blurred")?;
    app.press("role:button[Unmount power]")?;
    app.press("role:button[Inspect ref]")?;
    app.wait_for("Detached")?;
    Ok(())
}

#[test]
fn power_search_renders_saved_values_with_the_upstream_label_budget() -> Result<(), String> {
    let mut app = app(
        r#"
import {mount} from 'nsh';
import {PowerSearch} from 'astryx-nsh/native';
const operators = ['string','string_list','nested','empty'].map(type => ({key:type,label:'is',value:{type}}));
const filters = [
    {field:'state',operator:'string',value:{type:'string',value:'👩‍💻'.repeat(14)}},
    {field:'state',operator:'string_list',value:{type:'string_list',value:['long item one','long item two']}},
    {field:'state',operator:'nested',value:{type:'nested',value:[{},{}]}},
    {field:'state',operator:'retired',value:{type:'string',value:'obsolete'}},
    {field:'deleted',operator:'empty',value:{type:'empty'}}
];
mount(() => PowerSearch({config:{name:'test',fields:[{key:'state',label:'State',operators}]},filters,maxTokenLength:12}));
"#,
        Os::MacOs,
    )?;
    for label in [
        format!("State: is {}...", "👩‍💻".repeat(10)),
        "State: is 2 items".into(),
        "State: is 2 filters".into(),
        "State".into(),
        "deleted".into(),
    ] {
        app.wait_for(&format!("role:button[{label}]"))?;
    }
    Ok(())
}

#[test]
fn table_pagination_keeps_js_identity_holes_and_page_coercion() -> Result<(), String> {
    let mut app = app(
        r#"
import {mount,Text} from 'nsh';
import {paginateData} from 'astryx-nsh/native';
const row = { id: 42 }, data = [0,1,,row,4,5,6,7,8,9,10];
const page = paginateData(data, 2.8, 2.1);
const correct = page.length === 2 && !(0 in page) && page[1] === row &&
  paginateData(data, -2, 0)[0] === 0 && paginateData(data, NaN, Infinity).length === 10 &&
  paginateData(data, 2000, 10).length === 0;
mount(() => Text({children:correct ? 'Page verified' : 'Invalid slice'}));
"#,
        Os::MacOs,
    )?;
    app.wait_for("Page verified")?;
    Ok(())
}

#[test]
fn table_pager_shows_distinct_landmarks_and_reports_controlled_page_changes() -> Result<(), String>
{
    let mut app = app(
        r#"
import {mount,View,Text,signal} from 'nsh';
import {Table,paginateData,useTablePagination,Button} from 'astryx-nsh/native';
mount(()=>{
 const page=signal(1), requested=signal(1), mode=signal('both');
 const rows=[{id:'one'},{id:'two'},{id:'three'}];
 return View({children:[
   Table({label:'Rows',columns:[{key:'id'}],get data(){return paginateData(rows,page(),1)},
     get plugins(){return {controls:useTablePagination({page:page(),onPageChange:n=>requested.set(n),
       totalItems:mode()==='cursor' ? undefined : 3,hasMore:true,pageSize:0,label:'Results',
       position:mode()==='cursor' ? 'below' : 'both',variant:mode()==='cursor' ? 'compact' : 'pages'})}}}),
   Text({get children(){return 'Requested '+requested()}}),
   Button({label:'Apply',onClick:()=>page.set(requested())}),
   Button({label:'Cursor',onClick:()=>mode.set('cursor')})]});
});
"#,
        Os::MacOs,
    )?;
    app.wait_for("role:navigation[Results (top)]")?;
    app.wait_for("role:navigation[Results (bottom)]")?;
    app.press("role:navigation[Results (bottom)] >> role:button[Go to page 3]")?;
    app.wait_for("Requested 3")?;
    app.wait_for("one")?;
    app.press("role:button[Apply]")?;
    app.wait_for("three")?;
    app.press("role:button[Cursor]")?;
    app.wait_for("role:navigation[Results]")?;
    app.press("role:button[Go to next page]")?;
    app.wait_for("Requested 4")?;
    Ok(())
}

#[test]
fn table_row_numbers_follow_the_view_or_an_explicit_record_order() -> Result<(), String> {
    let mut app = app(
        r#"
import {mount,View,signal} from 'nsh';
import {Button,Table,useTableRowIndex} from 'astryx-nsh/native';
const rows = [{id:'alpha'},{id:'beta'},{id:'gamma'}];
mount(()=>{
 const mode = signal(0);
 const plugin = () => useTableRowIndex(mode() === 0 ? {label:'Ordinal',startFrom:30} :
    {data:rows,label:'Ordinal',startFrom:30,...(mode()===2 ? {getRowKey:r=>r.id} : {})});
 return View({children:[
   Table({get data(){return mode()===2 ? [{id:'gamma'}] : [rows[2]]},columns:[{key:'id'}],
     get plugins(){return {numbers:plugin()}}}),
   Button({label:'Reference order',onClick:()=>mode.set(1)}),
   Button({label:'Key order',onClick:()=>mode.set(2)})]});
});
"#,
        Os::MacOs,
    )?;
    app.wait_for("Ordinal")?;
    app.wait_for("30")?;
    app.press("role:button[Reference order]")?;
    app.wait_for("32")?;
    app.press("role:button[Key order]")?;
    app.wait_for("32")?;
    Ok(())
}

#[test]
fn table_context_in_an_embedded_registry_updates_scalar_content() -> Result<(), String> {
    let mut app = app(
        r#"
import {mount, signal, View} from 'nsh';
import {Button, TableContext, TableContextProvider} from 'astryx-nsh/native';
mount(() => {
  const density = signal('compact');
  return View({children: [
    Button({label: 'Change density', onClick: () => density.set('spacious')}),
    TableContextProvider({
      get value() {
        return {density: density(), dividers: 'none', isStriped: false,
          hasHover: true, verticalAlign: 'top', textOverflow: 'wrap'};
      },
      get children() {
        return TableContext({children: value => 'Appearance ' + value.density});
      }
    })
  ]});
});
"#,
        Os::MacOs,
    )?;
    app.wait_for("text:Appearance compact")?;
    app.press("role:button[Change density]")?;
    app.wait_for("text:Appearance spacious")?;
    assert!(!app.screen().shows("text:Appearance compact"));
    Ok(())
}

#[test]
fn table_context_action_getters_resolve_on_each_call_and_keep_the_original_items()
-> Result<(), String> {
    let mut app = app(
        r#"
import {mount,Text} from 'nsh';
import {resolveContextActions} from 'astryx-nsh/native';
const action={id:'edit',label:'Edit',onSelect:()=>42}, actions=[action];
let calls=0;
const getter=()=> (++calls === 1 ? [] : actions);
const pass=resolveContextActions(undefined).length === 0 && resolveContextActions(actions) === actions &&
  resolveContextActions(getter).length === 0 && resolveContextActions(getter) === actions && calls === 2;
mount(()=>Text({children:pass ? 'Resolved' : 'Invalid actions'}));
"#,
        Os::MacOs,
    )?;
    app.wait_for("Resolved")?;
    Ok(())
}

#[test]
fn mixed_column_floors_and_proportions_match_upstream() {
    use astryx_nsh::{
        ProportionalWidthOptions, ResolvedColumnSize, TableColumn, pixel, proportional,
        resolve_column_widths,
    };
    let make = |key: &str, width| TableColumn {
        key: key.to_owned().into(),
        width,
        ..Default::default()
    };
    let cols = [
        make("fixed", Some(pixel(80.))),
        make(
            "larger",
            Some(proportional(
                Some(3.),
                Some(ProportionalWidthOptions {
                    min_width: Some(300.),
                }),
            )),
        ),
        make("flex", None),
    ];
    let resolved = resolve_column_widths(&cols);
    assert_eq!(resolved.table_min_width, 480.);
    let width = |key: &str| {
        resolved
            .columns
            .get(&nsh_core::prelude::SharedString::from(key.to_owned()))
            .copied()
            .unwrap()
    };
    assert_eq!(
        width("larger").width,
        Some(ResolvedColumnSize::Percent(75.))
    );
    assert_eq!(width("flex").min_width, 60.);
    assert_eq!(width("fixed").width, Some(ResolvedColumnSize::Pixels(80.)));
    assert_eq!(resolve_column_widths(&[]).table_min_width, 0.);
}

#[test]
fn table_column_utilities_match_the_widths_used_by_the_component() -> Result<(), String> {
    let mut app = app(
        r#"
import {mount,Text} from 'nsh';
import {DEFAULT_MIN_COLUMN_WIDTH, pixel, proportional, generateColumns} from 'astryx-nsh/native';
const cols=generateColumns([{emoji:'🚀🚀🚀🚀🚀🚀🚀🚀',date:new Date(0)}]);
const values=[DEFAULT_MIN_COLUMN_WIDTH, pixel(80).value,proportional().value,proportional().minWidth,
    proportional(2,{minWidth:95}).minWidth,cols[0].header,cols[0].width.value,cols[0].width.minWidth,cols[1].width.minWidth];
mount(()=>Text({children:values.join('|')}));
"#,
        Os::MacOs,
    )?;
    app.wait_for("120|80|1|120|95|Emoji|3|128|60")?;
    Ok(())
}

#[test]
fn power_search_token_and_editor_overrides_receive_and_return_complete_filters()
-> Result<(), String> {
    let mut app = app(
        r#"
import {mount,signal,Text,View} from 'nsh';
import {Button,PowerSearch} from 'astryx-nsh/native';
const config={name:'demo',fields:[{key:'name',label:'Name',operators:[{key:'eq',label:'is',value:{type:'string'}}]}]};
const first={field:'name',operator:'eq',value:{type:'string',value:'old'}};
mount(()=>{
 const filters=signal([first]), result=signal('Ready');
 const components={string:{
   Token:({filter,onClick,maxLength})=>Button({label:'Edit '+filter.value.value+' '+maxLength,onClick}),
   Editor:({mode,filter,onSave})=>View({children:[
     Button({label:mode+' custom filter',onClick:()=>onSave({...filter,value:{type:'string',value:'new'}})}),
     Button({label:'Delete custom filter',onClick:()=>onSave(null)})]})
 }};
 return View({children:[PowerSearch({config,components,maxTokenLength:24,get filters(){return filters()},
   onChange:(next,kind,index)=>{filters.set(next);result.set(kind+' '+index)}}),Text({get children(){return result()}})]});
});
"#,
        Os::MacOs,
    )?;
    app.wait_for("role:button[Edit old 24]")?;
    app.press("role:button[Edit old 24]")?;
    app.wait_for("role:button[edit custom filter]")?;
    app.press("role:button[edit custom filter]")?;
    app.wait_for("role:button[Edit new 24]")?;
    app.press("role:button[Edit new 24]")?;
    app.press("role:button[Delete custom filter]")?;
    app.wait_for("remove 0")?;
    Ok(())
}

#[test]
fn power_search_preserves_photos_for_existing_and_new_entities() -> Result<(), String> {
    let mut app = app(
        r#"
import {mount,signal,Text,View} from 'nsh';
import {PowerSearch} from 'astryx-nsh/native';
const bob={id:'b',label:'Bob',auxiliaryData:{photo:'bob.png'}};
const config={name:'people',fields:[{key:'user',label:'Owner',operators:[{key:'in',label:'in',
  value:{type:'entity_list',searchSource:{entries:[bob],bootstrap(){return this.entries},search(){return this.entries}},renderItem:i=>'Profile '+i.label}}]}]};
const first={field:'user',operator:'in',value:{type:'entity_list',value:[{id:'a',label:'Ann',photo:'ann.png'}]}};
mount(()=>{
  const filters=signal([first]), result=signal('Ready');
  return View({children:[PowerSearch({config,get filters(){return filters()},onChange:f=>{
    filters.set(f); result.set(f[0].value.value.map(v=>v.photo).join(' / '))}}),Text({get children(){return result()}})]});
});
"#,
        Os::MacOs,
    )?;
    let step = |name: &str, result: Result<(), String>| result.map_err(|e| format!("{name}: {e}"));
    step("mount", app.wait_for("role:button[Owner: in Ann]"))?;
    step("open", app.press("role:button[Owner: in Ann]"))?;
    step("values", app.wait_for("role:combobox[Values]"))?;
    step("search", app.type_text("role:combobox[Values]", "B"))?;
    step("render", app.wait_for("Profile Bob"))?;
    step("pick", app.press("role:option[Bob]"))?;
    step("save", app.press("role:button[Apply]"))?;
    step("output", app.wait_for("ann.png / bob.png"))?;
    Ok(())
}

#[test]
fn power_search_edits_nested_groups_and_deletes_saved_filters() -> Result<(), String> {
    let mut app = app(
        r#"
import {mount,signal,Text,View} from 'nsh';
import {PowerSearch} from 'astryx-nsh/native';
const config={name:'filters',fields:[
  {key:'name',label:'Name',operators:[{key:'is',label:'is',value:{type:'string'}}]},
  {key:'group',label:'Group',operators:[{key:'all',label:'all',value:{type:'nested'}}]}]};
const group = value => ({field:'group',operator:'all',value:{type:'nested',value}});
mount(()=>{
  const filters=signal([group([group([{field:'name',operator:'is',value:{type:'string',value:'old'}}])])]), result=signal('Ready');
  return View({children:[PowerSearch({config,get filters(){return filters()},onChange:(f,kind,index)=>{
     filters.set(f); result.set(kind==='remove'?'Removed '+index:'Nested value '+f[0].value.value[0].value.value[0].value.value); }}),
     Text({get children(){return result()}})]});
});
"#,
        Os::MacOs,
    )?;
    let token = "role:button[Group: all 1 filter]";
    app.wait_for(token)?;
    app.press(token)?;
    app.wait_for("role:textbox[Value]")?;
    app.type_text("role:textbox[Value]", "er")?;
    app.press("role:button[Apply]")?;
    app.wait_for("Nested value older")?;
    app.press(token)?;
    app.press("role:button[Delete]")?;
    app.wait_for("Removed 0")?;
    app.wait_for_gone(token, std::time::Duration::from_secs(2))?;
    Ok(())
}

#[test]
fn power_search_commits_ranges_at_each_days_local_midnight() -> Result<(), String> {
    let mut app = app(
        r#"
import {mount, Text, View, signal} from 'nsh';
import {PowerSearch} from 'astryx-nsh/native';
mount(() => {
 const result = signal(''), filters = signal([]);
 const config = {name:'logs',fields:[{key:'when',label:'Created',operators:[{key:'between',value:{type:'date_range'}}]}]};
 return View({children:[PowerSearch({label:'Filter logs',config,timezoneID:'America/Los_Angeles',get filters(){return filters()},
   onChange:(items)=>{filters.set(items);const range=items[0].value.value;result.set(range.start.unixSeconds+' to '+range.end.unixSeconds)}}),
   Text({get children(){return result()}})]});
});
"#,
        Os::MacOs,
    )?;
    app.wait_for("role:combobox[Filter logs]")?;
    app.type_text("role:combobox[Filter logs]", "Created")?;
    app.wait_for("role:option[Created]")?;
    app.press_key("return")?;
    app.wait_for("role:textbox[Start date]")?;
    app.type_text("role:textbox[Start date]", "2025-03-09")?;
    app.type_text("role:textbox[End date]", "2025-03-10")?;
    app.press("role:button[Apply]")?;
    app.wait_for("1741507200 to 1741590000")?;
    Ok(())
}

#[test]
fn horizontal_switch_drags_deliver_one_change_per_release() -> Result<(), String> {
    use nsh_core::prelude::{point, px};
    use nsh_testing::DragOptions;
    let mut app = app(
        r#"
import {mount, View, Text, signal} from 'nsh';
import {Switch} from 'astryx-nsh/native';
mount(() => {
  const value=signal(false), count=signal(0);
  return View({children:[Switch({label:'Drag switch',isLabelHidden:true,width:40,get value(){return value()},
      onChange:next=>{value.set(next);count.set(count()+1)}}),
      Text({get children(){return 'Changes '+count()+' '+value()}})]});
});
"#,
        Os::MacOs,
    )?;
    let control = "role:switch[Drag switch]";
    app.wait_for(control)?;
    // Headless drag starts at the named node. Aim at the visual track just as a finger would.
    let row = app.screen().id(control)?;
    let id = app
        .screen()
        .layout_nodes()
        .into_iter()
        .find(|n| n.parent == row && n.bounds.size.width == px(40.))
        .ok_or("missing switch track")?
        .id;
    let track = format!("view:{id}");
    app.drag(&track, point(px(64.), px(0.)), DragOptions::default())?;
    app.wait_for("Changes 1 true")?;
    app.drag(&track, point(px(-64.), px(0.)), DragOptions::default())?;
    app.wait_for("Changes 2 false")?;
    Ok(())
}

#[test]
fn table_row_window_scrolls_the_complete_data_and_falls_back_for_duplicate_keys()
-> Result<(), String> {
    use nsh_core::prelude::px;
    let mut app = app(
        r#"
import {mount,View,signal} from 'nsh';
import {Table,useTableRowsVirtualization,Button} from 'astryx-nsh/native';
mount(()=>{
    const records=Array.from({length:160},(_,i)=>({id:i,label:'Record '+i}));
    const rows=signal(records);
    const virtualization=useTableRowsVirtualization({rowHeight:44,initialViewportHeight:220});
    return View({style:{height:290},children:[
        Table({label:'Windowed',idKey:'id',get data(){return rows()},columns:[{key:'label'}],virtualization}),
        Button({label:'Duplicate',onClick:()=>rows.set(records.map(x=>({...x,id:0})))})
    ]});
});
"#,
        Os::MacOs,
    )?;
    app.wait_for("text:Record 0")?;
    let mounted_records = |app: &Headless| {
        app.screen()
            .layout_nodes()
            .into_iter()
            .filter(|node| {
                node.text
                    .as_ref()
                    .is_some_and(|t| t.text.text.starts_with("Record "))
            })
            .count()
    };
    assert!(mounted_records(&app) < 160);
    for _ in 0..24 {
        if app.screen().matches("text:Record 159")? {
            break;
        }
        if let Err(error) = app.scroll("role:rowgroup", px(660.)) {
            return Err(format!("{error}; visible {:?}", app.screen().texts()));
        }
    }
    app.wait_for("text:Record 159")?;
    app.press("role:button[Duplicate]")?;
    app.wait_for("text:Record 0")?;
    assert_eq!(
        mounted_records(&app),
        160,
        "ordinary fallback mounts every row"
    );
    Ok(())
}

#[test]
fn power_search_keeps_custom_editor_values_and_uses_the_configured_formatter() -> Result<(), String>
{
    let mut app = app(
        r#"
import {mount,Text,View,signal} from 'nsh';
import {PowerSearch,Button} from 'astryx-nsh/native';
mount(()=>{
 const filters=signal([]);
 const config={name:'catalog',fields:[{key:'custom',label:'Priority',operators:[{key:'is',value:{type:'custom',
   Editor:props=>Button({label:'Choose high',onClick:()=>props.onChange('{"priority":1}')}),
   getString:json=>JSON.parse(json).priority===1?'High':'Normal'
 }}]}]};
 return View({children:[PowerSearch({label:'Project filter',config,get filters(){return filters()},
 onChange:next=>filters.set(next)}),Text({get children(){return filters()[0]?.value?.value||''}})]});
});
"#,
        Os::MacOs,
    )?;
    let search = "role:combobox[Project filter]";
    app.wait_for(search)?;
    app.type_text(search, "Priority")?;
    app.wait_for("role:option[Priority]")?;
    app.press_key("return")?;
    app.wait_for("role:button[Choose high]")?;
    app.press("role:button[Choose high]")?;
    app.press("role:button[Apply]")?;
    app.wait_for("role:button[Priority: is High]")?;
    app.wait_for("text:{\"priority\":1}")?;
    Ok(())
}

#[test]
fn tokenizer_overflow_expands_in_place_or_over_the_next_control() -> Result<(), String> {
    for mode in ["unfocusedInline", "unfocusedLayer"] {
        let mut app = app(
            &r#"
import {mount,View,Text} from 'nsh';
import {Tokenizer,TextInput} from 'astryx-nsh/native';
const tokens=Array.from({length:8},(_,i)=>({id:String(i),label:'Team '+i}));
mount(()=>View({style:{width:230},children:[
    Tokenizer({label:'Tags',value:tokens,tokenOverflowBehavior:'MODE',
        renderToken:item=>View({style:{width:75,height:32},children:Text({children:item.label})}),
        searchSource:{bootstrap:()=>[],search:()=>[]}}),
    TextInput({label:'Outside'})
]}));
"#
            .replace("MODE", mode),
            Os::MacOs,
        )?;
        let field = "role:combobox[Tags]";
        let outside = "role:textbox[Outside]";
        let position = |app: &Headless| -> Result<f32, String> {
            Ok(app
                .screen()
                .layout(outside)?
                .ok_or("Missing next field")?
                .bounds
                .origin
                .y
                .0)
        };
        app.wait_for(if mode == "unfocusedLayer" {
            "role:group[Tags]"
        } else {
            field
        })?;
        app.wait_for(if mode == "unfocusedLayer" {
            "+6 more"
        } else {
            "+7 more"
        })?;
        let closed = position(&app)?;
        app.press_key("tab")?;
        app.wait_for(field)?;
        app.wait_for("Team 7")?;
        app.type_text(field, "query")?;
        let expanded = position(&app)?;
        if mode == "unfocusedInline" {
            assert!(expanded > closed + 32., "{mode}: {closed} -> {expanded}");
        } else {
            assert!(
                (expanded - closed).abs() < 1.,
                "{mode}: {closed} -> {expanded}"
            );
        }
        app.press_key("tab")?;
        assert!((position(&app)? - closed).abs() < 1., "{mode} after blur");
    }
    Ok(())
}

#[test]
fn table_sortable_emits_changes_but_only_the_owner_can_commit_them() -> Result<(), String> {
    let mut app = app(
        r#"
import {mount,Text,View,signal} from 'nsh';
import {Table,useTableSortable,Button} from 'astryx-nsh/native';
mount(()=>{
  const pending=signal([]), committed=signal([]);
  return View({children:[
    Table({label:'Rows',columns:[{key:'a',header:'Alpha',sortable:{sortKey:'alias'}}],data:[{a:'Zed'},{a:'Ann'}],
      get plugins(){return {sorting:useTableSortable({sort:committed(),onSortChange:next=>pending.set(next),allowUnsortedState:false})}}}),
    Button({label:'Commit',onClick:()=>committed.set(pending())}),
    Text({get children(){return 'Pending '+pending().map(e=>e.sortKey+' '+e.direction).join(',')}})]});
});
"#,
        Os::MacOs,
    )?;
    let header = "role:button[Alpha]";
    app.wait_for(header)?;
    app.press(header)?;
    app.wait_for("Pending alias ascending")?;
    app.press(header)?;
    app.wait_for("Pending alias ascending")?;
    app.press("role:button[Commit]")?;
    app.press(header)?;
    app.wait_for("Pending alias descending")?;
    app.press("role:button[Commit]")?;
    app.press(header)?;
    app.wait_for("Pending alias ascending")?;
    Ok(())
}

#[test]
fn table_displays_non_json_scalars_and_sizes_only_measurable_values() -> Result<(), String> {
    let mut app = app(
        r#"
import {mount,Text,View} from 'nsh';
import {Table,generateColumns} from 'astryx-nsh/native';
const data=[{b:123456789123456789123456789n, n:Infinity, nan:NaN, d:new Date('+010000-01-01T00:00:00Z'), s:Symbol('hidden')}];
mount(()=>View({children:[Table({label:'Values',data}), Text({children:'Widths '+generateColumns(data).map(c=>c.width.minWidth).join('/')})]}));
"#,
        Os::MacOs,
    )?;
    for text in [
        "123456789123456789123456789",
        "Infinity",
        "NaN",
        "+010000-01-01T00:00:00.000Z",
        "Widths 60/64/60/60/60",
    ] {
        app.wait_for(text)?;
    }
    Ok(())
}

#[test]
fn table_displays_javascript_numbers_in_plain_or_exponential_form() {
    for (number, expected) in [
        (-0.0, "0"),
        (52.0, "52"),
        (-1.25, "-1.25"),
        (1e-6, "0.000001"),
        (1e-7, "1e-7"),
        (1e21, "1e+21"),
    ] {
        let row = astryx_nsh::TableRecord::new([("n".to_owned(), number.into())]);
        assert_eq!(row.display("n"), expected);
    }
}

#[test]
fn table_windows_columns_on_scroll_and_rejects_conflicting_capabilities() -> Result<(), String> {
    use nsh_core::prelude::{point, px};
    let mut app = app(
        r#"
import {mount,signal,View} from 'nsh';
import {Table,Button,useTableColumnsVirtualization,useTableRowsVirtualization} from 'astryx-nsh/native';
mount(()=>{
    const cols=Array.from({length:80},(_,i)=>({key:'c'+i,header:'Header '+i,width:{type:'pixel',value:80}}));
    const data=Array.from({length:80},(_,r)=>Object.fromEntries([['id',r],...cols.map((c,i)=>[c.key,'Cell '+r+'/'+i])]));
    const columns=useTableColumnsVirtualization({initialViewportWidth:240});
    const rows=useTableRowsVirtualization({rowHeight:40,initialViewportHeight:200});
    const mode=signal(0);
    return View({style:{width:240,height:320},children:[
        Table({label:'Grid',data,columns:cols,idKey:'id',get virtualization(){return mode()===0?columns:mode()===1?[rows,columns]:[columns,columns]}}),
        Button({label:'Both axes',onClick:()=>mode.set(1)}),
        Button({label:'Invalid axes',onClick:()=>mode.set(2)})
    ]});
});"#,
        Os::MacOs,
    )?;
    app.wait_for("text:Cell 0/0")?;
    assert!(!app.screen().shows("Cell 0/79"));
    assert!(
        app.screen().shows("Cell 79/0"),
        "columns alone keep all rows"
    );
    app.wheel("text:Header 1", point(px(8000.), px(0.)))?;
    app.wait_for("text:Header 79")?;
    app.wait_for("text:Cell 0/79")?;
    assert!(!app.screen().shows("Cell 0/0"));
    app.press("role:button[Both axes]")?;
    assert!(!app.screen().shows("Cell 79/79"));
    app.press("role:button[Invalid axes]")?;
    app.wait_for("text:Cell 79/79")?;
    app.wait_for("text:Cell 0/0")?;
    Ok(())
}

#[test]
fn outline_follows_markdown_targets_and_skips_missing_sections() -> Result<(), String> {
    let mut app = app(
        r#"
import {mount, View, Text, signal} from 'nsh';
import {Markdown, Outline, parseOutlineFromMarkdown} from 'astryx-nsh/native';
const md = '# Intro\n\n## Setup';
mount(() => {
  const log = signal('Ready');
  const add = tag => id => log.set(log()+' '+tag+'/'+id);
  return View({children:[
    Outline({items:[...parseOutlineFromMarkdown(md),{id:'absent',label:'Absent',level:2}],
      activeId:'intro',hasScrollOnClick:false,
      onNavigateStart:add('start'),onActiveIdChange:add('change'),onNavigateEnd:add('end')}),
    Markdown({children:md}),Text({get children(){return log()}})
  ]});
});"#,
        Os::MacOs,
    )?;
    app.wait_for("role:link[Absent]")?;
    app.press("role:link[Absent]")?;
    app.press("role:link[Setup]")?;
    app.wait_for("Ready start/setup change/setup end/setup")?;
    Ok(())
}

#[test]
fn outline_uses_the_current_id_and_lifetime_of_a_custom_panel() -> Result<(), String> {
    let mut app = app(
        r#"
import {mount, View, Text, signal} from 'nsh';
import {Button, Outline, OutlineTarget} from 'astryx-nsh/native';
mount(() => {
  const id = signal('first'), shown = signal(true), log = signal('Visited');
  return View({children:[
    Outline({items:['first','second'].map(id=>({id,label:id,level:2})), hasScrollOnClick:false,
      onNavigateEnd:id=>log.set(log()+' '+id)}),
    View({get children(){return shown() ? OutlineTarget({get id(){return id()},label:'Panel',children:'Details'}) : null}}),
    Button({label:'Rename',onClick:()=>id.set('second')}),
    Button({label:'Toggle',onClick:()=>shown.set(!shown())}),
    Text({get children(){return log()}})
  ]});
});"#,
        Os::MacOs,
    )?;
    app.wait_for("role:link[first]")?;
    app.press("role:link[first]")?;
    app.wait_for("Visited first")?;
    app.press("role:button[Rename]")?;
    app.press("role:link[first]")?;
    app.press("role:link[second]")?;
    app.wait_for("Visited first second")?;
    app.press("role:button[Toggle]")?;
    app.press("role:link[second]")?;
    app.press("role:button[Toggle]")?;
    app.press("role:link[second]")?;
    app.wait_for("Visited first second second")?;
    Ok(())
}

#[test]
fn rust_listbox_renderer_places_live_options_between_its_own_labels() -> Result<(), String> {
    use astryx_nsh::{
        BaseTypeaheadListboxMenuInfo, BaseTypeaheadMenu, CallbackProp, ContentRenderer,
        SearchSource, SearchableItem, TypeaheadListboxMenu, typeahead,
    };
    use nsh_core::prelude::*;

    #[derive(Clone, Debug, PartialEq, Props)]
    struct SearchSceneProps {}

    #[component]
    fn SearchScene(_props: SearchSceneProps, cx: Scope<NoEvent>) -> impl IntoElement {
        let source = SearchSource {
            search: CallbackProp::sync(|_| {
                vec![SearchableItem {
                    id: "pear".into(),
                    label: "Pear".into(),
                    ..Default::default()
                }]
            }),
            ..Default::default()
        };
        let selected = signal(None::<SearchableItem>);
        let width = signal(px(180.));
        let field = typeahead()
            .label("Fruit")
            .search_source(source)
            .debounce_ms(0u32)
            .menu(Some(BaseTypeaheadMenu::CustomListbox(
                TypeaheadListboxMenu {
                    listbox: None,
                    render: ContentRenderer::new(move |info: &BaseTypeaheadListboxMenuInfo| {
                        view()
                            .child(text(format!("Results for {}", info.query)))
                            .child(info.listbox.render(cx.__host(), "choices"))
                            .child(text("Choose a fruit"))
                    }),
                },
            )))
            .value(selected)
            .on_change_query(move |query: &SharedString| {
                width.set(px(if query.len() > 2 { 260. } else { 180. }));
            })
            .on_change(move |item: &Option<SearchableItem>| selected.set(item.clone()));
        view().w(move || width.get()).child(field)
    }

    let mut app = Headless::start(EngineConfig::new(
        nsh_testing::windowed_root::<SearchScene>(),
    ))
    .map_err(|err| err.to_string())?;
    app.wait_for("role:combobox[Fruit]")?;
    app.type_text("role:combobox[Fruit]", "pe")?;
    app.wait_for("text:Results for pe")?;
    app.wait_for("role:option[Pear]")?;
    app.wait_for("text:Choose a fruit")?;
    let list_width = |app: &Headless| -> Result<f32, String> {
        Ok(app
            .screen()
            .layout("role:listbox")?
            .unwrap()
            .bounds
            .size
            .width
            .0)
    };
    assert_eq!(list_width(&app)?, 180.);
    app.type_text("role:combobox[Fruit]", "ar")?;
    app.wait_for("text:Results for pear")?;
    assert_eq!(list_width(&app)?, 260.);
    app.press_key("return")?;
    app.wait_for("role:button[Pear]")?;
    Ok(())
}

#[test]
fn rust_base_field_offers_local_choices_without_fetching_short_queries() -> Result<(), String> {
    use astryx_nsh::{
        CallbackProp, SearchSource, SearchableItem, SyncCallbackProp, base_typeahead,
    };
    use nsh_core::prelude::*;

    #[derive(Clone, Debug, PartialEq, Props)]
    struct SceneProps {}

    #[component]
    fn Scene(_props: SceneProps) -> impl IntoElement {
        let fetches = signal(0usize);
        let cancels = signal(0usize);
        let selection = signal(String::new());
        let source = SearchSource {
            search: CallbackProp::sync(move |_| {
                fetches.update(|count| *count += 1);
                vec![SearchableItem {
                    id: "one".into(),
                    label: "One match".into(),
                    ..Default::default()
                }]
            }),
            cancel: Some(CallbackProp::sync(move |()| {
                cancels.update(|count| *count += 1);
            })),
            ..Default::default()
        };
        let field = base_typeahead()
            .label("Lookup")
            .search_source(source)
            .min_query_length(3u32)
            .debounce_ms(0u32)
            .query_entries(Some(SyncCallbackProp::new(
                |(query, matches): (SharedString, Vec<SearchableItem>)| {
                    vec![SearchableItem {
                        label: format!("Use {query} with {}", matches.len()).into(),
                        id: query,
                        ..Default::default()
                    }]
                },
            )))
            .on_change(move |picked: &Option<SearchableItem>| {
                selection.set(
                    picked
                        .as_ref()
                        .map(|item| item.id.to_string())
                        .unwrap_or_default(),
                );
            });
        view()
            .child(field)
            .child(text(move || format!("Fetched {}", fetches.get())))
            .child(text(move || format!("Cancelled {}", cancels.get())))
            .child(text(move || format!("Picked {}", selection.get())))
    }
    let mut app = Headless::start(EngineConfig::new(nsh_testing::windowed_root::<Scene>()))
        .map_err(|error| error.to_string())?;
    let input = "role:combobox[Lookup]";
    app.wait_for(input)?;
    app.type_text(input, "Q")?;
    app.wait_for("text:Cancelled 1")?;
    app.type_text(input, "A")?;
    app.wait_for("text:Cancelled 2")?;
    app.wait_for("role:option[Use QA with 0]")?;
    app.wait_for("text:Fetched 0")?;
    app.type_text(input, "X")?;
    app.wait_for("role:option[One match]")?;
    app.wait_for("role:option[Use QAX with 1]")?;
    app.wait_for("text:Cancelled 3")?;
    app.press_key("end")?;
    app.press_key("return")?;
    app.wait_for("text:Fetched 1")?;
    app.wait_for("text:Picked QAX")?;
    Ok(())
}

#[test]
fn source_swap_during_debounce_keeps_previous_source_search_per_pinned_upstream()
-> Result<(), String> {
    use astryx_nsh::{CallbackProp, SearchSource, SearchableItem, base_typeahead, button};
    use nsh_core::prelude::*;

    #[derive(Clone, Debug, PartialEq, Props)]
    struct SceneProps {}

    #[component]
    fn Scene(_props: SceneProps) -> impl IntoElement {
        let provider = signal("A");
        let reads = signal(Vec::<String>::new());
        let make = move |name: &'static str| SearchSource {
            search: CallbackProp::sync(move |(query, _)| {
                reads.update(|log| log.push(format!("{name} {query}")));
                vec![SearchableItem {
                    id: format!("{name}-{query}").into(),
                    label: format!("{name} {query}").into(),
                    ..Default::default()
                }]
            }),
            ..Default::default()
        };
        let a = make("A");
        let b = make("B");
        let field = base_typeahead()
            .label("Lookup")
            .debounce_ms(120u32)
            .search_source(move || {
                if provider.get() == "A" {
                    a.clone()
                } else {
                    b.clone()
                }
            });
        view()
            .child(button("Use B").on_click(move || provider.set("B")))
            .child(field)
            .child(text(move || format!("Reads {}", reads.get().join(" / "))))
    }

    let mut app = Headless::start(EngineConfig::new(nsh_testing::windowed_root::<Scene>()))
        .map_err(|error| error.to_string())?;
    let input = "role:combobox[Lookup]";
    app.wait_for(input)?;
    app.type_text(input, "probe")?;
    app.press("role:button[Use B]")?;
    app.wait_for("role:option[A probe]")?;
    app.wait_for("text:Reads A probe")?;
    app.type_text(input, "2")?;
    app.wait_for("role:option[B probe2]")?;
    app.wait_for("text:Reads A probe / B probe2")?;
    Ok(())
}

#[test]
fn dialog_menu_returns_focus_to_external_opener_button() -> Result<(), String> {
    let mut app = app(
        r#"
import {mount,View,Text,signal} from 'nsh';
import {Button,Typeahead} from 'astryx-nsh/native';
const handle = {current: null};
const source = {bootstrap: () => [], search: () => []};
mount(() => {
  const opens = signal(0);
  const menu = {
    role: 'dialog',
    label: 'Person actions',
    render: ({close}) => View({children: [Button({label: 'Done', onClick: close})]}),
  };
  return View({children: [
    Typeahead({label: 'Person', searchSource: source, handleRef: handle, menu}),
    Button({label: 'Open person', onClick: () => { opens.update(n => n + 1); handle.current?.open(); }}),
    Text({get children() { return 'Opens ' + opens(); }}),
  ]});
});
"#,
        Os::Web,
    )?;
    app.wait_for("role:button[Open person]")?;
    app.press_key("tab")?; // combobox
    app.press_key("tab")?; // Open person button
    app.press_key("return")?;
    app.wait_for("role:dialog[Person actions]")?;
    app.wait_for("text:Opens 1")?;
    app.press_key("escape")?;
    app.wait_for_gone(
        "role:dialog[Person actions]",
        std::time::Duration::from_secs(2),
    )?;
    // Pressing Return immediately re-activates the opener button, proving focus returned there.
    app.press_key("return")?;
    app.wait_for("role:dialog[Person actions]")?;
    app.wait_for("text:Opens 2")?;
    Ok(())
}

#[test]
fn power_search_presentation_swap_preserves_focus_without_extra_events() -> Result<(), String> {
    let mut app = app(
        r#"
import {mount,View,Text,signal} from 'nsh';
import {Button,PowerSearch} from 'astryx-nsh/native';
const config = {
  name: 'projects',
  fields: [{key: 'name', label: 'Name', operators: [{key: 'contains', label: 'contains', value: {type: 'string'}}]}],
};
mount(() => {
  const mode = signal('popover');
  const events = signal('');
  const filters = signal([]);
  return View({children: [
    View({style: {flexDirection: 'row', alignItems: 'flex-start', gap: 12}, children: [
      View({style: {width: 260}, children: [
        PowerSearch({
          label: 'Filters',
          get presentation() { return mode(); },
          hasAutoFocus: true,
          config,
          get filters() { return filters(); },
          onChange: f => filters.set(f),
          onFocus: () => events.update(s => s + '+'),
          onBlur: () => events.update(s => s + '-'),
        }),
      ]}),
      Button({label: 'Toggle mode', onClick: () => mode.set(mode() === 'popover' ? 'bottom-sheet' : 'popover')}),
    ]}),
    Text({get children() { return 'Mode ' + mode(); }}),
    Text({get children() { return 'FocusEvents ' + events(); }}),
  ]});
});
"#,
        Os::Web,
    )?;
    app.wait_for("role:combobox[Filters]")?;
    app.wait_for("text:FocusEvents +")?;
    // Swap while PowerSearch holds focus: focus transfers to the sheet trigger without extra blur/focus events.
    app.press("role:button[Toggle mode]")?;
    app.wait_for("text:Mode bottom-sheet")?;
    app.wait_for("role:button[Filters]")?;
    app.wait_for("text:FocusEvents +")?;
    // Move focus away to Toggle mode (blurred once), then swap back: hasAutoFocus must NOT steal focus.
    app.press_key("tab")?;
    app.wait_for("text:FocusEvents +-")?;
    app.press_key("return")?;
    app.wait_for("text:Mode popover")?;
    app.wait_for("role:combobox[Filters]")?;
    app.wait_for("text:FocusEvents +-")?;
    Ok(())
}

#[test]
fn power_search_custom_editor_keeps_focus_when_destructuring_value_eagerly() -> Result<(), String> {
    let mut app = app(
        r#"
import {mount,View,Text,signal} from 'nsh';
import {PowerSearch,TextInput} from 'astryx-nsh/native';
const config = {
  name: 'projects',
  fields: [{
    key: 'owner',
    label: 'Owner',
    operators: [{
      key: 'is',
      label: 'is',
      value: {
        type: 'custom',
        Editor: ({value, onChange}) => View({children: [
          TextInput({label: 'Owner name', value: value ?? '', onChange}),
          Text({get children() { return 'Draft ' + (value ?? 'empty'); }}),
        ]}),
      },
    }],
  }],
};
mount(() => {
  const filters = signal([]);
  return View({children: [
    PowerSearch({
      label: 'Filters',
      presentation: 'popover',
      config,
      get filters() { return filters(); },
      onChange: f => filters.set(f),
    }),
    Text({get children() { return 'Saved ' + filters().map(f => f.value.value).join(','); }}),
  ]});
});
"#,
        Os::Web,
    )?;
    app.wait_for("role:combobox[Filters]")?;
    app.type_text("role:combobox[Filters]", "Owner")?;
    app.wait_for("role:option[Owner is]")?;
    app.press_key("return")?;
    app.wait_for("role:textbox[Owner name]")?;
    app.type_text("role:textbox[Owner name]", "A")?;
    app.wait_for("text:Draft A")?;
    // Continue typing without re-focusing — focus must remain on Owner name after eager destructure!
    app.type_text("role:textbox[Owner name]", "da")?;
    app.wait_for("text:Draft Ada")?;
    app.press("role:button[Apply]")?;
    app.wait_for("text:Saved Ada")?;
    Ok(())
}

#[test]
fn toggle_button_holds_latest_optimistic_state_until_all_concurrent_actions_settle()
-> Result<(), String> {
    let mut app = app(
        r#"
import {mount, View, signal} from 'nsh';
import {Button, ToggleButton} from 'astryx-nsh/native';
mount(() => {
  const pinned = signal(false);
  const pending = [];
  return View({children: [
    ToggleButton({
      label: 'Star',
      get isPressed() { return pinned(); },
      pressedChangeAction: () => new Promise(resolve => pending.push(resolve)),
    }),
    Button({label: 'Adopt first', onClick: () => pinned.set(true)}),
    Button({label: 'Finish second', onClick: () => pending[1]?.()}),
    Button({label: 'Finish first', onClick: () => { pinned.set(false); pending[0]?.(); }}),
  ]});
});
"#,
        Os::MacOs,
    )?;
    let star = "role:button[Star]";
    app.wait_for(star)?;
    app.press(star)?;
    app.press("role:button[Adopt first]")?;
    app.press(star)?;
    assert_eq!(
        app.screen().accessibility(Some(star))?.unwrap().pressed,
        Some(nsh_core::Checked::False)
    );
    app.press("role:button[Finish second]")?;
    assert_eq!(
        app.screen().accessibility(Some(star))?.unwrap().pressed,
        Some(nsh_core::Checked::False)
    );
    assert!(app.screen().accessibility_state(star)?.busy);
    app.press("role:button[Finish first]")?;
    assert!(!app.screen().accessibility_state(star)?.busy);
    assert_eq!(
        app.screen().accessibility(Some(star))?.unwrap().pressed,
        Some(nsh_core::Checked::False)
    );
    Ok(())
}

#[test]
fn multi_selector_holds_latest_optimistic_selection_across_out_of_order_actions()
-> Result<(), String> {
    let mut app = app(
        r#"
import {mount, View, Text, signal} from 'nsh';
import {Button, MultiSelector} from 'astryx-nsh/native';
mount(() => {
  const value = signal([]);
  const failNext = signal(true);
  const actions = signal(0);
  const pending = [];
  return View({children: [
    View({style: {flexDirection: 'row', gap: 8}, children: [
      Button({label: 'Resolve second', onClick: () => pending[1]?.()}),
      Button({label: 'Resolve first', onClick: () => { value.set(['Alpha', 'Beta']); pending[0]?.(); }}),
      Text({get children() { return 'Actions ' + actions(); }}),
    ]}),
    MultiSelector({
      label: 'Tags',
      options: ['Alpha', 'Beta'],
      get value() { return value(); },
      onChange: () => {
        if (failNext()) {
          failNext.set(false);
          throw new Error('expected onChange throw');
        }
      },
      changeAction: () => {
        actions.set(actions() + 1);
        return new Promise(resolve => pending.push(resolve));
      },
    }),
  ]});
});
"#,
        Os::MacOs,
    )?;
    let trigger = "role:combobox[Tags]";
    app.wait_for(trigger)?;
    app.press(trigger)?;
    app.wait_for("role:option[Alpha]")?;
    app.press("role:option[Alpha]")?;
    app.wait_for("text:Actions 0")?;
    assert!(!app.screen().shows("1 selected"));
    app.press("role:option[Alpha]")?;
    app.wait_for("text:1 selected")?;
    app.wait_for("text:Actions 1")?;
    app.press("role:option[Beta]")?;
    app.wait_for("text:2 selected")?;
    app.wait_for("text:Actions 2")?;
    app.press("role:button[Resolve second]")?;
    assert!(app.screen().shows("2 selected"));
    assert!(app.screen().accessibility_state(trigger)?.busy);
    app.press("role:button[Resolve first]")?;
    assert!(!app.screen().accessibility_state(trigger)?.busy);
    app.wait_for("text:2 selected")?;
    Ok(())
}

#[test]
fn selector_and_multi_selector_latch_mobile_sheet_across_viewport_resize() -> Result<(), String> {
    use nsh_core::geometry::{Size, px};
    let mut config = EngineConfig::new(Bundle::source(
        r#"
import {mount, View, Text, signal} from 'nsh';
import {Button, MultiSelector, Selector} from 'astryx-nsh/native';
mount(() => {
  const priority = signal(null);
  const tags = signal([]);
  return View({children: [
    Selector({
      label: 'Priority',
      width: 140,
      presentation: 'adaptive',
      options: ['Low', 'High'],
      get value() { return priority(); },
      onChange: next => priority.set(next),
    }),
    MultiSelector({
      label: 'Tags',
      presentation: 'adaptive',
      options: ['Alpha', 'Beta'],
      get value() { return tags(); },
      onChange: next => tags.set(next),
      renderTrigger: props => View({children: [
        Button({label: 'Edit tags', ref: props.ref, onClick: props.onClick}),
        Text({get children() { return 'Popup ' + props['aria-haspopup']; }}),
      ]}),
    }),
  ]});
});
"#
        .to_owned(),
    ));
    config.ui_sets = vec![astryx_nsh::registry()];
    config.environment.os = Os::Android;
    config.environment.idiom = Idiom::Phone;
    config.viewport = Size {
        width: px(390.),
        height: px(844.),
    };
    let mut app = Headless::start(config).map_err(|e| e.to_string())?;
    let trigger = "role:combobox[Priority]";
    app.wait_for(trigger)?;
    app.wait_for("text:Popup dialog")?;
    app.press(trigger)?;
    app.wait_for("role:option[Low]")?;
    assert!(
        app.screen()
            .layout("role:listbox[Priority]")?
            .unwrap()
            .bounds
            .size
            .width
            .0
            > 300.
    );
    app.set_viewport(Size {
        width: px(960.),
        height: px(700.),
    })?;
    assert!(
        app.screen()
            .layout("role:listbox[Priority]")?
            .unwrap()
            .bounds
            .size
            .width
            .0
            > 500.,
        "open Selector mobile sheet must stay latched across viewport resize"
    );
    app.press_key("escape")?;
    app.wait_for_gone("role:option[Low]", std::time::Duration::from_secs(2))?;
    app.press(trigger)?;
    app.wait_for("role:option[Low]")?;
    assert!(
        app.screen()
            .layout("role:listbox[Priority]")?
            .unwrap()
            .bounds
            .size
            .width
            .0
            < 300.,
        "reopened Selector on wide viewport must use anchored popover"
    );
    app.press_key("escape")?;
    app.wait_for_gone("role:option[Low]", std::time::Duration::from_secs(2))?;

    app.set_viewport(Size {
        width: px(390.),
        height: px(844.),
    })?;
    app.wait_for("text:Popup dialog")?;
    app.press("role:button[Edit tags]")?;
    app.wait_for("role:option[Alpha]")?;
    app.set_viewport(Size {
        width: px(960.),
        height: px(700.),
    })?;
    assert!(
        app.screen().shows("Popup dialog"),
        "open MultiSelector trigger popup kind must stay latched across viewport resize"
    );
    app.press_key("escape")?;
    app.wait_for("text:Popup listbox")?;
    Ok(())
}

#[test]
fn tokenizer_sheet_uses_grapheme_min_query_length_and_streams_batches() -> Result<(), String> {
    let mut config = EngineConfig::new(Bundle::source(
        r#"
import {mount, View, Text, signal} from 'nsh';
import {Tokenizer} from 'astryx-nsh/native';
mount(() => {
  const calls = signal(0);
  const source = {
    bootstrap: () => [],
    search: (query, context) => {
      calls.set(calls() + 1);
      context?.update([{id: 'streamed', label: 'Streamed ' + query}]);
      return new Promise(resolve => {
        setTimeout(() => resolve([{id: 'final', label: 'Final ' + query}]), 100);
      });
    },
  };
  return View({children: [
    Tokenizer({
      label: 'Assignees',
      presentation: 'bottom-sheet',
      value: [],
      minQueryLength: 2,
      debounceMs: 0,
      searchSource: source,
    }),
    Text({get children() { return 'Calls ' + calls(); }}),
  ]});
});
"#
        .to_owned(),
    ));
    config.ui_sets = vec![astryx_nsh::registry()];
    config.environment.os = Os::MacOs;
    config.environment.idiom = Idiom::Desktop;
    config.clock = nsh_core::time::Clock::manual(std::time::SystemTime::UNIX_EPOCH);
    let mut app = Headless::start(config).map_err(|e| e.to_string())?;
    app.wait_for("role:button[Assignees]")?;
    app.press("role:button[Assignees]")?;
    let search = "Search Assignees";
    app.wait_for(search)?;
    app.type_text(search, "👨‍👩‍👧‍👦")?;
    assert!(
        app.screen().shows("Calls 0"),
        "single grapheme emoji must stay below minQueryLength 2 in mobile sheet"
    );
    app.type_text(search, "a")?;
    app.wait_for("Streamed 👨‍👩‍👧‍👦a")?;
    app.wait_for("Calls 1")?;
    app.wait(std::time::Duration::from_millis(120))?;
    app.wait_for("Final 👨‍👩‍👧‍👦a")?;
    Ok(())
}
