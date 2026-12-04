use super::callback::UiCommand;
use nsh_core::prelude::*;
use std::{cell::Cell, rc::Rc};

#[derive(Clone, Copy)]
pub(super) enum SearchCommand {
    Focus,
    Blur,
    Open,
    Close,
}

/// Record an open request at the call site, before its queued UI command runs.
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
