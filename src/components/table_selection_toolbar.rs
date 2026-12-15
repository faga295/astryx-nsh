use super::field::local;
use crate::{
    ButtonClickHandler, ButtonSize, ButtonVariant, CallbackProp, ContentRenderer, NodeContent,
    SectionEdge, SectionVariant, SpacingStep,
};
use nsh_core::{
    element::{JsHost, JsIn, JsOwned, PropError, TsTypes, announce_for_accessibility},
    geometry::Axis,
    prelude::*,
};

/// The complete owner-controlled selection, including rows outside the current table view.
#[derive(Clone, Debug, PartialEq)]
pub struct TableSelectionState {
    pub selected_count: u32,
    pub has_selection: bool,
    pub clear_selection: CallbackProp,
}

impl Default for TableSelectionState {
    fn default() -> Self {
        Self {
            selected_count: 0,
            has_selection: false,
            clear_selection: CallbackProp::sync(|()| {}),
        }
    }
}

impl JsValue for TableSelectionState {
    fn ts_type(t: &mut TsTypes) -> String {
        t.declare("TableSelectionState", |_| "export interface TableSelectionState { readonly selectedKeys?: ReadonlySet<string>; readonly selectedCount: number; readonly hasSelection: boolean; clearSelection: () => void; }".into())
    }
    fn from_js(v: JsIn<'_>) -> Result<Self, PropError> {
        Ok(Self {
            selected_count: u32::from_js(v.field("selectedCount")?.get())?,
            has_selection: bool::from_js(v.field("hasSelection")?.get())?,
            clear_selection: CallbackProp::from_js(v.field("clearSelection")?.get())?,
        })
    }
    fn to_js<'a>(&self, h: &'a dyn JsHost) -> Result<JsOwned<'a>, PropError> {
        let object = JsOwned::new(h, h.new_object()?);
        for (key, v) in [
            ("selectedCount", self.selected_count.to_js(h)?),
            ("hasSelection", self.has_selection.to_js(h)?),
            ("clearSelection", self.clear_selection.to_js(h)?),
        ] {
            h.set_field(object.get().raw(), key, v.into_raw())?;
        }
        Ok(object)
    }
}

#[derive(Clone, Debug, PartialEq, Props)]
pub struct TableSelectionToolbarProps {
    pub selection: Prop<TableSelectionState>,
    pub label: Prop<Option<SharedString>>,
    pub clear_label: Prop<Option<SharedString>>,
    pub render_selection_label: Prop<Option<ContentRenderer<u32>>>,
    pub start_content: Prop<Option<NodeContent>>,
    pub center_content: Prop<Option<NodeContent>>,
    #[prop(default=Axis::Horizontal)]
    pub orientation: Prop<Axis>,
    #[prop(default=ButtonSize::Sm)]
    pub size: Prop<ButtonSize>,
    #[prop(default=SpacingStep::from(1.))]
    pub gap: Prop<SpacingStep>,
    #[prop(default=SectionVariant::Muted)]
    pub variant: Prop<SectionVariant>,
    #[prop(default)]
    pub dividers: Prop<Vec<SectionEdge>>,
}
/// Display bulk actions and clear the caller's complete selection in one command.
#[component]
pub fn TableSelectionToolbar(
    props: TableSelectionToolbarProps,
    cx: Scope<NoEvent>,
) -> impl IntoElement {
    let clear = ButtonClickHandler::new(move |_| {
        let job = props.selection.get_untracked().clear_selection.call(());
        spawn(async move {
            if let Err(err) = job.await {
                eprintln!("TableSelectionToolbar clearSelection: {err}");
            }
        });
    });
    let host = cx.__host();
    let announced_count = stored(None::<u32>);
    let mounted = stored(false);
    effect(move || {
        let state = props.selection.get();
        let next = state.has_selection.then_some(state.selected_count);
        let previous = announced_count.replace(next);
        if !mounted.replace(true) {
            return;
        }
        if let Some(count) = next
            && previous != next
        {
            let label = if super::i18n::current_locale().as_str().split(['-', '_']).next().is_some_and(|lang| lang.eq_ignore_ascii_case("zh")) {
                format!("已选择 {count} 项")
            } else {
                format!("{count} selected")
            };
            announce_for_accessibility(label);
        }
    });
    when(
        move || props.selection.get().has_selection,
        move || {
            let clear = clear.clone();
            crate::toolbar()
                .label(move || {
                    props
                        .label
                        .get()
                        .unwrap_or_else(|| local("Bulk actions", "批量操作").into())
                })
                .start_content(NodeContent::forward_opt(props.start_content, host))
                .center_content(NodeContent::forward_opt(props.center_content, host))
                .size(move || Some(props.size.get()))
                .orientation(props.orientation)
                .gap(props.gap)
                .variant(props.variant)
                .dividers(props.dividers)
                .end_content(Some(NodeContent::List(vec![
                    NodeContent::new(move || -> AnyElement {
                        let count = props.selection.get().selected_count;
                        if let Some(renderer) = props.render_selection_label.get() {
                            renderer.render_value(cx.__host(), "selectionLabel".into(), count)
                        } else {
                            text(if super::i18n::current_locale().as_str().split(['-', '_']).next().is_some_and(|lang| lang.eq_ignore_ascii_case("zh")) {
                                format!("已选择 {count} 项")
                            } else {
                                format!("{count} selected")
                            })
                            .text_size(px(14.))
                            .line_height(nsh_core::LineHeight::Points(px(20.)))
                            .text_color(crate::theme::foreground())
                            .into_element()
                        }
                    }),
                    NodeContent::new(move || {
                        crate::button(move || {
                            props
                                .clear_label
                                .get()
                                .unwrap_or_else(|| local("Unselect All", "取消全选").into())
                        })
                        .variant(ButtonVariant::Ghost)
                        .click_handler(Some(clear.clone()))
                    }),
                ])))
        },
    )
}
