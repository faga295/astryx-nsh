//! Swipe definitions and native row gesture handling.
use super::{
    callback::CallbackProp,
    node_content::{NodeContent, RetainedJsValue, retain_js_value},
};
use crate::theme;
use nsh_core::{
    NodeId, PanActivation, PointerEvents, PointerType, TouchEvent, TouchPhase,
    element::{
        Callback, JsHost, JsIn, JsKind, JsOwned, PanEvent, PropError, Spring, TsTypes, layout_rtl,
        reduce_motion,
    },
    prelude::*,
};

#[derive(Debug, Clone, PartialEq)]
pub enum ListItemKey {
    String(SharedString),
    Number(f64),
}
impl From<&str> for ListItemKey {
    fn from(value: &str) -> Self {
        Self::String(value.to_owned().into())
    }
}
impl From<String> for ListItemKey {
    fn from(value: String) -> Self {
        Self::String(value.into())
    }
}
impl From<f64> for ListItemKey {
    fn from(value: f64) -> Self {
        Self::Number(value)
    }
}
impl JsValue for ListItemKey {
    fn ts_type(_: &mut TsTypes) -> String {
        "string | number".into()
    }
    fn from_js(value: JsIn<'_>) -> Result<Self, PropError> {
        if value.kind() == JsKind::Number {
            f64::from_js(value).map(Self::Number)
        } else {
            SharedString::from_js(value).map(Self::String)
        }
    }
    fn to_js<'a>(&self, host: &'a dyn JsHost) -> Result<JsOwned<'a>, PropError> {
        match self {
            Self::String(value) => value.to_js(host),
            Self::Number(value) => value.to_js(host),
        }
    }
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum ItemSwipeBehavior {
    #[default]
    Reveal,
    Commit,
}
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum ItemSwipeActionVariant {
    Neutral,
    #[default]
    Accent,
    Destructive,
}
#[derive(Debug, Clone, PartialEq, JsObject)]
pub struct SwipeActivateEvent {
    pub id: SharedString,
    #[prop(skip_none)]
    pub item_key: Option<ListItemKey>,
}
#[derive(Debug, Clone, PartialEq, JsObject)]
pub struct SwipeAction {
    pub id: SharedString,
    pub label: SharedString,
    pub icon: Option<NodeContent>,
    pub on_activate: CallbackProp<SwipeActivateEvent>,
    #[prop(default)]
    pub is_disabled: bool,
    #[prop(default)]
    pub variant: ItemSwipeActionVariant,
    #[prop(default)]
    pub has_removal: bool,
}
#[derive(Debug, Clone, PartialEq, JsObject)]
pub struct ItemSwipeAction {
    pub id: Option<SharedString>,
    pub label: SharedString,
    pub icon: Option<NodeContent>,
    pub on_activate: CallbackProp,
    #[prop(default)]
    pub is_disabled: bool,
    #[prop(default)]
    pub variant: ItemSwipeActionVariant,
    #[prop(default)]
    pub has_removal: bool,
}
#[derive(Debug, Clone, Default, PartialEq, JsObject)]
pub struct ItemSwipeActions {
    #[prop(default)]
    pub leading: Vec<ItemSwipeAction>,
    #[prop(default)]
    pub trailing: Vec<ItemSwipeAction>,
}
#[derive(Debug, Clone, Default, PartialEq, JsObject)]
pub struct CreateSwipeOptions {
    #[prop(default)]
    pub leading: Vec<SwipeAction>,
    #[prop(default)]
    pub trailing: Vec<SwipeAction>,
    #[prop(default)]
    pub swipe_behavior: ItemSwipeBehavior,
}

/// A reusable swipe definition. Upstream symbol-branded values are decoded by their host's declared actions.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Swipe(pub CreateSwipeOptions);
impl JsValue for Swipe {
    fn ts_type(types: &mut TsTypes) -> String {
        types.declare("Swipe", |_| "export interface Swipe<Id extends string = string> { readonly '@astryxdesign/core/swipe/v1'?: never; readonly '@astryxdesign/core/swipe/ids'?: Id; }".into())
    }
    fn from_js(value: JsIn<'_>) -> Result<Self, PropError> {
        // This package's createSwipe returns the declared configuration, without a React runtime.
        if !value.field("leading")?.get().is_nullish()
            || !value.field("trailing")?.get().is_nullish()
            || !value.field("swipeBehavior")?.get().is_nullish()
        {
            return CreateSwipeOptions::from_js(value).map(Self);
        }
        // Upstream stores SwipeHost under a non-enumerable global symbol.
        let object = value.field("constructor")?;
        let symbols = static_builtin(object.get(), "getOwnPropertySymbols", &[value])?;
        for index in 0..symbols.get().array_len()?.unwrap_or(0) {
            let symbol = symbols.get().index(index)?;
            if symbol
                .get()
                .field("description")?
                .get()
                .as_string()
                .as_deref()
                != Some("@astryxdesign/core/swipe/host")
            {
                continue;
            }
            let descriptor = static_builtin(
                object.get(),
                "getOwnPropertyDescriptor",
                &[value, symbol.get()],
            )?;
            let declared = descriptor.get().field("value")?;
            if declared.get().is_nullish()
                || declared.get().field("leading")?.get().is_nullish()
                || declared.get().field("trailing")?.get().is_nullish()
                || declared.get().field("behavior")?.get().is_nullish()
            {
                continue;
            }
            let mut options = CreateSwipeOptions::from_js(declared.get())?;
            options.swipe_behavior =
                ItemSwipeBehavior::from_js(declared.get().field("behavior")?.get())?;
            return Ok(Self(options));
        }
        Ok(Self::default())
    }
    fn to_js<'a>(&self, host: &'a dyn JsHost) -> Result<JsOwned<'a>, PropError> {
        self.0.to_js(host)
    }
}

#[derive(Clone, Debug, PartialEq)]
struct JsReference(RetainedJsValue);
impl JsValue for JsReference {
    fn ts_type(_: &mut TsTypes) -> String {
        "unknown".into()
    }
    fn from_js(value: JsIn<'_>) -> Result<Self, PropError> {
        retain_js_value(value).map(Self)
    }
    fn to_js<'a>(&self, host: &'a dyn JsHost) -> Result<JsOwned<'a>, PropError> {
        self.0.to_js(host)
    }
}

// QuickJS props decode outside Callback::call's native-class call frame. The
// browser has synchronous callbacks there, but does not implement host.invoke.
pub(super) fn static_builtin<'a>(
    object: JsIn<'a>,
    name: &str,
    args: &[JsIn<'a>],
) -> Result<JsOwned<'a>, PropError> {
    match object.invoke(name, args) {
        Ok(value) => return Ok(value),
        Err(error) if error.0 == format!("`{name}` cannot be called here") => {}
        Err(error) => return Err(error),
    }
    let function = object.field(name)?;
    let keep = |value| retain_js_value(value).map(JsReference);
    let value = match args {
        [a] => {
            <Callback<JsReference, JsReference> as nsh_core::element::Arg>::from_js(function.get())?
                .call(keep(*a)?)
        }
        [a, b] => {
            <Callback<(JsReference, JsReference), JsReference> as nsh_core::element::Arg>::from_js(
                function.get(),
            )?
            .call((keep(*a)?, keep(*b)?))
        }
        _ => return Err(PropError("Unsupported swipe builtin arity".into())),
    }
    .map_err(PropError)?;
    value.to_js(object.host())
}

/// Create a reusable definition of a row's leading and trailing swipe actions.
pub fn create_swipe(options: CreateSwipeOptions) -> Swipe {
    Swipe(options)
}
// NSH emits a non-generic signature for module functions. Publish the literal-ID
// overload before it while decoding through the same Rust options as other callers.
pub struct SwipeArguments(CreateSwipeOptions);

impl nsh_core::element::Arg for SwipeArguments {
    fn ts_type(types: &mut TsTypes) -> String {
        <ItemSwipeBehavior as JsValue>::ts_type(types);
        <ItemSwipeActionVariant as JsValue>::ts_type(types);
        types.declare("CreateSwipeOptions", |_| include_str!("swipe.d.ts").into())
    }

    fn from_js(value: JsIn<'_>) -> Result<Self, PropError> {
        <CreateSwipeOptions as JsValue>::from_js(value).map(Self)
    }
}

#[module]
pub struct SwipeFunctions;
#[module(flat)]
impl SwipeFunctions {
    /// Create reusable swipe actions for ListItem.swipe.
    pub fn create_swipe(options: SwipeArguments) -> Swipe {
        create_swipe(options.0)
    }
}

#[derive(Clone, PartialEq)]
enum Activate {
    Current(CallbackProp<SwipeActivateEvent>),
    Legacy(CallbackProp),
}
#[derive(Clone, PartialEq)]
struct Entry {
    id: SharedString,
    label: SharedString,
    icon: Option<NodeContent>,
    disabled: bool,
    variant: ItemSwipeActionVariant,
    removal: bool,
    activate: Activate,
}
#[derive(Clone, Default, PartialEq)]
struct Entries {
    leading: Vec<Entry>,
    trailing: Vec<Entry>,
    behavior: ItemSwipeBehavior,
}
impl Entries {
    fn side(&self, side: i8) -> &[Entry] {
        if side > 0 {
            &self.leading
        } else {
            &self.trailing
        }
    }
    fn empty(&self) -> bool {
        self.leading.is_empty() && self.trailing.is_empty()
    }
    fn identity(&self) -> Vec<(i8, SharedString)> {
        self.leading
            .iter()
            .map(|a| (1, a.id.clone()))
            .chain(self.trailing.iter().map(|a| (-1, a.id.clone())))
            .collect()
    }
}
fn entries(
    swipe: Option<Swipe>,
    legacy: Option<ItemSwipeActions>,
    behavior: ItemSwipeBehavior,
) -> Entries {
    if let Some(Swipe(options)) = swipe {
        let convert = |a: SwipeAction| Entry {
            id: a.id,
            label: a.label,
            icon: a.icon,
            disabled: a.is_disabled,
            variant: a.variant,
            removal: a.has_removal,
            activate: Activate::Current(a.on_activate),
        };
        return Entries {
            leading: options.leading.into_iter().map(convert).collect(),
            trailing: options.trailing.into_iter().map(convert).collect(),
            behavior: options.swipe_behavior,
        };
    }
    let legacy = legacy.unwrap_or_default();
    let convert = |(i, a): (usize, ItemSwipeAction)| Entry {
        id: a.id.unwrap_or_else(|| i.to_string().into()),
        label: a.label,
        icon: a.icon,
        disabled: a.is_disabled,
        variant: a.variant,
        removal: a.has_removal,
        activate: Activate::Legacy(a.on_activate),
    };
    Entries {
        leading: legacy
            .leading
            .into_iter()
            .enumerate()
            .map(convert)
            .collect(),
        trailing: legacy
            .trailing
            .into_iter()
            .enumerate()
            .map(convert)
            .collect(),
        behavior,
    }
}
#[derive(Clone, Copy)]
struct SwipeGroup(Signal<Option<NodeId>>);
pub(crate) fn provide_swipe_group() {
    provide_context(SwipeGroup(signal(None)));
}

const ACTION_WIDTH: f32 = 76.;
fn confirm_point(panel: f32, row: f32) -> f32 {
    panel.max(panel + (row - 29. - panel) * 0.69)
}
#[derive(Debug, PartialEq)]
enum Release {
    Closed,
    Open,
    Perform,
}
fn release(
    travel: f32,
    velocity: f32,
    panel: f32,
    confirmed: bool,
    was_confirmed: bool,
    behavior: ItemSwipeBehavior,
) -> Release {
    if confirmed {
        Release::Perform
    } else if behavior == ItemSwipeBehavior::Commit || was_confirmed || velocity <= -48. {
        Release::Closed
    } else if velocity >= 48. || travel >= panel * 0.5 {
        Release::Open
    } else {
        Release::Closed
    }
}
fn settle(value: AnimatedValue, target: f32) {
    if reduce_motion() {
        value.set(target);
    } else {
        drop(value.spring(
            target,
            Spring {
                mass: 2.,
                stiffness: 200.,
                damping: 40.,
                ..Default::default()
            },
        ));
    }
}

pub(crate) fn wrap_swipe(
    content: impl IntoElement,
    swipe: Prop<Option<Swipe>>,
    legacy: Prop<Option<ItemSwipeActions>>,
    behavior: Prop<ItemSwipeBehavior>,
    item_key: Prop<Option<ListItemKey>>,
    disabled: impl Fn() -> bool + Copy + 'static,
    link: impl Fn() -> bool + Copy + 'static,
    host: NodeId,
) -> impl IntoElement {
    let entries = computed(move || entries(swipe.get(), legacy.get(), behavior.get()));
    let root = element_ref();
    let offset = animated_value(0.);
    let rest = signal(0.0_f32);
    let width = signal(1.0_f32);
    let height = signal(1.0_f32);
    let dragging = signal(false);
    let pointer_allowed = signal(true);
    let held = signal(false);
    let pending = signal(false);
    let origin = stored(0.0_f32);
    let start_rest = stored(0.0_f32);
    let was_confirmed = stored(false);
    let active_side = signal(0_i8);
    let group = use_context::<SwipeGroup>();
    let direction = move || if layout_rtl() { -1. } else { 1. };
    let enabled =
        move || !disabled() && !link() && !entries.get().empty() && !held.get() && !pending.get();
    let close = move || {
        if !held.get_untracked() {
            rest.set(0.);
            active_side.set(0);
            settle(offset, 0.);
        }
    };
    let previous = stored(Vec::new());
    effect(move || {
        let identity = entries.get().identity();
        if previous.replace(identity.clone()) != identity {
            held.set(false);
            pending.set(false);
            close();
        }
        if disabled() || link() {
            held.set(false);
            close();
        }
    });
    if let Some(group) = group {
        effect(move || {
            if group.0.get().is_some_and(|row| row != host) {
                close();
            }
        });
    }
    let activate = move |entry: Entry, side: i8, slide: bool| {
        if entry.disabled || pending.get_untracked() || held.get_untracked() {
            return;
        }
        pending.set(true);
        let key = item_key.get_untracked();
        let physical = side as f32 * untracked(direction);
        spawn(async move {
            if slide || entry.removal {
                let target = physical * (width.get_untracked() + 24.);
                rest.set(target);
                if reduce_motion() {
                    offset.set(target);
                } else if !offset
                    .spring(
                        target,
                        Spring {
                            mass: 2.,
                            stiffness: 200.,
                            damping: 40.,
                            ..Default::default()
                        },
                    )
                    .await
                {
                    pending.set(false);
                    return;
                }
            }
            let call = entry.activate.clone();
            let id = entry.id.clone();
            spawn(async move {
                let result = match call {
                    Activate::Current(callback) => {
                        callback
                            .call(SwipeActivateEvent { id, item_key: key })
                            .await
                    }
                    Activate::Legacy(callback) => callback.call(()).await,
                };
                if let Err(error) = result {
                    eprintln!("Swipe action: {error}");
                }
            });
            held.set(entry.removal);
            pending.set(false);
            if !entry.removal {
                close();
            }
        });
    };
    let panel = move |side: i8| {
        view()
            .absolute()
            .top(px(0.))
            .bottom(px(0.))
            .flex_row()
            .style_with(move |style| {
                if (side > 0) != layout_rtl() {
                    style.left(px(0.))
                } else {
                    style.right(px(0.))
                }
            })
            .w(move || px(entries.get().side(side).len() as f32 * ACTION_WIDTH))
            .accessibility_elements_hidden(move || {
                rest.get() == 0.
                    || entries.get().behavior == ItemSwipeBehavior::Commit
                    || active_side.get() != side
            })
            .pointer_events(move || {
                if rest.get() != 0.
                    && active_side.get() == side
                    && !dragging.get()
                    && entries.get().behavior == ItemSwipeBehavior::Reveal
                {
                    PointerEvents::Auto
                } else {
                    PointerEvents::None
                }
            })
            .child(dynamic(move || {
                view()
                    .flex_row()
                    .style_when(move || side > 0, |s| s.flex_row_reverse())
                    .h_full()
                    .children(entries.get().side(side).iter().cloned().enumerate().map(
                        move |(index, entry)| {
                            let callback_entry = entry.clone();
                            let icon = entry.icon.clone();
                            let live = move || {
                                rest.get() != 0.
                                    && active_side.get() == side
                                    && !dragging.get()
                                    && !pending.get()
                                    && !held.get()
                                    && entries.get().behavior == ItemSwipeBehavior::Reveal
                            };
                            view()
                                .key(entry.id.clone())
                                .w(px(ACTION_WIDTH))
                                .h_full()
                                .items_center()
                                .justify_center()
                                .gap(px(4.))
                                .bg(move || match entry.variant {
                                    ItemSwipeActionVariant::Neutral => theme::neutral(),
                                    ItemSwipeActionVariant::Accent => theme::accent(),
                                    ItemSwipeActionVariant::Destructive => theme::danger(),
                                })
                                .text_color(move || match entry.variant {
                                    ItemSwipeActionVariant::Neutral => theme::foreground(),
                                    ItemSwipeActionVariant::Accent => theme::on_accent(),
                                    ItemSwipeActionVariant::Destructive => theme::on_danger(),
                                })
                                .role(AccessibilityRole::Button)
                                .label(entry.label.clone())
                                .focusable(live)
                                .disabled(entry.disabled)
                                .opacity(if entry.disabled { 0.5_f32 } else { 1. })
                                .on_press(move || {
                                    if untracked(live) {
                                        activate(callback_entry.clone(), side, false);
                                    }
                                })
                                .when_some(icon, |view, icon| {
                                    view.child(
                                        icon.render(host, format!("swipe:{side}:{index}:icon")),
                                    )
                                })
                                .child(text(entry.label).text_size(px(12.)))
                        },
                    ))
            }))
    };
    view()
        .overflow_hidden()
        .element_ref(&root)
        .on_layout(move |bounds: &Bounds<Points>| {
            width.set(bounds.size.width.0.max(1.));
            height.set(bounds.size.height.0.max(1.));
        })
        .on_key_down(move |event: &KeyEvent| {
            if event.key.as_ref() == "Escape" && rest.get_untracked() != 0. {
                close();
            }
        })
        .child(panel(1))
        .child(panel(-1))
        .child(
            view()
                .bg(theme::surface)
                .bind_translate_x(&offset)
                .pan_values(Some(&offset), None)
                .pan_activation(
                    PanActivation::default()
                        .active_offset_x(px(8.))
                        .fail_offset_y(px(8.)),
                )
                .pan_enabled(move || enabled() && pointer_allowed.get())
                .on_touch(move |event: &TouchEvent| {
                    let Some(point) = event.points.first() else {
                        return;
                    };
                    match event.phase {
                        TouchPhase::Start => {
                            pointer_allowed.set(point.pointer_type != PointerType::Mouse);
                            origin.replace(point.page.x.0);
                            start_rest.replace(rest.get_untracked());
                            was_confirmed.replace(false);
                        }
                        TouchPhase::Move if dragging.get_untracked() => {
                            let travel = (start_rest.get() + point.page.x.0 - origin.get())
                                * untracked(direction);
                            let side = if travel >= 0. { 1 } else { -1 };
                            active_side.set(side);
                            let config = entries.get_untracked();
                            let actions = config.side(side);
                            let panel = actions.len() as f32 * ACTION_WIDTH;
                            let can = actions.last().is_some_and(|a| !a.disabled)
                                && (actions.len() == 1
                                    || (config.behavior == ItemSwipeBehavior::Reveal
                                        && start_rest.get() * untracked(direction) * side as f32
                                            > 0.));
                            if can && travel.abs() >= confirm_point(panel, width.get_untracked()) {
                                was_confirmed.replace(true);
                            }
                        }
                        _ => {}
                    }
                })
                .on_pan_start(move |event: &PanEvent| {
                    origin.replace(event.origin.x.0);
                    start_rest.replace(
                        event.value_x.unwrap_or(rest.get_untracked()) - event.translation.x.0,
                    );
                    was_confirmed.replace(false);
                    dragging.set(true);
                    if let Some(group) = group {
                        group.0.set(Some(host));
                    }
                })
                .on_pan_end(move |event: &PanEvent| {
                    dragging.set(false);
                    if event.cancelled || !untracked(enabled) || !pointer_allowed.get_untracked() {
                        close();
                        return;
                    }
                    let physical = event
                        .value_x
                        .unwrap_or(start_rest.get() + event.translation.x.0);
                    let travel = physical * untracked(direction);
                    let side = if travel >= 0. { 1 } else { -1 };
                    active_side.set(side);
                    let config = entries.get_untracked();
                    let actions = config.side(side);
                    let panel = actions.len() as f32 * ACTION_WIDTH;
                    let can = actions.last().is_some_and(|a| !a.disabled)
                        && (actions.len() == 1
                            || (config.behavior == ItemSwipeBehavior::Reveal
                                && start_rest.get() * untracked(direction) * side as f32 > 0.));
                    let confirmed =
                        can && travel.abs() >= confirm_point(panel, width.get_untracked());
                    if actions.is_empty() {
                        close();
                        return;
                    }
                    match release(
                        travel.abs(),
                        event.velocity_x * untracked(direction) * side as f32,
                        panel,
                        confirmed,
                        was_confirmed.get(),
                        config.behavior,
                    ) {
                        Release::Closed => close(),
                        Release::Open => {
                            let target = panel * side as f32 * untracked(direction);
                            rest.set(target);
                            settle(offset, target);
                        }
                        Release::Perform => activate(actions.last().unwrap().clone(), side, true),
                    }
                })
                .child(content)
                .child(when(
                    move || rest.get() != 0. && !held.get(),
                    move || {
                        view()
                            .absolute()
                            .top(px(0.))
                            .bottom(px(0.))
                            .left(px(0.))
                            .right(px(0.))
                            .focusable(false)
                            .on_press(close)
                    },
                )),
        )
        .child(when(
            move || rest.get() != 0. && !held.get(),
            move || {
                overlay()
                    .anchor_content(&root)
                    .placement(Placement::Bottom)
                    .align(Align::Start)
                    .offset(move || px(-height.get()))
                    .w(move || px(width.get()))
                    .h(move || px(height.get()))
                    .pointer_events(PointerEvents::None)
                    .on_cancel(close)
                    .on_press_outside(move |_: &Point<Points>| close())
            },
        ))
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn release_thresholds_and_commit_do_not_turn_a_fling_into_activation() {
        assert_eq!(
            release(10., 1000., 76., false, false, ItemSwipeBehavior::Reveal),
            Release::Open
        );
        assert_eq!(
            release(60., -60., 76., false, false, ItemSwipeBehavior::Reveal),
            Release::Closed
        );
        assert_eq!(
            release(60., 0., 76., false, false, ItemSwipeBehavior::Commit),
            Release::Closed
        );
        assert_eq!(
            release(300., 0., 76., true, false, ItemSwipeBehavior::Commit),
            Release::Perform
        );
        assert_eq!(
            release(60., 0., 76., false, true, ItemSwipeBehavior::Reveal),
            Release::Closed
        );
        assert!((confirm_point(76., 400.) - 279.55).abs() < 0.001);
    }
}
