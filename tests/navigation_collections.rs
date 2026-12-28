#![cfg(not(target_arch = "wasm32"))]
use astryx_nsh::*;
use nsh_core::{
    platform::{Idiom, Os},
    prelude::*,
};
use nsh_engine::EngineConfig;
use nsh_testing::{Headless, windowed_root};

#[component]
fn TabsScene() -> impl IntoElement {
    let page = signal(SharedString::from("one"));
    view()
        .w(px(400.))
        .child(
            tab_list()
                .role(AccessibilityRole::Tablist)
                .value(move || page.get())
                .on_change(move |v: &SharedString| page.set(v.clone()))
                .child(tab().value("one").label("First").panel_id("one-panel"))
                .child(
                    tab()
                        .value("disabled")
                        .label("Unavailable")
                        .is_disabled(true),
                )
                .child(
                    tab()
                        .value("two")
                        .label("Second")
                        .href("https://example.org"),
                ),
        )
        .child(
            tab_panel()
                .id("one-panel")
                .accessibility_label("First page")
                .children(NodeContent::from("Panel contents")),
        )
        .child(nsh_core::element::text(move || {
            format!("Current {}", page.get())
        }))
}
fn config(mut config: EngineConfig) -> EngineConfig {
    config.environment.os = Os::MacOs;
    config.environment.idiom = Idiom::Desktop;
    config
}
#[test]
fn panel_tabs_move_focus_without_selecting_or_navigating() -> Result<(), String> {
    let mut app = Headless::start(config(EngineConfig::new(windowed_root::<TabsScene>())))
        .map_err(|e| e.to_string())?;
    app.wait_for("role:tab[First]")?;
    app.wait_for("role:tabpanel[First page]")?;
    assert_eq!(
        app.screen().accessibility_controls("role:tab[First]")?,
        Some(app.screen().id("role:tabpanel[First page]")?)
    );
    app.press_key("tab")?;
    app.press_key("right")?;
    app.wait_for("Current one")?;
    app.press_key("return")?;
    app.wait_for("Current two")?;
    assert!(app.screen().opened_urls().is_empty());
    app.press_key("home")?;
    app.press_key("space")?;
    app.wait_for("Current one")?;
    Ok(())
}

fn js(source: &str) -> Result<Headless, String> {
    let mut config = config(EngineConfig::new(nsh_engine::Bundle::source(
        source.to_owned(),
    )));
    config.ui_sets = vec![astryx_nsh::registry()];
    Headless::start(config).map_err(|e| e.to_string())
}

#[test]
fn custom_theme_variants_keep_shell_content_and_tree_navigation() -> Result<(), String> {
    let mut app = js(r#"
import {mount} from 'nsh';
import {AppShell, TreeList} from 'astryx-nsh/native';
mount(() => AppShell({variant:'panel', children:TreeList({
    variant:'dotted', header:'Files', items:[{id:'x',label:'Report'}]
})}));
"#)?;
    app.wait_for("role:treeitem[Report]")?;
    Ok(())
}

#[test]
fn js_navigation_and_menu_select_controlled_values() -> Result<(), String> {
    let mut app = js(r#"
import {mount,signal,View,Text} from 'nsh';
import {TabList,Tab,TabMenu} from 'astryx-nsh/native';
mount(()=>{const p=signal('a'), changes=signal(0);return View({children:[
    TabList({get value(){return p()},onChange:v=>{p.set(v);changes.set(changes()+1)},accessibilityLabel:'Folders',children:[
        Tab({value:'a',label:'Inbox'}),Tab({value:'b',label:'Sent',href:'https://example.org/sent'}),
        TabMenu({label:'More',options:[{value:'c',label:'Drafts'}]})
    ]}),Text({get children(){return 'Showing '+p()}}),Text({get children(){return 'Changes '+changes()}})]})});
"#)?;
    app.wait_for("role:navigation[Folders]")?;
    app.press("role:link[Sent]")?;
    app.wait_for("Showing b")?;
    assert_eq!(app.screen().opened_urls(), ["https://example.org/sent"]);
    app.press("role:button[More]")?;
    app.wait_for("role:menuitemradio[Drafts]")?;
    app.press("role:menuitemradio[Drafts]")?;
    app.wait_for("Showing c")?;
    app.press("role:button[Drafts]")?;
    app.wait_for("role:header[More]")?;
    app.press("role:menuitemradio[Drafts]")?;
    app.wait_for("Changes 3")?;
    Ok(())
}

#[test]
fn js_tree_expands_with_arrows_skips_disabled_rows_and_preserves_selection() -> Result<(), String> {
    let mut app = js(r#"
import {mount,signal,Text,View} from 'nsh';import {TreeList} from 'astryx-nsh/native';
mount(()=>{const n=signal(0);return View({children:[
 TreeList({header:'Files',items:[{id:'p',label:'Folder',children:[
 {id:'x',label:'Blocked',isDisabled:true},{id:'a',label:'Notes',description:'Meeting notes',onClick:()=>n.set(n()+1)}]}]}),
 Text({get children(){return 'Opens '+n()}})]})});
"#)?;
    app.wait_for("role:tree[Files]")?;
    assert!(
        app.screen()
            .accessibility(Some("role:treeitem[Notes]"))?
            .is_none()
    );
    app.press_key("tab")?;
    app.press_key("right")?;
    app.wait_for("role:treeitem[Notes]")?;
    app.press_key("down")?;
    app.press_key("return")?;
    app.wait_for("Opens 1")?;
    let row = app
        .screen()
        .accessibility(Some("role:treeitem[Notes]"))?
        .unwrap();
    assert_eq!(row.description.as_deref(), Some("Meeting notes"));
    assert!(!row.selected);
    app.press_key("left")?;
    app.press_key("left")?;
    app.wait_for("role:treeitem[Folder]")?;
    assert!(
        app.screen()
            .accessibility(Some("role:treeitem[Notes]"))?
            .is_none()
    );
    Ok(())
}

#[test]
fn mobile_shell_requests_controlled_drawer_and_preserves_main() -> Result<(), String> {
    let mut app = js(r#"
import {mount,signal,Text,View} from 'nsh';import {AppShell} from 'astryx-nsh/native';
mount(()=>{const open=signal(false); return AppShell({banner:'Notice',topNav:'Studio',sideNav:'Folders',
get mobileNav(){return {breakpoint:'2xl',isOpen:open(),onOpenChange:v=>open.set(v)}},
children:Text({get children(){return open()?'Menu open':'Menu closed'}})});});
"#)?;
    app.wait_for("role:button[Navigation menu]")?;
    app.press("role:button[Navigation menu]")?;
    app.wait_for("Menu open")?;
    app.wait_for("role:button[Close menu]")?;
    app.press_key("escape")?;
    app.wait_for("Menu closed")?;
    Ok(())
}

#[test]
fn shell_composition_inputs() -> Result<(), String> {
    for (name, props) in [
        ("text", "{children:'Child'}"),
        ("element", "{children:Text({children:'Child'})}"),
        (
            "slots",
            "{banner:'Notice',topNav:'Studio',sideNav:'Folders',children:'Child'}",
        ),
        (
            "config",
            "{mobileNav:{breakpoint:'2xl',isOpen:false,onOpenChange:()=>{}},children:'Child'}",
        ),
        (
            "open",
            "{mobileNav:{breakpoint:'2xl',isOpen:true},sideNav:'Folders',children:'Child'}",
        ),
    ] {
        let mut app = js(&format!(
            "import {{mount,Text,View}} from 'nsh';import {{AppShell}} from 'astryx-nsh/native';mount(()=>AppShell({props}));"
        ))?;
        app.wait_for("Child").map_err(|e| format!("{name}: {e}"))?;
    }
    Ok(())
}

#[test]
fn script_consumers_dispatch_through_their_nearest_native_context() -> Result<(), String> {
    let mut app = js(r#"
import {mount,signal,Text,View} from 'nsh';
import {Button,AppShell,AppShellMobileContext,TabList,TabListContext,Tab} from 'astryx-nsh/native';
mount(()=>{ const value=signal('a'); return AppShell({
  sideNav:'Folders',mobileNav:{breakpoint:'2xl',hasToggle:false},
  children:[AppShellMobileContext({children:s=>Button({get label(){return s.isMobile?'Custom drawer':'Wide'},onClick:()=>s.openMobileNav()})}),
  TabList({get value(){return value()},onChange:v=>value.set(v),children:[
    Tab({label:'First',value:'a'}),TabListContext({children:s=>Button({get label(){return 'Current '+s.value},onClick:()=>s.onChange('b')})})]})]});});
"#)?;
    app.wait_for("role:button[Current a]")?;
    app.press("role:button[Current a]")?;
    app.wait_for("role:button[Current b]")?;
    app.press("role:button[Custom drawer]")?;
    app.wait_for("role:button[Close menu]")?;
    Ok(())
}

#[test]
fn breakpoint_equality_keeps_the_sidebar_and_resize_keeps_main_state() -> Result<(), String> {
    let mut app = js(r#"
import {mount,signal,Text,View} from 'nsh';import {AppShell,Button} from 'astryx-nsh/native';
mount(()=>{const n=signal(0);return AppShell({sideNav:'Folders',mobileNav:{breakpoint:'md'},
children:Button({get label(){return 'Count '+n()},onClick:()=>n.set(n()+1)})});});
"#)?;
    app.first_render()?;
    app.set_viewport(size(px(768.), px(600.)))?;
    app.wait_for("Folders")?;
    assert!(!app.screen().matches("role:button[Navigation menu]")?);
    app.press("role:button[Count 0]")?;
    app.set_viewport(size(px(767.), px(600.)))?;
    app.wait_for("role:button[Navigation menu]")?;
    app.wait_for("role:button[Count 1]")?;
    app.set_viewport(size(px(768.), px(600.)))?;
    app.wait_for("Folders")?;
    app.wait_for("role:button[Count 1]")?;
    Ok(())
}

#[test]
fn prop_collapse_returns_focus_to_the_parent_and_keeps_nested_controls_independent()
-> Result<(), String> {
    let mut app = js(r#"
import {mount,signal,Text,View} from 'nsh';import {TreeList,Button} from 'astryx-nsh/native';
mount(()=>{const expanded=signal(true), action=signal('ready');
 return View({children:[TreeList({header:'Files',get items(){return [
 {id:'p',label:'Folder',isExpanded:expanded(),onClick:()=>action.set('parent'),children:[
 {id:'c',label:'Child',onClick:()=>expanded.set(false),endContent:Button({label:'Star',onClick:()=>action.set('star')})}]}]}}),
 Text({get children(){return 'Action '+action()}})]})});
"#)?;
    app.wait_for("role:treeitem[Child]")?;
    app.press("role:button[Star]")?;
    app.wait_for("Action star")?;
    app.wait_for("role:treeitem[Child]")?;
    app.press_key("tab")?;
    app.press_key("home")?;
    app.press_key("down")?;
    app.press_key("return")?;
    assert!(!app.screen().matches("role:treeitem[Child]")?);
    app.press_key("return")?;
    app.wait_for("Action parent")?;
    Ok(())
}

#[test]
fn typeahead_folds_accents_and_cycles_without_selecting() -> Result<(), String> {
    let mut app = js(r#"
import {mount,signal,View,Text} from 'nsh';import {TreeList} from 'astryx-nsh/native';
mount(()=>{const v=signal('none');return View({children:[
TreeList({items:['First','Édition','Eagle'].map(s=>({id:s,label:s,onClick:()=>v.set(s)}))}),
Text({get children(){return 'Chosen '+v()}})]})});
"#)?;
    app.wait_for("role:treeitem[First]")?;
    app.press_key("tab")?;
    app.press_key("e")?;
    app.press_key("return")?;
    app.wait_for("Chosen Édition")?;
    app.press_key("e")?;
    app.press_key("return")?;
    app.wait_for("Chosen Eagle")?;
    Ok(())
}

mod shell_example {
    use astryx_nsh::{AppShellVariant, NodeContent, SpacingStep, app_shell, button};
    use nsh_core::prelude::*;

    pub fn scene() -> impl IntoElement {
        let page = signal("Overview");
        app_shell()
            .variant(AppShellVariant::Section)
            .content_padding(SpacingStep::from(4.))
            .banner(NodeContent::from("Project workspace"))
            .top_nav(NodeContent::from("Astryx Studio"))
            .side_nav(NodeContent::new(move || {
                view()
                    .gap(px(8.))
                    .p(px(8.))
                    .child(button("Overview").on_click(move || page.set("Overview")))
                    .child(button("Activity").on_click(move || page.set("Activity")))
            }))
            .child(text(move || page.get()))
    }
}

mod tabs_example {
    use astryx_nsh::{TabMenuOption, tab, tab_list, tab_menu};
    use nsh_core::prelude::*;

    pub fn scene() -> impl IntoElement {
        let page = signal(SharedString::from("inbox"));
        view()
            .gap(px(16.))
            .child(
                tab_list()
                    .accessibility_label("Workspace")
                    .has_divider(true)
                    .value(move || page.get())
                    .on_change(move |value: &SharedString| page.set(value.clone()))
                    .child(tab().value("inbox").label("Inbox"))
                    .child(tab().value("sent").label("Sent"))
                    .child(tab_menu().label("More").options(vec![
                        TabMenuOption {
                            value: "drafts".into(),
                            label: "Drafts".into(),
                            icon: None,
                        },
                        TabMenuOption {
                            value: "archive".into(),
                            label: "Archive".into(),
                            icon: None,
                        },
                    ])),
            )
            .child(text(move || page.get()))
    }
}

mod tree_example {
    use astryx_nsh::{ButtonClickHandler, NodeContent, TreeListItemData, tree_list};
    use nsh_core::prelude::*;

    pub fn scene() -> impl IntoElement {
        let file = signal("Choose a file");
        let item = move |id, label: &'static str| TreeListItemData {
            is_selected: file.get() == label,
            on_click: Some(ButtonClickHandler::new(move |_| file.set(label))),
            ..TreeListItemData::new(id, label)
        };
        view()
            .gap(px(16.))
            .child(
                tree_list()
                    .header(NodeContent::from("Files"))
                    .items(move || {
                        vec![
                            TreeListItemData {
                                is_expanded: true,
                                children: vec![
                                    TreeListItemData {
                                        description: Some("Meeting notes".into()),
                                        ..item("notes", "Notes")
                                    },
                                    TreeListItemData {
                                        is_disabled: true,
                                        ..TreeListItemData::new("private", "Private folder")
                                    },
                                ],
                                ..TreeListItemData::new("docs", "Documents")
                            },
                            item("images", "Images"),
                        ]
                    }),
            )
            .child(text(move || file.get()))
    }
}

#[component]
fn ShellExample() -> impl IntoElement {
    shell_example::scene()
}
#[component]
fn TabsExample() -> impl IntoElement {
    tabs_example::scene()
}
#[component]
fn TreeExample() -> impl IntoElement {
    tree_example::scene()
}

fn exercise_example(slug: &str, mut app: Headless) -> Result<(), String> {
    match slug {
        "app-shell" => {
            app.first_render()?;
            app.set_viewport(size(px(900.), px(600.)))?;
            app.wait_for("role:button[Activity]")?;
            app.press("role:button[Activity]")?;
            app.set_viewport(size(px(600.), px(600.)))?;
            app.wait_for("role:button[Navigation menu]")?;
            app.wait_for("Activity")?;
        }
        "tab-list" => {
            app.wait_for("role:button[More]")?;
            app.press("role:button[More]")?;
            app.press("role:menuitemradio[Archive]")?;
            app.wait_for("archive")?;
        }
        "tree-list" => {
            app.wait_for("role:treeitem[Notes]")?;
            app.press("role:treeitem[Notes]")?;
            let item = app
                .screen()
                .accessibility(Some("role:treeitem[Notes]"))?
                .unwrap();
            assert!(item.selected);
        }
        _ => unreachable!(),
    }
    Ok(())
}

#[test]
fn rust_catalog_examples() -> Result<(), String> {
    for (slug, root) in [
        ("app-shell", windowed_root::<ShellExample>()),
        ("tab-list", windowed_root::<TabsExample>()),
        ("tree-list", windowed_root::<TreeExample>()),
    ] {
        let app = Headless::start(config(EngineConfig::new(root))).map_err(|e| e.to_string())?;
        exercise_example(slug, app).map_err(|e| format!("{slug}: {e}"))?;
    }
    Ok(())
}

#[test]
#[ignore = "Build the three examples with nsh build -o .local/bundles/<slug> first"]
fn compiled_tsx_catalog_examples() -> Result<(), String> {
    for slug in ["app-shell", "tab-list", "tree-list"] {
        let bundle = std::fs::read_to_string(format!(".local/bundles/{slug}/bundle.js"))
            .map_err(|e| e.to_string())?;
        exercise_example(slug, js(&bundle)?).map_err(|e| format!("{slug}: {e}"))?;
    }
    Ok(())
}

#[test]
fn cancelled_navigation_preserves_selection_and_destination() -> Result<(), String> {
    let mut app = js(r#"
import {mount,signal,View,Text} from 'nsh';import {TabList,Tab} from 'astryx-nsh/native';
mount(()=>{const page=signal('first'), clicks=signal(0);return View({children:[
 TabList({get value(){return page()},onChange:v=>page.set(v),children:[
 Tab({value:'first',label:'First'}),Tab({value:'second',label:'Second',href:'https://example.org',
 onClick:e=>{e.preventDefault();clicks.set(clicks()+1)}})]}),
 Text({get children(){return page()+' '+clicks()}})]})});
"#)?;
    app.wait_for("role:link[Second]")?;
    app.press("role:link[Second]")?;
    app.wait_for("first 1")?;
    assert!(app.screen().opened_urls().is_empty());
    Ok(())
}

#[test]
fn a_top_navigation_node_remains_actionable_after_dismissing_its_drawer() -> Result<(), String> {
    let mut app = js(r#"
import {mount,signal,Text} from 'nsh';import {AppShell,Button} from 'astryx-nsh/native';
mount(()=>{const clicks=signal(0);return AppShell({mobileNav:{breakpoint:'2xl'},
topNav:Button({label:'Workspace',onClick:()=>clicks.set(clicks()+1)}),
children:Text({get children(){return 'Visits '+clicks()}})});});
"#)?;
    app.wait_for("role:button[Navigation menu]")?;
    app.press("role:button[Navigation menu]")?;
    app.wait_for("role:button[Close menu]")?;
    app.press_key("escape")?;
    app.press("role:button[Workspace]")?;
    app.wait_for("Visits 1")?;
    Ok(())
}

#[test]
fn a_folder_link_and_its_chevron_have_independent_actions() -> Result<(), String> {
    let mut app = js(r#"
import {mount} from 'nsh';import {TreeList} from 'astryx-nsh/native';
mount(()=>TreeList({items:[{id:'p',label:'Project',href:'https://example.org/project',
children:[{id:'f',label:'File'}]}]}));
"#)?;
    app.wait_for("role:link[Project]")?;
    app.press("role:link[Project]")?;
    assert_eq!(app.screen().opened_urls(), ["https://example.org/project"]);
    assert!(!app.screen().matches("role:treeitem[File]")?);
    app.press("role:button[Toggle children]")?;
    app.wait_for("role:treeitem[File]")?;
    assert_eq!(app.screen().opened_urls().len(), 1);
    Ok(())
}
