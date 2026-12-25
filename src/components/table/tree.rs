use crate::components::field::effective_rtl;
use super::{
    Appearance, DataRow, TableColumn, TableDensity, TablePlugin, TablePlugins, TableRecord,
    binding::TableBinding, local,
};
use crate::{
    ContentRenderer, IconColor, IconSize, SyncCallbackProp, components::callback::UiCommand, theme,
};
use nsh_core::{
    element::Instance,
    prelude::*,
};
use std::{collections::HashMap, rc::Rc};

#[derive(Clone, Debug, PartialEq, JsObject)]
pub struct TableTreeRowMeta {
    pub id: SharedString,
    pub level: u32,
    pub has_children: bool,
    pub is_expanded: bool,
    pub label: Option<SharedString>,
}

#[derive(Clone, Debug, Default, PartialEq, JsObject)]
pub struct TableTreePresentation {
    pub has_expandable_rows: bool,
    pub tree_column_key: Option<SharedString>,
    pub indent: f32,
    pub click_rows: bool,
    pub header_expanded: Option<bool>,
    pub rows: Vec<Option<TableTreeRowMeta>>,
}

#[class(interface)]
pub struct TableTreeBinding {
    items: Vec<TableRecord>,
    update: UiCommand<TableTreePresentation>,
}
#[class]
impl TableTreeBinding {
    /// The visible records, in table order, with their original JS identity.
    #[getter]
    pub fn items(&self) -> Vec<TableRecord> {
        self.items.clone()
    }
    pub fn update(&self, next: TableTreePresentation) {
        self.update.send(next);
    }
}

#[derive(Clone, Debug, PartialEq, JsObject)]
pub struct TableTreeToggle {
    pub item: TableRecord,
    pub expanded: bool,
}

#[derive(Clone, Debug, PartialEq, JsObject)]
pub struct TableTreeDataPlugin {
    pub bind_tree_data: ContentRenderer<TableBinding<TableTreeBinding>>,
    pub on_toggle_tree_row: SyncCallbackProp<TableTreeToggle>,
    pub on_toggle_tree_all: SyncCallbackProp<bool>,
}

#[derive(Clone, Debug, Default, PartialEq)]
struct TreeState {
    presentation: TableTreePresentation,
    by_item: Rc<HashMap<(bool, u64), usize>>,
}

#[derive(Clone, Copy)]
pub(super) struct Tree {
    plugin: Memo<Option<TableTreeDataPlugin>>,
    state: Signal<Rc<TreeState>>,
    column: Memo<Option<Option<SharedString>>>,
    header: Memo<Option<bool>>,
}
impl Tree {
    pub fn new(plugins: Prop<Option<TablePlugins>>) -> Self {
        let plugin = computed(move || {
            plugins.with(|p| {
                p.as_ref()?.0.iter().rev().find_map(|(_, p)| match p {
                    TablePlugin::Tree(p) => Some(p.clone()),
                    _ => None,
                })
            })
        });
        let state = signal(Rc::new(TreeState::default()));
        let column = computed(move || {
            state.with(|s| {
                s.presentation
                    .has_expandable_rows
                    .then(|| s.presentation.tree_column_key.clone())
            })
        });
        let header = computed(move || state.with(|s| s.presentation.header_expanded));
        Self {
            plugin,
            state,
            column,
            header,
        }
    }

    pub fn observer(
        self,
        data: Prop<Option<Vec<TableRecord>>>,
        host: nsh_core::NodeId,
    ) -> impl IntoElement {
        let binder = computed(move || {
            self.plugin
                .with(|p| p.as_ref().map(|p| p.bind_tree_data.clone()))
        });
        dynamic(move || {
            let Some(binder) = binder.get() else {
                self.state.set(Rc::default());
                return None;
            };
            let items = data.get().unwrap_or_default();
            let by_item: HashMap<_, _> = items
                .iter()
                .enumerate()
                .map(|(i, r)| (r.identity(), i))
                .collect();
            let by_item = Rc::new(by_item);
            let binding = TableBinding(Instance::new(TableTreeBinding {
                items,
                update: UiCommand::new(move |presentation| {
                    self.state.set(Rc::new(TreeState {
                        presentation,
                        by_item: by_item.clone(),
                    }));
                }),
            }));
            Some(
                view()
                    .absolute()
                    .size(px(0.))
                    .invisible()
                    .accessibility_elements_hidden(true)
                    .pointer_events(PointerEvents::None)
                    .child(binder.render_value(host, "tree:visible".into(), binding)),
            )
        })
    }

    pub fn key(self, columns: &[TableColumn]) -> Option<SharedString> {
        let configured = self.column.get()?;
        configured
            .filter(|key| columns.iter().any(|c| &c.key == key))
            .or_else(|| {
                columns
                    .iter()
                    .find(|c| !c.key.starts_with("__"))
                    .or_else(|| columns.first())
                    .map(|c| c.key.clone())
            })
    }

    pub fn header(self, style: Appearance, value: AnyElement) -> AnyElement {
        view()
            .flex_row()
            .items_center()
            .min_w(px(0.))
            .gap(move || px(if self.header.get().is_some() { 4. } else { 0. }))
            .child(when(
                move || self.header.get().is_some(),
                move || {
                    let open = move || self.header.get().unwrap_or(false);
                    chevron(
                        style,
                        IconSize::Xsm,
                        open,
                        move || {
                            local(
                                if open() {
                                    "Collapse all rows"
                                } else {
                                    "Expand all rows"
                                },
                                if open() {
                                    "收起所有行"
                                } else {
                                    "展开所有行"
                                },
                            )
                            .into()
                        },
                        Vec::new(),
                        move || {
                            if let Some(plugin) = self.plugin.get_untracked() {
                                let pending = plugin
                                    .on_toggle_tree_all
                                    .call(self.header.get_untracked() != Some(true));
                                spawn(async move {
                                    if let Err(e) = pending.await {
                                        eprintln!("Table tree header: {e}");
                                    }
                                });
                            }
                        },
                    )
                },
            ))
            .child(value)
            .into_element()
    }

    pub fn toggle(self, item: &TableRecord, expanded: bool) {
        if let Some(plugin) = self.plugin.get_untracked() {
            let pending = plugin.on_toggle_tree_row.call(TableTreeToggle {
                item: item.clone(),
                expanded,
            });
            spawn(async move {
                if let Err(e) = pending.await {
                    eprintln!("Table tree row: {e}");
                }
            });
        }
    }

    pub fn rows(self, data: &[DataRow]) -> Vec<Option<TreeRow>> {
        self.state.with(|s| {
            if !s.presentation.has_expandable_rows {
                return Vec::new();
            }
            let metas: Vec<_> = data
                .iter()
                .map(|r| {
                    s.by_item
                        .get(&r.item.identity())
                        .and_then(|i| s.presentation.rows.get(*i))
                        .and_then(Option::as_ref)
                })
                .collect();
            let children = direct_children(&metas);
            let refs: Vec<_> = metas.iter().map(|m| m.map(|_| element_ref())).collect();
            metas
                .into_iter()
                .enumerate()
                .map(|(i, meta)| {
                    let meta = meta?;
                    Some(TreeRow {
                        meta: meta.clone(),
                        row_ref: refs[i]?,
                        children: children[i].iter().filter_map(|&n| refs[n]).collect(),
                        indent: s.presentation.indent,
                        selection: (s.presentation.click_rows && meta.has_children)
                            .then(|| signal(false)),
                    })
                })
                .collect()
        })
    }
}

// Consume the visible preorder. An unknown row ends a branch; grandchildren never
// enter a parent's controls relation.
fn direct_children(metas: &[Option<&TableTreeRowMeta>]) -> Vec<Vec<usize>> {
    let mut parents: Vec<(u32, usize)> = Vec::new();
    let mut children = vec![Vec::new(); metas.len()];
    for (i, meta) in metas.iter().enumerate() {
        let Some(meta) = meta else {
            parents.clear();
            continue;
        };
        while parents
            .last()
            .is_some_and(|(level, _)| *level >= meta.level)
        {
            parents.pop();
        }
        if let Some(&(level, parent)) = parents.last()
            && meta.level.checked_sub(1) == Some(level)
        {
            children[parent].push(i);
        }
        if meta.has_children && meta.is_expanded {
            parents.push((meta.level, i));
        }
    }
    children
}

#[derive(Clone)]
pub(super) struct TreeRow {
    meta: TableTreeRowMeta,
    row_ref: ElementRef,
    children: Vec<ElementRef>,
    indent: f32,
    selection: Option<Signal<bool>>,
}
impl TreeRow {
    pub fn attach(&self, row: View, tree: Tree, item: TableRecord, host: nsh_core::NodeId) -> View {
        use std::fmt::Write;
        let mut id = format!("astryx-tree-{host}-");
        for ch in self.meta.id.chars() {
            if ch.is_ascii_alphanumeric() || ch == '-' {
                id.push(ch);
            } else {
                let _ = write!(id, "_{:x}_", ch as u32);
            }
        }
        let expand = !self.meta.is_expanded;
        let row = row.element_ref(&self.row_ref).native_id(&id);
        let Some(selected) = self.selection else {
            return row;
        };
        row.focusable(false)
            .cursor_pointer()
            .on_press(move |event: &PressEvent| {
                if event.clicks > 0 && !selected.get_untracked() {
                    tree.toggle(&item, expand);
                }
            })
    }

    // Keep the disclosure outside selectable text. AppKit treats a second
    // click inside a selection area as word selection and consumes the press.
    pub fn selectable_content(&self, value: AnyElement) -> AnyElement {
        let Some(selected) = self.selection else {
            return value;
        };
        view()
            .min_w(px(0.))
            .selectable(true)
            .on_text_selection_change(move |event: &nsh_core::element::TextSelectionEvent| {
                selected.set(!event.text.is_empty());
            })
            .child(value)
            .into_element()
    }

    pub fn cell(
        &self,
        style: Appearance,
        tree: Tree,
        item: TableRecord,
        value: AnyElement,
    ) -> AnyElement {
        let open = self.meta.is_expanded;
        let control = if self.meta.has_children {
            let label = self.meta.label.clone();
            chevron(
                style,
                IconSize::Xsm,
                move || open,
                move || {
                    let named = label.as_deref().map(str::trim).filter(|s| !s.is_empty());
                    match (open, named) {
                        (true, None) => local("Collapse row", "收起行").into(),
                        (false, None) => local("Expand row", "展开行").into(),
                        (true, Some(name)) => {
                            format!("{} {name}", local("Collapse", "收起")).into()
                        }
                        (false, Some(name)) => format!("{} {name}", local("Expand", "展开")).into(),
                    }
                },
                self.children.clone(),
                move || tree.toggle(&item, !open),
            )
            .into_element()
        } else {
            view()
                .size(px(24.))
                .flex_shrink_0()
                .accessibility_elements_hidden(true)
                .into_element()
        };
        view()
            .flex_row()
            .items_center()
            .min_w(px(0.))
            .gap(px(4.))
            .ps(px(self.meta.level as f32 * self.indent))
            .child(control)
            .child(value)
            .into_element()
    }
}

pub(super) fn chevron(
    style: Appearance,
    size: IconSize,
    open: impl Fn() -> bool + Copy + 'static,
    label: impl Fn() -> SharedString + 'static,
    controls: Vec<ElementRef>,
    toggle: impl Fn() + 'static,
) -> View {
    chevron_inner(style, size, open, label, controls, false, toggle)
}

pub(super) fn chevron_inset(
    style: Appearance,
    size: IconSize,
    open: impl Fn() -> bool + Copy + 'static,
    label: impl Fn() -> SharedString + 'static,
    controls: Vec<ElementRef>,
    toggle: impl Fn() + 'static,
) -> View {
    chevron_inner(style, size, open, label, controls, true, toggle)
}

fn chevron_inner(
    style: Appearance,
    size: IconSize,
    open: impl Fn() -> bool + Copy + 'static,
    label: impl Fn() -> SharedString + 'static,
    controls: Vec<ElementRef>,
    inset_focus: bool,
    toggle: impl Fn() + 'static,
) -> View {
    toggle_button_inner(style, open, label, controls, inset_focus, toggle).child(
        view().accessibility_elements_hidden(true).child(
            crate::icon("chevronRight")
                .size(size)
                .color(IconColor::Secondary)
                .style_with(move |s| {
                    let s = if reduce_motion() {
                        s.transition_none()
                    } else {
                        let [x1, y1, x2, y2] = theme::EASE_STANDARD;
                        s.transition_transform()
                            .duration(150.0)
                            .ease_bezier(x1, y1, x2, y2)
                    };
                    let is_open = open();
                    let rtl = effective_rtl();
                    let angle = if is_open {
                        if rtl { -90. } else { 90. }
                    } else {
                        0.
                    };
                    let s = s.rotate(nsh_core::element::deg(angle));
                    if rtl { s.scale_x(-1.0) } else { s }
                }),
        ),
    )
}

pub(super) fn toggle_button(
    style: Appearance,
    open: impl Fn() -> bool + Copy + 'static,
    label: impl Fn() -> SharedString + 'static,
    controls: Vec<ElementRef>,
    toggle: impl Fn() + 'static,
) -> View {
    toggle_button_inner(style, open, label, controls, false, toggle)
}

fn toggle_button_inner(
    style: Appearance,
    open: impl Fn() -> bool + Copy + 'static,
    label: impl Fn() -> SharedString + 'static,
    controls: Vec<ElementRef>,
    inset_focus: bool,
    toggle: impl Fn() + 'static,
) -> View {
    use crate::components::interaction::{self, FocusRingTone};
    view()
        .role(AccessibilityRole::Button)
        .focusable(true)
        .label(label)
        .size(px(24.))
        .flex_shrink_0()
        .items_center()
        .justify_center()
        .rounded(px(4.))
        .hover(|s| s.bg(theme::neutral))
        .cursor_pointer()
        .focus_visible(move |s| {
            if inset_focus {
                interaction::focus_ring_style(s, FocusRingTone::Accent)
                    .outline_offset(px(-interaction::FOCUS_RING_WIDTH))
            } else {
                interaction::focus_ring_style(s, FocusRingTone::Accent).outline_offset(move || {
                    px(if style.density.get() == TableDensity::Compact {
                        -interaction::FOCUS_RING_WIDTH
                    } else {
                        0.
                    })
                })
            }
        })
        .accessibility_state(move || AccessibilityState {
            expanded: Some(open()),
            ..Default::default()
        })
        .accessibility_controls(controls)
        .on_press(toggle)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn controls_only_known_direct_children_of_expanded_rows() {
        let branch = |level, expanded| TableTreeRowMeta {
            id: "row".into(),
            level,
            has_children: true,
            is_expanded: expanded,
            label: None,
        };
        let root = branch(0, true);
        let parent = branch(1, true);
        let child = branch(2, false);
        let leaf = branch(1, false);
        let metas = [
            Some(&root),
            Some(&parent),
            Some(&child),
            Some(&leaf),
            Some(&root),
            Some(&parent),
            None,
            Some(&child),
        ];
        assert_eq!(
            direct_children(&metas),
            vec![
                vec![1, 3],
                vec![2],
                vec![],
                vec![],
                vec![5],
                vec![],
                vec![],
                vec![],
            ]
        );
    }
}
