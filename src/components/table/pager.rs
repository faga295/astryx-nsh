use super::{TableColumnAlign, local};
use crate::{FieldSize, SelectorItem, SyncCallbackProp, theme};
use nsh_core::{
    AccessibilityCurrent,
    element::{Arg, JsIn, PropError, TsTypes, announce_for_accessibility},
    prelude::*,
};

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PropEnum)]
pub enum TablePaginationPosition {
    #[default]
    Below,
    Above,
    Both,
    None,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PropEnum)]
pub enum TablePaginationVariant {
    #[default]
    Pages,
    Count,
    Compact,
    Dots,
    None,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PropEnum)]
pub enum TablePaginationSize {
    Sm,
    #[default]
    Md,
}

#[derive(Clone, Debug, PartialEq, JsObject)]
pub struct UseTablePaginationConfig {
    pub page: f64,
    pub on_page_change: SyncCallbackProp<f64>,
    pub total_items: Option<f64>,
    pub total_pages: Option<f64>,
    pub has_more: Option<bool>,
    pub page_size: Option<f64>,
    pub on_page_size_change: Option<SyncCallbackProp<f64>>,
    pub page_size_options: Option<Vec<f64>>,
    pub variant: Option<TablePaginationVariant>,
    pub size: Option<TablePaginationSize>,
    pub position: Option<TablePaginationPosition>,
    pub align: Option<TableColumnAlign>,
    pub label: Option<SharedString>,
}

#[derive(Clone, Debug, PartialEq, JsObject)]
pub struct TablePaginationPlugin {
    pub pagination: UseTablePaginationConfig,
}

pub struct TablePaginationArgument(pub(super) UseTablePaginationConfig);

impl Arg for TablePaginationArgument {
    fn ts_type(t: &mut TsTypes) -> String {
        t.declare("useTablePagination", |_| "export declare function useTablePagination<T extends Record<string, unknown>>(config: UseTablePaginationConfig): TablePaginationPlugin;".into());
        <UseTablePaginationConfig as JsValue>::ts_type(t)
    }
    fn from_js(value: JsIn<'_>) -> Result<Self, PropError> {
        <UseTablePaginationConfig as JsValue>::from_js(value).map(Self)
    }
}

pub fn use_table_pagination(config: UseTablePaginationConfig) -> TablePaginationPlugin {
    TablePaginationPlugin { pagination: config }
}

impl UseTablePaginationConfig {
    pub fn new(page: f64, on_page_change: SyncCallbackProp<f64>) -> Self {
        Self {
            page,
            on_page_change,
            total_items: None,
            total_pages: None,
            has_more: None,
            page_size: None,
            on_page_size_change: None,
            page_size_options: None,
            variant: None,
            size: None,
            position: None,
            align: None,
            label: None,
        }
    }
    pub fn with_items(mut self, total: f64, page_size: f64) -> Self {
        self.total_items = Some(total);
        self.page_size = Some(page_size);
        self
    }
    fn size_per_page(&self) -> f64 {
        super::pagination::positive_integer(self.page_size.unwrap_or(10.), 10) as f64
    }

    fn total(&self) -> Option<f64> {
        self.total_pages.or_else(|| {
            self.total_items
                .map(|items| (items / self.size_per_page()).ceil())
        })
    }

    fn shows(&self, side: TablePaginationPosition) -> bool {
        let position = self.position.unwrap_or_default();
        (position == side || position == TablePaginationPosition::Both)
            && !self.total_items.is_some_and(|n| n <= 0.)
            && !self
                .total()
                .is_some_and(|n| n <= 0. || n == 1. && self.has_more != Some(true))
    }

    fn name(&self, side: TablePaginationPosition) -> SharedString {
        let label = self
            .label
            .as_deref()
            .unwrap_or_else(|| local("Table pagination", "表格分页"));
        if self.position != Some(TablePaginationPosition::Both) {
            return label.to_owned().into();
        }
        let top = side == TablePaginationPosition::Above;
        let suffix = if top {
            local(" (top)", "（顶部）")
        } else {
            local(" (bottom)", "（底部）")
        };
        format!("{label}{suffix}").into()
    }

    fn page_text(&self, page: f64) -> String {
        match self.total() {
            Some(total) if local("en", "zh") == "zh" => format!("第 {page} 页，共 {total} 页"),
            Some(total) => format!("Page {page} of {total}"),
            None if local("en", "zh") == "zh" => format!("第 {page} 页"),
            None => format!("Page {page}"),
        }
    }

    fn change(&self, page: f64) {
        notify(&self.on_page_change, page, "onPageChange");
        announce_for_accessibility(self.page_text(page));
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
enum PageItem {
    Number(usize),
    Before,
    After,
}

/// First and last pages, one sibling either side, and at most seven slots.
fn page_items(page: usize, total: usize) -> Vec<PageItem> {
    use PageItem::*;
    if total <= 7 {
        return (1..=total).map(Number).collect();
    }
    if page <= 3 {
        return (1..=5).map(Number).chain([After, Number(total)]).collect();
    }
    if page >= total - 2 {
        return [Number(1), Before]
            .into_iter()
            .chain((total - 4..=total).map(Number))
            .collect();
    }
    vec![
        Number(1),
        Before,
        Number(page - 1),
        Number(page),
        Number(page + 1),
        After,
        Number(total),
    ]
}

type Config = Memo<UseTablePaginationConfig>;

fn notify(handler: &SyncCallbackProp<f64>, value: f64, name: &'static str) {
    let result = handler.call(value);
    spawn(async move {
        if let Err(error) = result.await {
            eprintln!("Table {name}: {error}");
        }
    });
}

fn control(config: Config) -> View {
    let size = move || {
        px(
            if config.with(|c| c.size == Some(TablePaginationSize::Sm)) {
                24.
            } else {
                32.
            },
        )
    };
    view()
        .role(AccessibilityRole::Button)
        .focusable(true)
        .items_center()
        .justify_center()
        .rounded(px(6.))
        .px(px(6.))
        .min_w(size)
        .h(size)
        .hover(|s| s.bg(theme::neutral))
        .focus_visible(|s| s.outline(px(2.)).outline_color(theme::focus))
}

fn arrow(config: Config, next: bool) -> View {
    let available = computed(move || {
        config.with(|c| {
            if next {
                c.total()
                    .map_or(c.has_more.unwrap_or(false), |total| c.page < total)
            } else {
                c.page > 1.
            }
        })
    });
    control(config)
        .label(move || {
            if next {
                local("Go to next page", "转到下一页")
            } else {
                local("Go to previous page", "转到上一页")
            }
        })
        .disabled(move || !available.get())
        .style_when(move || !available.get(), |s| s.opacity(0.4))
        .on_press(move || {
            if available.get_untracked() {
                let c = config.get_untracked();
                c.change(if next {
                    c.page + 1.
                } else {
                    (c.page - 1.).max(1.)
                });
            }
        })
        .child(
            crate::icon(move || {
                if next != nsh_core::element::layout_rtl() {
                    "chevronRight"
                } else {
                    "chevronLeft"
                }
            })
            .size(crate::IconSize::Sm),
        )
}

fn numbered(config: Config) -> impl IntoElement {
    each(
        move || {
            config.with(|c| {
                page_items(
                    c.page as usize,
                    c.total().filter(|n| n.is_finite()).unwrap_or(0.) as usize,
                )
            })
        },
        |item| *item,
        move |item, _| {
            let PageItem::Number(n) = item.get_untracked() else {
                return view().accessibility_elements_hidden(true).child(text("…"));
            };
            let current = move || config.with(|c| c.page == n as f64);
            control(config)
                .label(move || {
                    if local("en", "zh") == "zh" {
                        format!("转到第 {n} 页")
                    } else {
                        format!("Go to page {n}")
                    }
                })
                .accessibility_state(move || AccessibilityState {
                    current: current().then_some(AccessibilityCurrent::Page),
                    ..Default::default()
                })
                .style_when(current, |s| s.bg(theme::neutral))
                .on_press(move || config.get_untracked().change(n as f64))
                .child(text(n.to_string()))
        },
    )
}

fn dots(config: Config) -> impl IntoElement {
    use super::super::collection_focus::{CollectionFocus, bind};
    let focus = CollectionFocus::new();
    let keyboard = focus.clone();
    effect(move || {
        if keyboard.focused.get().is_none() {
            return;
        }
        let rtl = nsh_core::element::layout_rtl();
        for (key, step) in [
            ("home", "home"),
            ("end", "end"),
            ("up", "previous"),
            ("down", "next"),
            ("left", if rtl { "next" } else { "previous" }),
            ("right", if rtl { "previous" } else { "next" }),
        ] {
            let group = keyboard.clone();
            bind(key, move || group.step(step, true));
        }
    });
    view()
        .role(AccessibilityRole::Radiogroup)
        .label(move || local("Page indicators", "页码指示器"))
        .flex_row()
        .items_center()
        .child(each(
            move || {
                let count =
                    config.with(|c| c.total().filter(|n| n.is_finite()).unwrap_or(0.) as usize);
                (1..=count).collect::<Vec<_>>()
            },
            |n| *n,
            move |page, _| {
                let n = page.get_untracked();
                let checked = computed(move || config.with(|c| c.page == n as f64));
                let node = focus.register(checked, computed(|| false));
                node.on_focus_in(move || {
                    if !checked.get_untracked() {
                        config.get_untracked().change(n as f64);
                    }
                });
                let group = focus.clone();
                focus
                    .row(node)
                    .role(AccessibilityRole::Radio)
                    .label(move || {
                        if local("en", "zh") == "zh" {
                            format!("第 {n} 页")
                        } else {
                            format!("Page {n}")
                        }
                    })
                    .accessibility_state(move || AccessibilityState {
                        checked: Some(if checked.get() {
                            nsh_core::Checked::True
                        } else {
                            nsh_core::Checked::False
                        }),
                        ..Default::default()
                    })
                    .w(px(24.))
                    .h(px(24.))
                    .items_center()
                    .justify_center()
                    .on_press(move || group.go(node))
                    .child(
                        view()
                            .w(px(8.))
                            .h(px(8.))
                            .rounded(px(4.))
                            .bg(theme::border)
                            .style_when(move || checked.get(), |s| s.bg(theme::foreground)),
                    )
            },
        ))
}

fn size_selector(config: Config) -> impl IntoElement {
    let owner = Owner::current();
    crate::components::selector::selector()
        .is_label_hidden(true)
        .label(move || local("Items per page", "每页项目数"))
        .w(px(80.))
        .size(move || {
            if config.with(|c| c.size == Some(TablePaginationSize::Sm)) {
                FieldSize::Sm
            } else {
                FieldSize::Md
            }
        })
        .options(move || {
            config.with(|c| {
                c.page_size_options
                    .iter()
                    .flatten()
                    .map(|n| SelectorItem::from(n.to_string().as_str()))
                    .collect::<Vec<_>>()
            })
        })
        .value(move || Some(config.with(|c| c.size_per_page().to_string()).into()))
        .on_change(Some(SyncCallbackProp::new(
            move |value: Option<SharedString>| {
                if let Some(size) = value.and_then(|s| s.parse::<f64>().ok()) {
                    let c = config.get_untracked();
                    // The option's owner is disposed when Selector closes its popup.
                    owner.run(|| {
                        spawn(async move {
                            if let Some(handler) = &c.on_page_size_change
                                && let Err(error) = handler.call(size).await
                            {
                                eprintln!("Table onPageSizeChange: {error}");
                                return;
                            }
                            c.change(1.);
                        })
                    });
                }
            },
        )))
}

pub(super) fn controls(
    config: Memo<Option<UseTablePaginationConfig>>,
    side: TablePaginationPosition,
) -> impl IntoElement {
    when(
        move || config.with(|c| c.as_ref().is_some_and(|c| c.shows(side))),
        move || {
            let initial = config.get_untracked().expect("visible pagination");
            let config = computed(move || config.get().unwrap_or_else(|| initial.clone()));
            let variant = computed(move || config.with(|c| c.variant.unwrap_or_default()));
            view()
                .role(AccessibilityRole::Navigation)
                .label(move || config.with(|c| c.name(side)))
                .text_color(theme::foreground)
                .flex_row()
                .items_center()
                .gap(px(4.))
                .style_with(move |s| {
                    match config.with(|c| c.align.unwrap_or(TableColumnAlign::Center)) {
                        TableColumnAlign::Start => s.justify_start(),
                        TableColumnAlign::Center => s.justify_center(),
                        TableColumnAlign::End => s.justify_end(),
                    }
                })
                .when(side == TablePaginationPosition::Above, |s| s.mb(px(8.)))
                .when(side == TablePaginationPosition::Below, |s| s.mt(px(8.)))
                .child(when(
                    move || {
                        config.with(|c| c.page_size_options.as_ref().is_some_and(|o| !o.is_empty()))
                    },
                    move || size_selector(config),
                ))
                .child(arrow(config, false))
                .child(dynamic(move || match variant.get() {
                    TablePaginationVariant::Pages => numbered(config).into_element(),
                    TablePaginationVariant::Dots => dots(config).into_element(),
                    TablePaginationVariant::Compact => text(move || {
                        config.with(|c| c.total().map(|_| c.page_text(c.page)).unwrap_or_default())
                    })
                    .into_element(),
                    TablePaginationVariant::Count => text(move || {
                        config.with(|c| {
                            c.total_items
                                .map(|total| {
                                    let start = (c.page - 1.) * c.size_per_page() + 1.;
                                    let end = (c.page * c.size_per_page()).min(total);
                                    if local("en", "zh") == "zh" {
                                        format!("{start}–{end}，共 {total}")
                                    } else {
                                        format!("{start}–{end} of {total}")
                                    }
                                })
                                .unwrap_or_default()
                        })
                    })
                    .into_element(),
                    TablePaginationVariant::None => view().hidden().into_element(),
                }))
                .child(arrow(config, true))
        },
    )
}
