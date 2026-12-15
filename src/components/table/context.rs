use super::{
    Appearance, HostTableProps, TableDensity, TableDividers, TableTextOverflow, TableVerticalAlign,
};
use nsh_core::prelude::*;

/// Appearance of the nearest Table in the current layer.
#[derive(Clone, Copy, Debug, Default, PartialEq, JsObject)]
pub struct TableContextValue {
    pub density: TableDensity,
    pub dividers: TableDividers,
    pub is_striped: bool,
    pub has_hover: bool,
    pub vertical_align: TableVerticalAlign,
    pub text_overflow: TableTextOverflow,
}

/// Read the nearest Table or explicit provider. Outside a table the value is absent.
pub fn use_table_context() -> Prop<Option<TableContextValue>> {
    use_context().unwrap_or_default()
}

pub(super) fn install(props: &HostTableProps, row_windowed: Signal<bool>) {
    let HostTableProps {
        density,
        dividers,
        is_striped,
        has_hover,
        vertical_align,
        text_overflow,
        virtualization,
        ..
    } = *props;
    provide_context(Prop::bind(move || {
        Some(TableContextValue {
            density: density.get(),
            dividers: dividers.get(),
            is_striped: is_striped.get(),
            has_hover: has_hover.get(),
            vertical_align: vertical_align.get(),
            text_overflow: text_overflow.get().unwrap_or(
                if row_windowed.get() || virtualization.get().is_some_and(|v| v.columns.is_some()) {
                    TableTextOverflow::Truncate
                } else {
                    TableTextOverflow::Wrap
                },
            ),
        })
    }));
}

pub(crate) fn reset_table_context() {
    provide_context(Prop::<Option<TableContextValue>>::default());
    crate::theme::reset_foreground_override();
    crate::theme::restore_icon_foreground_inheritance(None);
    crate::components::media_theme::reset_media_theme_scope();
    crate::components::selectable_card::reset_selectable_card_group();
}

#[derive(Clone, Debug, PartialEq, Props)]
struct LayerScopeProps {
    #[prop(default)]
    reset_table: Prop<bool>,
    #[prop(default)]
    reset_foreground: Prop<bool>,
    #[prop(default)]
    reset_media: Prop<bool>,
    #[prop(default)]
    reset_top_nav_slot: Prop<bool>,
    #[prop(default)]
    reset_selectable_group: Prop<bool>,
    content: Prop<Option<crate::NodeContent>>,
}

#[component]
fn LayerScope(props: LayerScopeProps) -> impl IntoElement {
    if props.reset_table.get_untracked() {
        provide_context(Prop::<Option<TableContextValue>>::default());
    }
    if props.reset_foreground.get_untracked() {
        crate::theme::reset_foreground_override();
        crate::theme::restore_icon_foreground_inheritance(None);
    }
    if props.reset_media.get_untracked() {
        crate::components::media_theme::reset_media_theme_scope();
    }
    if props.reset_top_nav_slot.get_untracked() {
        crate::components::app_shell::reset_app_shell_top_nav_slot();
    }
    if props.reset_selectable_group.get_untracked() {
        crate::components::selectable_card::reset_selectable_card_group();
    }
    match props.content.get_untracked() {
        Some(crate::NodeContent::Native(render)) => render(),
        _ => view().into_element(),
    }
}

// Evaluate floating layer content inside a dedicated component host so both
// Rust-built subtrees and JS-projected children inherit the reset context
// while the trigger stays in its outer table/surface.
pub(crate) fn layer_content<E: IntoElement>(render: impl Fn() -> E + 'static) -> AnyElement {
    let has_table = use_context::<Prop<Option<TableContextValue>>>().is_some();
    let has_fg = use_context::<crate::theme::ForegroundOverride>().is_some_and(|ov| ov.0.is_some())
        || crate::theme::icon_foreground_inheritance().is_some();
    let has_media = crate::components::media_theme::has_media_theme_scope();
    let has_top_nav = crate::components::app_shell::has_app_shell_top_nav_slot();
    let has_selectable_group = crate::components::selectable_card::use_selectable_card_group().is_some();
    if has_table || has_fg || has_media || has_top_nav || has_selectable_group {
        layer_scope()
            .reset_table(has_table)
            .reset_foreground(has_fg)
            .reset_media(has_media)
            .reset_top_nav_slot(has_top_nav)
            .reset_selectable_group(has_selectable_group)
            .content(Some(crate::NodeContent::new(render)))
            .into_element()
    } else {
        render().into_element()
    }
}

pub(super) fn appearance() -> Appearance {
    let source = use_table_context();
    let value = move || source.get().unwrap_or_default();
    Appearance {
        density: Prop::bind(move || value().density),
        dividers: Prop::bind(move || value().dividers),
        vertical: Prop::bind(move || value().vertical_align),
        hover: Prop::bind(move || value().has_hover),
        overflow: Prop::bind(move || source.get().map(|s| s.text_overflow)),
    }
}

#[derive(Clone, Debug, PartialEq, Props)]
pub struct TableContextProps {
    /// Render with the owning table's appearance, or null outside a provider.
    pub children: Prop<Option<Renderer<Option<TableContextValue>>>>,
}

/// Render a consumer of the live table appearance.
#[component]
pub fn TableContext(props: TableContextProps) -> impl IntoElement {
    let source = use_table_context();
    dynamic(move || {
        props
            .children
            .get()
            .map(|render| render.render("appearance", source.get()))
    })
}

// Keep the Rust renderer builder public while TSX function children observe live props.
pub(crate) mod host {
    use super::{TableContextValue, use_table_context};
    use crate::components::content_renderer::ObservedRenderer;
    use nsh_core::prelude::*;

    #[derive(Clone, Debug, PartialEq, Props)]
    pub(crate) struct ContextReaderProps {
        /// Render with the owning table's appearance, or null outside a provider.
        children: Prop<Option<ObservedRenderer<Option<TableContextValue>>>>,
    }

    pub(crate) struct TableContext;
    impl Component for TableContext {
        type Props = ContextReaderProps;
        type Event = NoEvent;
        const DOC: &'static str = <super::TableContext as Component>::DOC;

        fn view(props: Self::Props, cx: Scope<NoEvent>) -> impl IntoElement {
            let source = use_table_context();
            dynamic(move || {
                let reader = props.children.get()?;
                let value = source.get();
                let key = if value.is_some() {
                    "appearance"
                } else {
                    "absent"
                };
                Some(reader.render(cx.__host(), key, value))
            })
        }
    }
}

#[derive(Clone, Debug, PartialEq, Props)]
pub struct TableContextProviderProps {
    /// Supply all six appearance fields, or null to clear the outer context.
    pub value: Prop<Option<TableContextValue>>,
    pub children: Prop<Children>,
}

/// Supply a complete appearance to custom content and native table sections.
#[component]
pub fn TableContextProvider(props: TableContextProviderProps) -> impl IntoElement {
    provide_context(props.value);
    props.children
}
