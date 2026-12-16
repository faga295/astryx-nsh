use super::callback::UiCommand;
use crate::{CallbackProp, ContentRenderer, NodeContent};
use nsh_core::{
    element::{JsHost, JsIn, JsOwned, NodeRef, PropError, TsTypes},
    overlay::OverlayAnchor,
    prelude::*,
};
use std::{cell::Cell, rc::Rc};

const OUTSIDE_LISTBOX_WARNING: &str = "BaseTypeahead: A listbox menu renders a control outside the result list. The arrow keys cannot reach it: make it a result in the list instead.";

#[derive(Clone)]
struct CustomListboxMenuScope {
    warned: Rc<Cell<bool>>,
    in_list: bool,
    warn: Option<CallbackProp<SharedString>>,
}

pub(crate) fn warn_if_outside_custom_listbox() {
    if let Some(scope) = use_context::<CustomListboxMenuScope>()
        && !scope.in_list
        && !scope.warned.replace(true)
    {
        if let Some(warn) = scope.warn {
            let job = untracked(|| warn.call(SharedString::from(OUTSIDE_LISTBOX_WARNING)));
            spawn(async move {
                let _ = job.await;
            });
        } else {
            eprintln!("{OUTSIDE_LISTBOX_WARNING}");
        }
    }
}

/// Closes just the menu whose renderer received this callback.
#[derive(Clone, Debug, PartialEq)]
pub struct TypeaheadMenuClose(UiCommand<()>);
impl TypeaheadMenuClose {
    pub fn call(&self) {
        self.0.send(());
    }
}
impl JsValue for TypeaheadMenuClose {
    fn ts_type(_: &mut TsTypes) -> String {
        "() => void".into()
    }
    fn from_js(v: JsIn<'_>) -> Result<Self, PropError> {
        Err(v.expected("a close callback supplied by the typeahead"))
    }
    fn to_js<'a>(&self, host: &'a dyn JsHost) -> Result<JsOwned<'a>, PropError> {
        let action = self.clone();
        Ok(JsOwned::new(
            host,
            host.new_function(Box::new(move || action.call()))?,
        ))
    }
}

/// Values passed to the renderer of a dialog-role menu.
#[derive(Clone, Debug, PartialEq, JsObject)]
pub struct BaseTypeaheadDialogMenuInfo {
    pub query: SharedString,
    pub close: TypeaheadMenuClose,
}

#[derive(Clone, Debug, PartialEq, JsObject)]
pub struct TypeaheadDialogMenu {
    pub label: SharedString,
    pub render: ContentRenderer<BaseTypeaheadDialogMenuInfo>,
}

/// State of the result list supplied to a custom menu layout.
#[derive(Clone, Debug, PartialEq, JsObject)]
pub struct BaseTypeaheadListboxMenuInfo {
    pub listbox: NodeContent,
    pub query: SharedString,
    pub is_busy: bool,
    pub is_empty_search: bool,
    pub close: TypeaheadMenuClose,
}

/// A JS layout supplies the projection node. A Rust layout receives a native builder.
#[derive(Clone, Debug, PartialEq, JsObject)]
pub struct TypeaheadListboxMenu {
    pub render: ContentRenderer<BaseTypeaheadListboxMenuInfo>,
    pub listbox: Option<NodeContent>,
}

#[derive(Clone)]
struct ListContent(NodeContent);

#[derive(Clone, Debug, PartialEq, Props)]
pub struct TypeaheadResultListProps {}

/// The field's result list at the position chosen by a TSX menu renderer.
#[component]
pub fn TypeaheadResultList(
    _props: TypeaheadResultListProps,
    cx: Scope<NoEvent>,
) -> impl IntoElement {
    let list = use_context::<ListContent>();
    if let Some(mut scope) = use_context::<CustomListboxMenuScope>() {
        scope.in_list = true;
        provide_context(scope);
    }
    dynamic(move || {
        list.as_ref()
            .map(|content| content.0.render(cx.__host(), "menu:results"))
    })
}

#[derive(Clone, Debug, PartialEq)]
pub enum BaseTypeaheadMenu {
    Listbox,
    CustomListbox(TypeaheadListboxMenu),
    #[doc(hidden)]
    CustomListboxWarned(TypeaheadListboxMenu, CallbackProp<SharedString>),
    Dialog(TypeaheadDialogMenu),
}
impl JsValue for BaseTypeaheadMenu {
    fn ts_type(t: &mut TsTypes) -> String {
        t.declare("BaseTypeaheadMenu", |t| {
            let list = TypeaheadListboxMenu::ts_type(t);
            let dialog = TypeaheadDialogMenu::ts_type(t);
            format!("export type BaseTypeaheadMenu = {{ role: \"listbox\"; render?: undefined }} | ({{ role: \"listbox\"; listbox: JSX.Element }} & {list}) | ({{ role: \"dialog\" }} & {dialog});")
        })
    }
    fn from_js(v: JsIn<'_>) -> Result<Self, PropError> {
        match String::from_js(v.field("role")?.get())?.as_str() {
            "listbox" if !v.field("render")?.get().is_nullish() => {
                let layout = TypeaheadListboxMenu::from_js(v)?;
                if layout.listbox.is_none() {
                    return Err(v.expected(
                        "a listbox projection from astryx-nsh/Typeahead or astryx-nsh/Tokenizer",
                    ));
                }
                let warn = v.field("__warn")?;
                if !warn.get().is_nullish() {
                    Ok(Self::CustomListboxWarned(
                        layout,
                        CallbackProp::from_js(warn.get())?,
                    ))
                } else {
                    Ok(Self::CustomListbox(layout))
                }
            }
            "listbox" => Ok(Self::Listbox),
            "dialog" => TypeaheadDialogMenu::from_js(v).map(Self::Dialog),
            _ => Err(v.expected("a listbox or dialog menu")),
        }
    }
    fn to_js<'a>(&self, host: &'a dyn JsHost) -> Result<JsOwned<'a>, PropError> {
        let (value, role) = match self {
            Self::Listbox => (JsOwned::new(host, host.new_object()?), "listbox"),
            Self::CustomListbox(menu) | Self::CustomListboxWarned(menu, _) => {
                (menu.to_js(host)?, "listbox")
            }
            Self::Dialog(menu) => (menu.to_js(host)?, "dialog"),
        };
        host.set_field(
            value.get().raw(),
            "role",
            role.to_owned().to_js(host)?.into_raw(),
        )?;
        Ok(value)
    }
}

impl BaseTypeaheadMenu {
    pub(super) fn dialog(menu: Prop<Option<Self>>) -> Memo<Option<TypeaheadDialogMenu>> {
        computed(move || match menu.get() {
            Some(Self::Dialog(dialog)) => Some(dialog),
            _ => None,
        })
    }
}

pub(super) fn menu_surface<E: IntoElement>(
    menu: Prop<Option<BaseTypeaheadMenu>>,
    dialog: Memo<Option<TypeaheadDialogMenu>>,
    state: super::search_source::Suggestions,
    query: Signal<SharedString>,
    anchor: ElementRef,
    external_anchor: Option<Prop<Option<NodeRef>>>,
    anchor_width: Prop<Points>,
    menu_width: Prop<Option<f32>>,
    panel: ElementRef,
    opener: Stored<Option<ElementRef>>,
    return_to: impl Fn() -> ElementRef + Copy + 'static,
    host: nsh_core::NodeId,
    list: impl Fn() -> E + Copy + 'static,
    close: impl Fn() + Copy + 'static,
    open: impl Fn() -> bool + Copy + 'static,
) -> impl IntoElement {
    let target_for_return = move || {
        opener
            .get()
            .filter(|el| el.node().is_some())
            .unwrap_or_else(return_to)
    };
    let dismiss = move || {
        if panel.node().is_some() {
            let target = opener
                .replace(None)
                .filter(|el| el.node().is_some())
                .unwrap_or_else(return_to);
            target.focus_back(panel);
        }
        close();
    };
    let gutter = crate::SpacingStep::from(4.).points();
    let cap = move || {
        let insets = safe_area();
        px((window().width.0 - gutter.max(insets.left).0 - gutter.max(insets.right).0).max(0.))
    };
    let presence = crate::theme::LayerPresence::new(open, crate::theme::DURATION_EXIT, false);
    view().child(when(move || presence.rendered.get(), move || {
    let closing = move || presence.rendered.get() && !open();
    nsh_core::element::overlay()
        .closing(closing)
        .pointer_events(move || {
            if closing() {
                nsh_core::PointerEvents::None
            } else {
                nsh_core::PointerEvents::Auto
            }
        })
        .accessibility_elements_hidden(closing)
        .anchor_to(move || {
            external_anchor
                .and_then(|a| a.get())
                .map(|a| OverlayAnchor::Node(a.0))
                .or_else(|| anchor.node().map(OverlayAnchor::Node))
                .unwrap_or(OverlayAnchor::None)
        })
        .align(Align::Start)
        .margin(gutter)
        .offset(crate::SpacingStep::from(1.).points())
        .min_w(move || anchor_width.get().min(cap()))
        .max_w(cap)
        .w(move || {
            menu_width
                .get()
                .map_or(Length::Auto, |w| Length::from(px(w.max(0.)).min(cap())))
        })
        .style_with(move |s| {
            crate::theme::layer_enter_style(
                s,
                presence.entered.get(),
                crate::theme::LayerMotionPlacement::Below,
                super::field::effective_rtl(),
            )
        })
        .on_cancel(dismiss)
        .on_press_outside(move |_: &nsh_core::geometry::Point<Points>| close())
        .child(super::table::layer_content(move || {
            when(
                move || dialog.with(Option::is_some),
                move || {
                    target_for_return().focus_back_origin();
                    after_answer(move || panel.focus());
                    let action = TypeaheadMenuClose(UiCommand::new(move |()| dismiss()));
                    view()
                        .element_ref(&panel)
                        .role(AccessibilityRole::Dialog)
                        .focusable(true)
                        .label(move || {
                            dialog.with(|menu| {
                                menu.as_ref().map(|m| m.label.clone()).unwrap_or_default()
                            })
                        })
                        .p(px(8.))
                        .bg(crate::theme::surface)
                        .text_color(crate::theme::portal_foreground)
                        .rounded(crate::theme::radius_container)
                        .border_1()
                        .border_color(crate::theme::portal_border)
                        .shadow_lg()
                        .child(dynamic(move || {
                            dialog.get().map(|menu| {
                                menu.render.render_snapshot(
                                    host,
                                    "menu:dialog".into(),
                                    BaseTypeaheadDialogMenuInfo {
                                        query: query.get(),
                                        close: action.clone(),
                                    },
                                )
                            })
                        }))
                },
            )
            .otherwise(move || {
                let native = NodeContent::new(move || {
                    if let Some(mut scope) = use_context::<CustomListboxMenuScope>() {
                        scope.in_list = true;
                        provide_context(scope);
                    }
                    list()
                });
                provide_context(ListContent(native.clone()));
                let action = TypeaheadMenuClose(UiCommand::new(move |()| close()));
                let warned = Rc::new(Cell::new(false));
                dynamic(move || match menu.get() {
                    Some(BaseTypeaheadMenu::CustomListbox(layout)) => {
                        provide_context(CustomListboxMenuScope {
                            warned: warned.clone(),
                            in_list: false,
                            warn: None,
                        });
                        let listbox = layout.listbox.unwrap_or_else(|| native.clone());
                        layout.render.render_snapshot(
                            host,
                            "menu:listbox".into(),
                            BaseTypeaheadListboxMenuInfo {
                                listbox,
                                query: query.get(),
                                is_busy: state.loading(),
                                is_empty_search: state.is_empty_search(),
                                close: action.clone(),
                            },
                        )
                    }
                    Some(BaseTypeaheadMenu::CustomListboxWarned(layout, warn)) => {
                        provide_context(CustomListboxMenuScope {
                            warned: warned.clone(),
                            in_list: false,
                            warn: Some(warn),
                        });
                        let listbox = layout.listbox.unwrap_or_else(|| native.clone());
                        layout.render.render_snapshot(
                            host,
                            "menu:listbox".into(),
                            BaseTypeaheadListboxMenuInfo {
                                listbox,
                                query: query.get(),
                                is_busy: state.loading(),
                                is_empty_search: state.is_empty_search(),
                                close: action.clone(),
                            },
                        )
                    }
                    _ => native.render(host, "menu:results"),
                })
            })
        }))
    }))
}
