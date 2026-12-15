// Copyright (c) Meta Platforms, Inc. and affiliates.
// Stepper SVG fallback from Astryx 0.7.18 Icon/defaultIcons.tsx at
// d63c24970f9ab1dc5e3024a7123ec7edee2a0f11.
//
// MIT License
//
// Copyright (c) 2026 Meta Platforms, Inc.
//
// Permission is hereby granted, free of charge, to any person obtaining a copy
// of this software and associated documentation files (the "Software"), to deal
// in the Software without restriction, including without limitation the rights
// to use, copy, modify, merge, publish, distribute, sublicense, and/or sell
// copies of the Software, and to permit persons to whom the Software is
// furnished to do so, subject to the following conditions:
//
// The above copyright notice and this permission notice shall be included in all
// copies or substantial portions of the Software.
//
// THE SOFTWARE IS PROVIDED "AS IS", WITHOUT WARRANTY OF ANY KIND, EXPRESS OR
// IMPLIED, INCLUDING BUT NOT LIMITED TO THE WARRANTIES OF MERCHANTABILITY,
// FITNESS FOR A PARTICULAR PURPOSE AND NONINFRINGEMENT. IN NO EVENT SHALL THE
// AUTHORS OR COPYRIGHT HOLDERS BE LIABLE FOR ANY CLAIM, DAMAGES OR OTHER
// LIABILITY, WHETHER IN AN ACTION OF CONTRACT, TORT OR OTHERWISE, ARISING FROM,
// OUT OF OR IN CONNECTION WITH THE SOFTWARE OR THE USE OR OTHER DEALINGS IN THE
// SOFTWARE.
//
use super::node_content::NodeContent;
use nsh_core::{
    NodeId,
    element::{ImageSrc, Svg},
    prelude::*,
};

/// Icon dimensions from the Astryx size scale.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PropEnum)]
pub enum IconSize {
    Xsm,
    Sm,
    #[default]
    Md,
    Lg,
}

impl IconSize {
    pub(crate) fn points(self) -> Points {
        px(match self {
            Self::Xsm => 12.,
            Self::Sm => 16.,
            Self::Md => 20.,
            Self::Lg => 24.,
        })
    }

    fn from_points(size: Points) -> Option<Self> {
        if (size.0 - 12.).abs() < f32::EPSILON {
            Some(Self::Xsm)
        } else if (size.0 - 16.).abs() < f32::EPSILON {
            Some(Self::Sm)
        } else if (size.0 - 20.).abs() < f32::EPSILON {
            Some(Self::Md)
        } else if (size.0 - 24.).abs() < f32::EPSILON {
            Some(Self::Lg)
        } else {
            None
        }
    }
}

/// Astryx Neutral icon foregrounds. Inherit follows the surrounding text.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PropEnum)]
pub enum IconColor {
    Primary,
    Secondary,
    Tertiary,
    Disabled,
    Accent,
    Info,
    Success,
    Error,
    Warning,
    #[default]
    Inherit,
    Blue,
    Red,
    Green,
    Gray,
    Cyan,
    Teal,
    Yellow,
    Orange,
    Pink,
    Purple,
}

impl IconColor {
    pub(crate) fn resolve(self) -> Option<AdaptiveColor> {
        let (token, light, dark) = match self {
            Self::Primary => return Some(crate::theme::foreground()),
            Self::Secondary | Self::Tertiary => return Some(crate::theme::icon_secondary()),
            Self::Disabled => return Some(crate::theme::text_disabled()),
            Self::Accent => return Some(crate::theme::accent()),
            Self::Info => ("astryx-icon-info", 0x0067ce, 0xa1caff),
            Self::Success => ("astryx-icon-success", 0x2f7d33, 0x90ca90),
            Self::Error => ("astryx-icon-error", 0xc0262c, 0xffaea7),
            Self::Warning => ("astryx-icon-warning", 0x836700, 0xeec448),
            Self::Inherit => return None,
            Self::Blue => ("astryx-icon-blue", 0x003978, 0x88bcff),
            Self::Red => ("astryx-icon-red", 0x76000c, 0xff9890),
            Self::Green => ("astryx-icon-green", 0x00490b, 0x90ca90),
            Self::Gray => ("astryx-icon-gray", 0x474747, 0x9e9e9e),
            Self::Cyan => ("astryx-icon-cyan", 0x004351, 0x71c7dd),
            Self::Teal => ("astryx-icon-teal", 0x00463d, 0x81c9bb),
            Self::Yellow => ("astryx-icon-yellow", 0x4b3900, 0xe2b623),
            Self::Orange => ("astryx-icon-orange", 0x622700, 0xff9e55),
            Self::Pink => ("astryx-icon-pink", 0x70003f, 0xfd92bd),
            Self::Purple => ("astryx-icon-purple", 0x5c0e6c, 0xe496f6),
        };
        Some(crate::theme::adaptive(
            token,
            AdaptiveColor::rgb(light, dark),
        ))
    }
}

#[doc(hidden)]
pub struct InheritedIconColor;

macro_rules! icon_color_handle {
    ($($handle:ident),+) => {$(
        impl nsh_core::element::IntoProp<Option<IconColor>, InheritedIconColor> for $handle<IconColor> {
            fn into_prop(self) -> Reactive<Option<IconColor>> {
                self.into_reactive().map(Some)
            }
        }
    )+};
}
icon_color_handle!(Signal, ReadSignal, Memo, Prop);
impl nsh_core::element::IntoProp<Option<IconColor>, InheritedIconColor> for Reactive<IconColor> {
    fn into_prop(self) -> Reactive<Option<IconColor>> {
        self.map(Some)
    }
}

/// A semantic icon name or caller-supplied SVG content.
#[derive(Clone, Debug, PartialEq)]
pub enum IconSource {
    Name(SharedString),
    Content(NodeContent),
}
impl Default for IconSource {
    fn default() -> Self {
        Self::Name(SharedString::default())
    }
}
impl nsh_core::element::JsValue for IconSource {
    fn ts_type(types: &mut nsh_core::element::TsTypes) -> String {
        format!("{} | JSX.Element", SharedString::ts_type(types))
    }
    fn from_js(
        value: nsh_core::element::JsIn<'_>,
    ) -> Result<Self, nsh_core::element::PropError> {
        if value.kind() == nsh_core::element::JsKind::String {
            return SharedString::from_js(value).map(Self::Name);
        }
        NodeContent::from_js(value).map(Self::Content)
    }
    fn to_js<'a>(
        &self,
        host: &'a dyn nsh_core::element::JsHost,
    ) -> Result<nsh_core::element::JsOwned<'a>, nsh_core::element::PropError> {
        match self {
            Self::Name(name) => name.to_js(host),
            Self::Content(content) => content.to_js(host),
        }
    }
}

#[derive(Clone, Debug, PartialEq, Props)]
pub struct IconProps {
    /// Neutral icon name, for example `chevronDown`, `info` or `close`, or an SVG component.
    #[prop(rename = "icon")]
    pub icon_source: Prop<IconSource>,
    /// Alternate theme glyph artwork, such as `filled`.
    pub variant: Prop<Option<SharedString>>,
    /// Defaults to the icon slot size or medium (20 points) outside a button.
    pub size: Prop<Option<IconSize>>,
    /// Defaults to the surrounding text color.
    pub color: Prop<Option<IconColor>>,
    /// Accessible name. Omit for decorative icons.
    pub label: Prop<Option<SharedString>>,
}

#[derive(Clone, Copy)]
pub(super) struct IconSlotSize(pub Memo<IconSize>);

#[derive(Clone, Debug, PartialEq, JsObject)]
#[doc(hidden)]
pub struct ThemeIconRequest {
    pub name: SharedString,
    pub size: IconSize,
    pub variant: Option<SharedString>,
}

#[derive(Clone, Copy)]
pub(crate) struct RowExpandRenderer {
    pub host: Memo<NodeId>,
    pub render: Prop<Option<crate::ContentRenderer<bool>>>,
}

#[derive(Clone, Copy)]
struct ThemeIconContext {
    host: Memo<NodeId>,
    custom_icons: Prop<Vec<SharedString>>,
    render_icon: Prop<Option<crate::ContentRenderer<ThemeIconRequest>>>,
}

#[derive(Clone, Copy)]
struct RestoredInheritance(Option<Memo<bool>>);

#[derive(Clone, Debug, PartialEq, Props)]
struct ComponentIconChildrenProps {
    children: Prop<Children>,
}

#[component]
fn ComponentIconChildren(props: ComponentIconChildrenProps) -> impl IntoElement {
    let outer = use_context::<RestoredInheritance>().and_then(|r| r.0);
    crate::theme::restore_icon_foreground_inheritance(outer);
    props.children
}

#[derive(Clone, Debug, PartialEq, Props)]
#[doc(hidden)]
pub struct ComponentIconProviderProps {
    #[prop(default)]
    pub custom_icons: Prop<Vec<SharedString>>,
    pub render_icon: Prop<Option<crate::ContentRenderer<ThemeIconRequest>>>,
    pub render_row_expand: Prop<Option<crate::ContentRenderer<bool>>>,
    pub children: Prop<Children>,
}

#[doc(hidden)]
#[component]
pub fn ComponentIconProvider(
    props: ComponentIconProviderProps,
    cx: Scope<NoEvent>,
) -> impl IntoElement {
    let outer_theme_icons = use_context::<ThemeIconContext>();
    let outer_row_expand = use_context::<RowExpandRenderer>();
    let outer_icon = crate::theme::icon_foreground_inheritance();
    // Theme replacement icons (renderIcon / renderRowExpand) execute under
    // ComponentIconProvider's JS host, always mounted inside an outer Icon or
    // TableDetail button that already established DOM text_color. Enable
    // icon-only inheritance on the provider host while restoring outer_icon for
    // regular children below.
    crate::theme::enable_icon_foreground_inheritance();
    provide_context(RestoredInheritance(outer_icon));
    let own_render_icon = props.render_icon;
    let own_render_row = props.render_row_expand;
    let own_custom_icons = props.custom_icons;
    let render_icon = Prop::bind(move || {
        own_render_icon
            .get()
            .or_else(|| outer_theme_icons.and_then(|ctx| ctx.render_icon.get()))
    });
    let custom_icons = Prop::bind(move || {
        if own_render_icon.get().is_some() {
            own_custom_icons.get()
        } else {
            outer_theme_icons
                .map(|ctx| ctx.custom_icons.get())
                .unwrap_or_default()
        }
    });
    let icon_host = computed(move || {
        if own_render_icon.get().is_some() {
            cx.__host()
        } else {
            outer_theme_icons
                .map(|ctx| ctx.host.get())
                .unwrap_or_else(|| cx.__host())
        }
    });
    let render_row_expand = Prop::bind(move || {
        own_render_row
            .get()
            .or_else(|| outer_row_expand.and_then(|ctx| ctx.render.get()))
    });
    let row_host = computed(move || {
        if own_render_row.get().is_some() {
            cx.__host()
        } else {
            outer_row_expand
                .map(|ctx| ctx.host.get())
                .unwrap_or_else(|| cx.__host())
        }
    });
    provide_context(ThemeIconContext {
        host: icon_host,
        custom_icons,
        render_icon,
    });
    provide_context(RowExpandRenderer {
        host: row_host,
        render: render_row_expand,
    });
    component_icon_children().child(props.children)
}

/// A named Neutral icon painted with the inherited text color.
impl IconElement {
    /// Set the icon from a semantic name or any prop producing one.
    pub fn icon<M>(
        self,
        name: impl nsh_core::element::IntoProp<SharedString, M>,
    ) -> Self {
        let source = name.into_prop().map(IconSource::Name);
        self.icon_source(Prop::from(source))
    }
}

#[component]
pub fn Icon(props: IconProps, cx: Scope<NoEvent>) -> impl IntoElement {
    let icon_id = cx.__host();
    let slot_size = use_context::<IconSlotSize>();
    let outer_surface = crate::theme::inherits_surface_foreground();
    let outer_icon = crate::theme::icon_foreground_inheritance();
    let theme_icons = use_context::<ThemeIconContext>();
    let size = move || {
        props
            .size
            .get()
            .or_else(|| slot_size.map(|slot| slot.0.get()))
            .unwrap_or_default()
    };
    let label = move || props.label.get().unwrap_or_default();
    dynamic(move || {
        let source = props.icon_source.get();
        let variant = props.variant.get();
        let current_size = size();
        let mut themed_custom = false;
        let artwork = match source {
            IconSource::Name(name) => {
                let themed = theme_icons.and_then(|ctx| {
                    ctx.custom_icons
                        .get()
                        .iter()
                        .any(|custom| custom == &name)
                        .then(|| ctx.render_icon.get().map(|render| (ctx.host.get(), render)))
                        .flatten()
                });
                if let Some((provider_host, render)) = themed {
                    themed_custom = true;
                    Some(render.render_snapshot(
                        provider_host,
                        format!("theme-icon:{icon_id}:{name}:{variant:?}:{current_size:?}"),
                        ThemeIconRequest {
                            name: name.clone(),
                            size: current_size,
                            variant: variant.clone(),
                        },
                    ))
                } else {
                    named_svg(&name).map(|svg| {
                        svg.size(relative(1.))
                            .accessibility_elements_hidden(true)
                            .into_element()
                    })
                }
            }
            IconSource::Content(content) => Some(
                view()
                    .size(relative(1.))
                    .accessibility_elements_hidden(true)
                    .child(content.render(icon_id, "icon-content"))
                    .into_element(),
            ),
        };
        artwork.map(|art| {
            let root = view()
                .flex_shrink_0()
                .items_center()
                .justify_center();
            let root = if themed_custom {
                root.min_w(move || size().points())
                    .min_h(move || size().points())
            } else {
                root.size(move || size().points())
            };
            root
                .style_with(move |style| match props.color.get() {
                    Some(IconColor::Inherit) => style,
                    Some(color) => match color.resolve() {
                        Some(resolved) => style.text_color(resolved),
                        None => style,
                    },
                    None if outer_surface || outer_icon.is_some_and(|flag| flag.get()) => style,
                    None => style.text_color(crate::theme::foreground()),
                })
                .accessibility_elements_hidden(move || label().is_empty())
                .role(move || {
                    if label().is_empty() {
                        AccessibilityRole::None
                    } else {
                        AccessibilityRole::Image
                    }
                })
                .label(label)
                .child(art)
        })
    })
}

pub(crate) fn render_icon(
    content: &NodeContent,
    host: NodeId,
    key: impl Into<String>,
    size: Points,
) -> AnyElement {
    match content {
        NodeContent::Text(name) => {
            if named_svg(name).is_none() {
                return dynamic(|| ());
            }
            if let Some(icon_size) = IconSize::from_points(size) {
                return icon()
                    .icon(name.clone())
                    .size(Some(icon_size))
                    .into_element();
            }
            named_svg(name)
                .expect("checked named icon")
                .size(size)
                .accessibility_elements_hidden(true)
                .into_element()
        }
        _ => content.render(host, key),
    }
}

// Astryx Neutral 0.7.18 names, mapped to lucide-static 1.67.0 artwork.
fn named_svg(name: &str) -> Option<Svg> {
    let markup = match name {
        "close" => include_str!("icons/x.svg"),
        "image" => include_str!("icons/image.svg"),
        "chevronDown" => include_str!("icons/chevron-down.svg"),
        "chevronLeft" => include_str!("icons/chevron-left.svg"),
        "chevronRight" => include_str!("icons/chevron-right.svg"),
        "chevronsLeft" => include_str!("icons/chevrons-left.svg"),
        "chevronsRight" => include_str!("icons/chevrons-right.svg"),
        "check" => include_str!("icons/check.svg"),
        "success" => include_str!("icons/check-circle.svg"),
        "error" => include_str!("icons/x-circle.svg"),
        "warning" => include_str!("icons/alert-triangle.svg"),
        "info" => include_str!("icons/info.svg"),
        "calendar" => include_str!("icons/calendar.svg"),
        "clock" => include_str!("icons/clock.svg"),
        "externalLink" => include_str!("icons/external-link.svg"),
        "menu" => include_str!("icons/menu.svg"),
        "moreHorizontal" => include_str!("icons/more-horizontal.svg"),
        "search" => include_str!("icons/search.svg"),
        "upload" => include_str!("icons/upload.svg"),
        "arrowUp" => include_str!("icons/arrow-up.svg"),
        "arrowDown" => include_str!("icons/arrow-down.svg"),
        "arrowsUpDown" => include_str!("icons/arrow-up-down.svg"),
        "funnel" => include_str!("icons/filter.svg"),
        "eyeSlash" => include_str!("icons/eye-off.svg"),
        "viewColumns" => include_str!("icons/columns.svg"),
        "copy" => include_str!("icons/copy.svg"),
        "checkDouble" => include_str!("icons/check-check.svg"),
        "wrench" => include_str!("icons/wrench.svg"),
        "stop" => include_str!("icons/square.svg"),
        "microphone" => include_str!("icons/mic.svg"),
        "drag" => include_str!("icons/grip-vertical.svg"),
        "undo" => include_str!("icons/undo-2.svg"),
        "redo" => include_str!("icons/redo-2.svg"),
        "star" => include_str!("icons/star.svg"),
        "bookmark" => include_str!("icons/bookmark.svg"),
        "notification" => include_str!("icons/bell.svg"),
        "tag" => include_str!("icons/tag.svg"),
        "download" => include_str!("icons/download.svg"),
        "share" => include_str!("icons/share-2.svg"),
        "delete" => include_str!("icons/trash-2.svg"),
        "rocket" => include_str!("icons/rocket.svg"),
        "book" => include_str!("icons/book-open.svg"),
        "code" => include_str!("icons/code.svg"),
        "shield" => include_str!("icons/shield.svg"),
        "edit" => include_str!("icons/pencil.svg"),
        "archive" => include_str!("icons/archive.svg"),
        "settings" => include_str!("icons/settings.svg"),
        "box" => include_str!("icons/box.svg"),
        "home" => include_str!("icons/house.svg"),
        "chart" => include_str!("icons/chart-no-axes-column.svg"),
        "document" => include_str!("icons/file-text.svg"),
        "users" => include_str!("icons/users.svg"),
        "scissors" | "cut" => include_str!("icons/scissors.svg"),
        "clipboard" | "paste" => include_str!("icons/clipboard.svg"),
        "arrowLeft" => include_str!("icons/arrow-left.svg"),
        "bookmarkFilled" => include_str!("icons/bookmark-filled.svg"),
        "speaker" | "volume" | "audio" => include_str!("icons/volume-2.svg"),
        "folder" => include_str!("icons/folder.svg"),
        "helpCircle" | "help" => include_str!("icons/help-circle.svg"),
        "userCircle" => include_str!("icons/circle-user.svg"),
        "apps" | "grid" | "layoutGrid" => include_str!("icons/layout-grid.svg"),
        "user" | "person" => include_str!("icons/user.svg"),
        "refresh" | "rotateCcw" => include_str!("icons/rotate-ccw.svg"),
        "thumbsUp" => include_str!("icons/thumbs-up.svg"),
        "thumbsDown" => include_str!("icons/thumbs-down.svg"),
        "numberInput:stepperUp" => {
            r#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" width="24" height="24" fill="none" stroke="currentColor" stroke-width="1.5" stroke-linecap="round" stroke-linejoin="round"><path d="M7.5 14.25l4.5-4.5 4.5 4.5" /></svg>"#
        }
        "numberInput:stepperDown" => {
            r#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" width="24" height="24" fill="none" stroke="currentColor" stroke-width="1.5" stroke-linecap="round" stroke-linejoin="round"><path d="M7.5 9.75l4.5 4.5 4.5-4.5" /></svg>"#
        }
        _ => return None,
    };
    Some(svg(ImageSrc::svg_markup(markup)).flex_shrink_0())
}
