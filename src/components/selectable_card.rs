//! Shared selection value and group coordination for [`SelectableCardGroup`].
use nsh_core::{
    element::{JsHost, JsIn, JsOwned, JsValue, OrderWatch, PropError, TsTypes, watch_order},
    prelude::*,
};
use std::{cell::RefCell, rc::Rc};

/// Selection semantics for a [`SelectableCardGroup`](super::selectable_card_group::SelectableCardGroup).
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum SelectableCardGroupType {
    /// A radio group with one value.
    #[default]
    Single,
    /// A radio group where activating the chosen card clears the value.
    SingleClearable,
    /// A named group of checkboxes.
    Multiple,
}

/// Layout direction of the cards in a selectable card group.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum SelectableCardGroupOrientation {
    /// Wrap cards in rows.
    #[default]
    Horizontal,
    /// Stack cards vertically.
    Vertical,
}

/// The controlled value of a [`SelectableCardGroup`](super::selectable_card_group::SelectableCardGroup):
/// one value or none for single choice, a list of values for multiple choice.
#[derive(Clone, Debug, PartialEq)]
pub enum SelectableCardGroupValue {
    Single(Option<SharedString>),
    Multiple(Vec<SharedString>),
}

impl Default for SelectableCardGroupValue {
    fn default() -> Self {
        Self::Single(None)
    }
}

impl SelectableCardGroupValue {
    pub fn single(value: Option<impl Into<SharedString>>) -> Self {
        Self::Single(value.map(Into::into))
    }

    pub fn multiple<I, S>(values: I) -> Self
    where
        I: IntoIterator<Item = S>,
        S: Into<SharedString>,
    {
        Self::Multiple(values.into_iter().map(Into::into).collect())
    }

    pub fn single_value(&self) -> Option<&SharedString> {
        match self {
            Self::Single(value) => value.as_ref(),
            Self::Multiple(_) => None,
        }
    }

    pub fn values(&self) -> &[SharedString] {
        match self {
            Self::Multiple(values) => values,
            Self::Single(_) => &[],
        }
    }

    pub fn is_selected(&self, value: &str) -> bool {
        match self {
            Self::Single(current) => current.as_deref() == Some(value),
            Self::Multiple(values) => values.iter().any(|v| v.as_ref() == value),
        }
    }
}

impl From<&str> for SelectableCardGroupValue {
    fn from(value: &str) -> Self {
        Self::Single(Some(value.to_owned().into()))
    }
}

impl From<String> for SelectableCardGroupValue {
    fn from(value: String) -> Self {
        Self::Single(Some(value.into()))
    }
}

impl From<SharedString> for SelectableCardGroupValue {
    fn from(value: SharedString) -> Self {
        Self::Single(Some(value))
    }
}

impl From<Option<SharedString>> for SelectableCardGroupValue {
    fn from(value: Option<SharedString>) -> Self {
        Self::Single(value)
    }
}

impl From<Vec<SharedString>> for SelectableCardGroupValue {
    fn from(values: Vec<SharedString>) -> Self {
        Self::Multiple(values)
    }
}

impl From<Vec<&'static str>> for SelectableCardGroupValue {
    fn from(values: Vec<&'static str>) -> Self {
        Self::Multiple(values.into_iter().map(Into::into).collect())
    }
}

impl JsValue for SelectableCardGroupValue {
    fn ts_type(types: &mut TsTypes) -> String {
        types.declare("SelectableCardGroupValue", |_| {
            "export type SelectableCardGroupValue = string | null | ReadonlyArray<string>;".into()
        })
    }

    fn from_js(value: JsIn<'_>) -> Result<Self, PropError> {
        if value.is_nullish() {
            return Ok(Self::Single(None));
        }
        if let Some(text) = value.as_string() {
            return Ok(Self::Single(Some(text.into())));
        }
        if let Some(len) = value.array_len()? {
            let mut values = Vec::with_capacity(len);
            for index in 0..len {
                let item = value.index(index)?;
                let item = item.get();
                let Some(text) = item.as_string() else {
                    return Err(item.expected("a string value"));
                };
                values.push(text.into());
            }
            return Ok(Self::Multiple(values));
        }
        Err(value.expected("a string, null, or an array of strings"))
    }

    fn to_js<'a>(&self, host: &'a dyn JsHost) -> Result<JsOwned<'a>, PropError> {
        match self {
            Self::Single(None) => Ok(JsOwned::new(host, host.null())),
            Self::Single(Some(value)) => value.to_js(host),
            Self::Multiple(values) => {
                let mut items = Vec::with_capacity(values.len());
                for value in values {
                    items.push(host.new_string(value.as_ref())?);
                }
                Ok(JsOwned::new(host, host.new_array(items)?))
            }
        }
    }
}

#[derive(Clone)]
pub(crate) struct SelectableCardEntry {
    pub key: u64,
    pub node: ElementRef,
    pub value: Prop<Option<SharedString>>,
    pub selected: Memo<bool>,
    pub disabled: Memo<bool>,
}

#[derive(Clone)]
pub(crate) struct SelectableCardGroupState {
    pub kind: Prop<SelectableCardGroupType>,
    pub value: Prop<SelectableCardGroupValue>,
    pub is_disabled: Prop<bool>,
    pub items: Rc<RefCell<Vec<SelectableCardEntry>>>,
    pub changed: Signal<u64>,
    pub focused: Signal<Option<u64>>,
    pub tab_stop: Memo<Option<u64>>,
    pub order: OrderWatch,
    pub emit: Rc<dyn Fn(SelectableCardGroupValue)>,
}

impl SelectableCardGroupState {
    pub fn new(
        kind: Prop<SelectableCardGroupType>,
        value: Prop<SelectableCardGroupValue>,
        is_disabled: Prop<bool>,
        emit: Rc<dyn Fn(SelectableCardGroupValue)>,
    ) -> Self {
        let items: Rc<RefCell<Vec<SelectableCardEntry>>> = Rc::new(RefCell::new(Vec::new()));
        let changed = signal(0_u64);
        let focused = signal(None::<u64>);
        let (read_order, write_order) = (items.clone(), items.clone());
        let order = watch_order(
            move || read_order.borrow().iter().map(|entry| entry.node).collect(),
            move |indices| {
                let previous = write_order.borrow().clone();
                *write_order.borrow_mut() = indices
                    .iter()
                    .filter_map(|&index| previous.get(index).cloned())
                    .collect();
                changed.update(|n| *n += 1);
            },
        );
        let read_stop = items.clone();
        let tab_stop = computed(move || {
            changed.get();
            if kind.get() == SelectableCardGroupType::Multiple {
                return None;
            }
            let all = read_stop.borrow();
            let member = |entry: &SelectableCardEntry| entry.value.get().is_some();
            let enabled = |entry: &SelectableCardEntry| !entry.disabled.try_get().unwrap_or(true);
            let selected = |entry: &SelectableCardEntry| entry.selected.try_get().unwrap_or(false);
            if let Some(current) = focused.get()
                && all
                    .iter()
                    .any(|entry| entry.key == current && member(entry) && enabled(entry))
            {
                return Some(current);
            }
            if let Some(entry) = all
                .iter()
                .find(|entry| member(entry) && selected(entry) && enabled(entry))
            {
                return Some(entry.key);
            }
            if let Some(entry) = all.iter().find(|entry| member(entry) && enabled(entry)) {
                return Some(entry.key);
            }
            all.iter().find(|entry| member(entry)).map(|entry| entry.key)
        });
        Self {
            kind,
            value,
            is_disabled,
            items,
            changed,
            focused,
            tab_stop,
            order,
            emit,
        }
    }

    pub fn is_multiple(&self) -> bool {
        self.kind.get() == SelectableCardGroupType::Multiple
    }

    pub fn is_selected(&self, value: &str) -> bool {
        self.value.get().is_selected(value)
    }

    pub fn register(
        &self,
        node: ElementRef,
        value: Prop<Option<SharedString>>,
        selected: Memo<bool>,
        disabled: Memo<bool>,
    ) -> u64 {
        // Keep keys unique even if an earlier item unmounts.
        let key = self
            .items
            .borrow()
            .iter()
            .map(|entry| entry.key)
            .max()
            .unwrap_or(0)
            + 1;
        self.items.borrow_mut().push(SelectableCardEntry {
            key,
            node,
            value,
            selected,
            disabled,
        });
        self.changed.update(|n| *n += 1);
        self.order.invalidate();
        let items = self.items.clone();
        let focused = self.focused;
        let changed = self.changed;
        let order = self.order.clone();
        cleanup(move || {
            items.borrow_mut().retain(|entry| entry.key != key);
            if focused.try_get() == Some(Some(key)) {
                focused.try_set(None);
            }
            if let Some(n) = changed.try_get() {
                changed.try_set(n + 1);
                order.invalidate();
            }
        });
        key
    }

    pub fn focus(&self, key: u64) {
        self.focused.set(Some(key));
    }

    pub fn blur(&self, key: u64) {
        if self.focused.try_get() == Some(Some(key)) {
            self.focused.try_set(None);
        }
    }

    pub fn activate(&self, value: &str, allow_clear: bool) {
        if self.is_disabled.get_untracked() {
            return;
        }
        let current = self.value.get_untracked();
        match self.kind.get_untracked() {
            SelectableCardGroupType::Single => {
                if !current.is_selected(value) {
                    (self.emit)(SelectableCardGroupValue::Single(Some(value.to_owned().into())));
                }
            }
            SelectableCardGroupType::SingleClearable => {
                if current.is_selected(value) {
                    if allow_clear {
                        (self.emit)(SelectableCardGroupValue::Single(None));
                    }
                } else {
                    (self.emit)(SelectableCardGroupValue::Single(Some(value.to_owned().into())));
                }
            }
            SelectableCardGroupType::Multiple => {
                let mut next = match current {
                    SelectableCardGroupValue::Multiple(values) => values,
                    SelectableCardGroupValue::Single(_) => Vec::new(),
                };
                if let Some(index) = next.iter().position(|v| v.as_ref() == value) {
                    next.remove(index);
                } else {
                    next.push(value.to_owned().into());
                }
                (self.emit)(SelectableCardGroupValue::Multiple(next));
            }
        }
    }

    pub fn step(&self, direction: &str) {
        if self.kind.get_untracked() == SelectableCardGroupType::Multiple
            || self.is_disabled.get_untracked()
        {
            return;
        }
        let target = {
            let items = self.items.borrow();
            let enabled: Vec<usize> = (0..items.len())
                .filter(|&index| {
                    items[index].value.get().is_some()
                        && !items[index].disabled.try_get().unwrap_or(true)
                })
                .collect();
            let (Some(&first), Some(&last)) = (enabled.first(), enabled.last()) else {
                return;
            };
            let from = self
                .focused
                .get_untracked()
                .and_then(|key| enabled.iter().position(|&index| items[index].key == key));
            let to = match (direction, from) {
                ("home", _) => first,
                ("end", _) => last,
                ("next", None) => first,
                ("prev", None) => last,
                ("next", Some(at)) => enabled[(at + 1) % enabled.len()],
                ("prev", Some(at)) => enabled[(at + enabled.len() - 1) % enabled.len()],
                _ => return,
            };
            let entry = &items[to];
            (
                entry.key,
                entry.node,
                entry.value.get_untracked().unwrap_or_default(),
            )
        };
        let (key, node, value) = target;
        self.focused.set(Some(key));
        after_answer(move || node.focus());
        if !self.value.get_untracked().is_selected(value.as_ref()) {
            (self.emit)(SelectableCardGroupValue::Single(Some(value)));
        }
    }
}

#[derive(Clone)]
pub(crate) struct SelectableCardGroupContext(pub Rc<SelectableCardGroupState>);

impl SelectableCardGroupContext {
    pub fn new(state: SelectableCardGroupState) -> Self {
        Self(Rc::new(state))
    }
}

impl std::ops::Deref for SelectableCardGroupContext {
    type Target = SelectableCardGroupState;
    fn deref(&self) -> &Self::Target {
        &self.0
    }
}

pub(crate) fn provide_selectable_card_group(ctx: SelectableCardGroupContext) {
    provide_context(Some(ctx));
}

pub(crate) fn reset_selectable_card_group() {
    provide_context(None::<SelectableCardGroupContext>);
}

pub(crate) fn use_selectable_card_group() -> Option<SelectableCardGroupContext> {
    use_context::<Option<SelectableCardGroupContext>>().flatten()
}

#[derive(Clone, Copy, Default)]
pub(crate) struct LabelFieldHostContext(pub bool);

#[allow(dead_code)]
pub(crate) fn provide_label_field_host(active: bool) {
    provide_context(LabelFieldHostContext(active));
}

pub(crate) fn is_in_label_field() -> bool {
    use_context::<LabelFieldHostContext>().is_some_and(|ctx| ctx.0)
}
