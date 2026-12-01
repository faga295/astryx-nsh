//! Render-prop access to the owning native component context from TSX.
use super::{
    app_shell::use_app_shell_mobile,
    callback::UiCommand,
    tab_list::{TabListLayout, TabListPattern, TabListSize, use_tab_list_context},
};
use nsh_core::{
    element::{Arg, Class, Instance, JsHost, JsIn, JsOwned, PropError, Ret, TsTypes},
    prelude::*,
};

/// A snapshot returned to an NSH renderer as a registered class instance.
#[derive(Clone, Debug, PartialEq)]
pub struct ContextSnapshot<T>(pub T);
impl<T: Class + Clone> JsValue for ContextSnapshot<T> {
    fn ts_type(types: &mut TsTypes) -> String {
        types.class(T::DEF)
    }
    fn from_js(v: JsIn<'_>) -> Result<Self, PropError> {
        <Instance<T> as Arg>::from_js(v).map(|v| Self(v.with(Clone::clone)))
    }
    fn to_js<'a>(&self, host: &'a dyn JsHost) -> Result<JsOwned<'a>, PropError> {
        Instance::new(self.0.clone()).into_js(host)
    }
}

/// Mobile navigation state and commands for the active shell.
#[class(interface)]
#[derive(Debug, Clone, PartialEq)]
pub struct AppShellMobileContextValue {
    mobile: bool,
    open: bool,
    enabled: bool,
    auto: bool,
    drawer: Option<SharedString>,
    command: UiCommand<Option<bool>>,
}
#[class]
impl AppShellMobileContextValue {
    /// Whether the window is below the configured breakpoint.
    #[getter]
    pub fn is_mobile(&self) -> bool {
        self.mobile
    }
    /// Whether the drawer has been requested open.
    #[getter]
    pub fn is_mobile_nav_open(&self) -> bool {
        self.open
    }
    /// Whether the shell manages mobile navigation.
    #[getter]
    pub fn is_mobile_nav_enabled(&self) -> bool {
        self.enabled
    }
    /// Whether the shell supplies its own toggle.
    #[getter]
    pub fn has_auto_toggle(&self) -> bool {
        self.auto
    }
    /// The id of the drawer controlled by this shell.
    #[getter]
    pub fn mobile_nav_id(&self) -> Option<SharedString> {
        self.drawer.clone()
    }
    /// Request that the drawer opens.
    pub fn open_mobile_nav(&self) {
        self.command.send(Some(true))
    }
    /// Request that the drawer closes.
    pub fn close_mobile_nav(&self) {
        self.command.send(Some(false))
    }
    /// Request the opposite opening state.
    pub fn toggle_mobile_nav(&self) {
        self.command.send(None)
    }
}
type MobileContextRenderer = crate::ContentRenderer<ContextSnapshot<AppShellMobileContextValue>>;

#[derive(Clone, Debug, PartialEq, Props)]
pub struct AppShellMobileContextProps {
    /// Render a control with the nearest shell’s current navigation state.
    pub children: Prop<Option<MobileContextRenderer>>,
}
/// Access shell navigation state and commands from a TSX render function.
#[component]
pub fn AppShellMobileContext(
    props: AppShellMobileContextProps,
    cx: Scope<NoEvent>,
) -> impl IntoElement {
    let state = use_app_shell_mobile();
    let command = UiCommand::new(move |value| match value {
        Some(true) => state.open_mobile_nav(),
        Some(false) => state.close_mobile_nav(),
        None => state.toggle_mobile_nav(),
    });
    dynamic(move || {
        let id = state.mobile_nav_id.get();
        props.children.get().map(|render| {
            render.render(
                cx.__host(),
                "mobile-state".into(),
                ContextSnapshot(AppShellMobileContextValue {
                    mobile: state.is_mobile.get(),
                    open: state.is_mobile_nav_open.get(),
                    enabled: state.is_mobile_nav_enabled.get(),
                    auto: state.has_auto_toggle.get(),
                    drawer: (!id.is_empty()).then_some(id),
                    command: command.clone(),
                }),
            )
        })
    })
}

/// Current selection and presentation of the containing tab strip.
#[class(interface)]
#[derive(Debug, Clone, PartialEq)]
pub struct TabListState {
    selected: SharedString,
    tab_size: TabListSize,
    tab_layout: TabListLayout,
    tab_pattern: TabListPattern,
    change: UiCommand<SharedString>,
}
#[class]
impl TabListState {
    /// The controlled value.
    #[getter]
    pub fn value(&self) -> SharedString {
        self.selected.clone()
    }
    /// The size of tabs in the strip.
    #[getter]
    pub fn size(&self) -> TabListSize {
        self.tab_size
    }
    /// The distribution of space in the strip.
    #[getter]
    pub fn layout(&self) -> TabListLayout {
        self.tab_layout
    }
    /// The navigation or panel selection pattern.
    #[getter]
    pub fn pattern(&self) -> TabListPattern {
        self.tab_pattern
    }
    /// Request a new controlled selection.
    pub fn on_change(&self, value: SharedString) {
        self.change.send(value);
    }
}
type TabContextRenderer = crate::ContentRenderer<ContextSnapshot<TabListState>>;

#[derive(Clone, Debug, PartialEq, Props)]
pub struct TabListContextProps {
    /// Render content with the owning strip’s selection and actions.
    pub children: Prop<Option<TabContextRenderer>>,
}
/// Access the containing tab strip from a TSX render function.
#[component]
pub fn TabListContext(props: TabListContextProps, cx: Scope<NoEvent>) -> impl IntoElement {
    let state = use_tab_list_context();
    let select = state.clone();
    let change = UiCommand::new(move |value: SharedString| select.on_change(value));
    dynamic(move || {
        props.children.get().map(|render| {
            render.render(
                cx.__host(),
                "tab-state".into(),
                ContextSnapshot(TabListState {
                    selected: state.value.get(),
                    tab_size: state.size.get(),
                    tab_layout: state.layout.get(),
                    tab_pattern: state.pattern.get(),
                    change: change.clone(),
                }),
            )
        })
    })
}
