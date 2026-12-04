use super::{DEFAULT_MIN_COLUMN_WIDTH, TableColumn, TableColumnWidth, TableWidthType};
use nsh_core::prelude::SharedString;
use std::collections::HashMap;

pub const DEFAULT_FLEXIBLE_COLUMN_MIN_WIDTH: f32 = 60.;

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum ResolvedColumnSize {
    Pixels(f64),
    Percent(f64),
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ResolvedColumnWidth {
    pub width: Option<ResolvedColumnSize>,
    pub min_width: f64,
}

#[derive(Clone, Debug, PartialEq)]
pub struct ResolvedColumnWidths {
    pub columns: HashMap<SharedString, ResolvedColumnWidth>,
    pub table_min_width: f64,
}

pub(super) fn minimum(width: Option<&TableColumnWidth>) -> f64 {
    match width {
        None => DEFAULT_FLEXIBLE_COLUMN_MIN_WIDTH.into(),
        Some(w) if w.r#type == TableWidthType::Pixel => f64::from(w.value),
        Some(w) => w.min_width.unwrap_or(DEFAULT_MIN_COLUMN_WIDTH).into(),
    }
}

pub(super) struct ColumnSpace {
    units: f64,
    pixels: f64,
    flexible: f64,
}

impl ColumnSpace {
    pub fn new(columns: &[TableColumn]) -> Self {
        let mut units = 0.;
        let mut pixels = 0.;
        for column in columns {
            match &column.width {
                Some(w) if w.r#type == TableWidthType::Pixel => pixels += f64::from(w.value),
                w => units += w.as_ref().map_or(1., |w| f64::from(w.value)),
            }
        }
        let mut flexible: f64 = 0.;
        if units > 0. {
            for column in columns {
                let width = column.width.as_ref();
                if !width.is_some_and(|w| w.r#type == TableWidthType::Pixel) {
                    let weight = width.map_or(1., |w| f64::from(w.value));
                    flexible = flexible.max(minimum(width) * units / weight);
                }
            }
        }
        Self {
            units,
            pixels,
            flexible,
        }
    }

    pub fn floor(&self, width: Option<&TableColumnWidth>) -> f64 {
        match width {
            Some(w) if w.r#type == TableWidthType::Pixel => f64::from(w.value),
            w if self.units > 0. => {
                w.map_or(1., |w| f64::from(w.value)) / self.units * self.flexible
            }
            w => minimum(w),
        }
    }
}

/// Resolve the shared minimum table width and each header's fixed or percentage width.
pub fn resolve_column_widths(columns: &[TableColumn]) -> ResolvedColumnWidths {
    let plan = ColumnSpace::new(columns);
    let widths = columns
        .iter()
        .map(|column| {
            let w = column.width.as_ref();
            let width = match w {
                Some(w) if w.r#type == TableWidthType::Pixel => {
                    Some(ResolvedColumnSize::Pixels(w.value.into()))
                }
                w if plan.units > 0. => Some(ResolvedColumnSize::Percent(
                    w.map_or(1., |w| f64::from(w.value)) / plan.units * 100.,
                )),
                _ => None,
            };
            (
                column.key.clone(),
                ResolvedColumnWidth {
                    width,
                    min_width: minimum(w),
                },
            )
        })
        .collect();
    ResolvedColumnWidths {
        columns: widths,
        table_min_width: plan.pixels + plan.flexible,
    }
}
