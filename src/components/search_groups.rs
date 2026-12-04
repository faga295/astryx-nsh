use crate::{SearchableItem, theme};
use nsh_core::{LineHeight, prelude::*};

#[derive(Clone, Copy)]
pub(super) enum GroupOrder {
    Source,
    UngroupedFirst,
    UngroupedLast,
}

impl GroupOrder {
    pub fn arrange(self, rows: &mut [SearchableItem]) {
        if matches!(self, Self::Source) {
            return;
        }
        let mut ranks = std::collections::HashMap::new();
        for group in rows.iter().filter_map(|item| item.group.as_ref()) {
            let next = ranks.len() + 1;
            ranks.entry(group.clone()).or_insert(next);
        }
        if !ranks.is_empty() {
            let ungrouped = if matches!(self, Self::UngroupedFirst) {
                0
            } else {
                ranks.len() + 1
            };
            rows.sort_by_key(|item| item.group.as_ref().map_or(ungrouped, |g| ranks[g]));
        }
    }
}

fn heading(name: Prop<SharedString>) -> Text {
    text(name)
        .text_size(px(12.))
        .line_height(LineHeight::Multiple(20. / 12.))
        .text_color(theme::secondary_foreground)
        .accessibility_elements_hidden(true)
}

pub(super) fn suggestion_group(name: Prop<SharedString>) -> View {
    view()
        .role(AccessibilityRole::Group)
        .label(name)
        .child(heading(name).px(px(8.)).pt(px(8.)).pb(px(4.)))
}

pub(super) fn command_group(name: Prop<SharedString>) -> View {
    view()
        .role(AccessibilityRole::Group)
        .label(name)
        .gap(px(2.))
        .py(px(4.))
        .child(heading(name).px(px(12.)).py(px(4.)))
}

// Keyboard navigation and active descendants use the same flat indices as these options.
pub(super) fn grouped_options(
    rows: &[SearchableItem],
    trailing: usize,
    group: impl Fn(Prop<SharedString>) -> View,
    option: impl Fn(usize, &SearchableItem) -> View,
) -> View {
    let mut children = Vec::new();
    let mut offset = 0;
    let (source, entries) = rows.split_at(rows.len().saturating_sub(trailing));
    for items in source.chunk_by(|a, b| a.group == b.group) {
        let options = items
            .iter()
            .enumerate()
            .map(|(i, item)| option(offset + i, item));
        if let Some(name) = &items[0].group {
            children.push(
                group(Prop::new(name.clone()))
                    .children(options)
                    .into_element(),
            );
        } else {
            children.extend(options.map(IntoElement::into_element));
        }
        offset += items.len();
    }
    children.extend(
        entries
            .iter()
            .enumerate()
            .map(|(i, item)| option(offset + i, item).into_element()),
    );
    view().children(children)
}
