use super::{TableColumn, TablePlugin, TablePlugins, detail, selection};
use crate::{
    SyncCallbackProp,
    components::node_content::{RetainedJsValue, retain_js_value},
};
use nsh_core::element::{JsHost, JsIn, JsOwned, PropError, TsTypes};
use nsh_core::prelude::*;

/// The current column definitions passed between native and JavaScript plugins.
#[derive(Clone, Debug, PartialEq)]
pub struct TablePluginColumns {
    items: Vec<(TableColumn, Option<RetainedJsValue>)>,
    array: Option<RetainedJsValue>,
}

impl From<Vec<TableColumn>> for TablePluginColumns {
    fn from(columns: Vec<TableColumn>) -> Self {
        Self {
            items: columns.into_iter().map(|c| (c, None)).collect(),
            array: None,
        }
    }
}

impl From<TablePluginColumns> for Vec<TableColumn> {
    fn from(batch: TablePluginColumns) -> Self {
        batch.items.into_iter().map(|(column, _)| column).collect()
    }
}

impl JsValue for TablePluginColumns {
    fn ts_type(t: &mut TsTypes) -> String {
        Vec::<TableColumn>::ts_type(t)
    }
    fn from_js(v: JsIn<'_>) -> Result<Self, PropError> {
        let count = v
            .array_len()?
            .ok_or_else(|| v.expected("an array of table columns"))?;
        let mut items = Vec::with_capacity(count);
        for index in 0..count {
            let item = v.index(index)?;
            items.push((
                TableColumn::from_js(item.get())?,
                Some(retain_js_value(item.get())?),
            ));
        }
        Ok(Self {
            items,
            array: Some(retain_js_value(v)?),
        })
    }
    fn to_js<'a>(&self, host: &'a dyn JsHost) -> Result<JsOwned<'a>, PropError> {
        if let Some(array) = &self.array {
            return array.to_js(host);
        }
        let values = self
            .items
            .iter()
            .map(|(col, original)| match original {
                Some(value) => value.to_js(host),
                None => col.to_js(host),
            })
            .collect::<Result<Vec<_>, _>>()?;
        let raw = values.into_iter().map(JsOwned::into_raw).collect();
        Ok(JsOwned::new(host, host.new_array(raw)?))
    }
}

#[derive(Clone, Debug, PartialEq, JsObject)]
pub struct TableColumnTransformPlugin {
    pub transform_columns: SyncCallbackProp<TablePluginColumns, TablePluginColumns>,
}

fn apply_builtin(plugin: &TablePlugin, columns: &mut TablePluginColumns) {
    let extra = match plugin {
        TablePlugin::Detail(_) => (detail::column(), None),
        TablePlugin::RowStatus(status) => (status.column(), None),
        TablePlugin::RowIndex(index) => (index.row_index.column(), None),
        TablePlugin::ScriptRowIndex(index) => {
            (index.definition.clone(), Some(index.column.clone()))
        }
        TablePlugin::Selection(_) => (selection::column(), None),
        TablePlugin::ColumnSettings(settings) => {
            columns.array = None;
            settings.apply(&mut columns.items);
            return;
        }
        _ => return,
    };
    columns.array = None;
    columns.items.insert(0, extra);
}

fn finish(
    mut columns: TablePluginColumns,
    plugins: TablePlugins,
) -> (Vec<TableColumn>, TablePlugins) {
    for (column, original) in &mut columns.items {
        if column.key.as_ref() == super::row_index::KEY && plugins.0.iter().any(|(_, plugin)| {
            matches!(plugin, TablePlugin::ScriptRowIndex(index) if original.as_ref() == Some(&index.column))
        }) {
            column.render_cell = None;
        }
    }
    (columns.into(), plugins)
}

/// Publish the complete column sequence and the plugins that produced it together.
/// Script callbacks run on the JS host. Replacing a pipeline cancels its pending result.
pub(super) fn resolve(
    input: Memo<TablePluginColumns>,
    layout: Memo<TablePlugins>,
    has_data: Memo<bool>,
) -> Signal<(Vec<TableColumn>, TablePlugins)> {
    let installed = signal((Vec::new(), TablePlugins::default()));
    effect(move || {
        if !has_data.get() {
            return;
        }
        let plugins = layout.get();
        let mut columns = input.get();
        if plugins.0.is_empty() {
            installed.set((columns.into(), plugins));
            return;
        }
        let first_script = plugins
            .0
            .iter()
            .position(|(_, p)| matches!(p, TablePlugin::ColumnTransform(_)));
        let split = first_script.unwrap_or(plugins.0.len());
        for (_, plugin) in &plugins.0[..split] {
            apply_builtin(plugin, &mut columns);
        }
        if first_script.is_none() {
            installed.set((columns.into(), plugins));
            return;
        }
        let task = spawn(async move {
            for (name, plugin) in &plugins.0[split..] {
                if let TablePlugin::ColumnTransform(transform) = plugin {
                    match transform.transform_columns.call(columns).await {
                        Ok(next) => columns = next,
                        Err(error) => {
                            eprintln!("Table plugin {name} transformColumns failed: {error}");
                            return;
                        }
                    }
                } else {
                    apply_builtin(plugin, &mut columns);
                }
            }
            installed.set(finish(columns, plugins));
        });
        cleanup(move || task.cancel());
    });
    installed
}
