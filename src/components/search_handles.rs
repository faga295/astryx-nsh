use super::callback::UiCommand;
use nsh_core::prelude::*;
use std::{
    cell::{Cell, RefCell},
    rc::Rc,
};

thread_local! {
    static FOCUSED_OPENER: RefCell<Option<ElementRef>> = const { RefCell::new(None) };
}

pub(crate) fn note_focused_opener(el: ElementRef) {
    FOCUSED_OPENER.with(|slot| *slot.borrow_mut() = Some(el));
}

pub(crate) fn clear_focused_opener(el: ElementRef) {
    FOCUSED_OPENER.with(|slot| {
        let mut slot = slot.borrow_mut();
        if slot.is_some_and(|current| current.node() == el.node()) {
            *slot = None;
        }
    });
}

pub(crate) fn focused_opener() -> Option<ElementRef> {
    FOCUSED_OPENER.with(|slot| slot.borrow().filter(|el| el.node().is_some()))
}

#[derive(Clone, Copy)]
pub(super) enum SearchCommand {
    Focus,
    Blur,
    Open,
    Close,
}

pub(super) struct MenuCommands {
    pub sender: UiCommand<SearchCommand>,
    pub opens: Rc<Cell<u64>>,
}
impl MenuCommands {
    fn open(&self) {
        self.opens.set(self.opens.get().wrapping_add(1));
        self.sender.send(SearchCommand::Open);
    }
}

#[class(interface)]
pub struct BaseTypeaheadHandle(pub(super) MenuCommands);
#[class]
impl BaseTypeaheadHandle {
    pub fn open(&self) {
        self.0.open();
    }
    pub fn close(&self) {
        self.0.sender.send(SearchCommand::Close);
    }
}

#[class(interface)]
pub struct TokenizerHandle(pub(super) MenuCommands);
#[class]
impl TokenizerHandle {
    pub fn focus(&self) {
        self.0.sender.send(SearchCommand::Focus);
    }
    pub fn blur(&self) {
        self.0.sender.send(SearchCommand::Blur);
    }
    pub fn open(&self) {
        self.0.open();
    }
    pub fn close(&self) {
        self.0.sender.send(SearchCommand::Close);
    }
}

#[class(interface)]
pub struct PowerSearchHandle(pub(super) UiCommand<SearchCommand>);
#[class]
impl PowerSearchHandle {
    pub fn focus_typeahead(&self) {
        self.0.send(SearchCommand::Focus);
    }
    pub fn blur_typeahead(&self) {
        self.0.send(SearchCommand::Blur);
    }
}
