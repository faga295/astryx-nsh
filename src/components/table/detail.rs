use super::{
    Appearance, TableColumn, TableColumnAlign, TableRecord, binding::TableBinding, local, pixel,
    tree,
};
use crate::{ContentRenderer, SyncCallbackProp, components::callback::UiCommand, theme};
use nsh_core::{
    NodeId,
    element::{Instance, View},
    prelude::*,
};

pub(super) const KEY: &str = "__expansion";
const WIDTH: f32 = 40.;

pub(super) fn column() -> TableColumn {
    TableColumn {
        key: KEY.into(),
        resizable: Some(false),
        width: Some(pixel(WIDTH)),
        align: Some(TableColumnAlign::Center),
        ..Default::default()
    }
}

#[derive(Clone, Debug, Default, PartialEq, JsObject)]
pub struct TableDetailState {
    pub expandable: bool,
    pub open: bool,
    pub click_row: bool,
    pub muted: bool,
    pub label: SharedString,
}

#[class(interface)]
pub struct TableDetailBinding {
    item: TableRecord,
    update: UiCommand<TableDetailState>,
}

#[class]
impl TableDetailBinding {
    #[getter]
    pub fn item(&self) -> TableRecord {
        self.item.clone()
    }
    pub fn update(&self, next: TableDetailState) {
        self.update.send(next);
    }
}

#[derive(Clone, Debug, PartialEq, JsObject)]
pub struct TableRowExpansionPlugin {
    pub bind_detail_row: ContentRenderer<TableBinding<TableDetailBinding>>,
    pub render_expanded: ContentRenderer<TableRecord>,
    pub on_toggle_detail: SyncCallbackProp<TableRecord>,
}

#[derive(Clone, Copy)]
pub(super) struct DetailRow {
    state: Signal<TableDetailState>,
    selected_text: Signal<bool>,
    item: Stored<TableRecord>,
    handler: Stored<SyncCallbackProp<TableRecord>>,
}

impl DetailRow {
    pub fn bind(
        plugin: &TableRowExpansionPlugin,
        item: &TableRecord,
        host: NodeId,
        id: &str,
    ) -> (Self, AnyElement) {
        let state = signal(TableDetailState::default());
        let binding = TableBinding(Instance::new(TableDetailBinding {
            item: item.clone(),
            update: UiCommand::new(move |next| state.set(next)),
        }));
        let observer = view()
            .absolute()
            .size(px(0.))
            .invisible()
            .accessibility_elements_hidden(true)
            .pointer_events(PointerEvents::None)
            .child(
                plugin
                    .bind_detail_row
                    .render_value(host, format!("detail:bind:{id}"), binding),
            );
        (
            Self {
                state,
                item: stored(item.clone()),
                handler: stored(plugin.on_toggle_detail.clone()),
                selected_text: signal(false),
            },
            observer.into_element(),
        )
    }

    fn toggle(self) {
        if self.state.with_untracked(|s| s.expandable) {
            let reply = self.handler.get().call(self.item.get());
            spawn(async move {
                if let Err(error) = reply.await {
                    eprintln!("Table detail toggle: {error}");
                }
            });
        }
    }

    fn action(self) -> &'static str {
        if self.state.with(|s| s.open) {
            local("Collapse row", "折叠行")
        } else {
            local("Expand row", "展开行")
        }
    }

    pub fn control(self, style: Appearance, host: NodeId, id: &str) -> AnyElement {
        let key = format!("detail:glyph:{host}:{id}");
        let theme = use_context::<crate::components::icon::RowExpandRenderer>();
        when(
            move || self.state.with(|s| s.expandable),
            move || {
                let open = move || self.state.with(|s| s.open);
                let key = key.clone();
                let glyph = view()
                    .size(crate::IconSize::Xsm.points())
                    .flex_shrink_0()
                    .items_center()
                    .justify_center()
                    .accessibility_elements_hidden(true)
                    .style_with(move |s| {
                        let rtl = nsh_core::element::layout_rtl();
                        let glyph = if rtl { s.scale_x(-1.) } else { s };
                        if open() {
                            // NSH composes rotation before scale. Reverse the turn of a mirrored glyph.
                            glyph.rotate(deg(if rtl { -90. } else { 90. }))
                        } else {
                            glyph
                        }
                    })
                    .style_when(
                        || !nsh_core::element::reduce_motion(),
                        |s| {
                            s.transition_transform()
                                .duration(125.)
                                .ease_bezier(0.24, 1., 0.4, 1.)
                        },
                    )
                    .child(dynamic(move || {
                        if let Some((provider_host, render)) =
                            theme.and_then(|p| p.render.get().map(|r| (p.host.get(), r)))
                        {
                            render.render_snapshot(provider_host, key.clone(), open())
                        } else {
                            crate::icon("chevronRight")
                                .size(crate::IconSize::Xsm)
                                .color(crate::IconColor::Inherit)
                                .into_element()
                        }
                    }));
                tree::toggle_button(
                    style,
                    open,
                    move || {
                        self.state.with(|s| {
                            if s.label.is_empty() {
                                self.action().into()
                            } else {
                                format!(
                                    "{} {}",
                                    if s.open {
                                        local("Collapse", "折叠")
                                    } else {
                                        local("Expand", "展开")
                                    },
                                    s.label
                                )
                                .into()
                            }
                        })
                    },
                    Vec::new(),
                    move || self.toggle(),
                )
                .text_color(|| crate::IconColor::Secondary.resolve().unwrap())
                .hover(|s| s.text_color(|| crate::IconColor::Primary.resolve().unwrap()))
                .child(glyph)
            },
        )
        .into_element()
    }

    pub fn attach(self, body: View) -> View {
        body.focusable(false)
            .style_when(move || self.state.with(|s| s.open), |s| s.border_b(px(0.)))
            .style_when(
                move || self.state.with(|s| s.click_row),
                |s| s.cursor_pointer(),
            )
            .on_press(move |e: &PressEvent| {
                if e.clicks > 0
                    && self.state.with_untracked(|s| s.click_row)
                    && !self.selected_text.get_untracked()
                {
                    self.toggle();
                }
            })
    }

    pub fn selectable(self, value: AnyElement) -> AnyElement {
        view()
            .min_w(px(0.))
            .selectable(move || self.state.with(|s| s.click_row))
            .on_text_selection_change(move |e: &nsh_core::element::TextSelectionEvent| {
                self.selected_text.set(!e.text.is_empty())
            })
            .child(value)
            .into_element()
    }

    pub fn menu(self, body: View) -> AnyElement {
        nsh_base::context_menu()
            .disabled(move || !self.state.with(|s| s.expandable))
            .trigger(body)
            .popup_style(|s| {
                s.min_w(px(144.))
                    .p(px(4.))
                    .bg(theme::surface)
                    .border_1()
                    .border_color(theme::border)
                    .rounded(px(6.))
            })
            .child(
                nsh_base::menu_item()
                    .px(px(8.))
                    .min_h(px(32.))
                    .justify_center()
                    .accessibility_label(move || Some(self.action().into()))
                    .on_select(move || self.toggle())
                    .child(text(move || self.action())),
            )
            .into_element()
    }

    pub fn panel(
        self,
        plugin: &TableRowExpansionPlugin,
        style: Appearance,
        host: NodeId,
        id: &str,
        last: bool,
    ) -> AnyElement {
        let renderer = plugin.render_expanded.clone();
        let key = format!("detail:panel:{id}");
        when(
            move || self.state.with(|s| s.open),
            move || {
                view().role(AccessibilityRole::Row).flex_row().child(
                    view()
                        .role(AccessibilityRole::Cell)
                        .flex_1()
                        .min_w(px(0.))
                        .ps(move || px(WIDTH + style.cell_inset()))
                        .pe(px(20.))
                        .py(px(16.))
                        .style_when(
                            move || self.state.with(|s| s.muted),
                            |s| s.bg(theme::background_muted()),
                        )
                        .style_when(
                            move || {
                                !last
                                    && matches!(
                                        style.dividers.get(),
                                        super::TableDividers::Rows | super::TableDividers::Grid
                                    )
                            },
                            |s| s.border_b_1().border_color(theme::border),
                        )
                        .child(renderer.render_value(host, key.clone(), self.item.get())),
                )
            },
        )
        .into_element()
    }
}
