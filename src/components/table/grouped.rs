use super::{Appearance, columns::InlineViewport, local, tree};
use crate::{ContentRenderer, SyncCallbackProp, theme};
use nsh_core::{NodeId, element::View, prelude::*};

/// A full-width section header and the number of input rows in that group.
#[derive(Clone, Debug, PartialEq, JsObject)]
pub struct TableGroupHeader {
    pub group_key: SharedString,
    pub count: usize,
    pub collapsed: bool,
}

#[derive(Clone, Debug, PartialEq, JsObject)]
pub struct TableGroupedRowsPlugin {
    pub on_toggle_group: SyncCallbackProp<SharedString>,
    pub render_group_header: Option<ContentRenderer<TableGroupHeader>>,
}

impl TableGroupedRowsPlugin {
    pub(super) fn row(
        &self,
        header: &TableGroupHeader,
        id: &str,
        style: Appearance,
        viewport: InlineViewport,
        host: NodeId,
    ) -> View {
        let key = stored(header.group_key.clone());
        let handler = self.on_toggle_group.clone();
        let toggle = move || {
            let reply = handler.call(key.get());
            spawn(async move {
                if let Err(error) = reply.await {
                    eprintln!("Table group toggle: {error}");
                }
            });
        };
        let open = !header.collapsed;
        let chevron = tree::chevron_inset(
            style,
            crate::IconSize::Sm,
            move || open,
            move || {
                let command = if open {
                    local("Collapse group", "收起分组")
                } else {
                    local("Expand group", "展开分组")
                };
                format!("{command} {}", key.get()).into()
            },
            Vec::new(),
            toggle.clone(),
        )
        .size(px(16.));
        let inner = view().flex_row().items_center().gap(px(4.)).ps(px(4.));
        let contents = if let Some(renderer) = &self.render_group_header {
            inner
                .child(
                    view()
                        .z_index(1)
                        .translate_x(move || viewport.pinned_offset())
                        .child(chevron),
                )
                .child(
                    view()
                        .flex_1()
                        .min_w(px(0.))
                        .child(renderer.render_snapshot(
                            host,
                            format!("group:{id}"),
                            header.clone(),
                        )),
                )
        } else {
            inner
                .self_start()
                .translate_x(move || viewport.pinned_offset())
                .child(chevron)
                .child(
                    text(key.get())
                        .font_weight(FontWeight::SEMIBOLD)
                        .text_color(theme::foreground),
                )
                .child(text(format!("({})", header.count)).text_color(theme::secondary_foreground))
        };
        super::row(style)
            .key(id.to_owned())
            .focusable(false)
            .cursor_pointer()
            .bg(theme::background_muted())
            .border_b_1()
            .border_color(theme::border)
            .on_press(toggle)
            .child(
                view()
                    .role(AccessibilityRole::Cell)
                    .flex_1()
                    .min_w(px(0.))
                    .py(px(8.))
                    .pe(px(12.))
                    .justify_center()
                    .child(contents),
            )
    }
}
