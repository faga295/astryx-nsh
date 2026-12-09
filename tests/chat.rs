#![cfg(not(target_arch = "wasm32"))]

use nsh_core::{
    platform::{Idiom, Os},
    prelude::*,
};
use nsh_engine::{Bundle, EngineConfig};
use nsh_testing::{Headless, windowed_root};

mod layout {
    use astryx_nsh::{
        ChatMessageSender, ChatToolCallItem, NodeContent, chat_composer, chat_layout, chat_message,
        chat_message_bubble, chat_message_list, chat_system_message, chat_tool_calls,
    };
    use nsh_core::prelude::*;

    pub fn scene() -> impl IntoElement {
        let messages = signal(Vec::<String>::new());
        chat_layout()
            .composer(NodeContent::new(move || {
                chat_composer().on_submit(move |value: &SharedString| {
                    messages.update(|items| items.push(value.to_string()));
                })
            }))
            .child(
                chat_message_list()
                    .empty_state(Some(NodeContent::from(
                        "Send a message to start the conversation",
                    )))
                    .children(move || {
                        NodeContent::List(
                            messages
                                .get()
                                .into_iter()
                                .map(|message| {
                                    let mut call = ChatToolCallItem::new("Read file");
                                    call.target = Some("README.md".into());
                                    call.result_detail = Some("Found setup instructions.".into());
                                    NodeContent::List(vec![
                                        NodeContent::element(
                                            chat_message().sender(ChatMessageSender::User).child(
                                                chat_message_bubble()
                                                    .children(NodeContent::from(message)),
                                            ),
                                        ),
                                        NodeContent::element(
                                            chat_message()
                                                .sender(ChatMessageSender::Assistant)
                                                .name(Some(NodeContent::from("Assistant")))
                                                .child(
                                                    chat_message_bubble().children(
                                                        NodeContent::from("README reviewed."),
                                                    ),
                                                )
                                                .child(chat_tool_calls(vec![call])),
                                        ),
                                        NodeContent::element(
                                            chat_system_message()
                                                .children(NodeContent::from("Turn complete")),
                                        ),
                                    ])
                                })
                                .collect(),
                        )
                    }),
            )
    }
}
#[component]
fn LayoutExample() -> impl IntoElement {
    layout::scene()
}

fn open(bundle: impl Into<nsh_engine::App>) -> Result<Headless, String> {
    let mut config = EngineConfig::new(bundle);
    config.environment.os = Os::MacOs;
    config.environment.idiom = Idiom::Desktop;
    config.ui_sets = vec![astryx_nsh::registry()];
    Headless::start(config).map_err(|e| e.to_string())
}

#[test]
fn rust_layout_sends_two_turns_and_opens_tool_detail() -> Result<(), String> {
    let mut app = open(windowed_root::<LayoutExample>())?;
    app.wait_for("Send a message to start the conversation")?;
    app.type_text("Message input", "  Review project  ")?;
    app.submit("Message input")?;
    app.wait_for("Review project")?;
    app.wait_for("README reviewed.")?;
    app.press("Read file · README.md · Complete")?;
    app.wait_for("Found setup instructions.")?;
    app.type_text("Message input", "Follow up")?;
    app.press("Send")?;
    app.wait_for("Follow up")
}

#[test]
fn js_composer_controlled_updates_stop_and_drawer() -> Result<(), String> {
    let mut app=open(Bundle::source(r#"
import {mount,signal,Text,View} from 'nsh';
import {ChatComposer,ChatComposerDrawer,ChatComposerInput,ChatSendButton} from 'astryx-nsh/native';
mount(()=>{
 const value=signal(''),sent=signal(''),working=signal(false),collapsed=signal(false);
 return View({children:[
 ChatComposer({get value(){return value()},onChange:v=>value.set(v),get isDisabled(){return working()},
   get isStopShown(){return working()},onStop:()=>working.set(false),onSubmit:v=>{sent.set(v);working.set(true)},
   input:ChatComposerInput({label:'Write here'}),sendButton:ChatSendButton({}),
   drawer:ChatComposerDrawer({count:1,label:'Attachments', get isCollapsed(){return collapsed()},
      onCollapsedChange:v=>collapsed.set(v),children:'README.md'})}),
 Text({get children(){return (working()?'Working: ':'Ready: ')+sent()}})
 ]});
});
"#.into()))?;
    app.wait_for("README.md")?;
    app.press("Collapse Attachments")?;
    assert_eq!(
        app.screen()
            .accessibility_state("Expand Attachments")?
            .expanded,
        Some(false)
    );
    app.press("Expand Attachments")?;
    app.type_text("Write here", "  hello  ")?;
    app.press("Send")?;
    app.wait_for("Working: hello")?;
    app.press("Stop")?;
    app.wait_for("Ready: hello")?;
    assert!(app.screen().accessibility_state("Send")?.disabled);
    Ok(())
}

#[test]
fn system_sender_suppresses_user_slots_and_divider_icon() -> Result<(), String> {
    let mut app=open(Bundle::source(r#"
import {mount, View} from 'nsh';
import {ChatMessage, ChatMessageBubble, ChatMessageMetadata, ChatSystemMessage} from 'astryx-nsh/native';
mount(()=>View({children:[
 ChatMessage({sender:'system',avatar:'Hidden avatar',name:'Hidden name',metadata:'Hidden metadata',
   children:ChatSystemMessage({variant:'divider',icon:'Hidden icon',children:'Today'})}),
 ChatMessage({sender:'user',name:'Alex',children:ChatMessageBubble({name:'Visible bubble name',metadata:ChatMessageMetadata({timestamp:'09:42',footer:'Mobile',status:'read'}),children:'Hello'})}),
 ChatSystemMessage({icon:'Visible icon',children:'Joined'})
]}));
"#.into()))?;
    for text in [
        "Today",
        "Alex",
        "Visible bubble name",
        "09:42",
        "Mobile",
        "Read",
        "Hello",
        "Visible icon",
        "Joined",
    ] {
        app.wait_for(text)?;
    }
    for text in [
        "Hidden avatar",
        "Hidden name",
        "Hidden metadata",
        "Hidden icon",
    ] {
        assert!(!app.screen().texts().contains(&text));
    }
    Ok(())
}

#[test]
fn editor_ref_restore_trigger_and_paste_keep_the_serialized_value() -> Result<(), String> {
    let mut app=open(Bundle::source(r#"
import {mount, signal, View, Text} from 'nsh';
import {Button, ChatComposerInput} from 'astryx-nsh/native';
mount(()=>{
 const value=signal('@sam'), sent=signal(''), info=signal('');
 const editor={current:null};
 const token={value:'@sam',label:'Sam Taylor'};
 const source={users:[{id:'sam',label:'Sam Taylor'}],bootstrap(){return this.users},async search(query){return this.users.filter(i=>i.label.toLowerCase().includes(query.toLowerCase()))}};
 const trigger={character:'@',searchSource:source,onSelect:()=>token,deserialize:v=>v==='@sam'?token:null};
 return View({children:[
 ChatComposerInput({handleRef:editor,label:'Draft',get value(){return value()},onChange:v=>value.set(v),onSubmit:v=>sent.set(v),
   debounceMs:0,triggers:[trigger],onPaste:(_,s)=>s==='blocked',onFiles:files=>info.set(files[0].name+':'+files[0].size)}),
 Button({label:'Clear draft',onClick:()=>value.set('')}),
 Button({label:'Read editor',onClick:()=>info.set('Draft='+editor.current.getValue())}),
 Text({get children(){return 'Sent='+sent()}}),Text({get children(){return info()}})
 ]});
});
"#.into()))?;
    app.wait_for("Sam Taylor")?;
    app.press("Read editor")?;
    app.wait_for("Draft=@sam")?;
    app.press("Clear draft")?;
    app.type_text("Draft", "@sa")?;
    app.wait_for("Sam Taylor")?;
    app.submit("Draft")?;
    app.press("Read editor")?;
    app.wait_for("Draft=@sam ")?;
    app.submit("Draft")?;
    app.wait_for("Sent=@sam")?;
    let mut paste = nsh_core::PasteEvent::default();
    paste.text = "blocked".into();
    app.paste("Draft", &paste)?;
    app.press("Read editor")?;
    app.wait_for("Draft=")?;
    paste.files.push(nsh_core::PastedFile::new(
        "note.txt",
        "text/plain",
        b"test".to_vec(),
    ));
    app.paste("Draft", &paste)?;
    app.wait_for("note.txt:4")
}

#[test]
fn external_scroll_follows_then_preserves_the_readers_place() -> Result<(), String> {
    let mut app=open(Bundle::source(r#"
import {mount,signal,View,Text,Scroll} from 'nsh';
import {Button,ChatLayout,ChatMessageList,ChatMessage} from 'astryx-nsh/native';
mount(()=>{
 const target=signal(null), count=signal(18), loads=signal(0);
 return View({style:{height:380},children:[
 Button({label:'Append',onClick:()=>count.update(n=>n+1)}),
 Text({get children(){return 'Loaded '+loads()}}),
 Scroll({ref:n=>target.set(n),accessibilityLabel:'Transcript',style:{height:260},children:
    ChatLayout({get scrollRef(){return target()},composer:'Dock',
      children:ChatMessageList({scrollToTopAction:async()=>{loads.update(n=>n+1)},
        get children(){return Array.from({length:count()},(_,n)=>ChatMessage({sender:'assistant',children:View({style:{height:52},children:Text({children:'Row '+n})})}))}
      })})})
 ]})
});
"#.into()))?;
    app.wait_for("Row 17")?;
    app.scroll("Transcript", px(-1800.))?;
    app.wait_for("Scroll to bottom")?;
    app.press("Append")?;
    app.wait_for("New messages")?;
    app.press("New messages")?;
    app.wait_for_gone("New messages", std::time::Duration::from_secs(3))?;
    app.wait_for("Row 18")
}

#[test]
fn editor_keyboard_recalls_sent_drafts_and_preserves_line_breaks() -> Result<(), String> {
    let mut app = open(Bundle::source(
        r#"
import {mount,signal,Text,View} from 'nsh';
import {ChatComposerInput} from 'astryx-nsh/native';
mount(()=>{
  const sent=signal('');
  return View({children:[ChatComposerInput({label:'Draft',onSubmit:s=>sent.set(s)}),
    Text({get children(){return 'Sent='+sent()}})]});
});
"#
        .into(),
    ))?;
    app.wait_for("Sent=")?;
    app.type_text("Draft", "First")?;
    app.press_key("shift+enter")?;
    app.type_text("Draft", "b")?;
    assert_eq!(app.screen().input_text("Draft")?, Some("First\nb"));
    app.press_key("enter")?;
    app.wait_for("Sent=First\nb")?;
    let wait_draft = |app: &mut Headless, expected: &str| {
        app.wait_until("draft text", std::time::Duration::from_secs(3), |ui| {
            ui.input_text("Draft").ok().flatten() == Some(expected)
        })
    };
    wait_draft(&mut app, "")?;
    app.press_key("up")?;
    wait_draft(&mut app, "First\nb")?;
    app.press_key("down")?;
    wait_draft(&mut app, "")?;
    Ok(())
}
