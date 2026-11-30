use super::node_content::NodeContent;
use crate::theme;
use nsh_core::{
    element::{JsHost, JsIn, JsOwned, JsValue, PropError, TsTypes},
    prelude::*,
};

/// A semantic heading level from one through six.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct EmptyStateHeadingLevel(u32);

impl Default for EmptyStateHeadingLevel {
    fn default() -> Self {
        Self(3)
    }
}

impl From<u32> for EmptyStateHeadingLevel {
    fn from(level: u32) -> Self {
        Self(if (1..=6).contains(&level) { level } else { 3 })
    }
}

impl JsValue for EmptyStateHeadingLevel {
    fn ts_type(_: &mut TsTypes) -> String {
        "1 | 2 | 3 | 4 | 5 | 6".into()
    }

    fn from_js(value: JsIn<'_>) -> Result<Self, PropError> {
        let level = u32::from_js(value)?;
        if (1..=6).contains(&level) {
            Ok(Self(level))
        } else {
            Err(value.expected("a heading level from 1 through 6"))
        }
    }

    fn to_js<'a>(&self, host: &'a dyn JsHost) -> Result<JsOwned<'a>, PropError> {
        self.0.to_js(host)
    }
}

/// The content and layout of an [`EmptyState`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct EmptyStateProps {
    /// What is empty, rendered as a heading.
    pub title: Prop<SharedString>,
    /// Optional context or guidance below the title.
    pub description: Prop<Option<SharedString>>,
    /// A decorative, non-interactive icon or illustration above the title.
    pub icon: Prop<Option<NodeContent>>,
    /// Actions in reading and tab order below the message.
    pub actions: Prop<Option<NodeContent>>,
    /// Accessible heading level (1 through 6). Defaults to 3.
    #[prop(default)]
    pub heading_level: Prop<EmptyStateHeadingLevel>,
    /// Reduce spacing and stack the actions vertically.
    #[prop(default)]
    pub is_compact: Prop<bool>,
    /// Announce the message on mount when it appears after initial load.
    #[prop(default)]
    pub announce_on_mount: Prop<bool>,
}

/// A centered placeholder for an empty content area, with optional next steps.
#[component]
pub fn EmptyState(props: EmptyStateProps, cx: Scope<NoEvent>) -> impl IntoElement {
    let compact = props.is_compact;
    let description = computed(move || {
        props
            .description
            .get()
            .filter(|text| !text.trim().is_empty())
    });
    let previous_message = stored(None);
    let announce_on_mount = props.announce_on_mount.get_untracked();
    effect(move || {
        let title = props.title.get();
        let description = description.get();
        let message = [
            title.trim(),
            description.as_deref().unwrap_or_default().trim(),
        ]
        .into_iter()
        .filter(|part| !part.is_empty())
        .collect::<Vec<_>>()
        .join(" ");
        let previous = previous_message.replace(Some(message.clone()));
        let should_announce = previous.map_or(announce_on_mount, |previous| previous != message);
        if should_announce && !message.is_empty() {
            announce_for_accessibility(message);
        }
    });

    view()
        .flex_col()
        .items_center()
        .justify_center()
        .gap(move || px(if compact.get() { 8. } else { 16. }))
        .px(move || px(if compact.get() { 16. } else { 24. }))
        .py(move || px(if compact.get() { 16. } else { 32. }))
        .child(NodeContent::place(
            props.icon,
            cx.__host(),
            "icon",
            |icon| icon.accessibility_elements_hidden(true),
        ))
        .child(
            view()
                .w(relative(1.0))
                .max_w(px(360.))
                .child(
                    text(props.title)
                        .role(AccessibilityRole::Header)
                        .accessibility_level(move || props.heading_level.get().0)
                        .text_center()
                        .whitespace_normal()
                        .text_size(move || px(if compact.get() { 14. } else { 17. }))
                        .line_height(move || px(if compact.get() { 20. } else { 24. }))
                        .font_weight(FontWeight::SEMIBOLD)
                        .text_color(theme::foreground),
                )
                .child(dynamic(move || {
                    description.get().map(|description| {
                        text(description)
                            .text_center()
                            .whitespace_normal()
                            .text_size(move || px(if compact.get() { 12. } else { 14. }))
                            .line_height(px(20.))
                            .text_color(theme::secondary_foreground)
                    })
                })),
        )
        .child(NodeContent::place(
            props.actions,
            cx.__host(),
            "actions",
            move |actions| {
                actions
                    .max_w(relative(1.0))
                    .items_center()
                    .justify_center()
                    .gap(px(8.))
                    .mt(px(4.))
                    .style_with(move |style| {
                        if compact.get() {
                            style.flex_col()
                        } else {
                            style.flex_row().flex_wrap()
                        }
                    })
            },
        ))
}
