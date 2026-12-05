#![cfg(not(target_arch = "wasm32"))]

use astryx_nsh::{
    MediaThemeFallback, MediaThemeMode, SyntaxThemeDefinition, TextDirection, catppuccin_latte,
    catppuccin_mocha, code_block, define_syntax_theme, dracula, get_locale_direction, github_dark,
    github_light, media_theme, monokai, nord, one_dark_pro, one_light, solarized_light,
    syntax_theme, theme, tokyo_night, tokyo_night_light,
};
use nsh_core::{
    color::Rgba,
    geometry::{point, px, size},
    platform::{Idiom, Os},
    prelude::*,
};
use nsh_engine::{Bundle, EngineConfig};
use nsh_testing::{Headless, windowed_root};
use std::time::Duration;

fn app(source: &str) -> Result<Headless, String> {
    let mut config = EngineConfig::new(Bundle::source(source.to_owned()));
    config.ui_sets = vec![astryx_nsh::registry()];
    config.environment.os = Os::MacOs;
    config.environment.idiom = Idiom::Desktop;
    config.viewport = size(px(900.0), px(700.0));
    Headless::start(config).map_err(|e| e.to_string())
}

fn u32_rgb_hex(color: u32) -> String {
    format!("#{:06x}", color >> 8)
}

fn color_hex(color: Rgba) -> String {
    let ch = |v: f32| (v.clamp(0.0, 1.0) * 255.0).round() as u8;
    format!("#{:02x}{:02x}{:02x}", ch(color.r), ch(color.g), ch(color.b))
}

#[test]
fn alert_dialog_modal_policy_inline_role_and_imperative_flow() -> Result<(), String> {
    let mut app = app(
        r#"
import {mount, View, Text, signal} from 'nsh';
import {AlertDialog, Button} from 'astryx-nsh/native';

function useImperativeAlertDialog() {
  const isOpen = signal(false);
  const options = signal(null);
  const show = (next) => {
    options.set(next);
    isOpen.set(true);
  };
  const hide = () => {
    isOpen.set(false);
  };
  const element = AlertDialog({
    get isOpen() { return isOpen() && options() !== null; },
    get title() { return options()?.title ?? ''; },
    get description() { return options()?.description ?? ''; },
    get actionLabel() { return options()?.actionLabel ?? ''; },
    get cancelLabel() { return options()?.cancelLabel; },
    get actionVariant() { return options()?.actionVariant; },
    onAction: () => options()?.onAction?.(),
    onOpenChange: (next) => { if (!next) isOpen.set(false); },
  });
  return {
    show,
    hide,
    get isOpen() { return isOpen(); },
    element,
  };
}

mount(() => {
  const open = signal(false);
  const actions = signal(0);
  const openChanges = signal('');
  const impActions = signal(0);

  const imperative = useImperativeAlertDialog();

  return View({style: {width: 800, height: 600, padding: 24, gap: 16}, children: [
    Button({label: 'Open alert', onClick: () => open.set(true)}),
    Button({
      label: 'Open imperative',
      onClick: () => imperative.show({
        title: 'Discard draft?',
        description: 'Unsaved edits will be lost.',
        actionLabel: 'Discard',
        cancelLabel: 'Keep editing',
        onAction: () => impActions.set(impActions() + 1),
      }),
    }),
    Button({label: 'Hide imperative', onClick: () => imperative.hide()}),
    AlertDialog({
      get isOpen() { return open(); },
      title: 'Delete project?',
      description: 'This action cannot be undone.',
      actionLabel: 'Delete',
      onOpenChange: (next) => {
        openChanges.set(openChanges() ? `${openChanges()},${next}` : `${next}`);
        open.set(next);
      },
      onAction: () => actions.set(actions() + 1),
    }),
    AlertDialog({
      isOpen: true,
      isInline: true,
      title: 'Inline preview',
      description: 'Rendered inline without modal role.',
      actionLabel: 'Confirm inline',
      cancelLabel: 'Dismiss inline',
      onOpenChange: () => {},
      onAction: () => {},
    }),
    imperative.element,
    Text({get children() {
      return `Open=${open()} Actions=${actions()} Changes=${openChanges()} ImpOpen=${imperative.isOpen} ImpActions=${impActions()}`;
    }}),
  ]});
});
"#,
    )?;

    app.wait_for("Open=false Actions=0 Changes= ImpOpen=false ImpActions=0")?;

    // Inline AlertDialog renders role:group rather than role:alertdialog
    app.wait_for("role:group[Inline preview]")?;
    assert!(!app.screen().matches("role:alertdialog[Inline preview]")?);

    // Open modal AlertDialog
    app.press("Open alert")?;
    app.wait_for("role:alertdialog[Delete project?]")?;
    app.wait_for("This action cannot be undone.")?;
    app.wait_for("role:button[Cancel]")?;
    app.wait_for("role:button[Delete]")?;

    // Desktop layout places Cancel to the left of Delete on the same row
    let cancel_box = app.screen().layout("role:button[Cancel]")?.unwrap().bounds;
    let delete_box = app.screen().layout("role:button[Delete]")?.unwrap().bounds;
    assert!(
        cancel_box.origin.x.0 < delete_box.origin.x.0,
        "desktop AlertDialog should place Cancel left of Action: cancel={cancel_box:?} delete={delete_box:?}"
    );

    // Backdrop click does NOT close AlertDialog (purpose=form)
    let _ = app.press_at("role:alertdialog[Delete project?]", point(px(4.0), px(4.0)));
    assert!(app.screen().matches("role:alertdialog[Delete project?]")?);
    app.wait_for("Open=true Actions=0 Changes= ImpOpen=false ImpActions=0")?;

    // Action button fires callback and does NOT auto-close
    app.press("role:button[Delete]")?;
    app.wait_for("Open=true Actions=1 Changes= ImpOpen=false ImpActions=0")?;
    assert!(app.screen().matches("role:alertdialog[Delete project?]")?);

    // Escape closes modal AlertDialog
    app.press_key("escape")?;
    app.wait_for_gone("role:alertdialog[Delete project?]", Duration::from_secs(2))?;
    app.wait_for("Open=false Actions=1 Changes=false ImpOpen=false ImpActions=0")?;

    // Reopen and verify Cancel button closes modal AlertDialog
    app.press("Open alert")?;
    app.wait_for("role:alertdialog[Delete project?]")?;
    app.press("role:button[Cancel]")?;
    app.wait_for_gone("role:alertdialog[Delete project?]", Duration::from_secs(2))?;
    app.wait_for("Open=false Actions=1 Changes=false,false ImpOpen=false ImpActions=0")?;

    // Imperative hook flow: show -> action does not auto-close -> Cancel closes
    app.press("Open imperative")?;
    app.wait_for("role:alertdialog[Discard draft?]")?;
    app.wait_for("Open=false Actions=1 Changes=false,false ImpOpen=true ImpActions=0")?;
    app.press("role:button[Discard]")?;
    app.wait_for("Open=false Actions=1 Changes=false,false ImpOpen=true ImpActions=1")?;
    assert!(app.screen().matches("role:alertdialog[Discard draft?]")?);
    app.press("role:button[Keep editing]")?;
    app.wait_for_gone("role:alertdialog[Discard draft?]", Duration::from_secs(2))?;
    app.wait_for("Open=false Actions=1 Changes=false,false ImpOpen=false ImpActions=1")?;

    Ok(())
}

#[test]
fn alert_dialog_stacks_action_above_cancel_on_narrow_viewport() -> Result<(), String> {
    let mut config = EngineConfig::new(Bundle::source(
        r#"
import {mount, View} from 'nsh';
import {AlertDialog} from 'astryx-nsh/native';

mount(() => View({style: {width: 390, height: 640}, children: [
  AlertDialog({
    isOpen: true,
    isInline: true,
    title: 'Remove member?',
    description: 'They will lose access.',
    actionLabel: 'Remove',
    cancelLabel: 'Cancel',
    onOpenChange: () => {},
    onAction: () => {},
  }),
]}));
"#
        .to_owned(),
    ));
    config.ui_sets = vec![astryx_nsh::registry()];
    config.environment.os = Os::MacOs;
    config.environment.idiom = Idiom::Desktop;
    config.viewport = size(px(390.0), px(640.0));
    let mut app = Headless::start(config).map_err(|e| e.to_string())?;

    app.wait_for("role:button[Remove]")?;
    app.wait_for("role:button[Cancel]")?;
    let action_box = app.screen().layout("role:button[Remove]")?.unwrap().bounds;
    let cancel_box = app.screen().layout("role:button[Cancel]")?.unwrap().bounds;
    assert!(
        action_box.origin.y.0 < cancel_box.origin.y.0,
        "narrow viewport should stack Action above Cancel: action={action_box:?} cancel={cancel_box:?}"
    );
    Ok(())
}

#[test]
fn internationalization_provider_direction_locale_resolution_and_native_children()
-> Result<(), String> {
    // 1. Rust get_locale_direction covers LTR, RTL languages, and explicit script subtags
    assert_eq!(get_locale_direction("en-US"), TextDirection::Ltr);
    assert_eq!(get_locale_direction("zh-CN"), TextDirection::Ltr);
    assert_eq!(get_locale_direction("ar"), TextDirection::Rtl);
    assert_eq!(get_locale_direction("ar-SA"), TextDirection::Rtl);
    assert_eq!(get_locale_direction("he-IL"), TextDirection::Rtl);
    assert_eq!(get_locale_direction("fa-IR"), TextDirection::Rtl);
    assert_eq!(get_locale_direction("ur-PK"), TextDirection::Rtl);
    assert_eq!(get_locale_direction("az-Arab"), TextDirection::Rtl);
    assert_eq!(get_locale_direction("dv-Thaa"), TextDirection::Rtl);
    assert_eq!(get_locale_direction("ku-Latn"), TextDirection::Ltr);

    // 2. Native InternationalizationProvider switches localized labels in AlertDialog & Field,
    //    and JS translator resolves overrides -> messages -> fallback chain + interpolation.
    let mut app = app(
        r#"
import {mount, View, Text, signal} from 'nsh';
import {AlertDialog, Button, Field, InternationalizationProvider} from 'astryx-nsh/native';

const RTL_LANGS = new Set(['ar','dv','fa','ha','he','iw','khw','ks','ku','ps','sd','syr','ug','ur','yi']);
const RTL_SCRIPTS = new Set(['arab','hebr','syrc','thaa']);
function getLocaleDirection(tag) {
  const parts = String(tag).trim().split(/[-_]/).filter(Boolean);
  for (let i = 1; i < parts.length; i++) {
    if (parts[i].length === 4) return RTL_SCRIPTS.has(parts[i].toLowerCase()) ? 'rtl' : 'ltr';
  }
  return parts[0] && RTL_LANGS.has(parts[0].toLowerCase()) ? 'rtl' : 'ltr';
}
function chainFor(tag) {
  const parts = tag.split('-');
  const out = [];
  for (let i = parts.length; i > 0; i--) out.push(parts.slice(0, i).join('-'));
  return out;
}
function makeTranslator(locale, messages, overrides) {
  const chain = chainFor(locale);
  const lookup = {};
  for (const tag of chain) {
    if (overrides?.[tag]) {
      for (const [k, v] of Object.entries(overrides[tag])) {
        if (lookup[k] === undefined) lookup[k] = v;
      }
    }
  }
  for (const tag of chain) {
    if (messages?.[tag]) {
      for (const [k, v] of Object.entries(messages[tag])) {
        const msg = typeof v === 'string' ? v : v?.defaultMessage;
        if (lookup[k] === undefined && msg != null) lookup[k] = msg;
      }
    }
  }
  const fallback = {'@astryx.pagination.page': 'Page {page}'};
  return (key, values) => {
    const raw = lookup[key] ?? fallback[key];
    if (raw === undefined) return key;
    if (!values) return raw;
    return raw.replace(/\{([a-zA-Z0-9_.-]+)\}/g, (m, k) => values[k] !== undefined ? String(values[k]) : m);
  };
}

mount(() => {
  const loc = signal('zh-CN');
  const tPt = makeTranslator(
    'pt-BR',
    {
      pt: {greet: 'Olá {name}', onlyPt: 'Base PT'},
      'pt-BR': {greet: 'Oi {name}'},
    },
    {
      'pt-BR': {greet: 'E aí {name}!'},
    },
  );
  const resolvedSummary = [
    tPt('greet', {name: 'Ana'}),
    tPt('onlyPt'),
    tPt('@astryx.pagination.page', {page: 3}),
    tPt('missing.key'),
    getLocaleDirection('ar-SA'),
    getLocaleDirection('en-US'),
  ].join('|');

  return View({style: {padding: 16, gap: 12}, children: [
    Button({
      label: 'Toggle locale',
      onClick: () => loc.set(loc() === 'zh-CN' ? 'en-US' : 'zh-CN'),
    }),
    Text({children: `Resolved=${resolvedSummary}`}),
    InternationalizationProvider({
      get locale() { return loc(); },
      children: View({style: {gap: 12}, children: [
        Field({
          label: 'Notes',
          isOptional: true,
          children: Text({children: 'Input body'}),
        }),
        AlertDialog({
          isOpen: true,
          isInline: true,
          title: 'Confirm',
          description: 'Proceed?',
          actionLabel: 'OK',
          onOpenChange: () => {},
          onAction: () => {},
        }),
      ]}),
    }),
  ]});
});
"#,
    )?;

    app.wait_for("Resolved=E aí Ana!|Base PT|Page 3|missing.key|rtl|ltr")?;
    // Under zh-CN, AlertDialog default Cancel button is localized to "取消" and Field optional to "Notes · 可选"
    app.wait_for("role:button[取消]")?;
    app.wait_for("Notes · 可选")?;

    // Toggle to en-US -> AlertDialog default Cancel updates to "Cancel" and Field optional updates to "Notes · Optional"
    app.press("Toggle locale")?;
    app.wait_for("role:button[Cancel]")?;
    app.wait_for("Notes · Optional")?;

    Ok(())
}

#[test]
fn layer_provider_nesting_and_use_layer_context_fixed_and_escape_dismissal() -> Result<(), String> {
    let mut app = app(
        r#"
import {mount, View, Text, context, signal} from 'nsh';
import {Button, LayerProvider as NativeLayerProvider, NativeLayerSurface} from 'astryx-nsh/native';

const LayerContext = context(null);

function LayerProvider(props) {
  const existing = LayerContext();
  if (existing) {
    if (props.inset == null) return props.children;
    const nested = {
      get toastConfig() { return existing.toastConfig; },
      get inset() { return props.inset; },
      isProvider: true,
    };
    return LayerContext.Provider({
      value: nested,
      get children() { return NativeLayerProvider({inset: props.inset, get children() { return props.children; }}); },
    });
  }
  const root = {
    get toastConfig() { return props.toast ?? {}; },
    get inset() { return props.inset; },
    isProvider: true,
  };
  return LayerContext.Provider({
    value: root,
    get children() { return NativeLayerProvider({toast: props.toast, inset: props.inset, get children() { return props.children; }}); },
  });
}

function useLayer(options) {
  const isOpen = signal(false);
  const anchor = signal(null);
  const show = () => {
    if (!isOpen()) {
      isOpen.set(true);
      options.onShow?.();
    }
  };
  const hide = () => {
    if (isOpen()) {
      isOpen.set(false);
      options.onHide?.();
    }
  };
  if (options.mode === 'fixed') {
    return {
      ref: undefined,
      show,
      hide,
      get isOpen() { return isOpen(); },
      render: (children, rp) => NativeLayerSurface({
        get isOpen() { return isOpen(); },
        mode: 'fixed',
        x: rp.x,
        y: rp.y,
        lightDismiss: options.lightDismiss ?? false,
        onHide: hide,
        children,
      }),
    };
  }
  return {
    ref: (node) => anchor.set(node ?? null),
    show,
    hide,
    get isOpen() { return isOpen(); },
    render: (children, rp) => NativeLayerSurface({
      get isOpen() { return isOpen(); },
      mode: 'context',
      get anchorRef() { return anchor() ?? undefined; },
      placement: rp?.placement ?? 'below',
      alignment: rp?.alignment ?? 'start',
      offset: rp?.offset ?? 0,
      lightDismiss: options.lightDismiss ?? false,
      role: rp?.role,
      label: rp?.['aria-label'],
      onHide: hide,
      children,
    }),
  };
}

function ContextProbe(props) {
  const ctx = LayerContext();
  return Text({
    children: `${props.name}:pos=${ctx?.toastConfig?.position ?? 'none'},max=${ctx?.toastConfig?.maxVisible ?? 0},end=${ctx?.inset?.blockEnd ?? 'none'}`,
  });
}

mount(() => {
  const events = signal('');
  const log = (e) => events.set(events() ? `${events()},${e}` : e);

  const ctxLayer = useLayer({
    mode: 'context',
    lightDismiss: true,
    onShow: () => log('ctx:show'),
    onHide: () => log('ctx:hide'),
  });
  const fixedLayer = useLayer({
    mode: 'fixed',
    lightDismiss: false,
    onShow: () => log('fixed:show'),
    onHide: () => log('fixed:hide'),
  });

  return LayerProvider({
    toast: {position: 'topEnd', maxVisible: 3},
    inset: {blockEnd: 40},
    get children() {
      return View({style: {width: 700, height: 500, padding: 16, gap: 12}, children: [
        ContextProbe({name: 'Outer'}),
        LayerProvider({
          toast: {position: 'bottomStart', maxVisible: 9},
          inset: {blockEnd: 72},
          get children() { return ContextProbe({name: 'InnerOverride'}); },
        }),
        LayerProvider({
          toast: {position: 'topStart', maxVisible: 1},
          get children() { return ContextProbe({name: 'InnerInherit'}); },
        }),
        View({
          ref: ctxLayer.ref,
          children: Button({label: 'Show context layer', onClick: () => ctxLayer.show()}),
        }),
        Button({label: 'Show fixed layer', onClick: () => fixedLayer.show()}),
        Button({label: 'Hide fixed layer', onClick: () => fixedLayer.hide()}),
        ctxLayer.render(
          View({style: {padding: 8}, children: Text({children: 'Context layer body'})}),
          {placement: 'below', alignment: 'start', offset: 6, role: 'dialog', 'aria-label': 'Context panel'},
        ),
        fixedLayer.render(
          View({testID: 'fixed-body', style: {padding: 8}, children: Text({children: 'Fixed layer body'})}),
          {x: 120, y: 80},
        ),
        Text({get children() { return `CtxOpen=${ctxLayer.isOpen} FixedOpen=${fixedLayer.isOpen} Events=${events()}`; }}),
      ]});
    },
  });
});
"#,
    )?;

    // Nested LayerProvider preserves outer toast config and only overrides inset when provided
    app.wait_for("Outer:pos=topEnd,max=3,end=40")?;
    app.wait_for("InnerOverride:pos=topEnd,max=3,end=72")?;
    app.wait_for("InnerInherit:pos=topEnd,max=3,end=40")?;
    app.wait_for("CtxOpen=false FixedOpen=false Events=")?;

    // Context layer opens and closes on Escape via lightDismiss
    app.press("Show context layer")?;
    app.wait_for("Context layer body")?;
    app.wait_for("CtxOpen=true FixedOpen=false Events=ctx:show")?;
    app.press_key("escape")?;
    app.wait_for_gone("Context layer body", Duration::from_secs(2))?;
    app.wait_for("CtxOpen=false FixedOpen=false Events=ctx:show,ctx:hide")?;

    // Fixed layer opens with lightDismiss=false: Escape does NOT close, hide() closes
    app.press("Show fixed layer")?;
    app.wait_for("Fixed layer body")?;
    app.wait_for("CtxOpen=false FixedOpen=true Events=ctx:show,ctx:hide,fixed:show")?;
    app.press_key("escape")?;
    assert!(app.screen().shows("Fixed layer body"));
    app.press("Hide fixed layer")?;
    app.wait_for_gone("Fixed layer body", Duration::from_secs(2))?;
    app.wait_for("CtxOpen=false FixedOpen=false Events=ctx:show,ctx:hide,fixed:show,fixed:hide")?;

    Ok(())
}

static MEDIA_CHILD_MOUNTS: std::sync::atomic::AtomicUsize =
    std::sync::atomic::AtomicUsize::new(0);

#[component]
fn StatefulMediaChild() -> impl IntoElement {
    let mount_no = MEDIA_CHILD_MOUNTS.fetch_add(1, std::sync::atomic::Ordering::SeqCst) + 1;
    let count = signal(0usize);
    view()
        .gap(px(4.0))
        .child(
            text(move || {
                format!(
                    "fg={} accent={} on_accent={}",
                    color_hex(theme::foreground().light.into()),
                    color_hex(theme::accent().light.into()),
                    color_hex(theme::on_accent().light.into()),
                )
            })
            .test_id("media-tokens"),
        )
        .child(
            text(move || format!("Mounts={mount_no} Count={}", count.get())).test_id("media-state"),
        )
        .child(astryx_nsh::button("Increment child").on_click(move || count.update(|n| *n += 1)))
}

#[component]
fn MediaThemeScene() -> impl IntoElement {
    let current_mode = signal(MediaThemeMode::Dark);
    let current_fallback = signal(MediaThemeFallback::Dark);
    view()
        .p(px(16.0))
        .gap(px(8.0))
        .child(
            astryx_nsh::button("Set dark").on_click(move || current_mode.set(MediaThemeMode::Dark)),
        )
        .child(
            astryx_nsh::button("Set light")
                .on_click(move || current_mode.set(MediaThemeMode::Light)),
        )
        .child(astryx_nsh::button("Set auto light").on_click(move || {
            current_fallback.set(MediaThemeFallback::Light);
            current_mode.set(MediaThemeMode::Auto);
        }))
        .child(astryx_nsh::button("Set auto dark").on_click(move || {
            current_fallback.set(MediaThemeFallback::Dark);
            current_mode.set(MediaThemeMode::Auto);
        }))
        .child(
            astryx_nsh::button("Set off").on_click(move || current_mode.set(MediaThemeMode::Off)),
        )
        .child(
            media_theme()
                .mode(move || current_mode.get())
                .fallback(move || current_fallback.get())
                .child(stateful_media_child()),
        )
}

#[test]
fn media_theme_modes_resolve_high_contrast_tokens_and_preserve_child_state() -> Result<(), String> {
    MEDIA_CHILD_MOUNTS.store(0, std::sync::atomic::Ordering::SeqCst);
    let mut config = EngineConfig::new(windowed_root::<MediaThemeScene>());
    config.environment.os = Os::MacOs;
    config.environment.idiom = Idiom::Desktop;
    let mut app = Headless::start(config).map_err(|e| e.to_string())?;

    // Initial dark mode resolves light-on-dark high-contrast tokens
    app.wait_for("fg=#ffffff accent=#ffffff on_accent=#111111")?;
    app.wait_for("Mounts=1 Count=0")?;

    // Mutate child state
    app.press("Increment child")?;
    app.press("Increment child")?;
    app.wait_for("Mounts=1 Count=2")?;

    // Switch dark -> off -> normal ambient tokens restored AND child did NOT remount
    app.press("Set off")?;
    app.wait_for("fg=#000000 accent=#1b1b1b on_accent=#ffffff")?;
    app.wait_for("Mounts=1 Count=2")?;

    // Switch off -> light -> dark-on-light tokens AND still mounted once
    app.press("Set light")?;
    app.wait_for("fg=#111111 accent=#111111 on_accent=#ffffff")?;
    app.wait_for("Mounts=1 Count=2")?;

    // Switch to auto with fallback=light -> resolves light tokens
    app.press("Set auto light")?;
    app.wait_for("fg=#111111 accent=#111111 on_accent=#ffffff")?;
    app.wait_for("Mounts=1 Count=2")?;

    // Switch to auto with fallback=dark -> resolves dark tokens
    app.press("Set auto dark")?;
    app.wait_for("fg=#ffffff accent=#ffffff on_accent=#111111")?;
    app.wait_for("Mounts=1 Count=2")?;

    // Switch back to dark -> child state & mount count remain untouched
    app.press("Set dark")?;
    app.wait_for("fg=#ffffff accent=#ffffff on_accent=#111111")?;
    app.wait_for("Mounts=1 Count=2")?;

    Ok(())
}

#[component]
fn SyntaxThemeScene() -> impl IntoElement {
    let active = signal(dracula());
    view()
        .p(px(16.0))
        .gap(px(12.0))
        .child(astryx_nsh::button("Use Nord").on_click(move || active.set(nord())))
        .child(
            syntax_theme()
                .theme(move || active.get())
                .child(
                    code_block("const answer = 42;")
                        .language("js")
                        .test_id("inherited-code"),
                )
                .child(
                    code_block("const explicit = 7;")
                        .language("js")
                        .syntax_theme(Some(github_light()))
                        .test_id("override-code"),
                ),
        )
}

#[test]
fn syntax_theme_presets_context_propagation_and_explicit_override() -> Result<(), String> {
    // 1. Validate all 12 built-in Rust presets and define_syntax_theme diff defaults
    let presets: Vec<SyntaxThemeDefinition> = vec![
        one_dark_pro(),
        dracula(),
        monokai(),
        nord(),
        tokyo_night(),
        catppuccin_mocha(),
        github_dark(),
        github_light(),
        solarized_light(),
        one_light(),
        catppuccin_latte(),
        tokyo_night_light(),
    ];
    assert_eq!(presets.len(), 12);
    let required_keys = [
        "keyword",
        "string",
        "comment",
        "number",
        "function",
        "type",
        "variable",
        "operator",
        "constant",
        "tag",
        "attribute",
        "property",
        "punctuation",
        "background",
    ];
    for preset in &presets {
        assert!(!preset.name.is_empty());
        for key in required_keys {
            let value = preset
                .tokens
                .get(key)
                .unwrap_or_else(|| panic!("preset {} missing key {key}", preset.name));
            assert!(
                value.starts_with('#') && value.len() == 7,
                "preset {} key {key} expected #rrggbb, got {value}",
                preset.name
            );
        }
        assert_eq!(
            preset.tokens.get("added-marker").map(String::as_str),
            Some("var(--color-syntax-punctuation)")
        );
        assert_eq!(
            preset.tokens.get("removed-marker").map(String::as_str),
            Some("var(--color-syntax-punctuation)")
        );
        assert_eq!(
            preset.tokens.get("diff-header").map(String::as_str),
            Some("transparent")
        );
    }

    let custom = define_syntax_theme(
        "dual",
        [
            ("keyword", "light-dark(#0064e0, #2694fe)"),
            ("punctuation", "#abb2bf"),
            ("background", "light-dark(#ffffff, #1e1e1e)"),
        ],
    );
    assert_eq!(custom.name.as_ref(), "dual");
    assert_eq!(
        custom.tokens.get("keyword").map(String::as_str),
        Some("light-dark(#0064e0, #2694fe)")
    );
    assert_eq!(
        custom.tokens.get("diff-header").map(String::as_str),
        Some("transparent")
    );

    // 2. SyntaxTheme propagates to CodeBlock via context; explicit CodeBlock syntaxTheme overrides
    let mut config = EngineConfig::new(windowed_root::<SyntaxThemeScene>());
    config.environment.os = Os::MacOs;
    config.environment.idiom = Idiom::Desktop;
    let mut app = Headless::start(config).map_err(|e| e.to_string())?;

    app.wait_for("const answer = 42;")?;
    app.wait_for("const explicit = 7;")?;

    let inherited_bg = app
        .screen()
        .view_style("inherited-code")?
        .unwrap()
        .background_color
        .unwrap();
    let override_bg = app
        .screen()
        .view_style("override-code")?
        .unwrap()
        .background_color
        .unwrap();
    assert_eq!(
        u32_rgb_hex(inherited_bg),
        "#282a36",
        "CodeBlock inside Dracula SyntaxTheme should inherit Dracula background"
    );
    assert_eq!(
        u32_rgb_hex(override_bg),
        "#ffffff",
        "CodeBlock with explicit github_light should override ambient SyntaxTheme"
    );

    // Switching SyntaxTheme reactively updates the inheriting CodeBlock while preserving override
    app.press("Use Nord")?;
    let deadline = std::time::Instant::now() + Duration::from_secs(2);
    loop {
        let bg = app
            .screen()
            .view_style("inherited-code")?
            .unwrap()
            .background_color
            .unwrap();
        if u32_rgb_hex(bg) == "#2e3440" {
            break;
        }
        assert!(
            std::time::Instant::now() < deadline,
            "inherited CodeBlock did not update to Nord background (#2e3440), got {}",
            u32_rgb_hex(bg)
        );
        std::thread::sleep(Duration::from_millis(20));
    }
    let override_bg_after = app
        .screen()
        .view_style("override-code")?
        .unwrap()
        .background_color
        .unwrap();
    assert_eq!(u32_rgb_hex(override_bg_after), "#ffffff");

    Ok(())
}

#[test]
fn syntax_theme_js_propagation_and_use_syntax_theme_resolution() -> Result<(), String> {
    let mut app = app(
        r#"
import {mount, View, Text, context, colorScheme} from 'nsh';
import {CodeBlock, SyntaxTheme as NativeSyntaxTheme} from 'astryx-nsh/native';

const SyntaxThemeContext = context(null);

function defineSyntaxTheme(input) {
  const keys = [
    'keyword','string','comment','number','function','type','variable','operator',
    'constant','tag','attribute','property','punctuation','background',
    'added','removed','diff-header','added-marker','removed-marker',
  ];
  const resolved = {};
  for (const key of keys) {
    const val = input.tokens[key];
    if (val !== undefined) {
      resolved[key] = Array.isArray(val) ? `light-dark(${val[0]}, ${val[1]})` : val;
    } else if (key === 'added-marker' || key === 'removed-marker') {
      resolved[key] = 'var(--color-syntax-punctuation)';
    } else if (key === 'diff-header') {
      resolved[key] = 'transparent';
    } else {
      resolved[key] = `var(--color-syntax-${key})`;
    }
  }
  return {name: input.name, tokens: resolved, __inputTokens: {...input.tokens}};
}

function useSyntaxTheme() {
  const ctx = SyntaxThemeContext();
  if (!ctx) return null;
  const mode = colorScheme();
  const tokens = {};
  for (const [k, v] of Object.entries(ctx.theme.tokens)) {
    const input = ctx.theme.__inputTokens?.[k];
    if (Array.isArray(input)) {
      tokens[k] = mode === 'dark' ? input[1] : input[0];
    } else if (k === 'added-marker' || k === 'removed-marker') {
      tokens[k] = tokens.punctuation ?? ctx.theme.__inputTokens?.punctuation ?? v;
    } else {
      tokens[k] = v;
    }
  }
  return {name: ctx.theme.name, mode, token: (k) => tokens[k] ?? '', tokens};
}

function SyntaxTheme(props) {
  return SyntaxThemeContext.Provider({
    value: {get theme() { return props.theme; }},
    get children() {
      return NativeSyntaxTheme({
        theme: props.theme,
        get children() { return props.children; },
      });
    },
  });
}

function Probe() {
  const st = useSyntaxTheme();
  return Text({
    children: `Name=${st?.name} Mode=${st?.mode} Kw=${st?.token('keyword')} Marker=${st?.token('added-marker')} Header=${st?.token('diff-header')}`,
  });
}

mount(() => {
  const custom = defineSyntaxTheme({
    name: 'brand-dual',
    tokens: {
      keyword: ['#0064e0', '#2694fe'],
      string: '#0b5615',
      comment: '#525252',
      number: '#733100',
      function: '#00458c',
      type: '#6b187c',
      variable: '#111111',
      operator: '#525252',
      constant: '#733100',
      tag: '#8a0011',
      attribute: '#584400',
      property: '#005348',
      punctuation: '#556677',
      background: ['#f5f5f5', '#181818'],
    },
  });
  return SyntaxTheme({
    theme: custom,
    get children() {
      return View({style: {padding: 16, gap: 8}, children: [
        Probe(),
        CodeBlock({testID: 'js-code', code: 'const x = 1;', language: 'js'}),
      ]});
    },
  });
});
"#,
    )?;

    app.wait_for("Name=brand-dual Mode=light Kw=#0064e0 Marker=#556677 Header=transparent")?;
    let bg = app
        .screen()
        .view_style("js-code")?
        .unwrap()
        .background_color
        .unwrap();
    assert_eq!(u32_rgb_hex(bg), "#f5f5f5");
    Ok(())
}
