#![cfg(not(target_arch = "wasm32"))]

use nsh_core::{
    Color, MountItem, NodeId, ViewStyle,
    geometry::{Size, px},
    platform::{ColorScheme, Idiom, Os},
};
use nsh_engine::{Bundle, EngineConfig};
use nsh_testing::Headless;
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
            sel_style.borders.colors,
            [expected_accent; 4],
            "Selected SelectableCard ({mode}) outer border should match theme::accent ({expected_accent:?}), got {:?}",
            sel_style.borders
        );
        assert_ne!(
            unsel_style.borders.colors,
            [expected_accent; 4],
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
    let scroll_bounds = scrollable.screen().layout("id:scroll-stack")?.unwrap().bounds;
    assert!(
        (scroll_bounds.size.width.0 - 400.0).abs() <= 1.5
            && (scroll_bounds.size.height.0 - 120.0).abs() <= 1.5,
        "Scrollable Stack with width='100%' maxWidth=400 height=120 should be 400x120, got {scroll_bounds:?}"
    );
    Ok(())
}
