use std::collections::HashSet;

use super::column_settings::ColumnSettingsConfig;
use crate::components::{
    js_method::{bind_method, invoke},
    node_content::RetainedJsValue,
};
use nsh_core::{
    element::{Instance, JsHost, JsIn, JsOwned, PropError, Ret, TsTypes},
    prelude::*,
};

enum ConfiguredColumns {
    All,
    AlwaysVisible,
}

impl ConfiguredColumns {
    fn keys(self, config: JsIn<'_>) -> Result<Vec<String>, PropError> {
        let columns = config.field("columns")?;
        let columns = columns.get();
        let count = columns
            .array_len()?
            .ok_or_else(|| columns.expected("an array of column options"))?;
        let mut keys = Vec::new();
        for index in 0..count {
            let column = columns.index(index)?;
            if matches!(self, Self::AlwaysVisible)
                && column.get().field("isAlwaysVisible")?.get().as_bool() != Some(true)
            {
                continue;
            }
            keys.push(<String as JsValue>::from_js(
                column.get().field("key")?.get(),
            )?);
        }
        Ok(keys)
    }
}

fn active_keys(config: JsIn<'_>) -> Result<Vec<String>, PropError> {
    Vec::<String>::from_js(config.field("activeColumnKeys")?.get())
}

fn toggleable(config: JsIn<'_>, key: &str) -> Result<bool, PropError> {
    Ok(!ConfiguredColumns::AlwaysVisible
        .keys(config)?
        .iter()
        .any(|k| k == key))
}

pub struct CurrentColumnKeys(RetainedJsValue);

impl Ret for CurrentColumnKeys {
    fn ts_type(_: &mut TsTypes) -> String {
        "ReadonlyArray<string>".into()
    }

    fn into_js<'a>(self, host: &'a dyn JsHost) -> Result<JsOwned<'a>, PropError> {
        self.0.to_js(host)?.get().field("activeColumnKeys")
    }
}

/// Read the current controlled config synchronously on the calling JS host.
pub struct ReadConfig<T> {
    config: RetainedJsValue,
    read: Box<dyn FnOnce(JsIn<'_>) -> Result<T, PropError>>,
}

impl<T: Ret> Ret for ReadConfig<T> {
    fn ts_type(t: &mut TsTypes) -> String {
        T::ts_type(t)
    }
    fn into_js<'a>(self, host: &'a dyn JsHost) -> Result<JsOwned<'a>, PropError> {
        let config = self.config.to_js(host)?;
        (self.read)(config.get())?.into_js(host)
    }
}

#[class(interface)]
pub struct ColumnSettingsActions(RetainedJsValue);

impl ColumnSettingsActions {
    fn read<T>(
        &self,
        read: impl FnOnce(JsIn<'_>) -> Result<T, PropError> + 'static,
    ) -> ReadConfig<T> {
        ReadConfig {
            config: self.0.clone(),
            read: Box::new(read),
        }
    }

    fn change(
        &self,
        next: impl FnOnce(JsIn<'_>) -> Result<Option<Vec<String>>, PropError> + 'static,
    ) -> ReadConfig<()> {
        self.read(move |config| {
            if let Some(keys) = next(config)? {
                invoke(
                    config,
                    "onChangeActiveColumnKeys",
                    vec![keys.to_js(config.host())?],
                )?;
            }
            Ok(())
        })
    }
}

#[class]
impl ColumnSettingsActions {
    pub fn keys(&self) -> CurrentColumnKeys {
        CurrentColumnKeys(self.0.clone())
    }
    pub fn is_column_active(&self, key: String) -> ReadConfig<bool> {
        self.read(move |c| Ok(active_keys(c)?.contains(&key)))
    }
    pub fn is_column_toggleable(&self, key: String) -> ReadConfig<bool> {
        self.read(move |c| toggleable(c, &key))
    }
    pub fn toggle_column(&self, key: String) -> ReadConfig<()> {
        self.change(move |c| {
            if !toggleable(c, &key)? {
                return Ok(None);
            }
            let mut keys = active_keys(c)?;
            if keys.contains(&key) {
                keys.retain(|k| k != &key);
            } else {
                keys.push(key);
            }
            Ok(Some(keys))
        })
    }
    pub fn show_all_columns(&self) -> ReadConfig<()> {
        self.change(|c| ConfiguredColumns::All.keys(c).map(Some))
    }
    pub fn reset_to_default(&self) -> ReadConfig<()> {
        self.change(|c| {
            let defaults = c.field("defaultColumnKeys")?;
            if defaults.get().is_nullish() {
                ConfiguredColumns::All.keys(c).map(Some)
            } else {
                Vec::<String>::from_js(defaults.get()).map(Some)
            }
        })
    }
    pub fn set_active_column_keys(&self, keys: Vec<String>) -> ReadConfig<()> {
        self.change(move |c| {
            let required = ConfiguredColumns::AlwaysVisible.keys(c)?;
            let mut seen = HashSet::new();
            Ok(Some(
                keys.into_iter()
                    .chain(required)
                    .filter(|k| seen.insert(k.clone()))
                    .collect(),
            ))
        })
    }
}

pub struct ColumnSettingsState(pub ColumnSettingsConfig);

impl Ret for ColumnSettingsState {
    fn ts_type(t: &mut TsTypes) -> String {
        t.declare("UseTableColumnSettingsStateConfig", |_| "export type UseTableColumnSettingsStateConfig<Key extends string = string> = UseTableColumnSettingsConfig<Key>;".into());
        t.declare("useTableColumnSettingsState", |_| "export declare function useTableColumnSettingsState<Key extends string = string>(config: UseTableColumnSettingsStateConfig<Key>): UseTableColumnSettingsStateReturn<Key>;".into());
        t.declare("UseTableColumnSettingsStateReturn", |_| "export interface UseTableColumnSettingsStateReturn<Key extends string = string> { columnSettingsConfig: UseTableColumnSettingsStateConfig<Key>; activeColumnKeys: ReadonlyArray<Key>; toggleColumn: (key: Key) => void; isColumnActive: (key: Key) => boolean; isColumnToggleable: (key: Key) => boolean; showAllColumns: () => void; resetToDefault: () => void; setActiveColumnKeys: (keys: string[]) => void }".into())
    }
    fn into_js<'a>(self, host: &'a dyn JsHost) -> Result<JsOwned<'a>, PropError> {
        let config = self.0.0;
        let state = JsOwned::new(host, host.new_object()?);
        host.set_field(
            state.get().raw(),
            "columnSettingsConfig",
            config.to_js(host)?.into_raw(),
        )?;
        let actions = Instance::new(ColumnSettingsActions(config));
        let bound = |name| bind_method(actions.clone().into_js(host)?, name);
        let descriptor = JsOwned::new(host, host.new_object()?);
        host.set_field(descriptor.get().raw(), "get", bound("keys")?.into_raw())?;
        host.set_field(descriptor.get().raw(), "enumerable", host.new_bool(true))?;
        host.set_field(descriptor.get().raw(), "configurable", host.new_bool(true))?;
        let object = state.get().field("constructor")?;
        let state = invoke(
            object.get(),
            "defineProperty",
            vec![
                state,
                "activeColumnKeys".to_string().to_js(host)?,
                descriptor,
            ],
        )?;
        for name in [
            "toggleColumn",
            "isColumnActive",
            "isColumnToggleable",
            "showAllColumns",
            "resetToDefault",
            "setActiveColumnKeys",
        ] {
            host.set_field(state.get().raw(), name, bound(name)?.into_raw())?;
        }
        Ok(state)
    }
}
