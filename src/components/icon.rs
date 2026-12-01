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
    fn points(self) -> Points {
        px(match self {
            Self::Xsm => 12.,
            Self::Sm => 16.,
            Self::Md => 20.,
            Self::Lg => 24.,
        })
    }
}

#[derive(Clone, Debug, PartialEq, Props)]
pub struct IconProps {
    /// Neutral icon name, for example `chevronDown`, `info` or `close`.
    pub icon: Prop<SharedString>,
    /// Defaults to medium (20 points).
    #[prop(default)]
    pub size: Prop<IconSize>,
    /// Accessible name. Omit for decorative icons.
    pub label: Prop<Option<SharedString>>,
}

/// A named Neutral icon painted with the inherited text color.
#[component]
pub fn Icon(props: IconProps) -> impl IntoElement {
    let label = move || props.label.get().unwrap_or_default();
    dynamic(move || {
        named_svg(&props.icon.get()).map(|svg| {
            view()
                .size(move || props.size.get().points())
                .flex_shrink_0()
                .accessibility_elements_hidden(move || label().is_empty())
                .role(move || {
                    if label().is_empty() {
                        AccessibilityRole::None
                    } else {
                        AccessibilityRole::Image
                    }
                })
                .label(label)
                .child(svg.size(relative(1.)).accessibility_elements_hidden(true))
        })
    })
}

/// Dedicated icon slots resolve string names and otherwise preserve caller content.
pub(crate) fn render_icon(
    content: &NodeContent,
    host: NodeId,
    key: impl Into<String>,
    size: Points,
) -> AnyElement {
    match content {
        NodeContent::Text(name) => match named_svg(name) {
            Some(svg) => svg
                .size(size)
                .accessibility_elements_hidden(true)
                .into_element(),
            None => dynamic(|| ()),
        },
        _ => content.render(host, key),
    }
}

// Astryx Neutral 0.7.18 names, mapped to lucide-static 1.67.0 artwork.
fn named_svg(name: &str) -> Option<Svg> {
    let markup = match name {
        "close" => include_str!("icons/x.svg"),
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
        "numberInput:stepperDown" => {
            r#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" width="24" height="24" fill="none" stroke="currentColor" stroke-width="1.5" stroke-linecap="round" stroke-linejoin="round"><path d="M7.5 9.75l4.5 4.5 4.5-4.5" /></svg>"#
        }
        _ => return None,
    };
    Some(svg(ImageSrc::svg_markup(markup)).flex_shrink_0())
}
