use super::{
    field::{
        FieldParts, body_input_font_size, effective_rtl, inline_row, local, status_icon_color, tip,
    },
    interaction::{self, InteractiveChromeOptions},
};
use crate::{
    FieldStatusPlacement, IconColor, IconSize, InputStatusType, SearchableItem, theme,
};
use nsh_core::{
    AccessibilityState, LineHeight, PointerEvents, SubmitBehavior, element::input, prelude::*,
};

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

/// Whether a selector-family trigger should show an inline status icon in place of its chevron.
pub(super) fn has_inline_status_icon(parts: FieldParts, in_group: bool) -> bool {
    !in_group
        && parts.status.get().is_some()
        && parts.placement.get() != FieldStatusPlacement::Detached
}

/// Compact 16px (`IconSize::Sm`) inline status icon (or tooltip trigger when `Tooltip` placement)
/// shared across `Selector`, `MultiSelector`, and `ComplexSelector`.
pub(super) fn inline_status_indicator(parts: FieldParts, in_group: bool) -> AnyElement {
    dynamic(move || {
        if !has_inline_status_icon(parts, in_group) {
            return None;
        }
        parts.status.get().map(|s| {
            let icon = match s.r#type {
                InputStatusType::Error => "error",
                InputStatusType::Success => "success",
                InputStatusType::Warning => "warning",
            };
            let color = status_icon_color(s.r#type);
            if parts.placement.get() == FieldStatusPlacement::Tooltip
                && !parts.message().is_empty()
            {
                let shown = signal(false);
                let tooltip = tip(move || parts.message())
                    .open(move || Some(shown.get()))
                    .on_open_change(move |event: &nsh_base::TooltipEvent| {
                        if let nsh_base::TooltipEvent::OpenChange(open, _) = event {
                            shown.set(*open);
                        }
                    });
                let status_type = s.r#type;
                interaction::interactive_chrome(
                    view()
                        .role(AccessibilityRole::Button)
                        .focusable(true)
                        .pointer_events(PointerEvents::Auto)
                        .flex_shrink_0()
                        .items_center()
                        .justify_center()
                        .rounded(theme::radius_full)
                        .label(move || {
                            match status_type {
                                InputStatusType::Error => local("Error details", "错误详情"),
                                InputStatusType::Warning => local("Warning details", "警告详情"),
                                InputStatusType::Success => local("Success details", "成功详情"),
                            }
                            .to_owned()
                        })
                        .accessibility_description(move || parts.message())
                        .on_press(move || shown.set(!shown.get_untracked()))
                        .tooltip(tooltip)
                        .child(crate::icon(icon).size(IconSize::Sm).color(color)),
                    || true,
                    interaction::transparent_fill,
                    InteractiveChromeOptions::default(),
                )
                .into_element()
            } else {
                view()
                    .flex_shrink_0()
                    .items_center()
                    .justify_center()
                    .child(crate::icon(icon).size(IconSize::Sm).color(color))
                    .into_element()
            }
        })
    })
}

/// Shared 16px secondary rotating dropdown chevron for selector-family triggers.
pub(super) fn trigger_chevron(open: impl Fn() -> bool + Copy + 'static) -> View {
    view()
        .flex_shrink_0()
        .items_center()
        .justify_center()
        .accessibility_elements_hidden(true)
        .style_with(move |s| theme::chevron_rotation(s, open()))
        .child(
            crate::icon("chevronDown")
                .size(IconSize::Sm)
                .color(IconColor::Secondary),
        )
}

/// Upstream `PanelSearchInput` parity: borderless transparent combobox row with leading 16px
/// `search` icon, clear button, and a 1px bottom hairline divider.
#[allow(clippy::too_many_arguments)]
pub(super) fn panel_search_input(
    search_ref: ElementRef,
    list_ref: ElementRef,
    active_ref: impl Fn() -> Option<ElementRef> + Copy + 'static,
    query: Signal<String>,
    placeholder: impl Fn() -> String + Copy + 'static,
    label: impl Fn() -> &'static str + Copy + 'static,
    auto_focus: bool,
    on_change: impl Fn(&str) + 'static,
    on_submit: Option<Box<dyn Fn(&str) + 'static>>,
    on_focus_change: impl Fn(bool) + Copy + 'static,
    on_composing: impl Fn(bool) + Copy + 'static,
    on_clear_focus: impl Fn(bool) + Copy + 'static,
) -> View {
    let mut field = input()
        .element_ref(&search_ref)
        .flex_1()
        .min_w(px(0.))
        .min_h(px(28.))
        .text_color(theme::portal_foreground)
        .style_with(|s| s.placeholder_color(theme::secondary_foreground))
        .text_size(body_input_font_size)
        .role(AccessibilityRole::Combobox)
        .label(label)
        .accessibility_state(AccessibilityState {
            expanded: Some(true),
            ..Default::default()
        })
        .accessibility_controls(Some(list_ref))
        .accessibility_active_descendant(active_ref)
        .placeholder(placeholder)
        .auto_focus(auto_focus)
        .on_composition_change(move |e: &nsh_core::element::Composition| {
            on_composing(e.composing);
        })
        .on_focus(move || on_focus_change(true))
        .on_blur(move || {
            on_focus_change(false);
            on_composing(false);
        })
        .value(move || query.get())
        .on_change(on_change);
    if let Some(submit) = on_submit {
        field = field
            .submit_behavior(SubmitBehavior::Submit)
            .on_submit(move |s: &str| submit(s));
    }
    view()
        .child(
            view()
                .style_with(move |s| inline_row(s, effective_rtl()))
                .items_center()
                .gap(px(6.))
                .px(px(8.))
                .py(px(4.))
                .min_h(px(32.))
                .child(
                    view()
                        .flex_shrink_0()
                        .items_center()
                        .justify_center()
                        .accessibility_elements_hidden(true)
                        .child(
                            crate::icon("search")
                                .size(IconSize::Sm)
                                .color(IconColor::Secondary),
                        ),
                )
                .child(field)
                .child(when(
                    move || !query.get().is_empty(),
                    move || {
                        interaction::interactive_chrome(
                            view()
                                .role(AccessibilityRole::Button)
                                .focusable(true)
                                .w(px(20.))
                                .h(px(20.))
                                .flex_shrink_0()
                                .items_center()
                                .justify_center()
                                .rounded(theme::radius_inner)
                                .label(local("Clear search", "清除搜索"))
                                .on_focus(move || on_clear_focus(true))
                                .on_blur(move || on_clear_focus(false))
                                .on_press(move || {
                                    query.set(String::new());
                                    search_ref.focus();
                                })
                                .child(
                                    crate::icon("close")
                                        .size(IconSize::Sm)
                                        .color(IconColor::Secondary),
                                ),
                            || true,
                            interaction::transparent_fill,
                            InteractiveChromeOptions::default(),
                        )
                    },
                )),
        )
        .child(view().h(px(1.)).bg(theme::border).mb(px(4.)))
}
