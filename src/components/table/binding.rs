use super::{TablePlugin, TablePlugins};
use nsh_core::element::{
    Arg, Class, Instance, JsHost, JsIn, JsOwned, JsValue, PropError, Ret, TsTypes,
};
use nsh_core::{NodeId, prelude::*};

/// A native binding passed as the argument of a TSX plugin renderer.
pub struct TableBinding<C: Class>(pub(super) Instance<C>);
impl<C: Class> Clone for TableBinding<C> {
    fn clone(&self) -> Self {
        Self(self.0.clone())
    }
}
impl<C: Class> std::fmt::Debug for TableBinding<C> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(C::DEF.name)
    }
}
impl<C: Class> PartialEq for TableBinding<C> {
    fn eq(&self, other: &Self) -> bool {
        self.0.ptr_eq(&other.0)
    }
}
impl<C: Class> JsValue for TableBinding<C> {
    fn ts_type(t: &mut TsTypes) -> String {
        t.class(C::DEF)
    }
    fn from_js(v: JsIn<'_>) -> Result<Self, PropError> {
        <Instance<C> as Arg>::from_js(v).map(Self)
    }
    fn to_js<'a>(&self, host: &'a dyn JsHost) -> Result<JsOwned<'a>, PropError> {
        self.0.clone().into_js(host)
    }
}

/// Observe each controlled plugin under its table's JS owner.
pub(super) fn install(
    source: Prop<Option<TablePlugins>>,
    host: NodeId,
) -> (Prop<Option<TablePlugins>>, AnyElement) {
    let sources = computed(move || {
        source.with(|plugins| {
            plugins
                .iter()
                .flat_map(|p| &p.0)
                .filter(|(_, plugin)| match plugin {
                    TablePlugin::LiveColumnSettings(_) => true,
                    TablePlugin::ScriptRowIndex(index) => index.bind.is_some(),
                    _ => false,
                })
                .cloned()
                .collect::<Vec<_>>()
        })
    });
    let active = signal(std::collections::HashMap::new());
    let observers = dynamic(move || {
        let mut bindings = std::collections::HashMap::new();
        let mut observers = Vec::new();
        for (key, plugin) in sources.get() {
            let state = signal(initial(&plugin));
            observers.push(match &plugin {
                TablePlugin::LiveColumnSettings(settings) => settings.observe(host, &key, state),
                TablePlugin::ScriptRowIndex(index) => index.observe(host, &key, state),
                _ => unreachable!("only controlled plugins have an observer"),
            });
            bindings.insert(key, (plugin, state));
        }
        active.set(bindings);
        (!observers.is_empty()).then(|| {
            view()
                .absolute()
                .size(px(0.))
                .invisible()
                .accessibility_elements_hidden(true)
                .pointer_events(PointerEvents::None)
                .children(observers)
        })
    });
    let installed = Prop::bind(move || {
        source.get().map(|mut plugins| {
            for (key, plugin) in &mut plugins.0 {
                let current = active.with(|bindings| {
                    bindings
                        .get(key)
                        .filter(|(original, _)| original == plugin)
                        .map(|(_, state)| state.get())
                });
                if let Some(current) = current {
                    *plugin = current;
                } else if let TablePlugin::LiveColumnSettings(settings) = plugin {
                    *plugin = settings.initial();
                }
            }
            plugins
        })
    });
    (installed, observers)
}

fn initial(plugin: &TablePlugin) -> TablePlugin {
    match plugin {
        TablePlugin::LiveColumnSettings(settings) => settings.initial(),
        plugin => plugin.clone(),
    }
}
