#![cfg(not(target_arch = "wasm32"))]

use astryx_nsh::{CallbackProp, SyncCallbackProp, button};
use nsh_core::{
    element::{JsValue, TsTypes},
    platform::{Idiom, Os},
    prelude::*,
};
use nsh_engine::{Bundle, EngineConfig};
use nsh_testing::Headless;
use std::task::{Context, Waker};

#[derive(Clone, Debug, PartialEq, Props)]
struct QueueProbeProps {
    handler: Prop<Option<SyncCallbackProp<SharedString>>>,
}

#[component]
fn QueueProbe(props: QueueProbeProps) -> impl IntoElement {
    view()
        .child(button("Drop unpolled callback").on_click(move || {
            drop(
                props
                    .handler
                    .get()
                    .expect("fixture callback")
                    .call("unpolled".into()),
            );
        }))
        .child(button("Cancel queued callback").on_click(move || {
            let mut future = props
                .handler
                .get()
                .expect("fixture callback")
                .call("cancelled".into());
            let mut context = Context::from_waker(Waker::noop());
            assert!(future.as_mut().poll(&mut context).is_pending());
            drop(future);
        }))
        .child(button("Run live callback").on_click(move || {
            let handler = props.handler.get().expect("fixture callback");
            spawn(async move {
                handler.call("live".into()).await.unwrap();
            });
        }))
}

#[native_module("button-queue-test")]
fn native(registry: &mut Registry) {
    registry.register::<QueueProbe>();
}

#[test]
fn discarded_callback_futures_do_not_consume_later_dispatches() -> Result<(), String> {
    // Nullable props must union with the function, not its return value.
    let mut types = TsTypes::default();
    assert_eq!(
        <Option<CallbackProp> as JsValue>::ts_type(&mut types),
        "(() => void) | null"
    );
    assert_eq!(
        <Option<SyncCallbackProp<()>> as JsValue>::ts_type(&mut types),
        "(() => void) | null"
    );
    let source = r#"
import {mount, signal, Text, View} from 'nsh';
import {QueueProbe} from 'button-queue-test';
mount(() => {
  const calls = signal('');
  return View({children: [
    QueueProbe({handler: value => calls.update(old => old + value + ';')}),
    Text({get children() { return `Calls:${calls()}`; }})
  ]});
});
"#;
    let mut config = EngineConfig::new(Bundle::source(source.to_owned()));
    config.ui_sets = vec![astryx_nsh::registry(), registry()];
    config.environment.os = Os::Android;
    config.environment.idiom = Idiom::Phone;
    let mut app = Headless::start(config).map_err(|error| error.to_string())?;
    app.wait_for("Drop unpolled callback")?;
    app.press("Drop unpolled callback")?;
    app.press("Run live callback")?;
    app.wait_for("text:Calls:live;")?;
    app.press("Cancel queued callback")?;
    app.press("Run live callback")?;
    app.wait_for("text:Calls:live;live;")
}

#[test]
fn click_handlers_share_cancelable_events_without_awaiting_handler_promises() -> Result<(), String>
{
    let source = r#"
import {mount, signal, View, Text} from 'nsh';
import {Button} from 'astryx-nsh/native';
mount(() => {
  const cancels = signal(0), actions = signal(0), clicks = signal(0);
  const same = signal(false), late = signal(false);
  let original;
  return View({children: [
    Button({label: 'Cancel action', onClick: event => {
      cancels.update(n => n + 1);
      event.preventDefault();
      if (!event.defaultPrevented || !event.isDefaultPrevented()) throw new Error('cancel flag not live');
    }, clickAction: () => actions.update(n => n + 1)}),
    Button({label: 'Ignore handler promise', onClick: event => {
      original = event;
      return new Promise(() => {});
    }, clickAction: event => {
      same.set(event === original);
      actions.update(n => n + 1);
    }}),
    Button({label: 'Late cancellation', onClick: event => {
      original = event;
      Promise.resolve().then(() => event.preventDefault());
    }, clickAction: event => {
      same.set(event === original);
      late.set(event.defaultPrevented);
      actions.update(n => n + 1);
    }}),
    Button({label: 'Click only', onClick: event => {
      if (event.defaultPrevented) throw new Error('new click inherited cancellation');
      clicks.update(n => n + 1);
    }}),
    Text({get children() {
      return `cancel:${cancels()} action:${actions()} click:${clicks()} same:${same()} late:${late()}`;
    }})
  ]});
});
"#;
    let mut config = EngineConfig::new(Bundle::source(source.to_owned()));
    config.ui_sets = vec![astryx_nsh::registry()];
    config.environment.os = Os::Android;
    config.environment.idiom = Idiom::Phone;
    let mut app = Headless::start(config).map_err(|error| error.to_string())?;
    app.wait_for("Cancel action")?;
    app.press("Cancel action")?;
    app.wait_for("text:cancel:1 action:0 click:0 same:false late:false")?;
    assert!(
        !app.screen()
            .accessibility(Some("role:button[Cancel action]"))?
            .unwrap()
            .busy
    );
    app.press("Ignore handler promise")?;
    app.wait_for("text:cancel:1 action:1 click:0 same:true late:false")?;
    app.press("Late cancellation")?;
    app.wait_for("text:cancel:1 action:2 click:0 same:true late:true")?;
    app.press("Click only")?;
    app.wait_for("text:cancel:1 action:2 click:1 same:true late:true")
}
