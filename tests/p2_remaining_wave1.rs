#![cfg(not(target_arch = "wasm32"))]

use nsh_core::{
    Checked, Command,
    platform::{Idiom, Os},
};
use nsh_engine::{Bundle, EngineConfig};
use nsh_testing::Headless;

fn app(source: &str) -> Result<Headless, String> {
    let mut config = EngineConfig::new(Bundle::source(source.to_owned()));
    config.ui_sets = vec![astryx_nsh::registry()];
    config.environment.os = Os::MacOs;
    config.environment.idiom = Idiom::Desktop;
    Headless::start(config).map_err(|e| e.to_string())
}

fn announcements(app: &Headless) -> Vec<String> {
    app.screen()
        .commands()
        .iter()
        .filter_map(|(_, cmd)| match cmd {
            Command::Announce(message) => Some(message.clone()),
            _ => None,
        })
        .collect()
}

#[test]
fn center_aligns_axes_and_resolves_padding_precedence() -> Result<(), String> {
    let mut app = app(
        r#"
import {mount, View, Text} from 'nsh';
import {Center} from 'astryx-nsh/native';

mount(() => View({style: {width: 400}, children: [
  Center({
    testID: 'center-both',
    width: 200,
    height: 100,
    children: View({testID: 'child-both', style: {width: 40, height: 20}, children: Text({children: 'Both'})}),
  }),
  Center({
    testID: 'center-horiz',
    axis: 'horizontal',
    width: 200,
    height: 100,
    children: View({testID: 'child-horiz', style: {width: 40, height: 20}, children: Text({children: 'Horiz'})}),
  }),
  Center({
    testID: 'center-vert',
    axis: 'vertical',
    width: 200,
    height: 100,
    children: View({testID: 'child-vert', style: {width: 40, height: 20}, children: Text({children: 'Vert'})}),
  }),
  Center({
    testID: 'center-pad',
    axis: 'vertical',
    width: 200,
    height: 80,
    padding: 2,
    paddingInline: 4,
    paddingInlineStart: 6,
    paddingBlockStart: 3,
    children: View({testID: 'child-pad', style: {width: 40, height: 20}, children: Text({children: 'Pad'})}),
  }),
  Center({
    testID: 'center-inline',
    isInline: true,
    children: View({style: {width: 60, height: 20}, children: Text({children: 'Inline'})}),
  }),
]}));
"#,
    )?;
    app.wait_for("Inline")?;

    let both_box = app.screen().layout("center-both")?.unwrap().bounds;
    let both_child = app.screen().layout("child-both")?.unwrap().bounds;
    // Centered on both axes inside 200x100: child (40x20) at (+80, +40)
    assert!(((both_child.origin.x.0 - both_box.origin.x.0) - 80.).abs() < 2.);
    assert!(((both_child.origin.y.0 - both_box.origin.y.0) - 40.).abs() < 2.);

    let horiz_box = app.screen().layout("center-horiz")?.unwrap().bounds;
    let horiz_child = app.screen().layout("child-horiz")?.unwrap().bounds;
    assert!(((horiz_child.origin.x.0 - horiz_box.origin.x.0) - 80.).abs() < 2.);
    assert!((horiz_child.origin.y.0 - horiz_box.origin.y.0).abs() < 2.);

    let vert_box = app.screen().layout("center-vert")?.unwrap().bounds;
    let vert_child = app.screen().layout("child-vert")?.unwrap().bounds;
    assert!((vert_child.origin.x.0 - vert_box.origin.x.0).abs() < 2.);
    assert!(((vert_child.origin.y.0 - vert_box.origin.y.0) - 40.).abs() < 2.);

    // paddingInlineStart (6 * 4 = 24pt) overrides paddingInline (16pt) and padding (8pt)
    let pad_box = app.screen().layout("center-pad")?.unwrap().bounds;
    let pad_child = app.screen().layout("child-pad")?.unwrap().bounds;
    assert!(((pad_child.origin.x.0 - pad_box.origin.x.0) - 24.).abs() < 2.);

    // isInline shrink-wraps to child width (60pt) instead of stretching to 400pt
    let inline_box = app.screen().layout("center-inline")?.unwrap().bounds;
    assert!((inline_box.size.width.0 - 60.).abs() < 2.);
    Ok(())
}

#[test]
fn field_status_renders_variants_and_announces_on_mount_and_update() -> Result<(), String> {
    let mut app = app(
        r#"
import {mount, View, signal} from 'nsh';
import {FieldStatus, Button} from 'astryx-nsh/native';

mount(() => {
  const statusType = signal('error');
  const message = signal('Email is required');
  return View({children: [
    FieldStatus({
      id: 'attached-status',
      type: 'warning',
      message: 'Caps lock is on',
      variant: 'attached',
    }),
    FieldStatus({
      id: 'detached-status',
      get type() { return statusType(); },
      get message() { return message(); },
      variant: 'detached',
    }),
    FieldStatus({
      id: 'tooltip-status',
      type: 'success',
      message: 'Saved draft',
      variant: 'tooltip',
    }),
    Button({
      label: 'Resolve error',
      onClick: () => {
        statusType.set('success');
        message.set('Email looks good');
      },
    }),
  ]});
});
"#,
    )?;
    app.wait_for("Caps lock is on")?;
    app.wait_for("Email is required")?;
    app.wait_for("Saved draft")?;

    let initial = announcements(&app);
    assert!(
        initial.iter().any(|m| m == "Email is required"),
        "expected mount announcement, got {initial:?}"
    );
    assert!(
        initial.iter().any(|m| m == "Caps lock is on"),
        "expected attached mount announcement, got {initial:?}"
    );

    app.press("role:button[Resolve error]")?;
    app.wait_for("Email looks good")?;

    let after = announcements(&app);
    assert!(
        after.iter().any(|m| m == "Email looks good"),
        "expected updated announcement, got {after:?}"
    );
    Ok(())
}

#[test]
fn indicators_render_dimensions_children_override_and_stay_a11y_hidden() -> Result<(), String> {
    let mut app = app(
        r#"
import {mount, View, Text} from 'nsh';
import {
  CheckboxIndicator,
  RadioIndicator,
  CheckIndicator,
} from 'astryx-nsh/native';

mount(() => View({children: [
  CheckboxIndicator({testID: 'cb-sm', state: 'checked', size: 'sm'}),
  CheckboxIndicator({testID: 'cb-md', state: 'indeterminate', size: 'md'}),
  CheckboxIndicator({
    testID: 'cb-override',
    state: 'unchecked',
    size: 'md',
    children: Text({children: 'BusyBox'}),
  }),
  RadioIndicator({testID: 'radio-sm', state: 'checked', size: 'sm'}),
  RadioIndicator({testID: 'radio-md', state: 'unchecked', size: 'md', isDisabled: true}),
  CheckIndicator({testID: 'check-off', state: 'unchecked'}),
  CheckIndicator({testID: 'check-on', state: 'checked'}),
  CheckIndicator({
    testID: 'check-override',
    state: 'unchecked',
    children: Text({children: 'Spin'}),
  }),
  Text({children: 'Ready'}),
]}));
"#,
    )?;
    app.wait_for("Ready")?;

    let cb_sm = app.screen().layout("cb-sm")?.unwrap().bounds.size;
    let cb_md = app.screen().layout("cb-md")?.unwrap().bounds.size;
    assert!((cb_sm.width.0 - 20.).abs() < 1. && (cb_sm.height.0 - 20.).abs() < 1.);
    assert!((cb_md.width.0 - 24.).abs() < 1. && (cb_md.height.0 - 24.).abs() < 1.);

    let radio_sm = app.screen().layout("radio-sm")?.unwrap().bounds.size;
    let radio_md = app.screen().layout("radio-md")?.unwrap().bounds.size;
    assert!((radio_sm.width.0 - 20.).abs() < 1. && (radio_sm.height.0 - 20.).abs() < 1.);
    assert!((radio_md.width.0 - 24.).abs() < 1. && (radio_md.height.0 - 24.).abs() < 1.);

    // Unchecked CheckIndicator with no renderable children renders nothing
    assert!(app.screen().layout("check-off")?.is_none());
    // Checked CheckIndicator renders 16x16 slot
    let check_on = app.screen().layout("check-on")?.unwrap().bounds.size;
    assert!((check_on.width.0 - 16.).abs() < 1. && (check_on.height.0 - 16.).abs() < 1.);

    // Children override renders inside the indicator even when unchecked
    assert!(app.screen().layout("cb-override")?.is_some());
    assert!(app.screen().layout("check-override")?.is_some());

    // Decorative indicators do not expose interactive roles
    assert!(!app.screen().matches("role:checkbox")?);
    assert!(!app.screen().matches("role:radio")?);
    Ok(())
}

#[test]
fn input_group_propagates_size_disabled_and_renders_addons() -> Result<(), String> {
    let mut app = app(
        r#"
import {mount, View, Text, signal, context} from 'nsh';
import {
  InputGroup,
  InputGroupText,
  TextInput,
  Button,
  IconButton,
} from 'astryx-nsh/native';

// Mirror the JS context contract exposed by astryx-nsh/InputGroup
const GroupCtx = context(null);
function Probe() {
  const ctx = GroupCtx();
  return Text({children: ctx ? `InGroup:${ctx.isInGroup}:${ctx.labelID}` : 'OutsideGroup'});
}

mount(() => {
  const amount = signal('42');
  const clicks = signal(0);
  const disabledClicks = signal(0);
  return View({style: {width: 480}, children: [
    Probe(),
    GroupCtx.Provider({
      value: {isInGroup: true, labelID: 'price-label'},
      get children() {
        return InputGroup({
          label: 'Price',
          labelID: 'price-label',
          size: 'lg',
          status: {type: 'error', message: 'Amount exceeds budget'},
          get children() {
            return [
              InputGroupText({testID: 'prefix', children: '$'}),
              TextInput({
                testID: 'amount-input',
                label: 'Amount',
                isLabelHidden: true,
                get value() { return amount(); },
                onChange: next => amount.set(next),
              }),
              Button({
                testID: 'inherited-btn',
                label: 'Apply',
                onClick: () => clicks.set(clicks() + 1),
              }),
              Button({
                testID: 'override-btn',
                label: 'Reset',
                size: 'sm',
                onClick: () => amount.set('0'),
              }),
              IconButton({
                testID: 'inherited-icon-btn',
                label: 'Help',
                icon: 'info',
              }),
              Probe(),
            ];
          },
        });
      },
    }),
    InputGroup({
      label: 'Locked group',
      isDisabled: true,
      children: [
        InputGroupText({children: 'https://'}),
        TextInput({
          label: 'Domain',
          isLabelHidden: true,
          value: 'example.com',
        }),
        Button({
          label: 'Blocked action',
          onClick: () => disabledClicks.set(disabledClicks() + 1),
        }),
      ],
    }),
    Text({get children() { return `Clicks=${clicks()} Blocked=${disabledClicks()} Amount=${amount()}`; }}),
  ]});
});
"#,
    )?;

    app.wait_for("OutsideGroup")?;
    app.wait_for("InGroup:true:price-label")?;
    app.wait_for("Amount exceeds budget")?;
    app.wait_for("$")?;
    app.wait_for("text:https://")?;

    // Inherited size="lg" -> 36pt inner height (38pt with 1pt border on input & stretched addon),
    // 36pt on button & icon button; explicit size="sm" -> 28pt
    let prefix = app.screen().layout("prefix")?.unwrap().bounds.size;
    let amount_input = app.screen().layout("amount-input")?.unwrap().bounds.size;
    let inherited_btn = app.screen().layout("inherited-btn")?.unwrap().bounds.size;
    let override_btn = app.screen().layout("override-btn")?.unwrap().bounds.size;
    let icon_btn = app.screen().layout("inherited-icon-btn")?.unwrap().bounds.size;
    assert!(
        (prefix.height.0 - amount_input.height.0).abs() < 2. && prefix.height.0 >= 36.,
        "prefix height {} vs input height {}",
        prefix.height.0,
        amount_input.height.0
    );
    assert!(
        (inherited_btn.height.0 - 36.).abs() < 2.,
        "inherited btn height {}",
        inherited_btn.height.0
    );
    assert!(
        (override_btn.height.0 - 28.).abs() < 2.,
        "override btn height {}",
        override_btn.height.0
    );
    assert!(
        (icon_btn.height.0 - 36.).abs() < 2.,
        "icon btn height {}",
        icon_btn.height.0
    );

    // Enabled button inside InputGroup works
    app.press("role:button[Apply]")?;
    app.wait_for("Clicks=1 Blocked=0 Amount=42")?;

    // Disabled InputGroup propagates disabled state to nested TextInput and Button
    assert!(app.screen().accessibility_state("role:button[Blocked action]")?.disabled);
    assert!(app.screen().accessibility_state("role:textbox[Domain]")?.disabled);
    let _ = app.press("role:button[Blocked action]");
    assert!(app.screen().shows("Clicks=1 Blocked=0 Amount=42"));
    Ok(())
}

#[test]
fn checkbox_list_collection_async_loading_standalone_readonly_and_disabled() -> Result<(), String> {
    let mut app = app(
        r#"
import {mount, View, Text, signal} from 'nsh';
import {CheckboxList, CheckboxListItem, Button} from 'astryx-nsh/native';

mount(() => {
  const selected = signal(['email']);
  const actionCount = signal(0);
  let resolvePending = null;
  const standalone = signal('indeterminate');
  const roValues = signal(['a']);
  const disabledValues = signal(['x']);

  return View({children: [
    CheckboxList({
      label: 'Notifications',
      get value() { return selected(); },
      onChange: next => selected.set(next),
      changeAction: next => {
        actionCount.set(actionCount() + 1);
        if (next.includes('sms') && !resolvePending) {
          return new Promise(res => { resolvePending = res; });
        }
      },
      children: [
        CheckboxListItem({label: 'Email', value: 'email', description: 'Daily digest'}),
        CheckboxListItem({label: 'SMS', value: 'sms'}),
        CheckboxListItem({label: 'Push', value: 'push'}),
      ],
    }),
    Button({
      label: 'Finish async',
      onClick: () => {
        if (resolvePending) {
          const done = resolvePending;
          resolvePending = null;
          done();
        }
      },
    }),
    CheckboxList({
      label: 'Standalone list',
      children: [
        CheckboxListItem({
          label: 'Select all',
          get isChecked() { return standalone(); },
          onCheck: next => standalone.set(next),
        }),
      ],
    }),
    CheckboxList({
      label: 'Read only list',
      isReadOnly: true,
      get value() { return roValues(); },
      onChange: next => roValues.set(next),
      children: [
        CheckboxListItem({label: 'Locked Option', value: 'a'}),
      ],
    }),
    CheckboxList({
      label: 'Disabled list',
      isDisabled: true,
      disabledMessage: 'Admin permission required',
      get value() { return disabledValues(); },
      onChange: next => disabledValues.set(next),
      children: [
        CheckboxListItem({label: 'Unavailable Option', value: 'x'}),
      ],
    }),
    Text({get children() {
      return `Selected=${selected().join(',')} Actions=${actionCount()} Standalone=${standalone()} RO=${roValues().join(',')} Dis=${disabledValues().join(',')}`;
    }}),
  ]});
});
"#,
    )?;

    app.wait_for("Selected=email Actions=0 Standalone=indeterminate RO=a Dis=x")?;
    assert_eq!(
        app.screen().accessibility(Some("role:checkbox[Email]"))?.unwrap().checked,
        Some(Checked::True)
    );
    assert_eq!(
        app.screen().accessibility(Some("role:checkbox[SMS]"))?.unwrap().checked,
        Some(Checked::False)
    );

    // Trigger pending async changeAction on SMS
    app.press("role:checkbox[SMS]")?;
    app.wait_for("Selected=email,sms Actions=1 Standalone=indeterminate RO=a Dis=x")?;
    assert!(app.screen().accessibility_state("role:checkbox[SMS]")?.busy);
    assert!(!app.screen().accessibility_state("role:checkbox[Push]")?.busy);

    // Re-toggling SMS while pending is blocked, while Push remains interactive
    app.press("role:checkbox[SMS]")?;
    app.press("role:checkbox[Push]")?;
    app.wait_for("Selected=email,sms,push Actions=2 Standalone=indeterminate RO=a Dis=x")?;

    // Finish pending async action -> SMS clears busy
    app.press("role:button[Finish async]")?;
    app.wait_for("Selected=email,sms,push Actions=2 Standalone=indeterminate RO=a Dis=x")?;
    assert!(!app.screen().accessibility_state("role:checkbox[SMS]")?.busy);

    // Pressing row description text delegates to toggling Email off
    app.press("text:Daily digest")?;
    app.wait_for("Selected=sms,push Actions=3 Standalone=indeterminate RO=a Dis=x")?;

    // Standalone mode: indeterminate -> true -> false
    assert_eq!(
        app.screen().accessibility(Some("role:checkbox[Select all]"))?.unwrap().checked,
        Some(Checked::Mixed)
    );
    app.press("role:checkbox[Select all]")?;
    app.wait_for("Selected=sms,push Actions=3 Standalone=true RO=a Dis=x")?;
    app.press("role:checkbox[Select all]")?;
    app.wait_for("Selected=sms,push Actions=3 Standalone=false RO=a Dis=x")?;

    // Read-only and disabled lists block toggling
    app.press("role:checkbox[Locked Option]")?;
    let _ = app.press("role:checkbox[Unavailable Option]");
    assert!(app.screen().shows("Selected=sms,push Actions=3 Standalone=false RO=a Dis=x"));
    assert!(app.screen().accessibility_state("role:checkbox[Unavailable Option]")?.disabled);
    Ok(())
}

#[test]
fn item_supports_layouts_selection_roles_interactions_links_and_swipe() -> Result<(), String> {
    let mut app = app(
        r#"
import {mount, View, Text, signal} from 'nsh';
import {Item, createSwipe} from 'astryx-nsh/native';

mount(() => {
  const clicks = signal(0);
  const blocked = signal(0);
  const swipeDef = createSwipe({
    trailing: [{
      id: 'archive',
      label: 'Archive',
      onActivate: () => {},
    }],
  });

  return View({style: {width: 400}, children: [
    Item({
      testID: 'stacked-item',
      label: Text({testID: 'stacked-label', children: 'Stacked Title'}),
      description: Text({testID: 'stacked-desc', children: 'Stacked Detail'}),
      marker: Text({children: '1.'}),
      startContent: Text({children: 'Start'}),
      endContent: Text({children: 'End'}),
    }),
    Item({
      testID: 'inline-item',
      layout: 'inline',
      label: Text({testID: 'inline-label', children: 'Inline Title'}),
      description: Text({testID: 'inline-desc', children: 'Inline Detail'}),
    }),
    Item({
      role: 'option',
      label: 'Selected Option',
      isSelected: true,
    }),
    Item({
      label: 'Current Row',
      isSelected: true,
      onClick: () => clicks.set(clicks() + 1),
    }),
    Item({
      label: 'Disabled Row',
      isDisabled: true,
      onClick: () => blocked.set(blocked() + 1),
    }),
    Item({
      label: 'Docs Link',
      href: 'https://example.com/item-docs',
    }),
    Item({
      label: 'Prevented Link',
      href: 'https://example.com/blocked-docs',
      onClick: e => e.preventDefault(),
    }),
    Item({
      label: 'Swipeable Row',
      itemKey: 'row-1',
      swipe: swipeDef,
    }),
    Text({get children() { return `Clicks=${clicks()} Blocked=${blocked()}`; }}),
  ]});
});
"#,
    )?;

    app.wait_for("Clicks=0 Blocked=0")?;
    app.wait_for("Swipeable Row")?;

    // Stacked puts description below label; inline places description to the right on the same row
    let s_label = app.screen().layout("stacked-label")?.unwrap().bounds;
    let s_desc = app.screen().layout("stacked-desc")?.unwrap().bounds;
    assert!(s_desc.origin.y.0 > s_label.origin.y.0);

    let i_label = app.screen().layout("inline-label")?.unwrap().bounds;
    let i_desc = app.screen().layout("inline-desc")?.unwrap().bounds;
    assert!(i_desc.origin.x.0 > i_label.origin.x.0);
    assert!((i_desc.origin.y.0 - i_label.origin.y.0).abs() < 6.);

    // Selection ARIA: role="option" gets aria-selected; button row gets aria-current instead
    let option_state = app.screen().accessibility_state("role:option[Selected Option]")?;
    assert!(option_state.selected);
    let current_state = app.screen().accessibility_state("role:button[Current Row]")?;
    assert!(!current_state.selected);
    assert!(current_state.current.is_some());

    // Clickable row works; disabled row stays blocked
    app.press("role:button[Current Row]")?;
    app.wait_for("Clicks=1 Blocked=0")?;
    assert!(app.screen().accessibility_state("role:button[Disabled Row]")?.disabled);
    let _ = app.press("role:button[Disabled Row]");
    assert!(app.screen().shows("Clicks=1 Blocked=0"));

    // Link row opens URL; preventDefault suppresses navigation
    app.press("role:link[Prevented Link]")?;
    assert!(app.screen().opened_urls().is_empty());
    app.press("role:link[Docs Link]")?;
    assert_eq!(
        app.screen().opened_urls(),
        ["https://example.com/item-docs"]
    );
    Ok(())
}
