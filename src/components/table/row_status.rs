use super::{TableColumn, TableColumnAlign, TableRecord, pixel};
use crate::components::field::tip;
use crate::{ContentRenderer, IconColor, IconSize};
use nsh_core::prelude::*;

pub(super) const KEY: &str = "__rowStatus";

#[derive(Clone, Debug, PartialEq, JsObject)]
pub struct TableRowStatusPlugin {
    pub row_status: ContentRenderer<TableRecord>,
}
impl TableRowStatusPlugin {
    pub(super) fn column(&self) -> TableColumn {
        TableColumn {
            key: KEY.into(),
            resizable: Some(false),
            width: Some(pixel(28.)),
            align: Some(TableColumnAlign::Center),
            render_cell: Some(self.row_status.clone()),
            ..Default::default()
        }
    }
}

#[derive(Clone, Debug, PartialEq, JsObject)]
pub struct TableRowStatusValue {
    pub status: Option<SharedString>,
    pub color: Option<SharedString>,
    pub icon: Option<SharedString>,
    pub label: SharedString,
}
#[derive(Clone, Debug, PartialEq, Props)]
pub struct TableRowStatusMarkerProps {
    pub value: Prop<Option<TableRowStatusValue>>,
}

fn named_color(color: &str, icon: bool) -> Option<IconColor> {
    use IconColor::*;
    Some(match color {
        "accent" => Accent,
        "success" if icon => Success,
        "error" if icon => Error,
        "warning" | "orange" | "yellow" if icon => Warning,
        "red" | "error" => Red,
        "green" | "success" => Green,
        "orange" | "warning" => Orange,
        "yellow" => Yellow,
        "blue" => Blue,
        "gray" => Gray,
        _ => return None,
    })
}

/// A compact status marker for the row-status column, named for assistive technologies.
#[component]
pub fn TableRowStatusMarker(props: TableRowStatusMarkerProps) -> impl IntoElement {
    dynamic(move || {
        let value = props.value.get()?;
        let semantic = value
            .status
            .as_deref()
            .filter(|s| matches!(*s, "success" | "warning" | "error"));
        let icon = semantic.or(value.icon.as_deref());
        let color = semantic.or(value.color.as_deref())?;
        let named = named_color(color, icon.is_some());
        let shade = move || named.and_then(IconColor::resolve);
        let raw = color
            .parse::<nsh_core::color::Rgba>()
            .ok()
            .map(|c| AdaptiveColor::new(c, c));
        let fill = move || shade().or(raw).unwrap_or(AdaptiveColor::TRANSPARENT);
        let mark = match icon {
            Some(name) => view()
                .text_color(fill)
                .child(
                    crate::icon(name.to_owned())
                        .size(IconSize::Xsm)
                        .color(IconColor::Inherit),
                ),
            None => view().size(px(8.)).rounded_full().bg(fill),
        };
        let label = stored(value.label);
        Some(
            view()
                .role(AccessibilityRole::Image)
                .label(label.get())
                .tooltip(tip(move || label.get()))
                .items_center()
                .justify_center()
                .child(mark.accessibility_elements_hidden(true)),
        )
    })
}
