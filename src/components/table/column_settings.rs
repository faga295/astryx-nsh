use super::TableColumnSettingsPlugin;
use crate::components::{
    js_method::{bind_method, invoke},
    node_content::{RetainedJsValue, retain_js_value},
};
use nsh_core::{
    element::{Arg, Instance, JsHost, JsIn, JsKind, JsOwned, PropError, Ret, TsTypes},
    prelude::*,
};

/// Keep the caller's controlled configuration and read it on each transform.
#[class(interface)]
pub struct ColumnSettingsTransform(RetainedJsValue);

impl Arg for ColumnSettingsConfig {
    fn ts_type(t: &mut TsTypes) -> String {
        t.declare("ColumnSettingsOption", |_| "export interface ColumnSettingsOption<Key extends string = string> { key: Key; label: string; isAlwaysVisible?: boolean; group?: string }".into());
        t.declare("useTableColumnSettings", |_| "export declare function useTableColumnSettings<T extends Record<string, unknown>, Key extends string = string>(config: UseTableColumnSettingsConfig<Key>): TableColumnSettingsTransform;".into());
        t.declare("UseTableColumnSettingsConfig", |_| "export interface UseTableColumnSettingsConfig<Key extends string = string> { columns: ReadonlyArray<ColumnSettingsOption<Key>>; activeColumnKeys: ReadonlyArray<Key>; onChangeActiveColumnKeys: (keys: ReadonlyArray<Key>) => void; defaultColumnKeys?: ReadonlyArray<Key> }".into())
    }
    fn from_js(v: JsIn<'_>) -> Result<Self, PropError> {
        Ok(Self(retain_js_value(v)?))
    }
}
pub struct ColumnSettingsConfig(pub(super) RetainedJsValue);

#[class]
impl ColumnSettingsTransform {
    /// The current visible column keys in the caller's chosen order.
    pub fn keys(&self) -> VisibleKeys {
        VisibleKeys(self.0.clone())
    }

    /// Bind this config to one mounted table.
    pub fn bind_column_settings(
        &self,
        target: Instance<ColumnSettingsTarget>,
    ) -> ColumnSettingsObserver {
        ColumnSettingsObserver {
            config: self.0.clone(),
            target,
        }
    }

    /// Filter the supplied columns while preserving each surviving object.
    pub fn transform_columns(&self, columns: RetainedJsValue) -> VisibleColumns {
        VisibleColumns {
            config: self.0.clone(),
            columns,
        }
    }
}

pub struct VisibleKeys(RetainedJsValue);
impl Ret for VisibleKeys {
    fn ts_type(_: &mut TsTypes) -> String {
        "string[]".into()
    }
    fn into_js<'a>(self, host: &'a dyn JsHost) -> Result<JsOwned<'a>, PropError> {
        let config = self.0.to_js(host)?;
        let keys = config.get().field("activeColumnKeys")?;
        invoke(keys.get(), "slice", vec![])
    }
}

pub struct VisibleColumns {
    config: RetainedJsValue,
    columns: RetainedJsValue,
}
impl Ret for VisibleColumns {
    fn ts_type(_: &mut TsTypes) -> String {
        "{key: string}[]".into()
    }
    fn into_js<'a>(self, host: &'a dyn JsHost) -> Result<JsOwned<'a>, PropError> {
        let config = self.config.to_js(host)?;
        let settings = <TableColumnSettingsPlugin as JsValue>::from_js(config.get())?;
        let columns = self.columns.to_js(host)?;
        let columns = columns.get();
        let count = columns
            .array_len()?
            .ok_or_else(|| columns.expected("an array of columns"))?;
        let mut selected = Vec::with_capacity(count);
        for i in 0..count {
            let column = columns.index(i)?;
            if column.get().kind() == JsKind::Undefined {
                continue;
            }
            let key = column.get().field("key")?;
            selected.push((<SharedString as JsValue>::from_js(key.get())?, column));
        }
        settings.order_by_key(&mut selected, |(key, _)| key);
        let values = selected
            .into_iter()
            .map(|(_, value)| value.into_raw())
            .collect();
        Ok(JsOwned::new(host, host.new_array(values)?))
    }
}

pub struct SettingsPlugin(pub ColumnSettingsConfig);
impl Ret for SettingsPlugin {
    fn ts_type(t: &mut TsTypes) -> String {
        <TableColumnSettingsPlugin as JsValue>::ts_type(t);
        t.declare("TableColumnSettingsTransform", |_| "export interface TableColumnSettingsTransform extends TableColumnSettingsPlugin { transformColumns<C extends {key: string}>(columns: readonly C[]): C[] }".into())
    }
    fn into_js<'a>(self, host: &'a dyn JsHost) -> Result<JsOwned<'a>, PropError> {
        let instance = Instance::new(ColumnSettingsTransform(self.0.0));
        let bound = |name| bind_method(instance.clone().into_js(host)?, name);
        let plugin = JsOwned::new(host, host.new_object()?);
        host.set_field(
            plugin.get().raw(),
            "transformColumns",
            bound("transformColumns")?.into_raw(),
        )?;
        let descriptors = JsOwned::new(host, host.new_object()?);
        let binding = JsOwned::new(host, host.new_object()?);
        host.set_field(
            binding.get().raw(),
            "value",
            bound("bindColumnSettings")?.into_raw(),
        )?;
        host.set_field(
            descriptors.get().raw(),
            "bindColumnSettings",
            binding.into_raw(),
        )?;
        let keys = JsOwned::new(host, host.new_object()?);
        host.set_field(keys.get().raw(), "get", bound("keys")?.into_raw())?;
        host.set_field(keys.get().raw(), "enumerable", host.new_bool(true))?;
        host.set_field(descriptors.get().raw(), "activeColumnKeys", keys.into_raw())?;
        let object = plugin.get().field("constructor")?;
        invoke(object.get(), "defineProperties", vec![plugin, descriptors])
    }
}

type ColumnKeysTarget = super::binding::TableBinding<ColumnSettingsTarget>;

#[class(interface)]
pub struct ColumnSettingsTarget(crate::components::callback::UiCommand<TableColumnSettingsPlugin>);

#[class]
impl ColumnSettingsTarget {
    /// Apply the keys read in this table's mounted JS observation.
    pub fn update(&self, config: TableColumnSettingsPlugin) {
        self.0.send(config);
    }
}

pub struct ColumnSettingsObserver {
    config: RetainedJsValue,
    target: Instance<ColumnSettingsTarget>,
}

impl Ret for ColumnSettingsObserver {
    fn ts_type(_: &mut TsTypes) -> String {
        "() => void".into()
    }
    fn into_js<'a>(self, host: &'a dyn JsHost) -> Result<JsOwned<'a>, PropError> {
        // NSH observes functions returned by a mounted JSX renderer. Decoding the
        // bound config in update reads activeColumnKeys inside that observation.
        let target = self.target.into_js(host)?;
        let method = target.get().field("update")?;
        invoke(method.get(), "bind", vec![target, self.config.to_js(host)?])
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct LiveColumnSettings {
    original: RetainedJsValue,
    initial: TableColumnSettingsPlugin,
    bind_column_settings: crate::ContentRenderer<ColumnKeysTarget>,
}

impl JsValue for LiveColumnSettings {
    fn ts_type(t: &mut TsTypes) -> String {
        <SettingsPlugin as Ret>::ts_type(t)
    }
    fn from_js(value: JsIn<'_>) -> Result<Self, PropError> {
        Ok(Self {
            original: retain_js_value(value)?,
            initial: <TableColumnSettingsPlugin as JsValue>::from_js(value)?,
            bind_column_settings: JsValue::from_js(value.field("bindColumnSettings")?.get())?,
        })
    }
    fn to_js<'a>(&self, host: &'a dyn JsHost) -> Result<JsOwned<'a>, PropError> {
        self.original.to_js(host)
    }
}

impl LiveColumnSettings {
    pub(super) fn initial(&self) -> super::TablePlugin {
        super::TablePlugin::ColumnSettings(self.initial.clone())
    }

    pub(super) fn observe(
        &self,
        host: nsh_core::NodeId,
        key: &str,
        state: Signal<super::TablePlugin>,
    ) -> AnyElement {
        let target =
            ColumnSettingsTarget(crate::components::callback::UiCommand::new(move |next| {
                state.set(super::TablePlugin::ColumnSettings(next));
            }));
        self.bind_column_settings.render_value(
            host,
            format!("settings:{key}"),
            super::binding::TableBinding(Instance::new(target)),
        )
    }
}
