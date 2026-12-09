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
}

// JS-projected children inherit the nearest mounted component host. A separate
// host keeps the trigger in its table/surface while the popup starts ambient.
pub(crate) fn layer_content(content: impl IntoElement) -> AnyElement {
    let has_table = use_context::<Prop<Option<TableContextValue>>>().is_some();
    let has_fg = use_context::<crate::theme::ForegroundOverride>().is_some_and(|ov| ov.0.is_some());
    match (has_table, has_fg) {
        (true, true) => table_context_provider()
            .child(crate::theme::ambient_surface().child(content))
            .into_element(),
        (true, false) => table_context_provider().child(content).into_element(),
        (false, true) => crate::theme::ambient_surface().child(content).into_element(),
        (false, false) => content.into_element(),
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
