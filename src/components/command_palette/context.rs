use super::{Palette, SearchableItem};
use crate::components::{callback::UiCommand, navigation_context::ContextSnapshot};
use nsh_core::prelude::*;

#[derive(Clone, Debug, PartialEq, JsObject)]
pub struct CommandPaletteOption {
    pub value: SharedString,
    pub label: SharedString,
}

/// State of one mounted palette. Results follow source order and options follow display order.
#[derive(Clone, Debug, PartialEq, JsObject)]
pub struct CommandPaletteSnapshot {
    pub search: SharedString,
    pub value: SharedString,
    pub highlighted_index: i32,
    pub selectable_items: Vec<CommandPaletteOption>,
    pub search_results: Vec<SearchableItem>,
    pub is_open: bool,
    pub is_busy: bool,
}

#[derive(Clone)]
enum Command {
    Search(SharedString),
    Select(SharedString),
    Highlight(i32),
    Key(SharedString),
    Close,
}

/// Dispatch commands to the mounted palette that produced the snapshot.
#[class(interface)]
#[derive(Clone, Debug, PartialEq)]
pub struct CommandPaletteActions(UiCommand<Command>);
#[class]
impl CommandPaletteActions {
    pub fn set_search(&self, value: SharedString) {
        self.0.send(Command::Search(value));
    }
    pub fn set_value(&self, value: SharedString) {
        self.0.send(Command::Select(value));
    }
    pub fn set_highlighted_index(&self, index: i32) {
        self.0.send(Command::Highlight(index));
    }
    pub fn key_down(&self, key: SharedString) {
        self.0.send(Command::Key(key));
    }
    pub fn close(&self) {
        self.0.send(Command::Close);
    }
}

pub type PaletteObserver = crate::CallbackProp<(
    CommandPaletteSnapshot,
    ContextSnapshot<CommandPaletteActions>,
)>;

pub(super) fn publish(
    observer: Prop<Option<PaletteObserver>>,
    palette: Palette,
    results: Memo<Vec<SearchableItem>>,
) {
    effect(move || {
        let Some(notify) = observer.get() else { return };
        let actions =
            ContextSnapshot(CommandPaletteActions(UiCommand::new(
                move |operation| match operation {
                    Command::Search(term) => palette.query.set(term),
                    Command::Select(id) => palette.set_value(id),
                    Command::Highlight(index) => palette.highlight(usize::try_from(index).ok()),
                    Command::Key(key) => {
                        if key != "Escape" || palette.inline.get_untracked() {
                            palette.input_key(&key);
                        }
                    }
                    Command::Close => palette.close(),
                },
            )));
        effect(move || {
            let state = CommandPaletteSnapshot {
                search: palette.query.get(),
                value: palette.selected(),
                highlighted_index: palette.active.get().map_or(-1, |i| i as i32),
                selectable_items: palette.rows.with(|items| {
                    items
                        .iter()
                        .map(|item| CommandPaletteOption {
                            value: item.id.clone(),
                            label: item.label.clone(),
                        })
                        .collect()
                }),
                search_results: results.get(),
                is_open: palette.open.get(),
                is_busy: palette.search.loading(),
            };
            drop(notify.call((state, actions.clone())));
        });
    });
}
