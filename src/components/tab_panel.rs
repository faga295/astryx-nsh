//! NSH's controls relation uses an ElementRef. A named TabPanel supplies
//! that ref for tabs mounted before or after the panel in the same engine.
use crate::NodeContent;
use nsh_core::{
    NodeId,
    element::{EngineId, engine_id},
    prelude::*,
};
use std::{cell::RefCell, collections::HashMap};

#[derive(Default)]
struct NamedPanel {
    panel: Vec<(NodeId, ElementRef)>,
    tabs: Vec<(NodeId, Signal<Option<ElementRef>>)>,
}
impl NamedPanel {
    fn refresh(&self) {
        let node = self.panel.first().map(|(_, node)| *node);
        for (_, tab) in &self.tabs {
            tab.try_set(node);
        }
    }
}
thread_local! {
    static LINKS: RefCell<HashMap<(EngineId,SharedString),NamedPanel>> = RefCell::default();
}
/// Rebind when an id changes. A tab may name a panel outside its own subtree.
fn register(
    id: SharedString,
    add: impl FnOnce(&mut NamedPanel),
    remove: impl FnOnce(&mut NamedPanel) + 'static,
) {
    let Some(engine) = engine_id() else { return };
    if id.is_empty() {
        return;
    }
    let key = (engine, id);
    LINKS.with_borrow_mut(|links| {
        let entry = links.entry(key.clone()).or_default();
        add(entry);
        entry.refresh();
    });
    cleanup(move || {
        LINKS.with_borrow_mut(|links| {
            if let Some(entry) = links.get_mut(&key) {
                remove(entry);
                entry.refresh();
                if entry.panel.is_empty() && entry.tabs.is_empty() {
                    links.remove(&key);
                }
            }
        })
    });
}
pub(super) fn panel_target(
    host: NodeId,
    id: Prop<Option<SharedString>>,
    enabled: Memo<bool>,
) -> Signal<Option<ElementRef>> {
    let target = signal(None);
    effect(move || {
        target.set(None);
        if enabled.get()
            && let Some(id) = id.get()
        {
            register(
                id,
                move |e| e.tabs.push((host, target)),
                move |e| e.tabs.retain(|(n, _)| *n != host),
            );
        }
    });
    target
}
#[derive(Debug, Clone, PartialEq, Props)]
pub struct TabPanelProps {
    /// String matched by the controlling Tab.panelId.
    pub id: Prop<SharedString>,
    /// Accessible name of the panel.
    pub accessibility_label: Prop<Option<SharedString>>,
    /// Content displayed inside the panel.
    pub children: Prop<NodeContent>,
}
/// Native target for Tab.panelId. The caller controls its content and visibility.
#[component]
pub fn TabPanel(props: TabPanelProps, cx: Scope<NoEvent>) -> impl IntoElement {
    let node = element_ref();
    let host = cx.__host();
    effect(move || {
        register(
            props.id.get(),
            move |e| e.panel.push((host, node)),
            move |e| e.panel.retain(|(n, _)| *n != host),
        )
    });
    view()
        .element_ref(&node)
        .role(AccessibilityRole::TabPanel)
        .optional_label(props.accessibility_label)
        .child(dynamic(move || props.children.get().render(host, "panel")))
}
