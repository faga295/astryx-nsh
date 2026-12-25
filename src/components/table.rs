mod accessibility;
pub use accessibility::*;
mod binding;
#[cfg(target_vendor = "apple")]
mod collation;
mod columns;
mod column_settings;
mod column_settings_state;
pub(crate) use column_settings_state::ColumnSettingsActions;
pub(crate) use column_settings::{ColumnSettingsTransform, ColumnSettingsTarget};
mod context;
use context::appearance;
pub use context::*;
mod context_actions;
pub(crate) use context::host as context_host;
mod widths;
pub use widths::*;
mod data;
mod detail;
pub use detail::*;
mod infinite;
pub use infinite::TableInfiniteScrollPlugin;
mod grouped;
pub use grouped::*;
mod pager;
pub use pager::*;
mod pagination;
pub use pagination::paginate_data;
mod plugin_columns;
pub use plugin_columns::{TableColumnTransformPlugin, TablePluginColumns};
mod resize;
pub use resize::{TableColumnResizePlugin, TableColumnWidths, UseTableColumnResizeConfig};
mod row_index;
pub use row_index::*;
mod search_filters;
mod row_status;
pub use row_status::*;
mod selection;
pub use selection::*;
mod sortable;
pub use sortable::*;
mod sticky;
pub use sticky::*;
mod tree;
pub use tree::*;
mod virtualization;
use super::field::{effective_rtl, inline_row, local};
use super::section::apply_border_inline;
use super::scrollable_area::{use_container_block_bleed, use_container_padding};
use crate::{NodeContent, theme};
pub use data::*;
use nsh_core::prelude::*;
use std::collections::HashMap;
pub use virtualization::*;

#[derive(Clone, Copy, Debug, Default, PartialEq, PropEnum)]
pub enum TableDensity {
    Compact,
    #[default]
    Balanced,
    Spacious,
}
#[derive(Clone, Copy, Debug, Default, PartialEq, PropEnum)]
pub enum TableDividers {
    #[default]
    Rows,
    Columns,
    Grid,
    None,
}
#[derive(Clone, Copy, Debug, Default, PartialEq, PropEnum)]
pub enum TableVerticalAlign {
    #[default]
    Middle,
    Top,
    Bottom,
}
#[derive(Clone, Copy, Debug, Default, PartialEq, PropEnum)]
pub enum TableTextOverflow {
    #[default]
    Wrap,
    Truncate,
}

// Rust callers supply typed columns. The JS entry keeps the original array and
// column objects so custom plugins receive the same values the caller passed.
macro_rules! table_props {
    ($($(#[$attr:meta])* $field:ident: $kind:ident$(<$value:ty>)?,)*) => {
        #[derive(Clone, Debug, PartialEq, Props)]
        pub struct TableProps {
            pub columns: Prop<Option<Vec<TableColumn>>>,
            $($(#[$attr])* pub $field: Prop<$kind$(<$value>)?>,)*
        }

        #[derive(Clone, Debug, PartialEq, Props)]
        pub(crate) struct HostTableProps {
            columns: Prop<Option<TablePluginColumns>>,
            $($(#[$attr])* $field: Prop<$kind$(<$value>)?>,)*
        }

        impl From<TableProps> for HostTableProps {
            fn from(props: TableProps) -> Self {
                Self {
                    columns: Prop::bind(move || props.columns.get().map(Into::into)),
                    $($field: props.$field,)*
                }
            }
        }
    };
}
table_props! {
    children: Option<NodeContent>,
    data: Option<Vec<TableRecord>>,
    id_key: Option<TableIdKey>,
    /// Opt into row or column virtualization, or supply one capability per axis.
    virtualization: Option<TableVirtualizationCapability>,
    plugins: Option<TablePlugins>,
    /// Opt into an accessibility pattern such as `tableAccessibilityGrid`.
    accessibility: Option<TableAccessibilityModule>,
    /// Logical index of the first row. Supplying it disables row windowing.
    /// The pinned Native Shell cannot expose this offset to assistive technologies.
    row_index_start: Option<u32>,
    /// Logical total row count. Supplying it disables row windowing.
    /// The pinned Native Shell exposes only the mounted rows to assistive technologies.
    row_count: Option<i32>,
    empty_state: Option<NodeContent>,
    #[prop(default)]
    density: TableDensity,
    #[prop(default)]
    dividers: TableDividers,
    #[prop(default)]
    is_striped: bool,
    #[prop(default)]
    has_hover: bool,
    #[prop(default)]
    vertical_align: TableVerticalAlign,
    text_overflow: Option<TableTextOverflow>,
    label: Option<SharedString>,
}

pub(crate) mod host {
    use super::*;

    pub(crate) struct Table;
    impl Component for Table {
        type Props = HostTableProps;
        type Event = NoEvent;
        const DOC: &'static str = <super::Table as Component>::DOC;

        fn view(props: Self::Props, cx: Scope<NoEvent>) -> impl IntoElement {
            table_view(props, cx)
        }
    }
}

#[derive(Clone, Copy)]
struct Appearance {
    density: Prop<TableDensity>,
    dividers: Prop<TableDividers>,
    vertical: Prop<TableVerticalAlign>,
    hover: Prop<bool>,
    overflow: Prop<Option<TableTextOverflow>>,
}
impl Appearance {
    fn cell_inset(self) -> f32 {
        match self.density.get() {
            TableDensity::Compact => 8.,
            TableDensity::Balanced => 12.,
            TableDensity::Spacious => 16.,
        }
    }

    fn height(self) -> Points {
        px(match self.density.get() {
            TableDensity::Compact => 28.,
            TableDensity::Balanced => 36.,
            TableDensity::Spacious => 44.,
        })
    }
}
fn row_styled(
    style: Appearance,
    is_header: bool,
    base_fill: impl Fn() -> AdaptiveColor + Copy + 'static,
) -> nsh_core::element::View {
    view()
        .role(AccessibilityRole::Row)
        .style_with(|s| inline_row(s, effective_rtl()))
        .min_w(px(0.))
        .min_h(move || style.height())
        .bg(move || base_fill())
        .style_when(
            move || style.hover.get() && !is_header,
            |s| theme::transition_colors(s, theme::MotionSpec::FAST),
        )
        .hover(move |s| {
            s.bg(move || {
                if style.hover.get() && !is_header {
                    theme::button_hover(base_fill())
                } else {
                    base_fill()
                }
            })
        })
}

fn row(style: Appearance) -> nsh_core::element::View {
    row_styled(style, false, || AdaptiveColor::TRANSPARENT)
}

fn cell_styled<B, C>(
    style: Appearance,
    heading: bool,
    width: Option<TableColumnWidth>,
    align: TableColumnAlign,
    bottom_border: B,
    column_divider: C,
) -> nsh_core::element::View
where
    B: Fn() -> bool + Copy + 'static,
    C: Fn() -> bool + Copy + 'static,
{
    let body = view()
        .role(if heading {
            AccessibilityRole::ColumnHeader
        } else {
            AccessibilityRole::Cell
        })
        .text_size(px(14.))
        .line_height(nsh_core::LineHeight::Points(px(20.)))
        .style_with(move |s| {
            if heading {
                s.font_weight(FontWeight::SEMIBOLD)
                    .text_color(theme::secondary_foreground())
            } else {
                s.text_color(theme::foreground())
            }
        })
        .px(move || px(style.cell_inset()))
        .py(move || px(style.cell_inset() - 4.))
        .style_with(move |s| {
            let mut s = if bottom_border() {
                s.border_b_1().border_color(theme::border)
            } else {
                s
            };
            if column_divider() {
                s = apply_border_inline(s, px(0.), px(1.), effective_rtl())
                    .border_color(theme::border);
            }
            s
        })
        .style_with(move |s| match style.vertical.get() {
            TableVerticalAlign::Middle => s.justify_center(),
            TableVerticalAlign::Top => s.justify_start(),
            TableVerticalAlign::Bottom => s.justify_end(),
        });
    let body = match align {
        TableColumnAlign::Start => body.items_start(),
        TableColumnAlign::Center => body.items_center(),
        TableColumnAlign::End => body.items_end(),
    };
    match width {
        Some(w) if w.r#type == TableWidthType::Pixel => body.w(px(w.value.max(0.))).flex_shrink_0(),
        Some(w) => body
            .flex_1()
            .flex_grow(w.value.max(0.))
            .min_w(px(w.min_width.unwrap_or(DEFAULT_MIN_COLUMN_WIDTH).max(0.))),
        None => body.flex_1().min_w(px(DEFAULT_FLEXIBLE_COLUMN_MIN_WIDTH)),
    }
}

/// A semantic table rendered from explicit sections or records and column definitions.
#[component]
pub fn Table(props: TableProps, cx: Scope<NoEvent>) -> impl IntoElement {
    table_view(props.into(), cx)
}

fn table_view(props: HostTableProps, cx: Scope<NoEvent>) -> impl IntoElement {
    let named_plugins = props.plugins;
    let ordered = computed(move || named_plugins.get().map(TablePlugins::ordered));
    let props = HostTableProps {
        plugins: Prop::bind(move || ordered.get()),
        ..props
    };
    let row_windowed = signal(false);
    context::install(&props, row_windowed);
    provide_context(TableRowOrder {
        refs: signal(Vec::new()),
        body_order: signal(HashMap::new()),
        last: signal(None),
        generation: signal(0_u64),
    });
    let style = Appearance {
        density: props.density,
        dividers: props.dividers,
        vertical: props.vertical_align,
        hover: props.has_hover,
        overflow: props.text_overflow,
    };
    let pagination = computed(move || {
        props
            .plugins
            .with(|plugins| plugins.as_ref().and_then(TablePlugins::pagination))
    });
    // Scope construction reads to the active branch. Appending or grouping rows
    // must not recreate the scroll region that owns keyboard focus.
    let virtualization = props.virtualization;
    let body = move || table_content(props.clone(), cx, style, row_windowed);
    let paged_body = body.clone();
    when(
        move || pagination.with(Option::is_some),
        move || {
            view()
                .min_w(px(0.))
                .style_when(
                    move || virtualization.get().is_some(),
                    |s| s.flex_1().min_h(px(0.)),
                )
                .child(pager::controls(pagination, TablePaginationPosition::Above))
                .child(paged_body())
                .child(pager::controls(pagination, TablePaginationPosition::Below))
        },
    )
    .otherwise(body)
}

fn table_content(
    props: HostTableProps,
    cx: Scope<NoEvent>,
    style: Appearance,
    row_windowed: Signal<bool>,
) -> impl IntoElement {
    let (plugins, plugin_observers) = binding::install(props.plugins, cx.__host());
    let props = HostTableProps { plugins, ..props };
    let viewport = columns::InlineViewport::new();
    let tree = tree::Tree::new(props.plugins);
    let records = data::keyed_rows(props.data, props.id_key);
    let has_data = computed(move || records.with(Option::is_some));
    let loading = infinite::Loading::new(
        props.plugins,
        computed(move || props.data.with(Option::is_some)),
    );
    let records = computed(move || {
        let rows = records.get().unwrap_or_default();
        data::window_keys(rows, props.virtualization.with(Option::is_some))
    });
    let valid_ids = computed(move || records.with(|(_, valid)| *valid));
    let unique_valid_keys = computed(move || {
        records.with(|(rows, _)| accessibility::has_unique_valid_keys(rows))
    });
    let row_count = computed(move || records.with(|(rows, _)| rows.len()));
    let empty = computed(move || row_count.get() == 0);
    let grid = accessibility::GridController::new();
    let diagnostics = accessibility::AccessibilityDiagnostics::new();
    let grid_active = signal(false);
    let has_selection = signal(false);
    effect(move || {
        if grid_active.get() {
            let keys = records.with(|(rows, _)| rows.iter().map(|r| r.id.clone()).collect());
            grid.sync_order(keys);
        } else {
            grid.reset();
        }
    });
    let sort = computed(move || {
        props
            .plugins
            .with(|plugins| plugins.as_ref().and_then(TablePlugins::sort))
    });
    let has_sort = computed(move || sort.with(Option::is_some));
    let grouped = computed(move || {
        props.plugins.with(|plugins| {
            plugins
                .as_ref()?
                .0
                .iter()
                .rev()
                .find_map(|(_, plugin)| match plugin {
                    TablePlugin::Grouped(group) => Some(group.clone()),
                    _ => None,
                })
        })
    });
    let has_groups = computed(move || grouped.with(Option::is_some));
    let resize_config = computed(move || {
        props.plugins.with(|all| {
            all.as_ref()?.0.iter().rev().find_map(|(_, p)| match p {
                TablePlugin::Resize(p) => Some(p.column_resize.clone()),
                _ => None,
            })
        })
    });
    let has_resize = computed(move || resize_config.with(Option::is_some));
    let layout_plugins = computed(move || {
        let mut plugins = props.plugins.get().unwrap_or_default();
        plugins.0.retain(|(_, plugin)| {
            !matches!(
                plugin,
                TablePlugin::Sortable(_)
                    | TablePlugin::Resize(_)
                    | TablePlugin::Pagination(_)
                    | TablePlugin::Tree(_)
                    | TablePlugin::Grouped(_)
                    | TablePlugin::Infinite(_)
            )
        });
        plugins
    });
    let cols = computed(move || {
        props.columns.get().unwrap_or_else(|| {
            props
                .data
                .with(|d| data::generate_columns(d.as_deref().unwrap_or_default()).into())
        })
    });
    let installed = plugin_columns::resolve(cols, layout_plugins, has_data);
    let loading_width = signal(px(0.));
    let rows_view = move || {
        if !has_data.get() {
            row_windowed.set(false);
            if grid_active.get_untracked() {
                grid_active.set(false);
            }
            if has_selection.get_untracked() {
                has_selection.set(false);
            }
            return props
                .children
                .get()
                .unwrap_or_default()
                .render(cx.__host(), "children");
        };
        let loading_marker = loading.marker.get();
        let (mut columns, plugins) = installed.get();
        let (numbering, script_numbers) = plugins.row_index()
            .filter(|_| columns.iter().any(|c| c.key.as_ref() == row_index::KEY && c.render_cell.is_none()))
            .map_or((None, None), |(config, render)| (Some(config), render));
        let selection = plugins.0.iter().rev().find_map(|(_, p)| match p {
            TablePlugin::Selection(plugin) => Some(plugin.clone()),
            _ => None,
        });
        let detail_plugin = plugins.0.iter().rev().find_map(|(_, p)| match p {
            TablePlugin::Detail(plugin) => Some(plugin.clone()),
            _ => None,
        });
        let tree_key = tree.key(&columns);
        let capability = props.virtualization.get();
        let admitted = detail_plugin.is_none()
            && !has_groups.get()
            && tree_key.is_none()
            && style.overflow.get() != Some(TableTextOverflow::Wrap)
            && columns.iter().all(|c| c.render_cell.is_none())
            && valid_ids.get()
            && numbering
                .as_ref()
                .is_none_or(|c| c.start_from.unwrap_or(1.) == 1.);
        let pitch = capability
            .and_then(|cap| cap.rows)
            .filter(|c| {
                !empty.get()
                    && c.row_height.is_finite()
                    && c.row_height > 0.
                    && c.initial_viewport_height.is_finite()
                    && c.initial_viewport_height > 0.
                    && admitted
                    && props.row_count.get().is_none()
                    && props.row_index_start.get().is_none()
            })
            .map(|c| px(c.row_height));
        if pitch.is_some()
            && numbering.is_some()
            && let Some(index_column) = columns
                .iter_mut()
                .find(|c| c.key.as_ref() == row_index::KEY)
        {
            let has_border = matches!(
                style.dividers.get(),
                TableDividers::Columns | TableDividers::Grid
            );
            index_column.width = Some(pixel(row_index::windowed_width(
                row_count.get(),
                style.cell_inset(),
                has_border,
            )));
        }
        let column_axis = capability.and_then(|cap| cap.columns);
        let truncates = pitch.is_some() || column_axis.is_some();
        row_windowed.set(pitch.is_some());
        let row_model = if detail_plugin.is_some() {
            "detail"
        } else if has_groups.get() {
            "grouped"
        } else if tree_key.is_some() {
            "tree"
        } else {
            "flat"
        };
        let requested_accessibility = props.accessibility.get();
        let has_id_key = props.id_key.with(Option::is_some);
        let is_grid_active = requested_accessibility == Some(TableAccessibilityModule::Grid)
            && row_model == "flat"
            && pitch.is_none()
            && has_id_key
            && unique_valid_keys.get();
        if let Some(module) = requested_accessibility {
            if !is_grid_active {
                let reason = accessibility::describe_inertness(
                    module,
                    row_model,
                    has_id_key,
                    pitch.is_some(),
                    false,
                );
                diagnostics.warn_once(format!(
                    "The {} accessibility module is inert because {reason}. The table keeps its native role and Tab order.",
                    module.mode_name()
                ));
            } else if props.label.with(Option::is_none) {
                diagnostics.warn_once(
                    "The grid accessibility module is active without a label. Pass label to name the grid.".to_owned(),
                );
            }
        }
        if grid_active.get_untracked() != is_grid_active {
            grid_active.set(is_grid_active);
        }
        let next_has_selection = selection.is_some();
        if has_selection.get_untracked() != next_has_selection {
            has_selection.set(next_has_selection);
        }
        let has_row_status = plugins
            .0
            .iter()
            .any(|(_, p)| matches!(p, TablePlugin::RowStatus(_)));
        let pinned = sticky::Pinned::resolve(&columns, plugins);
        let columns = columns::Columns::new(
            columns,
            viewport,
            column_axis.map(|c| c.initial_viewport_width),
            admitted,
            pinned,
            has_resize.get().then_some(resize_config),
        );
        let table_width = columns.width();
        if loading_marker.is_some() {
            let width = columns.width();
            effect(move || loading_width.set(width()));
        }
        let sortable = has_sort.get();
        let header = selection.clone();
        let header_key = tree_key.clone();
        let has_detail = detail_plugin.is_some();
        let resize_surface = columns.resize_surface();
        let column_count = columns.len();
        let mut head = row_styled(style, true, || AdaptiveColor::TRANSPARENT);
        if let Some((_, hover)) = resize_surface {
            head = head
                .on_mouse_enter(move |_: &MouseEvent| hover.set(true))
                .on_mouse_leave(move |_: &MouseEvent| hover.set(false));
        }
        let head = head.children(columns.cells(true, None, move |index, col| {
            let align = col.align.unwrap_or_default();
            let has_column_divider = move || {
                index + 1 < column_count
                    && matches!(
                        style.dividers.get(),
                        TableDividers::Columns | TableDividers::Grid
                    )
            };
            let mut header_cell = cell_styled(
                style,
                true,
                col.width.clone(),
                align,
                || true,
                has_column_divider,
            );
            let content = if has_detail && col.key.as_ref() == detail::KEY {
                header_cell = header_cell
                    .px(px(0.))
                    .label(move || local("Row expansion", "行展开"));
                view().into_element()
            } else if has_row_status && col.key.as_ref() == row_status::KEY {
                header_cell = header_cell.label(move || local("Row status", "行状态"));
                view().into_element()
            } else if col.key.as_ref() == selection::KEY
                && let Some(plugin) = &header
            {
                header_cell = header_cell.px(px(0.));
                plugin.selection_header.render_value(
                    cx.__host(),
                    "selection:header".into(),
                    local("Select all rows", "选择所有行").into(),
                )
            } else {
                let label = col.header.clone().unwrap_or_else(|| col.key.clone().into());
                if sortable && let Some(key) = col.sortable.as_ref().and_then(|s| s.key(&col.key)) {
                    let button_attrs = col
                        .sortable
                        .as_ref()
                        .and_then(|s| s.button_data_attributes());
                    sortable::header(
                        sort,
                        key,
                        label,
                        col.key.clone(),
                        align,
                        button_attrs,
                        cx.__host(),
                    )
                } else {
                    label.render(cx.__host(), format!("header:{}", col.key))
                }
            };
            let content = if header_key.as_ref() == Some(&col.key) {
                tree.header(style, content)
            } else {
                content
            };
            let host = cx.__host();
            let line = match &col.render_header_after {
                Some(after) => view()
                    .flex_row()
                    .items_center()
                    .child(content)
                    .child(after.render_value(
                        host,
                        format!("header-after:{}", col.key),
                        col.key.clone(),
                    ))
                    .into_element(),
                None => content,
            };
            let header_cell = header_cell.child(line);
            let sort_key = col.sortable.as_ref().and_then(|s| s.key(&col.key));
            let sort_config = sort;
            let header_cell = if let Some(sort_key) = sort_key {
                let sort_key = stored(sort_key);
                header_cell.child(dynamic(move || {
                    let state = sort_config.with(|cfg| {
                        let Some(cfg) = cfg.as_ref() else {
                            return "none";
                        };
                        let key = sort_key.get();
                        cfg.sort
                            .iter()
                            .find(|entry| entry.sort_key == key)
                            .map(|entry| match entry.direction {
                                TableSortDirection::Ascending => "ascending",
                                TableSortDirection::Descending => "descending",
                            })
                            .unwrap_or("none")
                    });
                    view()
                        .size(px(0.))
                        .invisible()
                        .pointer_events(PointerEvents::None)
                        .accessibility_elements_hidden(true)
                        .test_id(&format!("astryx-sort:{state}"))
                }))
            } else {
                header_cell
            };
            match &col.render_header_below {
                Some(below) => header_cell.child(view().w_full().child(below.render_value(
                    host,
                    format!("header-below:{}", col.key),
                    col.key.clone(),
                ))),
                None => header_cell,
            }
        }));
        let windowed = pitch.is_some() || columns.can_window();
        let script_numbers = script_numbers.filter(|_| !windowed).map(signal);
        let numbering = numbering.filter(|_| script_numbers.is_none());
        let striped = props.is_striped;
        let host = cx.__host();
        let render = move |index: usize,
                           row_data: &DataRow,
                           numbers: Option<row_index::RowNumbers>,
                           branch: Option<tree::TreeRow>,
                           detail: Option<detail::DetailRow>,
                           last_row: bool| {
            let id = row_data.id.clone();
            if let (Some(plugin), Some(header)) = (grouped.get(), &row_data.item.group_header) {
                return plugin.row(header, &id, style, viewport, host);
            }
            let item = row_data.item.clone();
            let tree_key = tree_key.clone();
            let bound = selection.as_ref().map(|plugin| {
                selection::RowSelection::bind(plugin, item.clone(), host, &id)
            });
            let selected = bound.as_ref().map(|(selection, _)| *selection);
            let highlight = selected.map(|s| s.highlighted);
            let striped_now = striped;
            let base_fill = move || {
                if highlight.is_some_and(|s| s.get()) {
                    selection::highlight_color()
                } else if striped_now.get() && index % 2 == 1 {
                    theme::background_muted()
                } else {
                    AdaptiveColor::TRANSPARENT
                }
            };
            let body = row_styled(style, false, base_fill).key(id.clone());
            let body = if let Some(branch) = &branch {
                branch.attach(body, tree, item.clone(), host)
            } else {
                body
            };
            let body = if let Some(detail) = detail {
                detail.attach(body)
            } else {
                body
            };
            let body = if is_grid_active {
                grid.attach_row(body, id.clone())
            } else {
                body
            };
            let body = if let Some((_, observer)) = bound {
                body.child(observer)
            } else {
                body
            };
            let on_select = selection.as_ref().map(|p| p.on_select_item.clone());
            body.accessibility_state(move || nsh_core::AccessibilityState {
                selected: selected.is_some_and(|s| s.state.with(|v| v.selected)),
                ..Default::default()
            })
            .children(columns.cells(false, highlight, move |index, col| {
                let has_column_divider = move || {
                    index + 1 < column_count
                        && matches!(
                            style.dividers.get(),
                            TableDividers::Columns | TableDividers::Grid
                        )
                };
                let has_row_divider = move || {
                    !last_row
                        && matches!(style.dividers.get(), TableDividers::Rows | TableDividers::Grid)
                };
                let mut body_cell = cell_styled(
                    style,
                    false,
                    col.width.clone(),
                    col.align.unwrap_or_default(),
                    has_row_divider,
                    has_column_divider,
                );
                let value = if col.key.as_ref() == detail::KEY
                    && let Some(detail) = detail
                {
                    return body_cell.px(px(0.)).child(detail.control(style, host, &id));
                } else if col.key.as_ref() == selection::KEY
                    && let (Some(selected), Some(handler)) = (selected, &on_select)
                {
                    body_cell = body_cell.px(px(0.));
                    selected.checkbox(handler.clone(), item.clone())
                } else if col.key.as_ref() == row_index::KEY
                    && col.render_cell.is_none()
                    && let Some(script) = script_numbers
                {
                    script.with(|renderer| renderer.render_snapshot(host, format!("row-index:{id}"), RowIndexCell {
                        item: item.clone(), logical_index: index,
                    }))
                } else if col.key.as_ref() == row_index::KEY
                    && col.render_cell.is_none()
                    && let Some(numbers) = numbers
                {
                    text(move || numbers.label(index))
                        .font_family("monospace")
                        .text_size(px(12.))
                        .text_color(theme::secondary_foreground)
                        .into_element()
                } else if let Some(render) = &col.render_cell {
                    render.render_value(host, format!("row:{id}:col:{}", col.key), item.clone())
                } else {
                    text(item.display(&col.key))
                        .style_when(
                            move || {
                                style
                                    .overflow
                                    .get()
                                    .map_or(truncates, |mode| mode == TableTextOverflow::Truncate)
                            },
                            |s| s.truncate(),
                        )
                        .into_element()
                };
                let value = if let Some(branch) = &branch {
                    let value = branch.selectable_content(value);
                    if tree_key.as_ref() == Some(&col.key) {
                        branch.cell(style, tree, item.clone(), value)
                    } else {
                        value
                    }
                } else {
                    value
                };
                let value = if let Some(detail) = detail {
                    detail.selectable(value)
                } else {
                    value
                };
                body_cell.child(value)
            }))
        };
        if let Some(pitch) = pitch {
            let block = element_ref();
            let numbers = numbering.map(|cfg| row_index::RowNumbers::new(cfg, &[], true));
            let render = std::rc::Rc::new(render);
            let list = nsh_core::element::list(
                move || row_count.get(),
                move |at| {
                    let render = render.clone();
                    dynamic(move || {
                        let index = at.index();
                        records.with(|(rows, _)| {
                            let last_row = index + 1 == rows.len();
                            rows.get(index)
                                .map(|r| render(index, r, numbers, None, None, last_row).min_h(pitch))
                        })
                    })
                },
            )
            .role(AccessibilityRole::RowGroup)
            .key_at(move |i| records.with(|(rows, _)| rows.get(i).map(|r| r.id.clone())))
            .estimated_item_size(pitch)
            .header(head);
            if loading_marker.is_some() {
                return view()
                    .role(AccessibilityRole::Table)
                    .optional_label(props.label)
                    .child(list.viewport(ListViewport::Parent))
                    .into_element();
            }
            let content = list.flex_1().min_h(px(0.)).element_ref(&block);
            return viewport
                .scroll(table_width, props.label, Some(block), content)
                .into_element();
        }
        let body = view()
            .role(AccessibilityRole::RowGroup)
            .child(dynamic(move || {
                records.with(|(rows, _)| {
                    let numbers = numbering
                        .clone()
                        .map(|cfg| row_index::RowNumbers::new(cfg, rows, windowed));
                    let branches = tree.rows(rows);
                    let mut children = Vec::with_capacity(rows.len());
                    for (i, row) in rows.iter().enumerate() {
                        let branch = branches.get(i).cloned().flatten();
                        if let Some(plugin) = &detail_plugin
                            && row.item.group_header.is_none()
                        {
                            let (detail, observer) =
                                detail::DetailRow::bind(plugin, &row.item, host, &row.id);
                            let last_row = i + 1 == rows.len();
                            let body = render(i, row, numbers, branch, Some(detail), last_row)
                                .child(observer);
                            children.push(detail.menu(body));
                            children.push(detail.panel(
                                plugin,
                                style,
                                host,
                                &row.id,
                                i + 1 == rows.len(),
                            ));
                        } else {
                            let last_row = i + 1 == rows.len();
                            children.push(
                                render(i, row, numbers, branch, None, last_row).into_element(),
                            );
                        }
                    }
                    children
                })
            }));
        let mut content = view();
        content = content.on_layout(move |bounds: &nsh_core::geometry::Bounds<Points>| {
            if let Some((height, _)) = resize_surface {
                height.set(bounds.size.height.0);
            }
            if is_grid_active && capability.is_none() {
                grid.note_viewport_height(bounds.size.height.0);
            }
        });
        let content = content
            .when(loading_marker.is_some(), |v| {
                v.role(move || {
                    if grid_active.get() {
                        AccessibilityRole::Grid
                    } else {
                        AccessibilityRole::Table
                    }
                })
                .optional_label(props.label)
                .project_data("grid", move || grid_active.get())
                .project_data("multiselectable", move || {
                    grid_active.get() && has_selection.get()
                })
            })
            .child(view().role(AccessibilityRole::RowGroup).child(head))
            .child(body)
            .child(when(
                move || {
                    empty.get() && (!loading.busy.get() || props.empty_state.with(Option::is_some))
                },
                move || {
                    props
                        .empty_state
                        .get()
                        .unwrap_or_else(|| local("No data", "暂无数据").into())
                        .render(cx.__host(), "emptyState")
                },
            ));
        if loading_marker.is_some() {
            return content.into_element();
        }
        let block = capability.map(|_| element_ref());
        let content = if let Some(block) = block {
            scroll()
                .element_ref(&block)
                .flex_1()
                .min_h(px(0.))
                .on_layout(move |bounds: &Bounds<Points>| {
                    if is_grid_active {
                        grid.note_viewport_height(bounds.size.height.0);
                    }
                })
                .child(content)
                .into_element()
        } else {
            content.into_element()
        };
        viewport
            .scroll(table_width, props.label, block, content)
            .into_element()
    };
    let container_inline = use_context::<super::list::ListContainerPadding>();
    let bleed_ref = element_ref();
    let outer_padding = use_container_padding();
    let bleed = use_container_block_bleed(outer_padding, bleed_ref, || true);
    view()
        .element_ref(&bleed_ref)
        .on_layout(move |_: &Bounds<Points>| bleed.note_layout())
        .role(move || {
            if loading.marker.with(Option::is_some) {
                AccessibilityRole::None
            } else if grid_active.get() {
                AccessibilityRole::Grid
            } else {
                AccessibilityRole::Table
            }
        })
        .project_data("grid", move || {
            !loading.marker.with(Option::is_some) && grid_active.get()
        })
        .project_data("multiselectable", move || {
            !loading.marker.with(Option::is_some) && grid_active.get() && has_selection.get()
        })
        .style_with(move |s| {
            if let Some(padding) = container_inline {
                let start = padding.inline(true).0;
                let end = padding.inline(false).0;
                let rtl = effective_rtl();
                if rtl {
                    return s.ml(px(-end)).mr(px(-start));
                }
                if start > 0. || end > 0. {
                    return s.ml(px(-start)).mr(px(-end));
                }
            }
            s
        })
        .child(plugin_observers)
        .child(tree.observer(props.data, cx.__host()))
        .optional_label(move || {
            if loading.marker.with(Option::is_some) {
                None
            } else {
                props.label.get()
            }
        })
        .style_when(
            move || props.virtualization.get().is_some(),
            |s| s.flex_1().min_h(px(0.)),
        )
        .min_w(px(0.))
        .child(dynamic(move || {
            let Some(marker) = loading.marker.get() else {
                return dynamic(rows_view).into_element();
            };
            // The load command and its focus live across changes in the row
            // render plan, including the first batch entering a virtual window.
            let block = props.virtualization.with(Option::is_some).then(element_ref);
            let contents = view().child(dynamic(rows_view)).child(loading.surface(
                cx.__host(),
                viewport,
                row_windowed,
            ));
            let contents = if let Some(block) = block {
                scroll()
                    .test_id(&format!("{marker}-viewport"))
                    .element_ref(&block)
                    .flex_1()
                    .min_h(px(0.))
                    .child(contents)
                    .into_element()
            } else {
                contents.into_element()
            };
            viewport
                .scroll(move || loading_width.get(), props.label, block, contents)
                .into_element()
        }))
}

macro_rules! section {
    ($name:ident,$props:ident) => {
        #[derive(Clone, Debug, PartialEq, Props)]
        pub struct $props {
            pub children: Prop<NodeContent>,
        }
        #[component]
        pub fn $name(props: $props, cx: Scope<NoEvent>) -> impl IntoElement {
            view()
                .role(AccessibilityRole::RowGroup)
                .child(dynamic(move || {
                    props.children.get().render(cx.__host(), "children")
                }))
        }
    };
}
section!(TableHeader, TableHeaderProps);
#[derive(Clone, Copy)]
struct TableRowOrder {
    refs: Signal<Vec<(nsh_core::NodeId, ElementRef, bool)>>,
    body_order: Signal<HashMap<nsh_core::NodeId, u32>>,
    last: Signal<Option<nsh_core::NodeId>>,
    generation: Signal<u64>,
}
impl TableRowOrder {
    fn refresh(self) {
        self.generation.update(|current| *current += 1);
        let generation = self.generation.get_untracked();
        let references = self.refs.get();
        spawn(async move {
            let mut measured = Vec::with_capacity(references.len());
            for (id, reference, becomes_body) in references {
                if reference.node().is_none() {
                    continue;
                }
                if let Some(found) = reference.measure().await {
                    measured.push((id, becomes_body, found));
                }
            }
            if self.generation.get_untracked() != generation {
                return;
            }
            measured.sort_by(|(_, _, a), (_, _, b)| {
                a.page
                    .y
                    .0
                    .total_cmp(&b.page.y.0)
                    .then_with(|| a.page.x.0.total_cmp(&b.page.x.0))
            });
            let last = measured.last().map(|(id, _, _)| *id);
            let body_order = measured
                .iter()
                .filter(|(_, is_body, _)| *is_body)
                .enumerate()
                .map(|(index, (id, _, _))| (*id, index as u32))
                .collect();
            self.last.try_set(last);
            self.body_order.try_set(body_order);
        });
    }
}
#[derive(Clone, Copy)]
struct TableRowMeta {
    is_last: Memo<bool>,
}
#[derive(Clone, Copy)]
struct TableInFooter;
#[derive(Clone, Debug, PartialEq, Props)]
pub struct TableBodyProps {
    pub children: Prop<NodeContent>,
}
#[component]
pub fn TableBody(props: TableBodyProps, cx: Scope<NoEvent>) -> impl IntoElement {
    view()
        .role(AccessibilityRole::RowGroup)
        .child(dynamic(move || {
            props.children.get().render(cx.__host(), "children")
        }))
}
#[derive(Clone, Debug, PartialEq, Props)]
pub struct TableFooterProps {
    pub children: Prop<NodeContent>,
}
#[component]
pub fn TableFooter(props: TableFooterProps, cx: Scope<NoEvent>) -> impl IntoElement {
    provide_context(TableInFooter);
    view()
        .role(AccessibilityRole::RowGroup)
        .child(dynamic(move || {
            props.children.get().render(cx.__host(), "children")
        }))
}
#[derive(Clone, Debug, PartialEq, Props)]
pub struct TableRowProps {
    pub children: Prop<NodeContent>,
    #[prop(default)]
    pub is_header_row: Prop<bool>,
    /// NSH utility classes applied to the row.
    pub class_name: Prop<Option<SharedString>>,
    /// Native style applied after the row's own styles.
    #[prop(default)]
    pub style: Prop<nsh_core::element::Style>,
}
#[component]
pub fn TableRow(props: TableRowProps, cx: Scope<NoEvent>) -> impl IntoElement {
    let style = appearance();
    let host = cx.__host();
    let is_header = props.is_header_row.get();
    let in_footer = use_context::<TableInFooter>().is_some();
    let is_body = !is_header && !in_footer;
    let order = use_context::<TableRowOrder>();
    let row_ref = element_ref();
    if let Some(areas) = order {
        areas.refs.update(|refs| refs.push((host, row_ref, is_body)));
        cleanup(move || {
            if let Some(mut refs) = areas.refs.try_get() {
                refs.retain(|(id, _, _)| *id != host);
                let _ = areas.refs.try_set(refs);
            }
            if let Some(mut body_order) = areas.body_order.try_get() {
                body_order.remove(&host);
                let _ = areas.body_order.try_set(body_order);
            }
        });
    }
    let body_index = move || {
        order
            .and_then(|areas| areas.body_order.get().get(&host).copied())
            .unwrap_or(0)
    };
    let is_last = computed(move || order.is_some_and(|areas| areas.last.get() == Some(host)));
    provide_context(TableRowMeta { is_last });
    let context = use_table_context();
    let striped = if is_header {
        Prop::from(false)
    } else {
        Prop::bind(move || context.get().is_some_and(|value| value.is_striped))
    };
    let base_fill = move || {
        if !is_header && striped.get() && body_index() % 2 == 1 {
            theme::background_muted()
        } else {
            AdaptiveColor::TRANSPARENT
        }
    };
    row_styled(style, is_header, base_fill)
        .element_ref(&row_ref)
        .on_layout(move |_: &nsh_core::geometry::Bounds<Points>| {
            if let Some(areas) = order {
                areas.refresh();
            }
        })
        .style_when(is_header, |s| {
            s.font_weight(FontWeight::SEMIBOLD)
                .text_color(theme::secondary_foreground())
        })
        .app_class(move || props.class_name.get().filter(|c| !c.is_empty()))
        .inline_style(props.style)
        .child(dynamic(move || {
            props.children.get().render(cx.__host(), "children")
        }))
}
#[derive(Clone, Debug, PartialEq, Props)]
pub struct TableCellProps {
    pub children: Prop<Option<NodeContent>>,
    #[prop(default = 1u32)]
    pub col_span: Prop<u32>,
}
#[component]
pub fn TableCell(props: TableCellProps, cx: Scope<NoEvent>) -> impl IntoElement {
    let style = appearance();
    let row = use_context::<TableRowMeta>();
    let bottom_border = move || {
        matches!(style.dividers.get(), TableDividers::Rows | TableDividers::Grid)
            && row.is_none_or(|meta| !meta.is_last.get())
    };
    let column_divider = move || {
        matches!(style.dividers.get(), TableDividers::Columns | TableDividers::Grid)
    };
    cell_styled(
        style,
        false,
        None,
        TableColumnAlign::Start,
        bottom_border,
        column_divider,
    )
    .flex_grow(move || props.col_span.get().max(1) as f32)
    .child(super::chat::slot(props.children, cx.__host(), "children"))
}
#[derive(Clone, Debug, PartialEq, Props)]
pub struct TableHeaderCellProps {
    pub children: Prop<Option<NodeContent>>,
}
#[component]
pub fn TableHeaderCell(props: TableHeaderCellProps, cx: Scope<NoEvent>) -> impl IntoElement {
    let style = appearance();
    cell_styled(
        style,
        true,
        None,
        TableColumnAlign::Start,
        || true,
        move || matches!(
            style.dividers.get(),
            TableDividers::Columns | TableDividers::Grid
        ),
    )
    .font_weight(FontWeight::SEMIBOLD)
    .text_color(theme::secondary_foreground())
    .child(super::chat::slot(props.children, cx.__host(), "children"))
}
