use super::{TablePlugin, TablePlugins, columns::InlineViewport};
use crate::{ContentRenderer, SyncCallbackProp};
use nsh_core::{NodeId, prelude::*};

/// The controlled batch and its mounted load command. Request ownership stays with the hook.
#[derive(Clone, Debug, PartialEq, JsObject)]
pub struct TableInfiniteScrollPlugin {
    pub scroll_marker: SharedString,
    pub has_more: bool,
    pub is_loading: bool,
    pub on_loading_unavailable: Option<SyncCallbackProp<SharedString>>,
    pub on_block_viewport_change: SyncCallbackProp<bool>,
    pub load_command: ContentRenderer<bool>,
}

#[derive(Clone, Copy)]
pub(super) struct Loading {
    plugin: Memo<Option<TableInfiniteScrollPlugin>>,
    pub marker: Memo<Option<SharedString>>,
    pub busy: Memo<bool>,
}

impl Loading {
    pub fn new(plugins: Prop<Option<TablePlugins>>, data: Memo<bool>) -> Self {
        let configured = computed(move || {
            plugins.with(|p| {
                p.as_ref()?.0.iter().rev().find_map(|(_, p)| match p {
                    TablePlugin::Infinite(p) => Some(p.clone()),
                    _ => None,
                })
            })
        });
        let reason = computed(move || {
            if !data.get() {
                return Some("Loading requires a data-driven Table.");
            }
            plugins.with(|p| {
                p.as_ref()?
                    .0
                    .iter()
                    .any(|(_, p)| {
                        matches!(
                            p,
                            TablePlugin::Grouped(_) | TablePlugin::Tree(_) | TablePlugin::Detail(_)
                        )
                    })
                    .then_some("Loading requires flat rows.")
            })
        });
        let diagnostic =
            computed(move || configured.with(|p| p.as_ref()?.on_loading_unavailable.clone()));
        effect(move || {
            if let (Some(reason), Some(notify)) = (reason.get(), diagnostic.get()) {
                let result = notify.call(reason.into());
                spawn(async move {
                    if let Err(error) = result.await {
                        eprintln!("Table loading diagnostic: {error}");
                    }
                });
            }
        });
        let plugin = computed(move || {
            if reason.get().is_none() {
                configured.get()
            } else {
                None
            }
        });
        Self {
            marker: computed(move || plugin.with(|p| p.as_ref().map(|p| p.scroll_marker.clone()))),
            busy: computed(move || {
                plugin.with(|p| p.as_ref().is_some_and(|p| p.has_more && p.is_loading))
            }),
            plugin,
        }
    }

    pub fn surface(
        self,
        host: NodeId,
        viewport: InlineViewport,
        bounded: Signal<bool>,
    ) -> impl IntoElement {
        let region = element_ref();
        let focused = signal(false);
        region.on_focus_in(move || focused.set(true));
        region.on_focus_out(move || focused.set(false));
        let available =
            computed(move || self.plugin.with(|p| p.as_ref().is_some_and(|p| p.has_more)));
        let renderer = computed(move || {
            self.plugin
                .with(|p| p.as_ref().map(|p| p.load_command.clone()))
        });
        let report = computed(move || {
            self.plugin
                .with(|p| p.as_ref().map(|p| p.on_block_viewport_change.clone()))
        });
        // Update the observer root independently of the mounted button. Moving
        // rendered JS content between hosts drops its keyboard focus on Web.
        effect(move || {
            if let Some(report) = report.get() {
                let reply = report.call(bounded.get());
                spawn(async move {
                    if let Err(error) = reply.await {
                        eprintln!("Table loading viewport: {error}");
                    }
                });
            }
        });
        effect(move || {
            if !available.get() && focused.get_untracked() {
                viewport.return_focus(region);
            }
        });
        when(
            move || available.get(),
            move || {
                view()
                    .element_ref(&region)
                    .style_with(move |style| viewport.command_style(style))
                    .child(dynamic(move || {
                        renderer.get().map(|r| {
                            r.render_value(host, "loadMore".into(), bounded.get_untracked())
                        })
                    }))
            },
        )
    }
}
