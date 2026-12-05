use super::*;

#[derive(Clone, Copy, PartialEq)]
pub(super) enum Pane {
    Manage,
    Fields,
    Value,
}

#[derive(Clone)]
pub(super) enum Target {
    Trigger,
    Panel(Pane),
    Add,
    Clear,
    Row(usize),
    Remove(usize),
    Field(SharedString),
    FieldAt(usize),
    ManageAt(usize),
    Search,
    Cancel,
}

#[derive(Clone, Copy)]
pub(super) struct Focus {
    owner: Owner,
    mounted: Stored<[bool; 3]>,
    pending: Stored<Option<Target>>,
    focused: Signal<Option<ElementRef>>,
    panel_stop: Signal<Option<Pane>>,
    leave: Stored<Rc<dyn Fn()>>,
    panels: [ElementRef; 3],
    pub add: ElementRef,
    pub clear: ElementRef,
    pub fields_done: ElementRef,
    pub search: ElementRef,
    pub cancel: ElementRef,
    // A filter's index is its position in the open draft. Plain rows have no controls.
    pub rows: Stored<Vec<(usize, ElementRef, ElementRef)>>,
    pub fields: Stored<Vec<(SharedString, FocusableButton)>>,
}

impl Focus {
    pub fn new(leave: impl Fn() + 'static) -> Self {
        Self {
            owner: Owner::current(),
            mounted: stored([false; 3]),
            pending: stored(None),
            focused: signal(None),
            panel_stop: signal(None),
            leave: stored(Rc::new(leave)),
            panels: std::array::from_fn(|_| element_ref()),
            add: element_ref(),
            clear: element_ref(),
            fields_done: element_ref(),
            search: element_ref(),
            cancel: element_ref(),
            rows: stored(Vec::new()),
            fields: stored(Vec::new()),
        }
    }

    pub fn panel(self, pane: Pane) -> ElementRef {
        self.panels[pane as usize]
    }

    pub fn panel_content(self, pane: Pane) -> View {
        view()
            .element_ref(&self.panel(pane))
            .focusable(move || self.panel_stop.get() == Some(pane))
            .on_blur(move || {
                if self.panel_stop.get_untracked() == Some(pane) {
                    self.panel_stop.set(None);
                }
            })
    }

    fn resolve(self, target: Target, editable: bool) -> Option<ElementRef> {
        let connected = |r: &ElementRef| r.node().is_some();
        let panel = |pane| {
            self.panel_stop.set(Some(pane));
            self.panel(pane)
        };
        let manager_first = || {
            Some(self.add)
                .filter(connected)
                .unwrap_or_else(|| panel(Pane::Manage))
        };
        let fields_first = || {
            Some(self.search)
                .filter(|r| (editable || os() == nsh_core::platform::Os::Web) && connected(r))
                .or_else(|| {
                    self.fields.with(|rows| {
                        rows.iter()
                            .map(|(_, r)| r.target(!editable))
                            .find(connected)
                    })
                })
                .unwrap_or_else(|| panel(Pane::Fields))
        };
        match target {
            Target::Trigger => {
                self.leave.with(|leave| leave());
                None
            }
            Target::Panel(pane) => Some(panel(pane)),
            Target::Add => Some(manager_first()),
            Target::Clear => Some(self.clear).filter(connected).or(Some(self.add)),
            Target::Cancel => Some(self.cancel),
            Target::Search => Some(fields_first()),
            Target::FieldAt(index) => self
                .fields
                .with(|rows| {
                    rows.get(index)
                        .or_else(|| rows.last())
                        .map(|(_, r)| r.target(!editable))
                })
                .filter(connected)
                .or_else(|| Some(fields_first())),
            Target::ManageAt(index) => self
                .rows
                .with(|rows| rows.get(index).or_else(|| rows.last()).map(|(_, r, _)| *r))
                .filter(connected)
                .or_else(|| Some(manager_first())),
            Target::Field(key) => self
                .fields
                .with(|rows| {
                    rows.iter()
                        .find(|(k, _)| k == &key)
                        .map(|(_, r)| r.target(!editable))
                })
                .filter(connected)
                .or_else(|| Some(fields_first())),
            Target::Row(index) | Target::Remove(index) => self
                .rows
                .with(|rows| {
                    rows.iter()
                        .filter(|(_, r, _)| connected(r))
                        .min_by_key(|(i, _, _)| (index.abs_diff(*i), *i < index))
                        .map(|(_, row, remove)| {
                            if matches!(target, Target::Remove(_)) {
                                *remove
                            } else {
                                *row
                            }
                        })
                })
                .or_else(|| Some(manager_first())),
        }
    }
}

impl Flow {
    pub(super) fn bind_content_navigation(self, enabled: impl Fn() -> bool + 'static) {
        effect(move || {
            if !enabled() || self.active_pane() != Some(Pane::Fields) {
                return;
            }
            let Some(current) = self.focus.focused.get() else {
                return;
            };
            let search = self.focus.search;
            let position = if current == search {
                Some(0)
            } else {
                self.focus.fields.with(|rows| {
                    rows.iter()
                        .position(|(_, r)| r.button == current || r.disabled_stop == current)
                        .map(|index| index + 1)
                })
            };
            let Some(position) = position else {
                return;
            };
            for (key, next) in [
                ("up", position.checked_sub(1)),
                ("down", Some(position + 1)),
            ] {
                on_key_with(
                    key,
                    KeyOptions {
                        when: nsh_core::keymap::When::Always,
                        for_focus: true,
                        ..Default::default()
                    },
                    move |_| {
                        if next == Some(0) {
                            search.focus();
                        } else if let Some(index) = next.and_then(|n| n.checked_sub(1))
                            && let Some(row) = self
                                .focus
                                .fields
                                .with(|rows| rows.get(index).map(|(_, r)| *r))
                        {
                            row.target(!self.editable()).focus();
                        }
                    },
                );
            }
        });
    }

    pub(super) fn wrap_panel(self, pane: Pane, body: View) -> View {
        if pane != Pane::Fields || os() != nsh_core::platform::Os::Web {
            return body;
        }
        use crate::components::dialog::focus_guard;
        let focus = self.focus;
        let last = move || {
            if focus.fields_done.node().is_some() {
                focus.fields_done.focus();
            } else if let Some(row) = focus
                .fields
                .with(|rows| rows.last().map(|(_, r)| r.target(!self.editable())))
            {
                row.focus();
            } else {
                self.focus_on(Target::Search);
            }
        };
        view()
            .flex_1()
            .min_h(px(0.))
            .child(focus_guard(last))
            .child(body)
            .child(focus_guard(move || self.focus_on(Target::Search)))
    }

    pub(super) fn shown(self, pane: Pane) -> bool {
        match pane {
            Pane::Manage => matches!(self.step.get(), Step::Manage | Step::FieldsFromManage),
            Pane::Fields => matches!(
                self.step.get(),
                Step::FieldsFromManage | Step::FieldsFromTrigger
            ),
            Pane::Value => self.editor.with(Option::is_some),
        }
    }

    // A config update can replace a focused row without any user navigation.
    // Remember its position among interactive rows for the same sheet's next render.
    pub(super) fn recover_on_unmount(self, node: ElementRef, pane: Pane, fallback: Target) {
        let focused = self.focus.focused;
        node.on_focus_in(move || {
            focused.set(Some(node));
        });
        node.on_focus_out(move || {
            if focused.get_untracked() == Some(node) && node.node().is_some() {
                focused.set(None);
            }
        });
        cleanup(move || {
            if focused.try_get() != Some(Some(node)) {
                return;
            }
            focused.set(None);
            if self.editor.with_untracked(Option::is_none)
                && self.shown(pane)
                && !(pane == Pane::Manage && self.shown(Pane::Fields))
                && self.focus.pending.with(|pending| pending.is_none())
            {
                self.focus_on(fallback);
            }
        });
    }

    pub(super) fn focus_on(self, target: Target) {
        if let Target::Panel(pane) = target {
            self.focus.panel_stop.set(Some(pane));
        }
        self.focus.pending.replace(Some(target));
        self.place_focus();
    }

    // A covered sheet still owns the platform focus trap during its exit.
    // Resolve refs after mounting the destination and retiring every departing modal.
    fn place_focus(self) {
        let focus = self.focus;
        focus.owner.run(|| {
            after_answer(move || {
                let mounted = focus.mounted.get();
                if [Pane::Manage, Pane::Fields, Pane::Value].map(|p| self.shown(p)) == mounted
                    && let Some(target) = focus.pending.replace(None)
                    && let Some(node) = focus.resolve(target, self.editable())
                {
                    node.focus();
                }
            })
        });
    }

    pub(super) fn pane_mounted(self, pane: Pane) {
        self.focus.mounted.with(|panes| panes[pane as usize] = true);
        self.place_focus();
        cleanup(move || {
            if self
                .focus
                .mounted
                .try_with(|panes| panes[pane as usize] = false)
                .is_some()
            {
                self.place_focus();
            }
        });
    }

    pub(super) fn cancel_value(self) {
        let Some(ed) = self.editor.get_untracked() else {
            return;
        };
        self.editor.set(None);
        self.focus_on(if let Some((i, _)) = ed.original {
            Target::Row(i)
        } else if self.from_search.get() {
            Target::Search
        } else {
            Target::Field(ed.field.key)
        });
    }
}
