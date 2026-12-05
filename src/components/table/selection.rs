use super::{TableColumn, TableColumnAlign, TableRecord, pixel};
use crate::{
    CheckboxChangeHandler, CheckboxInputSize, ContentRenderer, SyncCallbackProp, checkbox_input,
    components::callback::UiCommand,
};
use nsh_core::{element::Instance, prelude::*};

pub(super) const KEY: &str = "__xds_selection";
pub(super) fn column() -> TableColumn {
    TableColumn {
        key: KEY.into(),
        resizable: Some(false),
        width: Some(pixel(36.)),
        align: Some(TableColumnAlign::Center),
        ..Default::default()
    }
}

#[derive(Clone, Debug, Default, PartialEq, JsObject)]
pub struct TableRowSelection {
    pub selected: bool,
    pub selectable: bool,
    pub enabled: bool,
    pub highlight: bool,
    pub label: SharedString,
}

#[class(interface)]
pub struct TableRowSelectionBinding {
    item: TableRecord,
    update: UiCommand<TableRowSelection>,
}
#[class]
impl TableRowSelectionBinding {
    #[getter]
    pub fn item(&self) -> TableRecord {
        self.item.clone()
    }
    pub fn update(&self, state: TableRowSelection) {
        self.update.send(state);
    }
}

pub type TableSelectionBindingValue = super::binding::TableBinding<TableRowSelectionBinding>;

#[derive(Clone, Debug, PartialEq, JsObject)]
pub struct TableSelectItem {
    pub item: TableRecord,
    pub is_selected: bool,
}
#[derive(Clone, Debug, PartialEq, JsObject)]
pub struct TableSelectionPlugin {
    pub selection_header: ContentRenderer<SharedString>,
    pub bind_selection_row: ContentRenderer<TableSelectionBindingValue>,
    pub on_select_item: SyncCallbackProp<TableSelectItem>,
}

#[derive(Clone, Copy)]
pub(super) struct RowSelection {
    pub state: Signal<TableRowSelection>,
    pub highlighted: Memo<bool>,
}
impl RowSelection {
    pub fn bind(
        plugin: &TableSelectionPlugin,
        item: TableRecord,
        host: nsh_core::NodeId,
        key: &str,
    ) -> (Self, AnyElement) {
        let state = signal(TableRowSelection::default());
        let highlighted = computed(move || state.with(|s| s.selected && s.highlight));
        let binding = super::binding::TableBinding(Instance::new(TableRowSelectionBinding {
            item,
            update: UiCommand::new(move |next| state.set(next)),
        }));
        let observer = view()
            .absolute()
            .size(px(0.))
            .invisible()
            .accessibility_elements_hidden(true)
            .pointer_events(PointerEvents::None)
            .child(plugin.bind_selection_row.render_value(
                host,
                format!("selection:row:{key}"),
                binding,
            ));
        (Self { state, highlighted }, observer.into_element())
    }

    pub fn checkbox(
        self,
        handler: SyncCallbackProp<TableSelectItem>,
        item: TableRecord,
    ) -> AnyElement {
        let state = self.state;
        let selectable = computed(move || state.with(|s| s.selectable));
        when(
            move || selectable.get(),
            move || {
                let handler = handler.clone();
                let item = item.clone();
                checkbox_input(move || state.with(|s| s.label.clone()))
                    .is_label_hidden(true)
                    .size(CheckboxInputSize::Sm)
                    .is_disabled(move || state.with(|s| !s.enabled))
                    .value(move || state.with(|s| crate::CheckboxValue::from(s.selected)))
                    .on_change(Some(CheckboxChangeHandler::new(move |next, _| {
                        let pending = handler.call(TableSelectItem {
                            item: item.clone(),
                            is_selected: next,
                        });
                        spawn(async move {
                            if let Err(error) = pending.await {
                                eprintln!("Table onSelectItem: {error}");
                            }
                        });
                    })))
            },
        )
        .into_element()
    }
}
pub(super) fn highlight_color() -> AdaptiveColor {
    crate::theme::adaptive(
        "astryx-accent-muted",
        AdaptiveColor::rgb(0xd4d4d4, 0x474747),
    )
}
