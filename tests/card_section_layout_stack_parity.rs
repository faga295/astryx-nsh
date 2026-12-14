#![cfg(not(target_arch = "wasm32"))]

use astryx_nsh::{CodeBlockLength, NodeContent, SpacingStep, card, scrollable_area, section};
use nsh_core::{
    Color, MountItem, NodeId, ViewKind, ViewStyle,
    geometry::{Point, Size, point, px},
    platform::{ColorScheme, Idiom, Os},
    prelude::*,
};
use nsh_engine::{Bundle, EngineConfig};
use nsh_testing::{Headless, windowed_root};
use std::{
    collections::HashMap,
    sync::{Arc, Mutex},
    time::Duration,
};

fn start(source: &str, dark: bool, width: f32, height: f32) -> Result<Headless, String> {
    let mut config = EngineConfig::new(Bundle::source(source.to_owned()));
    config.environment.os = Os::MacOs;
    config.environment.idiom = Idiom::Desktop;
    config.environment.color_scheme = if dark {
        ColorScheme::Dark
    } else {
        ColorScheme::Light
    };
    config.environment.window = Size {
        width: px(width),
        height: px(height),
    };
    config.viewport = Size {
        width: px(width),
        height: px(height),
    };
    config.ui_sets = vec![astryx_nsh::registry()];
    let mut app = Headless::start(config).map_err(|error| error.to_string())?;
    app.set_viewport(Size {
        width: px(width),
        height: px(height),
    })?;
    Ok(app)
}

fn record_view_styles(app: &mut Headless) -> Arc<Mutex<HashMap<NodeId, ViewStyle>>> {
    let styles = Arc::new(Mutex::new(HashMap::new()));
    let captured = styles.clone();
    app.observe(move |_, batch| {
        let mut map = captured.lock().unwrap();
        for item in &batch.items {
            if let MountItem::ViewStyle { id, style } = item {
                map.insert(*id, (**style).clone());
            }
        }
    });
    styles
}

#[test]
fn issue_104_sibling_sections_inside_card_do_not_overlap_and_toolbar_clicks_work()
-> Result<(), String> {
    let source = r#"
import {mount, signal, View} from 'nsh';
import {Button, Card, Heading, Icon, Section, Text, Toolbar} from 'astryx-nsh/native';

mount(() => {
  const clicked = signal('none');
  return View({
    style: {width: 640, height: 300, padding: 16},
    children: [
      Card({
        testID: 'toolbar-card',
        width: 600,
        maxWidth: '100%',
        children: [
          Toolbar({
            testID: 'doc-toolbar',
            label: 'Document toolbar',
            dividers: ['bottom'],
            startContent: Button({
              label: 'Back',
              variant: 'ghost',
              icon: Icon({icon: 'chevronLeft'}),
              isIconOnly: true,
              onClick: () => clicked.set('back')
            }),
            centerContent: Heading({level: 4, children: 'Title'}),
            endContent: [
              Button({
                label: 'Discard',
                variant: 'secondary',
                onClick: () => clicked.set('discard')
              }),
              Button({
                label: 'Save',
                variant: 'primary',
                onClick: () => clicked.set('save')
              })
            ]
          }),
          Section({
            testID: 'sibling-section',
            children: Text({children: 'Body content'})
          })
        ]
      }),
      Text({get children() { return 'Clicked: ' + clicked(); }})
    ]
  });
});
"#;
    let mut app = start(source, false, 800., 600.)?;
    app.wait_for("Clicked: none")?;
    app.wait(Duration::from_millis(40))?;

    let card = app
        .screen()
        .layout("id:toolbar-card")?
        .expect("Card layout")
        .bounds;
    let toolbar = app
        .screen()
        .layout("id:doc-toolbar")?
        .expect("Toolbar layout")
        .bounds;
    let sibling = app
        .screen()
        .layout("id:sibling-section")?
        .expect("Sibling Section layout")
        .bounds;

    // Toolbar bleeds flush to Card's top inner edge (1px border).
    assert!(
        (toolbar.origin.y.0 - (card.origin.y.0 + 1.0)).abs() <= 1.5,
        "Toolbar should bleed flush to Card top border: card={card:?}, toolbar={toolbar:?}"
    );
    // Sibling Section must begin directly below Toolbar with zero vertical overlap.
    let toolbar_bottom = toolbar.origin.y.0 + toolbar.size.height.0;
    assert!(
        (sibling.origin.y.0 - toolbar_bottom).abs() <= 1.5,
        "Sibling Section overlapped Toolbar instead of starting at toolbar bottom ({toolbar_bottom}): toolbar={toolbar:?}, sibling={sibling:?}"
    );
    // Sibling Section bleeds flush to Card's bottom inner edge (1px border).
    let sibling_bottom = sibling.origin.y.0 + sibling.size.height.0;
    let card_inner_bottom = card.origin.y.0 + card.size.height.0 - 1.0;
    assert!(
        (sibling_bottom - card_inner_bottom).abs() <= 1.5,
        "Last sibling Section should bleed flush to Card bottom border: card={card:?}, sibling={sibling:?}"
    );

    // Clicking Save (via pointer at its bounds center) must not be intercepted by the sibling Section.
    app.press("role:button[Save]")?;
    app.wait_for("Clicked: save")?;
    app.press("role:button[Discard]")?;
    app.wait_for("Clicked: discard")?;
    app.press("role:button[Back]")?;
    app.wait_for("Clicked: back")?;

    // Three sibling Sections inside Card: only first bleeds top, middle bleeds neither, last bleeds bottom.
    let three_source = r#"
import {mount, View} from 'nsh';
import {Card, Section, Text} from 'astryx-nsh/native';

mount(() => View({
  style: {width: 400, padding: 16},
  children: [
    Card({
      testID: 'three-card',
      width: 320,
      children: [
        Section({testID: 'sec-1', children: Text({children: 'First'})}),
        Section({testID: 'sec-2', children: Text({children: 'Second'})}),
        Section({testID: 'sec-3', children: Text({children: 'Third'})})
      ]
    })
  ]
}));
"#;
    let mut three = start(three_source, false, 600., 400.)?;
    three.wait_for("Third")?;
    let s1 = three.screen().layout("id:sec-1")?.expect("sec-1").bounds;
    let s2 = three.screen().layout("id:sec-2")?.expect("sec-2").bounds;
    let s3 = three.screen().layout("id:sec-3")?.expect("sec-3").bounds;
    assert!(
        (s2.origin.y.0 - (s1.origin.y.0 + s1.size.height.0)).abs() <= 1.5,
        "sec-2 should sit directly below sec-1: s1={s1:?}, s2={s2:?}"
    );
    assert!(
        (s3.origin.y.0 - (s2.origin.y.0 + s2.size.height.0)).abs() <= 1.5,
        "sec-3 should sit directly below sec-2: s2={s2:?}, s3={s3:?}"
    );

    // Fixed-height Card (height="100%") with sibling Toolbar + Section and reactive removal of Toolbar.
    let fixed_reactive = r#"
import {mount, signal, View} from 'nsh';
import {Button, Card, Heading, Section, Text, Toolbar} from 'astryx-nsh/native';

mount(() => {
  const showToolbar = signal(true);
  return View({
    style: {width: 640, height: 260, padding: 16, gap: 8},
    children: [
      Button({label: 'Toggle toolbar', onClick: () => showToolbar.set(!showToolbar())}),
      View({
        style: {width: 600, height: 180},
        children: [
          Card({
            testID: 'fill-card',
            width: 600,
            maxWidth: '100%',
            height: '100%',
            get children() {
              return [
                showToolbar() ? Toolbar({
                  testID: 'fill-toolbar',
                  label: 'Fill toolbar',
                  dividers: ['bottom'],
                  centerContent: Heading({level: 4, children: 'Header'})
                }) : null,
                Section({
                  testID: 'fill-section',
                  children: Text({children: 'Fill body'})
                })
              ];
            }
          })
        ]
      })
    ]
  });
});
"#;
    let mut reactive = start(fixed_reactive, false, 800., 400.)?;
    reactive.wait_for("Fill body")?;
    let fill_card = reactive.screen().layout("id:fill-card")?.unwrap().bounds;
    let fill_tb = reactive.screen().layout("id:fill-toolbar")?.unwrap().bounds;
    let fill_sec_with_tb = reactive.screen().layout("id:fill-section")?.unwrap().bounds;
    assert!(
        (fill_sec_with_tb.origin.y.0 - (fill_tb.origin.y.0 + fill_tb.size.height.0)).abs() <= 1.5,
        "Fixed-height Card sibling Section overlapped Toolbar: tb={fill_tb:?}, sec={fill_sec_with_tb:?}"
    );
    reactive.press("role:button[Toggle toolbar]")?;
    reactive.wait(Duration::from_millis(40))?;
    let fill_sec_alone = reactive.screen().layout("id:fill-section")?.unwrap().bounds;
    assert!(
        (fill_sec_alone.origin.y.0 - (fill_card.origin.y.0 + 1.0)).abs() <= 1.5,
        "After removing Toolbar, remaining Section should bleed flush to Card top border: card={fill_card:?}, sec={fill_sec_alone:?}"
    );
    Ok(())
}

#[test]
fn issue_112_card_default_padding_is_12px() -> Result<(), String> {
    let source = r#"
import {mount, View} from 'nsh';
import {Card, Text} from 'astryx-nsh/native';

mount(() => View({
  style: {width: 400, padding: 16},
  children: [
    Card({
      testID: 'default-card',
      width: 320,
      children: View({
        testID: 'default-content',
        children: Text({children: 'Default card body'})
      })
    }),
    Card({
      testID: 'muted-card',
      variant: 'muted',
      width: 320,
      children: View({
        testID: 'muted-content',
        children: Text({children: 'Muted card body'})
      })
    })
  ]
}));
"#;
    let mut app = start(source, false, 600., 400.)?;
    app.wait_for("Muted card body")?;

    let default_card = app.screen().layout("id:default-card")?.unwrap().bounds;
    let default_content = app.screen().layout("id:default-content")?.unwrap().bounds;
    let muted_card = app.screen().layout("id:muted-card")?.unwrap().bounds;
    let muted_content = app.screen().layout("id:muted-content")?.unwrap().bounds;

    // 320px Card with 12px default padding (1px border + 11px padding on each side) -> 296px content width.
    assert!(
        (default_content.size.width.0 - 296.0).abs() <= 1.0,
        "Default Card content width inside 320px card should be 296px (12px padding), got {:?} (card={:?})",
        default_content,
        default_card
    );
    assert!(
        ((default_content.origin.x.0 - default_card.origin.x.0) - 12.0).abs() <= 1.0,
        "Default Card horizontal inset should be 12px, got {:?}",
        default_content.origin.x.0 - default_card.origin.x.0
    );
    // Muted Card has no border, 12px padding -> also 296px content width.
    assert!(
        (muted_content.size.width.0 - 296.0).abs() <= 1.0,
        "Muted Card content width inside 320px card should be 296px (12px padding), got {:?} (card={:?})",
        muted_content,
        muted_card
    );
    Ok(())
}

#[test]
fn issue_112_selectable_card_selected_border_matches_accent_in_light_and_dark() -> Result<(), String>
{
    let source = r#"
import {mount, signal, View} from 'nsh';
import {Button, SelectableCard, Text} from 'astryx-nsh/native';

mount(() => {
  const show = signal(false);
  const selected = signal(true);
  return View({
    style: {width: 400, padding: 16, gap: 12},
    children: [
      Button({label: 'Mount cards', onClick: () => show.set(true)}),
      () => show() ? View({
        style: {gap: 12},
        children: [
          SelectableCard({
            testID: 'sel-card',
            label: 'Daily backups',
            width: 180,
            get isSelected() { return selected(); },
            onChange: next => selected.set(next),
            children: Text({children: 'Automated every night'})
          }),
          SelectableCard({
            testID: 'unsel-card',
            label: 'Weekly backups',
            width: 180,
            isSelected: false,
            children: Text({children: 'Every Sunday'})
          })
        ]
      }) : null
    ]
  });
});
"#;
    for (dark, expected_accent) in [
        (false, Color::rgba(0x1b, 0x1b, 0x1b, 0xff)),
        (true, Color::rgba(0xf1, 0xf1, 0xf1, 0xff)),
    ] {
        let mode = if dark { "dark" } else { "light" };
        let mut app = start(source, dark, 600., 400.)?;
        let styles = record_view_styles(&mut app);
        app.wait_for("role:button[Mount cards]")?;
        app.press("role:button[Mount cards]")?;
        app.wait_for("Automated every night")?;

        let sel_id = app.screen().id("id:sel-card")?;
        let unsel_id = app.screen().id("id:unsel-card")?;
        let sel_style = styles
            .lock()
            .unwrap()
            .get(&sel_id)
            .cloned()
            .ok_or("missing ViewStyle for selected card")?;
        let unsel_style = styles
            .lock()
            .unwrap()
            .get(&unsel_id)
            .cloned()
            .ok_or("missing ViewStyle for unselected card")?;

        assert_eq!(
            sel_style.borders.colors, [expected_accent; 4],
            "Selected SelectableCard ({mode}) outer border should match theme::accent ({expected_accent:?}), got {:?}",
            sel_style.borders
        );
        assert_ne!(
            unsel_style.borders.colors, [expected_accent; 4],
            "Unselected SelectableCard ({mode}) should keep muted border color"
        );

        // Toggling off restores the unselected border color.
        app.press("role:checkbox[Daily backups]")?;
        app.wait(Duration::from_millis(40))?;
        let toggled_style = styles
            .lock()
            .unwrap()
            .get(&sel_id)
            .cloned()
            .ok_or("missing ViewStyle after toggle")?;
        assert_eq!(
            toggled_style.borders.colors, unsel_style.borders.colors,
            "Unselecting SelectableCard ({mode}) should restore unselected border color"
        );
    }
    Ok(())
}

#[test]
fn issue_112_layout_bleeds_out_of_section_and_card_and_fills_fixed_height_card()
-> Result<(), String> {
    // 1. Layout inside Section with padding={4} bleeds flush to Section edges (both auto and fixed height).
    let section_source = r#"
import {mount, View} from 'nsh';
import {
  Heading, Layout, LayoutContent, LayoutFooter, LayoutHeader, LayoutPanel, Section, Text
} from 'astryx-nsh/native';

mount(() => View({
  style: {width: 520, padding: 16, gap: 16},
  children: [
    Section({
      testID: 'auto-sec',
      padding: 4,
      children: Layout({
        testID: 'auto-layout',
        header: LayoutHeader({hasDivider: true, children: Heading({level: 4, children: 'Projects'})}),
        start: LayoutPanel({hasDivider: true, width: 140, children: Text({children: 'Nav'})}),
        content: LayoutContent({children: Text({children: 'Body'})}),
        footer: LayoutFooter({hasDivider: true, children: Text({children: 'Footer'})})
      })
    }),
    Section({
      testID: 'fixed-sec',
      padding: 4,
      height: 240,
      children: Layout({
        testID: 'fixed-layout',
        height: 'fill',
        header: LayoutHeader({hasDivider: true, children: Text({children: 'Fixed Header'})}),
        content: LayoutContent({label: 'Fixed Body', children: Text({children: 'Main'})}),
        footer: LayoutFooter({hasDivider: true, children: Text({children: 'Fixed Footer'})})
      })
    })
  ]
}));
"#;
    let mut sec_app = start(section_source, false, 600., 700.)?;
    sec_app.wait_for("Fixed Footer")?;

    let auto_sec = sec_app.screen().layout("id:auto-sec")?.unwrap().bounds;
    let auto_layout = sec_app.screen().layout("id:auto-layout")?.unwrap().bounds;
    assert!(
        (auto_layout.origin.x.0 - auto_sec.origin.x.0).abs() <= 1.5
            && (auto_layout.origin.y.0 - auto_sec.origin.y.0).abs() <= 1.5
            && (auto_layout.size.width.0 - auto_sec.size.width.0).abs() <= 1.5
            && (auto_layout.size.height.0 - auto_sec.size.height.0).abs() <= 1.5,
        "Layout inside auto-height Section should bleed flush to Section bounds: sec={auto_sec:?}, layout={auto_layout:?}"
    );

    let fixed_sec = sec_app.screen().layout("id:fixed-sec")?.unwrap().bounds;
    let fixed_layout = sec_app.screen().layout("id:fixed-layout")?.unwrap().bounds;
    assert!(
        (fixed_layout.origin.x.0 - fixed_sec.origin.x.0).abs() <= 1.5
            && (fixed_layout.origin.y.0 - fixed_sec.origin.y.0).abs() <= 1.5
            && (fixed_layout.size.width.0 - fixed_sec.size.width.0).abs() <= 1.5
            && (fixed_layout.size.height.0 - 240.0).abs() <= 1.5,
        "Layout height='fill' inside fixed-height Section should fill full 240px and bleed flush: sec={fixed_sec:?}, layout={fixed_layout:?}"
    );

    // 2. Fixed-height Card with Layout height="fill" + ResizeHandle fills full 240px height and bleeds flush.
    let card_source = r#"
import {mount, View} from 'nsh';
import {
  Card, Heading, Layout, LayoutContent, LayoutPanel, ResizeHandle, Text
} from 'astryx-nsh/native';

mount(() => View({
  style: {width: 600, padding: 16},
  children: [
    Card({
      testID: 'fixed-card',
      variant: 'muted',
      height: 240,
      width: 500,
      maxWidth: '100%',
      children: Layout({
        testID: 'card-layout',
        height: 'fill',
        start: [
          LayoutPanel({
            label: 'Sidebar panel',
            width: 160,
            hasDivider: false,
            children: Heading({level: 4, children: 'Sidebar'})
          }),
          ResizeHandle({
            direction: 'horizontal',
            hasDivider: true,
            size: 160,
            minSize: 120,
            maxSize: 320,
            label: 'Resize sidebar'
          })
        ],
        content: LayoutContent({
          label: 'Card content',
          children: Text({children: 'Drag handle'})
        })
      })
    })
  ]
}));
"#;
    let mut card_app = start(card_source, false, 700., 500.)?;
    card_app.wait_for("Drag handle")?;

    let card = card_app.screen().layout("id:fixed-card")?.unwrap().bounds;
    let card_layout = card_app.screen().layout("id:card-layout")?.unwrap().bounds;
    let sidebar = card_app
        .screen()
        .layout("label:Sidebar panel")?
        .expect("Sidebar panel")
        .bounds;
    let content = card_app
        .screen()
        .layout("label:Card content")?
        .expect("Card content")
        .bounds;

    assert!(
        (card_layout.origin.x.0 - card.origin.x.0).abs() <= 1.5
            && (card_layout.origin.y.0 - card.origin.y.0).abs() <= 1.5
            && (card_layout.size.width.0 - 500.0).abs() <= 1.5
            && (card_layout.size.height.0 - 240.0).abs() <= 1.5,
        "Layout inside fixed-height 500x240 muted Card should fill and bleed to 500x240: card={card:?}, layout={card_layout:?}"
    );
    assert!(
        (sidebar.size.height.0 - 240.0).abs() <= 2.0,
        "LayoutPanel inside fixed-height Card should fill full 240px height, got {sidebar:?}"
    );
    assert!(
        (content.size.height.0 - 240.0).abs() <= 2.0,
        "LayoutContent inside fixed-height Card should fill full 240px height, got {content:?}"
    );

    // 3. Fixed-height Card with overflowing plain content still scrolls properly.
    let scroll_card_source = r#"
import {mount, View} from 'nsh';
import {Card, Text} from 'astryx-nsh/native';

const rows = Array.from({length: 25}, (_, i) => Text({children: `Card line ${i + 1}`}));
mount(() => View({
  style: {width: 400, padding: 16},
  children: [
    Card({
      testID: 'scroll-card',
      height: 160,
      width: 320,
      children: View({style: {gap: 8}, children: rows})
    })
  ]
}));
"#;
    let mut scroll_app = start(scroll_card_source, false, 600., 400.)?;
    scroll_app.wait_for("Card line 1")?;
    let scroll_nodes: Vec<_> = scroll_app
        .screen()
        .layout_nodes()
        .into_iter()
        .filter(|n| n.kind == nsh_core::ViewKind::Scroll)
        .collect();
    assert!(
        scroll_nodes.iter().any(|n| {
            n.scroll
                .as_ref()
                .and_then(|s| s.content_size)
                .is_some_and(|c| c.height.0 > n.bounds.size.height.0 + 40.0)
        }),
        "Fixed-height Card with tall content must keep scrollable overflow content_size > viewport: {scroll_nodes:?}"
    );
    Ok(())
}

#[test]
fn issue_114_stack_percent_width_with_max_width_expands_inside_flex_parent() -> Result<(), String> {
    let source = r#"
import {mount, View} from 'nsh';
import {InputGroup, InputGroupText, Stack, TextInput} from 'astryx-nsh/native';

mount(() => View({
  class: 'flex h-full w-full items-center justify-center p-6',
  children: [
    Stack({
      testID: 'centered-stack',
      direction: 'vertical',
      gap: 4,
      width: '100%',
      maxWidth: 400,
      children: [
        InputGroup({
          label: 'Price',
          children: [
            InputGroupText({children: '$'}),
            TextInput({label: 'Amount', isLabelHidden: true, value: '', placeholder: '0.00'})
          ]
        })
      ]
    })
  ]
}));
"#;
    let mut app = start(source, false, 800., 600.)?;
    app.wait_for("0.00")?;

    let stack_bounds = app
        .screen()
        .layout("id:centered-stack")?
        .expect("Stack bounds")
        .bounds;
    assert!(
        (stack_bounds.size.width.0 - 400.0).abs() <= 1.5,
        "Stack with width='100%' and maxWidth=400 inside centered flex parent should expand to 400px, got {stack_bounds:?}"
    );

    // Narrow viewport (320px with p-6 => 272px available): width="100%" clamps below maxWidth=400.
    let mut narrow = start(source, false, 320., 400.)?;
    narrow.wait_for("0.00")?;
    let narrow_bounds = narrow
        .screen()
        .layout("id:centered-stack")?
        .expect("Narrow Stack bounds")
        .bounds;
    assert!(
        (narrow_bounds.size.width.0 - 272.0).abs() <= 1.5,
        "Stack with width='100%' and maxWidth=400 in 272px available width should be 272px, got {narrow_bounds:?}"
    );

    // Percent width without double-scaling (50% of 600px parent = 300px, not 150px).
    let half_source = r#"
import {mount, View} from 'nsh';
import {Stack, Text} from 'astryx-nsh/native';

mount(() => View({
  style: {width: 600, height: 400, alignItems: 'center'},
  children: [
    Stack({
      testID: 'half-stack',
      width: '50%',
      height: '50%',
      children: [
        View({
          testID: 'half-child',
          style: {height: 20},
          children: [Text({children: 'Half'})]
        })
      ]
    })
  ]
}));
"#;
    let mut half = start(half_source, false, 800., 600.)?;
    half.wait_for("Half")?;
    let half_stack = half.screen().layout("id:half-stack")?.unwrap().bounds;
    let half_child = half.screen().layout("id:half-child")?.unwrap().bounds;
    assert!(
        (half_stack.size.width.0 - 300.0).abs() <= 1.5
            && (half_stack.size.height.0 - 200.0).abs() <= 1.5
            && (half_child.size.width.0 - 300.0).abs() <= 1.5,
        "Stack width='50%' height='50%' in 600x400 parent must resolve to 300x200 without double-scaling: stack={half_stack:?}, child={half_child:?}"
    );

    // Scrollable Stack with width="100%" and maxWidth={400} inside centered flex parent expands and scrolls.
    let scroll_source = r#"
import {mount, View} from 'nsh';
import {Stack, Text} from 'astryx-nsh/native';

const items = Array.from({length: 20}, (_, i) => Text({children: `Row ${i + 1}`}));
mount(() => View({
  class: 'flex h-full w-full items-center justify-center p-6',
  children: [
    Stack({
      testID: 'scroll-stack',
      direction: 'vertical',
      width: '100%',
      maxWidth: 400,
      height: 120,
      isScrollable: true,
      children: items
    })
  ]
}));
"#;
    let mut scrollable = start(scroll_source, false, 800., 600.)?;
    scrollable.wait_for("Row 1")?;
    let scroll_bounds = scrollable
        .screen()
        .layout("id:scroll-stack")?
        .unwrap()
        .bounds;
    assert!(
        (scroll_bounds.size.width.0 - 400.0).abs() <= 1.5
            && (scroll_bounds.size.height.0 - 120.0).abs() <= 1.5,
        "Scrollable Stack with width='100%' maxWidth=400 height=120 should be 400x120, got {scroll_bounds:?}"
    );
    Ok(())
}

#[test]
fn stage1_b1_conditional_thunk_table_toolbar_stack_and_rust_scrollable_bleed_do_not_overlap()
-> Result<(), String> {
    // 1. TSX conditional thunk siblings (both thunks and single thunk + Section): zero overlap, clicks work, sole Section bleeds top on hide.
    let thunk_source = r#"
import {mount, signal, View} from 'nsh';
import {Button, Card, Heading, Section, Text, Toolbar} from 'astryx-nsh/native';

mount(() => {
  const showToolbar = signal(true);
  const clicked = signal('none');
  return View({
    testID: 'root',
    style: {width: 640, height: 480, padding: 16, gap: 12},
    children: [
      Button({label: 'Toggle toolbar', onClick: () => showToolbar.set(!showToolbar())}),
      Card({
        testID: 'default-card',
        width: 600,
        get children() {
          return [
            () => showToolbar() ? Toolbar({
              testID: 'default-toolbar',
              label: 'Default toolbar',
              dividers: ['bottom'],
              centerContent: Heading({level: 4, children: 'Header'}),
              endContent: Button({
                testID: 'default-save',
                label: 'Save default',
                variant: 'primary',
                onClick: () => clicked.set('default-save')
              })
            }) : null,
            Section({
              testID: 'default-section',
              children: Text({children: 'Default body'})
            })
          ];
        }
      }),
      Card({
        testID: 'padded-card',
        width: 600,
        padding: 10,
        children: [
          () => showToolbar() ? Toolbar({
            testID: 'padded-toolbar',
            label: 'Padded toolbar',
            size: 'sm',
            dividers: ['bottom'],
            endContent: Button({
              label: 'Save padded',
              variant: 'primary',
              onClick: () => clicked.set('padded-save')
            })
          }) : null,
          () => Section({
            testID: 'padded-section',
            children: Text({children: 'Padded body'})
          })
        ]
      }),
      Text({get children() { return 'Clicked: ' + clicked(); }})
    ]
  });
});
"#;
    let mut app = start(thunk_source, false, 800., 600.)?;
    app.wait_for("Padded body")?;
    app.wait(Duration::from_millis(40))?;

    let tb = app.screen().layout("id:default-toolbar")?.unwrap().bounds;
    let sec = app.screen().layout("id:default-section")?.unwrap().bounds;
    let save = app.screen().layout("id:default-save")?.unwrap().bounds;
    let overlap = (tb.origin.y.0 + tb.size.height.0) - sec.origin.y.0;
    assert!(
        overlap.abs() <= 1.5,
        "Conditional thunk Toolbar overlapped sibling Section by {overlap}pt: tb={tb:?}, sec={sec:?}"
    );
    let bottom_edge_pt: Point<Points> =
        point(px(save.size.width.0 * 0.5), px(save.size.height.0 - 2.0));
    app.press_at("role:button[Save default]", bottom_edge_pt)?;
    app.wait_for("Clicked: default-save")?;
    app.press("role:button[Save padded]")?;
    app.wait_for("Clicked: padded-save")?;

    app.press("role:button[Toggle toolbar]")?;
    app.wait(Duration::from_millis(40))?;
    let card_hidden = app.screen().layout("id:default-card")?.unwrap().bounds;
    let sec_hidden = app.screen().layout("id:default-section")?.unwrap().bounds;
    assert!(
        ((sec_hidden.origin.y.0 - card_hidden.origin.y.0) - 1.0).abs() <= 1.5,
        "Sole remaining Section should bleed flush to Card top border after hiding thunk Toolbar: card={card_hidden:?}, sec={sec_hidden:?}"
    );

    // 2. TableSelectionToolbar + Section inside Card: zero overlap, clickable Unselect All, top bleed restored after clear.
    let tst_source = r#"
import {mount, signal, View} from 'nsh';
import {Button, Card, Section, TableSelectionToolbar, Text} from 'astryx-nsh/native';

mount(() => {
  const count = signal(3);
  return View({
    style: {width: 640, padding: 16},
    children: [
      Card({
        testID: 'tst-card',
        width: 600,
        padding: 10,
        children: [
          TableSelectionToolbar({
            dividers: ['bottom'],
            get selection() {
              return {
                selectedCount: count(),
                hasSelection: count() > 0,
                clearSelection: () => count.set(0)
              };
            },
            startContent: Button({label: 'Archive', variant: 'ghost', onClick: () => count.set(0)})
          }),
          Section({
            testID: 'tst-section',
            children: Text({children: 'Table rows'})
          })
        ]
      }),
      Text({get children() { return 'Count: ' + count(); }})
    ]
  });
});
"#;
    let mut tst = start(tst_source, false, 800., 500.)?;
    tst.wait_for("Table rows")?;
    tst.wait(Duration::from_millis(40))?;
    let bar_inner = tst.screen().layout("role:toolbar")?.unwrap().bounds;
    let sec_shown = tst.screen().layout("id:tst-section")?.unwrap().bounds;
    let tst_overlap = (bar_inner.origin.y.0 + bar_inner.size.height.0 + 9.0) - sec_shown.origin.y.0;
    assert!(
        tst_overlap.abs() <= 1.5,
        "TableSelectionToolbar overlapped sibling Section by {tst_overlap}pt"
    );
    tst.press("role:button[Unselect All]")?;
    tst.wait_for("Count: 0")?;
    tst.wait(Duration::from_millis(40))?;
    let tst_card = tst.screen().layout("id:tst-card")?.unwrap().bounds;
    let tst_sec_cleared = tst.screen().layout("id:tst-section")?.unwrap().bounds;
    assert!(
        ((tst_sec_cleared.origin.y.0 - tst_card.origin.y.0) - 1.0).abs() <= 1.5,
        "Section should bleed flush to Card top border after TableSelectionToolbar hides: card={tst_card:?}, sec={tst_sec_cleared:?}"
    );

    // 3. Stack-wrapped Toolbar + Section inside Card: zero overlap and clickable Save.
    let stack_wrap = r#"
import {mount, signal, View} from 'nsh';
import {Button, Card, Heading, Section, Stack, Text, Toolbar} from 'astryx-nsh/native';

mount(() => {
  const clicked = signal('none');
  return View({
    style: {width: 640, height: 320, padding: 16, gap: 8},
    children: [
      Card({
        testID: 'card-stk',
        width: 600,
        padding: 4,
        children: Stack({
          children: [
            Toolbar({
              testID: 'tb-stk',
              label: 'Stack toolbar',
              dividers: ['bottom'],
              centerContent: Heading({level: 4, children: 'Title'}),
              endContent: Button({label: 'Save', variant: 'primary', onClick: () => clicked.set('save')})
            }),
            Section({
              testID: 'sec-stk',
              children: Text({children: 'Body'})
            })
          ]
        })
      }),
      Text({get children() { return 'Clicked: ' + clicked(); }})
    ]
  });
});
"#;
    let mut stk = start(stack_wrap, false, 800., 600.)?;
    stk.wait_for("Clicked: none")?;
    stk.wait(Duration::from_millis(40))?;
    let tb_stk = stk.screen().layout("id:tb-stk")?.unwrap().bounds;
    let sec_stk = stk.screen().layout("id:sec-stk")?.unwrap().bounds;
    assert!(
        ((tb_stk.origin.y.0 + tb_stk.size.height.0) - sec_stk.origin.y.0).abs() <= 1.5,
        "Stack-wrapped Toolbar overlapped Section: tb={tb_stk:?}, sec={sec_stk:?}"
    );
    stk.press("role:button[Save]")?;
    stk.wait_for("Clicked: save")?;

    // 4. Rust-native ScrollableArea(is_full_bleed=true) siblings inside ScrollableArea & Card: zero overlap.
    #[component]
    fn RustScrollableBleedSiblingsScene() -> impl IntoElement {
        view()
            .w(px(500.))
            .h(px(600.))
            .p(px(16.))
            .gap(px(16.))
            .child(
                scrollable_area("Outer")
                    .test_id("rust-outer-sa")
                    .padding(SpacingStep::from(4.))
                    .child(
                        scrollable_area("Inner 1")
                            .test_id("rust-inner-sa1")
                            .is_full_bleed(true)
                            .height(DefiniteLength::from(px(60.)))
                            .child(text("One")),
                    )
                    .child(
                        scrollable_area("Inner 2")
                            .test_id("rust-inner-sa2")
                            .is_full_bleed(true)
                            .height(DefiniteLength::from(px(60.)))
                            .child(text("Two")),
                    ),
            )
            .child(
                card()
                    .test_id("rc-sa")
                    .width(CodeBlockLength::Points(400.))
                    .children(Some(NodeContent::List(vec![
                        NodeContent::element(
                            section()
                                .test_id("rc-sec")
                                .children(Some(NodeContent::from("Header"))),
                        ),
                        NodeContent::element(
                            scrollable_area("Body")
                                .test_id("rc-body-sa")
                                .is_full_bleed(true)
                                .height(DefiniteLength::from(px(60.)))
                                .child(text("Scrollable")),
                        ),
                    ]))),
            )
    }
    let mut cfg = EngineConfig::new(windowed_root::<RustScrollableBleedSiblingsScene>());
    cfg.environment.os = Os::MacOs;
    cfg.environment.idiom = Idiom::Desktop;
    cfg.environment.window = Size {
        width: px(600.),
        height: px(700.),
    };
    cfg.viewport = Size {
        width: px(600.),
        height: px(700.),
    };
    let mut rust_app = Headless::start(cfg).map_err(|e| e.to_string())?;
    rust_app.wait_for("Scrollable")?;
    rust_app.wait(Duration::from_millis(40))?;
    let sa1 = rust_app
        .screen()
        .layout("id:rust-inner-sa1")?
        .unwrap()
        .bounds;
    let sa2 = rust_app
        .screen()
        .layout("id:rust-inner-sa2")?
        .unwrap()
        .bounds;
    let rc_sec = rust_app.screen().layout("id:rc-sec")?.unwrap().bounds;
    let rc_sa = rust_app.screen().layout("id:rc-body-sa")?.unwrap().bounds;
    assert!(
        ((sa1.origin.y.0 + sa1.size.height.0) - sa2.origin.y.0).abs() <= 1.5
            && ((rc_sec.origin.y.0 + rc_sec.size.height.0) - rc_sa.origin.y.0).abs() <= 1.5,
        "Rust-native full-bleed ScrollableArea siblings overlapped: sa1={sa1:?}, sa2={sa2:?}, rc_sec={rc_sec:?}, rc_sa={rc_sa:?}"
    );
    Ok(())
}

#[test]
fn stage1_b2_fixed_height_card_constrains_tall_layout_fill_and_percent_scrollable_area()
-> Result<(), String> {
    let source = r#"
import {mount, View} from 'nsh';
import {
  Card, Heading, Layout, LayoutContent, LayoutFooter, LayoutHeader, LayoutPanel, ScrollableArea, Text
} from 'astryx-nsh/native';

const rows = Array.from({length: 30}, (_, i) => Text({children: `Row ${i + 1}`}));
mount(() => View({
  style: {width: 600, height: 1100, padding: 16, gap: 16},
  children: [
    Card({
      testID: 'def-card',
      variant: 'default',
      width: 500,
      height: 240,
      children: Layout({
        testID: 'def-layout',
        height: 'fill',
        header: LayoutHeader({testID: 'def-hdr', hasDivider: true, children: Heading({level: 4, children: 'Pinned Header'})}),
        start: LayoutPanel({label: 'Pinned Sidebar', width: 130, hasDivider: true, children: Text({children: 'Nav'})}),
        content: LayoutContent({testID: 'def-cnt', label: 'Main body', children: View({style: {gap: 8}, children: rows})}),
        footer: LayoutFooter({testID: 'def-ftr', hasDivider: true, children: Text({children: 'Pinned Footer'})})
      })
    }),
    Card({
      testID: 'panel-card',
      variant: 'muted',
      width: 500,
      height: 200,
      children: Layout({
        testID: 'panel-layout',
        height: 'fill',
        start: LayoutPanel({
          testID: 'tall-panel',
          label: 'Tall sidebar',
          width: 160,
          hasDivider: true,
          children: View({style: {gap: 8}, children: rows.map((_, i) => Text({children: `Nav ${i}`}))})
        }),
        content: LayoutContent({children: Text({children: 'Main'})})
      })
    }),
    Card({
      testID: 'sa-card',
      width: 500,
      height: 200,
      children: ScrollableArea({
        testID: 'tall-sa',
        label: 'Inner SA',
        height: '100%',
        isFullBleed: true,
        padding: 3,
        children: View({style: {gap: 6}, children: rows.map((_, i) => Text({children: `SA ${i}`}))})
      })
    })
  ]
}));
"#;
    let mut app = start(source, false, 700., 1200.)?;
    app.wait_for("SA 29")?;
    app.wait(Duration::from_millis(40))?;

    let def_card = app.screen().layout("id:def-card")?.unwrap().bounds;
    let def_layout = app.screen().layout("id:def-layout")?.unwrap().bounds;
    let def_ftr = app.screen().layout("id:def-ftr")?.unwrap().bounds;
    let panel_layout = app.screen().layout("id:panel-layout")?.unwrap().bounds;
    let tall_sa = app.screen().layout("id:tall-sa")?.unwrap().bounds;

    assert!(
        (def_layout.size.height.0 - 238.0).abs() <= 2.0
            && def_ftr.origin.y.0 + def_ftr.size.height.0
                <= def_card.origin.y.0 + def_card.size.height.0 + 1.0,
        "Fixed-height default Card must constrain Layout height='fill' to 238pt and pin Footer inside Card: card={def_card:?}, layout={def_layout:?}, ftr={def_ftr:?}"
    );
    assert!(
        (panel_layout.size.height.0 - 200.0).abs() <= 2.0,
        "Fixed-height muted Card must constrain Layout with tall LayoutPanel to 200pt, got {panel_layout:?}"
    );
    assert!(
        (tall_sa.size.height.0 - 198.0).abs() <= 2.0,
        "Fixed-height default Card must constrain full-bleed ScrollableArea height='100%' to 198pt, got {tall_sa:?}"
    );

    // Inner LayoutContent must actually scroll its overflowing rows.
    let row1_before = app.screen().layout("text:Row 1")?.unwrap().bounds;
    app.scroll("label:Main body", px(80.))?;
    let row1_after = app.screen().layout("text:Row 1")?.unwrap().bounds;
    assert!(
        row1_after.origin.y.0 < row1_before.origin.y.0 - 20.0,
        "LayoutContent inside fixed-height Card should scroll internally: before={row1_before:?}, after={row1_after:?}"
    );
    Ok(())
}

#[test]
fn stage1_b3_layout_and_dialog_isolate_container_padding_and_nested_layout_fills_content()
-> Result<(), String> {
    // 1. Layout consumes parent ContainerPadding without leaking to direct Toolbar/nested Layout slots; Dialog isolates outer Section padding.
    let leak_source = r#"
import {mount, View} from 'nsh';
import {
  Button, Card, Dialog, Heading, Layout, LayoutContent, LayoutHeader, LayoutPanel, Section, Text, Toolbar
} from 'astryx-nsh/native';

mount(() => View({
  style: {width: 700, padding: 32, gap: 24},
  children: [
    Card({
      testID: 'outer-card',
      width: 500,
      height: 220,
      children: Layout({
        testID: 'outer-layout',
        height: 'fill',
        header: Toolbar({
          testID: 'header-toolbar',
          label: 'Header actions',
          dividers: ['bottom'],
          startContent: Button({label: 'Act'})
        }),
        content: Layout({
          testID: 'nested-layout',
          height: 'fill',
          start: LayoutPanel({width: 120, hasDivider: true, children: Text({children: 'Side'})}),
          content: LayoutContent({label: 'Nested Body', children: Text({children: 'Main'})})
        })
      })
    }),
    Section({
      padding: 8,
      children: Dialog({
        isOpen: true,
        isInline: true,
        title: 'Dialog With Layout',
        padding: 4,
        children: Layout({
          testID: 'dialog-layout',
          height: 'auto',
          header: LayoutHeader({hasDivider: true, children: Heading({level: 4, children: 'Modal Header'})}),
          content: LayoutContent({isScrollable: false, children: Text({children: 'Modal Body'})})
        })
      })
    })
  ]
}));
"#;
    let mut app = start(leak_source, false, 800., 800.)?;
    app.wait_for("Modal Body")?;
    app.wait(Duration::from_millis(40))?;

    let outer_layout = app.screen().layout("id:outer-layout")?.unwrap().bounds;
    let header_tb = app.screen().layout("id:header-toolbar")?.unwrap().bounds;
    let nested_layout = app.screen().layout("id:nested-layout")?.unwrap().bounds;
    let dialog = app
        .screen()
        .layout("role:group[Dialog With Layout]")?
        .unwrap()
        .bounds;
    let dialog_layout = app.screen().layout("id:dialog-layout")?.unwrap().bounds;

    assert!(
        (header_tb.origin.x.0 - outer_layout.origin.x.0).abs() <= 1.5
            && (header_tb.origin.y.0 - outer_layout.origin.y.0).abs() <= 1.5
            && (header_tb.size.width.0 - outer_layout.size.width.0).abs() <= 1.5
            && (nested_layout.origin.x.0 - outer_layout.origin.x.0).abs() <= 1.5
            && (nested_layout.size.width.0 - outer_layout.size.width.0).abs() <= 1.5,
        "Layout leaked consumed ContainerPadding into direct children: outer={outer_layout:?}, header_tb={header_tb:?}, nested={nested_layout:?}"
    );
    assert!(
        dialog_layout.origin.x.0 >= dialog.origin.x.0 - 0.5
            && dialog_layout.size.width.0 <= dialog.size.width.0 + 0.5,
        "Dialog leaked outer Section ContainerPadding into Dialog Layout: dialog={dialog:?}, dialog_layout={dialog_layout:?}"
    );

    // 2. Nested Layout height="fill" inside LayoutContent fills full region height while bleeding padding.
    let nested_source = r#"
import {mount, View} from 'nsh';
import {Layout, LayoutContent, LayoutFooter, LayoutHeader, LayoutPanel, Text} from 'astryx-nsh/native';

mount(() => View({
  style: {width: 500, height: 300},
  children: [
    Layout({
      height: 'fill',
      header: LayoutHeader({hasDivider: true, children: Text({children: 'Outer Header'})}),
      content: LayoutContent({
        label: 'Outer Content',
        children: Layout({
          testID: 'inner-fill-layout',
          height: 'fill',
          start: LayoutPanel({width: 110, hasDivider: true, children: Text({children: 'Inner Side'})}),
          content: LayoutContent({label: 'Inner Content', children: Text({children: 'Inner Body'})}),
          footer: LayoutFooter({hasDivider: true, children: Text({children: 'Inner Footer'})})
        })
      })
    })
  ]
}));
"#;
    let mut nested = start(nested_source, false, 600., 400.)?;
    nested.wait_for("Inner Footer")?;
    nested.wait(Duration::from_millis(40))?;
    let outer_content = nested
        .screen()
        .layout("label:Outer Content")?
        .unwrap()
        .bounds;
    let inner_layout = nested
        .screen()
        .layout("id:inner-fill-layout")?
        .unwrap()
        .bounds;
    assert!(
        (inner_layout.size.height.0 - outer_content.size.height.0).abs() <= 2.0
            && (inner_layout.size.width.0 - outer_content.size.width.0).abs() <= 2.0,
        "Nested Layout height='fill' inside LayoutContent should fill Outer Content: outer={outer_content:?}, inner={inner_layout:?}"
    );
    Ok(())
}

#[test]
fn stage1_b4_scrollable_stack_percent_height_in_auto_parent_and_percentage_stack_item_fill()
-> Result<(), String> {
    // 1. Scrollable VStack / HStack with height="100%" inside auto-height parent must not collapse to 0pt.
    let auto_scroll = r#"
import {mount, View} from 'nsh';
import {HStack, Text, VStack} from 'astryx-nsh/native';

mount(() => View({
  style: {width: 600, height: 600, padding: 16, gap: 16},
  children: [
    View({
      style: {width: 300},
      children: [
        VStack({
          testID: 'head-v-stack',
          height: '100%',
          isScrollable: true,
          children: [View({style: {height: 40}, children: [Text({children: 'HeadV'})]})]
        })
      ]
    }),
    View({
      style: {width: 300},
      children: [
        HStack({
          testID: 'head-h-stack',
          height: '100%',
          isScrollable: true,
          children: [View({style: {width: 100, height: 40, flexShrink: 0}, children: [Text({children: 'HeadH'})]})]
        })
      ]
    })
  ]
}));
"#;
    let mut app = start(auto_scroll, false, 700., 700.)?;
    app.wait_for("HeadH")?;
    let head_v = app.screen().layout("id:head-v-stack")?.unwrap().bounds;
    let head_h = app.screen().layout("id:head-h-stack")?.unwrap().bounds;
    assert!(
        (head_v.size.height.0 - 40.0).abs() <= 1.5 && (head_h.size.height.0 - 40.0).abs() <= 1.5,
        "Scrollable Stack with height='100%' inside auto-height parent collapsed: head_v={head_v:?}, head_h={head_h:?}"
    );

    // 2. Stack(width="50%", height="50%") + StackItem(size="fill") must fill 300x200 without triple-scaling.
    let item_fill = r#"
import {mount, View} from 'nsh';
import {Stack, StackItem, Text} from 'astryx-nsh/native';

mount(() => View({
  style: {width: 600, height: 400, alignItems: 'center'},
  children: [
    Stack({
      testID: 'half-stack',
      width: '50%',
      height: '50%',
      children: [
        StackItem({
          testID: 'fill-item',
          accessibilityLabel: 'Fill Item Inner',
          size: 'fill',
          children: View({
            testID: 'fill-item-child',
            style: {width: '100%', height: '100%'},
            children: [Text({children: 'Filled'})]
          })
        })
      ]
    })
  ]
}));
"#;
    let mut fill_app = start(item_fill, false, 800., 600.)?;
    fill_app.wait_for("Filled")?;
    let item_outer = fill_app.screen().layout("id:fill-item")?.unwrap().bounds;
    let item_inner = fill_app
        .screen()
        .layout("label:Fill Item Inner")?
        .unwrap()
        .bounds;
    let item_child = fill_app
        .screen()
        .layout("id:fill-item-child")?
        .unwrap()
        .bounds;
    assert!(
        (item_outer.size.width.0 - 300.0).abs() <= 1.5
            && (item_outer.size.height.0 - 200.0).abs() <= 1.5
            && (item_inner.size.width.0 - 300.0).abs() <= 1.5
            && (item_inner.size.height.0 - 200.0).abs() <= 1.5
            && (item_child.size.width.0 - 300.0).abs() <= 1.5
            && (item_child.size.height.0 - 200.0).abs() <= 1.5,
        "StackItem size='fill' inside 300x200 Stack(width='50%', height='50%') did not fill 300x200: outer={item_outer:?}, inner={item_inner:?}, child={item_child:?}"
    );
    Ok(())
}

#[test]
fn stage3_f1_block_bleed_has_zero_layout_oscillation_in_parallel_columns() -> Result<(), String> {
    let source = r#"
import {mount, signal, View} from 'nsh';
import {Card, HStack, Section, Text} from 'astryx-nsh/native';

mount(() => {
  const cardLayouts = signal(0);
  const rawLayouts = signal(0);
  return View({
    style: {width: 600, height: 500, padding: 16, gap: 12},
    children: [
      Card({
        testID: 'hstack-card',
        variant: 'muted',
        padding: 4,
        width: 500,
        onLayout: () => cardLayouts.set(cardLayouts() + 1),
        children: HStack({
          align: 'start',
          gap: 3,
          children: [
            Section({
              testID: 'col-left',
              width: 200,
              height: 80,
              children: Text({children: 'Left 80'})
            }),
            Section({
              testID: 'col-right',
              width: 200,
              height: 90,
              children: Text({children: 'Right 90'})
            })
          ]
        })
      }),
      Card({
        testID: 'raw-row-card',
        variant: 'muted',
        padding: 4,
        width: 500,
        onLayout: () => rawLayouts.set(rawLayouts() + 1),
        children: View({
          style: {flexDirection: 'row', alignItems: 'flex-start', gap: 12},
          children: [
            Section({
              testID: 'raw-left',
              width: 200,
              height: 80,
              children: Text({children: 'Raw 80'})
            }),
            Section({
              testID: 'raw-right',
              width: 200,
              height: 90,
              children: Text({children: 'Raw 90'})
            })
          ]
        })
      }),
      Text({get children() { return `card_on_layout_count=${cardLayouts()},${rawLayouts()}`; }})
    ]
  });
});
"#;
    let mut app = start(source, false, 700., 600.)?;
    app.wait_for("Raw 90")?;

    let mut sampled_heights = Vec::new();
    let mut raw_heights = Vec::new();
    for _ in 0..6 {
        app.wait(Duration::from_millis(25))?;
        sampled_heights.push(
            app.screen()
                .layout("id:hstack-card")?
                .unwrap()
                .bounds
                .size
                .height
                .0,
        );
        raw_heights.push(
            app.screen()
                .layout("id:raw-row-card")?
                .unwrap()
                .bounds
                .size
                .height
                .0,
        );
    }
    let count_line = app
        .screen()
        .layout_nodes()
        .into_iter()
        .filter_map(|n| n.text.map(|t| t.text.text.to_string()))
        .find(|t| t.starts_with("card_on_layout_count="))
        .unwrap_or_default();
    let counts: Vec<u64> = count_line
        .strip_prefix("card_on_layout_count=")
        .unwrap_or_default()
        .split(',')
        .filter_map(|s| s.parse().ok())
        .collect();
    let hstack_count = counts.first().copied().unwrap_or(0);
    let raw_count = counts.get(1).copied().unwrap_or(0);

    let min_h = sampled_heights
        .iter()
        .copied()
        .fold(f32::INFINITY, f32::min);
    let max_h = sampled_heights
        .iter()
        .copied()
        .fold(f32::NEG_INFINITY, f32::max);
    let raw_min = raw_heights.iter().copied().fold(f32::INFINITY, f32::min);
    let raw_max = raw_heights
        .iter()
        .copied()
        .fold(f32::NEG_INFINITY, f32::max);
    assert!(
        hstack_count <= 10 && (max_h - min_h).abs() <= 0.5,
        "HStack Card oscillated: heights={sampled_heights:?}, count={hstack_count}"
    );
    assert!(
        raw_count <= 10 && (raw_max - raw_min).abs() <= 0.5,
        "Raw flex-row Card oscillated: heights={raw_heights:?}, count={raw_count}"
    );

    // Sections inside HStack must not bleed Card's inline padding horizontally into each other.
    let left = app.screen().layout("id:col-left")?.unwrap().bounds;
    let right = app.screen().layout("id:col-right")?.unwrap().bounds;
    assert!(
        right.origin.x.0 >= left.origin.x.0 + left.size.width.0 + 10.0,
        "Sections inside HStack overlapped horizontally: left={left:?}, right={right:?}"
    );
    Ok(())
}

#[test]
fn stage3_f2_wrapper_children_never_lock_into_parasitic_bleed_and_preserve_non_bleed_edges()
-> Result<(), String> {
    let source = r#"
import {mount, View} from 'nsh';
import {Button, Card, Heading, Section, Stack, Text, Toolbar} from 'astryx-nsh/native';

mount(() => View({
  style: {width: 700, height: 700, padding: 16, gap: 20},
  children: [
    Card({
      testID: 'stack-card',
      width: 600,
      padding: 8,
      children: Stack({
        children: [
          Toolbar({
            testID: 'stack-tb',
            label: 'Stack toolbar',
            dividers: ['bottom'],
            centerContent: Heading({level: 4, children: 'Document'}),
            endContent: Button({label: 'Save', variant: 'primary'})
          }),
          Section({
            testID: 'stack-sec',
            children: Text({children: 'Stack body'})
          })
        ]
      })
    }),
    Card({
      testID: 'thunk-card',
      width: 600,
      padding: 8,
      children: () => [
        Toolbar({
          testID: 'thunk-tb',
          label: 'Thunk toolbar',
          dividers: ['bottom'],
          centerContent: Heading({level: 4, children: 'Thunk Document'}),
          endContent: Button({label: 'Apply', variant: 'primary'})
        }),
        Section({
          testID: 'thunk-sec',
          children: Text({children: 'Thunk body'})
        })
      ]
    }),
    Card({
      testID: 'mixed-card',
      variant: 'muted',
      width: 600,
      padding: 4,
      children: [
        Text({testID: 'mixed-top', children: 'Top intro'}),
        Section({testID: 'mixed-mid', children: Text({children: 'Mid section'})}),
        Text({testID: 'mixed-bot', children: 'Bottom outro'})
      ]
    })
  ]
}));
"#;
    let mut app = start(source, false, 800., 800.)?;
    app.wait_for("Bottom outro")?;
    app.wait(Duration::from_millis(60))?;

    let stack_tb = app.screen().layout("id:stack-tb")?.unwrap().bounds;
    let stack_sec = app.screen().layout("id:stack-sec")?.unwrap().bounds;
    let thunk_tb = app.screen().layout("id:thunk-tb")?.unwrap().bounds;
    let thunk_sec = app.screen().layout("id:thunk-sec")?.unwrap().bounds;

    let stack_overlap = (stack_tb.origin.y.0 + stack_tb.size.height.0) - stack_sec.origin.y.0;
    let thunk_overlap = (thunk_tb.origin.y.0 + thunk_tb.size.height.0) - thunk_sec.origin.y.0;
    assert!(
        stack_overlap.abs() <= 1.5 && thunk_overlap.abs() <= 1.5,
        "Sibling Section overlapped Toolbar with large padding: stack_overlap={stack_overlap}pt, thunk_overlap={thunk_overlap}pt"
    );

    // Non-bleeding top/bottom siblings keep the container's 16pt block padding.
    let mixed_card = app.screen().layout("id:mixed-card")?.unwrap().bounds;
    let mixed_top = app.screen().layout("id:mixed-top")?.unwrap().bounds;
    let mixed_bot = app.screen().layout("id:mixed-bot")?.unwrap().bounds;
    assert!(
        ((mixed_top.origin.y.0 - mixed_card.origin.y.0) - 16.0).abs() <= 1.5,
        "Card top padding should be preserved above non-bleeding Text: card={mixed_card:?}, top={mixed_top:?}"
    );
    let bottom_pad = (mixed_card.origin.y.0 + mixed_card.size.height.0)
        - (mixed_bot.origin.y.0 + mixed_bot.size.height.0);
    assert!(
        (bottom_pad - 16.0).abs() <= 1.5,
        "Card bottom padding should be preserved below non-bleeding Text (got {bottom_pad}pt): card={mixed_card:?}, bot={mixed_bot:?}"
    );
    Ok(())
}

#[test]
fn stage3_f3_fixed_height_containers_update_on_dynamic_siblings_and_overflowing_sections()
-> Result<(), String> {
    let source = r#"
import {mount, signal, View} from 'nsh';
import {
  Button, Heading, Layout, LayoutContent, Section, SelectableCard, Stack, Text, Toolbar
} from 'astryx-nsh/native';

mount(() => {
  const showHeader = signal(false);
  return View({
    style: {width: 700, height: 800, padding: 16, gap: 20},
    children: [
      Button({label: 'Toggle header', onClick: () => showHeader.set(!showHeader())}),
      View({
        style: {width: 500, height: 200},
        children: [
          Layout({
            height: 'fill',
            content: LayoutContent({
              testID: 'fixed-lc',
              isScrollable: false,
              padding: 4,
              children: [
                () => showHeader() ? Toolbar({
                  testID: 'lc-dyn-tb',
                  label: 'LC toolbar',
                  dividers: ['bottom'],
                  centerContent: Heading({level: 4, children: 'Header'})
                }) : null,
                Stack({
                  children: [
                    Section({
                      testID: 'lc-wrapped-sec',
                      variant: 'muted',
                      children: Text({children: 'LC body'})
                    })
                  ]
                })
              ]
            })
          })
        ]
      }),
      SelectableCard({
        testID: 'fixed-sel-card',
        label: 'Fixed selectable card',
        width: 500,
        height: 200,
        padding: 4,
        isSelected: false,
        children: [
          () => showHeader() ? Toolbar({
            testID: 'sel-dyn-tb',
            label: 'Sel toolbar',
            dividers: ['bottom'],
            centerContent: Heading({level: 4, children: 'Card Header'})
          }) : null,
          Stack({
            children: [
              Section({
                testID: 'sel-wrapped-sec',
                variant: 'muted',
                children: Text({children: 'Card body'})
              })
            ]
          })
        ]
      }),
      Section({
        testID: 'fixed-sec-parent',
        width: 500,
        height: 160,
        padding: 4,
        children: [
          Section({
            testID: 'direct-first',
            minHeight: 160,
            children: Text({children: 'Direct first 160'})
          }),
          Section({
            testID: 'direct-second',
            children: Text({children: 'Direct second'})
          })
        ]
      })
    ]
  });
});
"#;
    let mut app = start(source, false, 800., 900.)?;
    app.wait_for("Direct second")?;
    app.wait(Duration::from_millis(50))?;

    let d1 = app.screen().layout("id:direct-first")?.unwrap().bounds;
    let d2 = app.screen().layout("id:direct-second")?.unwrap().bounds;
    let direct_overlap = (d1.origin.y.0 + d1.size.height.0) - d2.origin.y.0;

    app.press("role:button[Toggle header]")?;
    app.wait_for("Card Header")?;
    app.wait(Duration::from_millis(50))?;

    let lc_tb = app.screen().layout("id:lc-dyn-tb")?.unwrap().bounds;
    let lc_sec = app.screen().layout("id:lc-wrapped-sec")?.unwrap().bounds;
    let lc_overlap = (lc_tb.origin.y.0 + lc_tb.size.height.0) - lc_sec.origin.y.0;

    let sel_tb = app.screen().layout("id:sel-dyn-tb")?.unwrap().bounds;
    let sel_sec = app.screen().layout("id:sel-wrapped-sec")?.unwrap().bounds;
    let sel_overlap = (sel_tb.origin.y.0 + sel_tb.size.height.0) - sel_sec.origin.y.0;

    assert!(
        lc_overlap.abs() <= 1.5 && sel_overlap.abs() <= 1.5 && direct_overlap.abs() <= 1.5,
        "Fixed-height container bleed overlapped siblings: lc_overlap={lc_overlap}pt, sel_overlap={sel_overlap}pt, direct_overlap={direct_overlap}pt"
    );
    Ok(())
}

#[test]
fn stage3_f4_fixed_height_card_supports_percent_section_sibling_scrollable_and_auto_parent_card()
-> Result<(), String> {
    let source = r#"
import {mount, View} from 'nsh';
import {
  Button, Card, Heading, ScrollableArea, Section, Text, Toolbar
} from 'astryx-nsh/native';

const rows = Array.from({length: 25}, (_, i) => Text({children: `Row ${i + 1}`}));

mount(() => View({
  style: {width: 700, height: 800, padding: 16, gap: 24},
  children: [
    Card({
      testID: 'pct-sec-card',
      width: 500,
      height: 200,
      padding: 4,
      children: Section({
        testID: 'pct-sec',
        height: '100%',
        variant: 'muted',
        children: Text({children: 'Full height section'})
      })
    }),
    Card({
      testID: 'tb-sa-card',
      width: 500,
      height: 220,
      padding: 4,
      children: [
        Toolbar({
          testID: 'card-tb',
          label: 'Card toolbar',
          dividers: ['bottom'],
          centerContent: Heading({level: 4, children: 'Items'}),
          endContent: Button({label: 'New', variant: 'primary'})
        }),
        ScrollableArea({
          testID: 'card-sa',
          label: 'Card items',
          height: '100%',
          isFullBleed: true,
          padding: 3,
          children: View({style: {gap: 6}, children: rows})
        })
      ]
    }),
    View({
      style: {width: 500},
      children: [
        Card({
          testID: 'auto-pct-card',
          height: '100%',
          children: Text({children: 'Auto parent percent card'})
        })
      ]
    })
  ]
}));
"#;
    let mut app = start(source, false, 800., 900.)?;
    app.wait_for("Auto parent percent card")?;
    app.wait(Duration::from_millis(50))?;

    let pct_sec = app.screen().layout("id:pct-sec")?.unwrap().bounds;
    let tb_sa_card = app.screen().layout("id:tb-sa-card")?.unwrap().bounds;
    let card_tb = app.screen().layout("id:card-tb")?.unwrap().bounds;
    let card_sa = app.screen().layout("id:card-sa")?.unwrap().bounds;
    let auto_pct_card = app.screen().layout("id:auto-pct-card")?.unwrap().bounds;

    let outer_card_scroll = app
        .screen()
        .layout_nodes()
        .into_iter()
        .find(|n| n.kind == ViewKind::Scroll && (n.bounds.size.height.0 - 218.0).abs() < 2.0)
        .and_then(|n| n.scroll.and_then(|s| s.content_size));

    let card_inner_bottom = tb_sa_card.origin.y.0 + tb_sa_card.size.height.0 - 1.0;
    let sa_bottom = card_sa.origin.y.0 + card_sa.size.height.0;
    let sa_overflow = sa_bottom - card_inner_bottom;

    assert!(
        (pct_sec.size.height.0 - 198.0).abs() <= 1.5,
        "Section(height='100%') inside 200pt Card(padding=4) should fill 198pt, got {}pt",
        pct_sec.size.height.0
    );
    assert!(
        card_tb.size.height.0 >= 40.0
            && sa_overflow.abs() <= 1.5
            && outer_card_scroll.is_none_or(|c| c.height.0 <= 219.0),
        "Toolbar+ScrollableArea(height='100%') should fit Card with zero outer scroll: tb={card_tb:?}, sa={card_sa:?}, sa_overflow={sa_overflow}pt, outer_scroll={outer_card_scroll:?}"
    );
    assert!(
        auto_pct_card.size.height.0 >= 30.0,
        "Card(height='100%') inside auto-height parent must not collapse to 0pt, got {auto_pct_card:?}"
    );
    Ok(())
}
