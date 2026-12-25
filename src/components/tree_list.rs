//! Keyed tree rows with separate focus, expansion and caller-owned selection.
use super::{chat::visible, collection_focus::{CollectionFocus, bind}, field::{effective_rtl, inline_row}};
use crate::{ButtonClickEvent, ButtonClickHandler, NodeContent, theme};
use nsh_core::{
    LayoutCurve, LayoutTransition, LineHeight, NodeId,
    element::{PropEnum, Style, deg},
    prelude::*,
    time::{Instant, now},
};
use std::{collections::HashMap, time::Duration};
use unicode_normalization::UnicodeNormalization;

#[derive(Debug, Clone, Copy, Default, PartialEq, PropEnum)]
pub enum TreeListDensity {
    Compact,
    #[default]
    Balanced,
    Spacious,
}
super::theme_variant::theme_variant!(
    TreeListVariant,
    TreeListVariantMap,
    LineGuides,
    LineGuides = "lineGuides",
    NoGuides = "noGuides",
);
#[derive(Debug, Clone, Default, PartialEq, JsObject)]
pub struct TreeListItemData {
    pub id: SharedString,
    pub label: NodeContent,
    pub description: Option<SharedString>,
    pub start_content: Option<NodeContent>,
    pub end_content: Option<NodeContent>,
    #[prop(default)]
    pub children: Vec<TreeListItemData>,
    pub on_click: Option<ButtonClickHandler>,
    pub href: Option<SharedString>,
    #[prop(default)]
    pub is_disabled: bool,
    #[prop(default)]
    pub is_selected: bool,
    #[prop(default)]
    pub is_expanded: bool,
    pub class_name: Option<SharedString>,
    #[prop(default)]
    pub style: Style,
}
impl TreeListItemData {
    pub fn new(id: impl Into<SharedString>, label: impl Into<NodeContent>) -> Self {
        Self {
            id: id.into(),
            label: label.into(),
            ..Default::default()
        }
    }
}
#[derive(Debug, Clone, PartialEq, Props)]
pub struct TreeListProps {
    /// Tree roots. Item ids must be unique across the tree.
    pub items: Prop<Vec<TreeListItemData>>,
    /// Vertical spacing of all rows.
    #[prop(default)]
    pub density: Prop<TreeListDensity>,
    /// Show hierarchy guides or use indentation alone.
    #[prop(default)]
    pub variant: Prop<TreeListVariant>,
    /// Heading displayed above the tree and used as its accessible name.
    pub header: Prop<Option<NodeContent>>,
    /// Accessible name when there is no header.
    pub accessibility_label: Prop<Option<SharedString>>,
    /// Animate the affected native layout subtree.
    pub animated_layout: Prop<Option<bool>>,
}
#[derive(Clone, Copy)]
struct Row {
    node: ElementRef,
    parent: Option<ElementRef>,
    name: Memo<SharedString>,
}
#[derive(Clone)]
struct Tree {
    focus: CollectionFocus,
    rows: Stored<Vec<Row>>,
    overrides: Signal<HashMap<SharedString, bool>>,
    expandable: Memo<bool>,
    props: TreeListProps,
    buffer: Stored<(String, Option<Instant>)>,
    host: NodeId,
}
impl Tree {
    fn focus_child(&self, parent: ElementRef) {
        let enabled = self.focus.enabled();
        if let Some(next) = enabled.into_iter().find(|n| {
            self.rows.with(|rows| {
                rows.iter()
                    .any(|r| r.node == *n && r.parent == Some(parent))
            })
        }) {
            self.focus.go(next);
        }
    }
    fn typeahead(&self, query: &str) {
        let rows = self.focus.enabled();
        let Some(at) = rows
            .iter()
            .position(|n| Some(*n) == self.focus.focused.get_untracked())
        else {
            return;
        };
        let start = usize::from(query.chars().count() == 1);
        let folded = fold_label(query);
        if folded.is_empty() {
            return;
        }
        let exact = exact_label(query);
        let marked = query
            .chars()
            .any(|c| fold_label(&c.to_string()) != c.to_lowercase().to_string())
            || query.nfd().any(|c| ('\u{0300}'..='\u{036f}').contains(&c));
        for strict in [true, false] {
            if strict && !marked {
                continue;
            }
            for offset in start..start + rows.len() {
                let node = rows[(at + offset) % rows.len()];
                let matches = self.rows.with(|items| {
                    items.iter().find(|r| r.node == node).is_some_and(|r| {
                        let name = r.name.get_untracked();
                        if strict {
                            exact_label(name.trim()).starts_with(&exact)
                        } else {
                            fold_label(name.trim()).starts_with(&folded)
                        }
                    })
                });
                if matches {
                    self.focus.go(node);
                    return;
                }
            }
        }
    }
    fn type_key(&self, key: &str) {
        let at = now();
        self.buffer.with(|(typed, last)| {
            if last.is_none_or(|t| at.duration_since(t) > Duration::from_millis(500))
                || typed
                    .chars()
                    .all(|c| fold_label(&c.to_string()) == fold_label(key))
            {
                typed.clear();
            }
            if typed.is_empty() && fold_label(key).is_empty() {
                return;
            }
            typed.push_str(key);
            *last = Some(at);
            self.typeahead(typed);
        });
    }
    fn bind_keys(&self) {
        let tree = self.clone();
        effect(move || {
            if tree.focus.focused.get().is_none() {
                return;
            }
            for (key, step) in [
                ("up", "previous"),
                ("down", "next"),
                ("home", "home"),
                ("end", "end"),
            ] {
                let focus = tree.focus.clone();
                bind(key, move || focus.step(step, false));
            }
            let typing = tree.clone();
            on_key_char(
                KeyOptions {
                    repeat: false,
                    ..Default::default()
                },
                move |chars| {
                    if !chars.is_empty() {
                        typing.type_key(chars);
                    }
                },
            );
        });
    }
}

fn fold_label(text: &str) -> String {
    text.nfd()
        .filter(|c| !('\u{0300}'..='\u{036f}').contains(c))
        .map(|c| match c {
            'đ' | 'Đ' => 'd',
            'ł' | 'Ł' => 'l',
            'ø' | 'Ø' => 'o',
            'ħ' | 'Ħ' => 'h',
            'ŧ' | 'Ŧ' => 't',
            'ƀ' | 'Ƀ' => 'b',
            'ı' => 'i',
            other => other,
        })
        .nfc()
        .collect::<String>()
        .to_lowercase()
}
fn exact_label(text: &str) -> String {
    text.nfc()
        .map(|c| match c {
            'I' => 'ı',
            'İ' => 'i',
            other => other,
        })
        .collect::<String>()
        .to_lowercase()
}

/// A tree of expandable rows with a single keyboard entry point.
#[component]
pub fn TreeList(props: TreeListProps, cx: Scope<NoEvent>) -> impl IntoElement {
    let tree = Tree {
        focus: CollectionFocus::new(),
        buffer: stored((String::new(), None)),
        rows: stored(Vec::new()),
        overrides: signal(HashMap::new()),
        expandable: computed(move || {
            props
                .items
                .with(|v| v.iter().any(|i| !i.children.is_empty()))
        }),
        props: props.clone(),
        host: cx.__host(),
    };
    tree.bind_keys();
    let header_ref = element_ref();
    let header_name = signal(SharedString::default());
    let refresh = move || {
        spawn(async move {
            header_name.set(header_ref.text_content().await.into());
        })
    };
    view()
        .child(when(
            move || props.header.get().as_ref().is_some_and(visible),
            move || {
                view().mb(px(8.)).child(NodeContent::place(
                    props.header,
                    cx.__host(),
                    "tree-header",
                    move |v| {
                        v.element_ref(&header_ref)
                            .on_layout(move |_: &Bounds<Points>| {
                                refresh();
                            })
                    },
                ))
            },
        ))
        .child(
            view()
                .role(AccessibilityRole::Tree)
                .optional_label(move || {
                    props
                        .header
                        .get()
                        .map(|v| {
                            let plain = v.plain_text();
                            if plain.is_empty() {
                                header_name.get()
                            } else {
                                plain.into()
                            }
                        })
                        .or_else(|| props.accessibility_label.get())
                })
                .child(branch(
                    tree,
                    computed(move || props.items.get()),
                    None,
                    Vec::new(),
                )),
        )
}

fn branch(
    tree: Tree,
    items: Memo<Vec<TreeListItemData>>,
    parent: Option<ElementRef>,
    ancestors: Vec<Memo<bool>>,
) -> AnyElement {
    let set_size = computed(move || items.with(Vec::len));
    each(
        move || items.get(),
        |item| item.id.clone(),
        move |data, index| {
            let last = computed(move || index.get() + 1 == set_size.get());
            row(
                tree.clone(),
                data,
                parent,
                ancestors.clone(),
                last,
                index,
                set_size,
            )
        },
    )
}
fn row(
    tree: Tree,
    data: ReadSignal<TreeListItemData>,
    parent: Option<ElementRef>,
    ancestors: Vec<Memo<bool>>,
    last: Memo<bool>,
    index: ReadSignal<usize>,
    set_size: Memo<usize>,
) -> View {
    let selected = computed(move || data.with(|i| i.is_selected));
    let disabled = computed(move || data.with(|i| i.is_disabled));
    let folder = computed(move || data.with(|i| !i.children.is_empty()));
    let id = data.with_untracked(|i| i.id.clone());
    let key = stored(id.clone());
    let expanded = computed(move || {
        key.with(|k| tree.overrides.with(|v| v.get(k).copied()))
            .unwrap_or_else(|| data.with(|i| i.is_expanded))
    });
    let label_ref = element_ref();
    let rich_name = signal(SharedString::default());
    let name = computed(move || {
        let plain = data.with(|i| i.label.plain_text());
        if plain.is_empty() {
            rich_name.get()
        } else {
            plain.into()
        }
    });
    let refresh = move || {
        spawn(async move {
            rich_name.set(label_ref.text_content().await.into());
        })
    };
    let node = tree.focus.register(selected, disabled);
    tree.rows.with(|rows| rows.push(Row { node, parent, name }));
    cleanup(move || {
        tree.rows.try_with(|rows| rows.retain(|r| r.node != node));
    });
    let subtree = element_ref();
    let descendants = element_ref();
    let focus_within = signal(false);
    descendants.on_focus_in(move || focus_within.set(true));
    descendants.on_focus_out(move || focus_within.set(false));
    let restore = tree.focus.clone();
    let toggle = move || {
        if !folder.get_untracked() || disabled.get_untracked() {
            return;
        }
        let animate = tree
            .props
            .animated_layout
            .get_untracked()
            .unwrap_or_else(|| {
                matches!(
                    nsh_core::element::idiom(),
                    nsh_core::platform::Idiom::Phone | nsh_core::platform::Idiom::Pad
                )
            });
        if animate && !reduce_motion() {
            subtree.animate_layout(LayoutTransition::new(LayoutCurve::EaseInEaseOut, 180.));
        }
        let next = !expanded.get_untracked();
        tree.overrides.update(|v| {
            v.insert(key.with(|k| k.clone()), next);
        });
    };
    let keys = tree.clone();
    effect(move || {
        if keys.focus.focused.get() != Some(node) {
            return;
        }
        let rtl = effective_rtl();
        let right = keys.clone();
        bind(if rtl { "left" } else { "right" }, move || {
            if folder.get_untracked() {
                if expanded.get_untracked() {
                    right.focus_child(node)
                } else {
                    toggle()
                }
            }
        });
        let left = keys.focus.clone();
        bind(if rtl { "right" } else { "left" }, move || {
            if folder.get_untracked() && expanded.get_untracked() {
                toggle()
            } else if let Some(p) = parent
                && left.enabled().contains(&p)
            {
                left.go(p);
            }
        });
    });
    let depth = ancestors.len();
    let mut child_ancestors = ancestors.clone();
    child_ancestors.push(last);
    let children = tree.clone();
    let group = tree.focus.clone();
    let activate = move |press: &PressEvent, label: bool| {
        if disabled.get_untracked() {
            return;
        }
        group.take(node);
        let item = data.get_untracked();
        if let Some(href) = &item.href
            && (label || press.clicks == 0)
        {
            if nsh_core::open_url::check_url(href).is_ok() {
                drop(open_url(href.to_string()));
            }
        } else if let Some(handler) = item.on_click {
            let event = ButtonClickEvent::new(*press);
            let handled = event.dispatch_to(&handler);
            spawn(async move {
                let _ = handled.await;
            });
        } else if folder.get_untracked() {
            toggle();
        } else if let Some(href) = item.href
            && nsh_core::open_url::check_url(&href).is_ok()
        {
            drop(open_url(href.to_string()));
        }
    };
    let row_focus = tree.focus.clone();
    let toggle_button = when(
        move || folder.get(),
        move || {
            view()
                .w(px(16.))
                .h(px(16.))
                .items_center()
                .justify_center()
                .rounded(theme::radius_inner())
                .role(AccessibilityRole::Button)
                .label("Toggle children")
                .disabled(disabled)
                .focusable(false)
                .style_when(move || !disabled.get(), |s| s.cursor_pointer())
                .on_press({
                    let focus = row_focus.clone();
                    move || {
                        focus.take(node);
                        toggle();
                    }
                })
                .child(
                    crate::icon("chevronRight")
                        .size(crate::IconSize::Sm)
                        .color(crate::IconColor::Secondary)
                        .style_with(move |s| {
                            let s = theme::transition_transform(s, theme::MotionSpec::FAST);
                            let open = expanded.get();
                            let rtl = effective_rtl();
                            let angle = if open {
                                if rtl { -90. } else { 90. }
                            } else {
                                0.
                            };
                            let s = s.rotate(deg(angle));
                            if rtl { s.scale_x(-1.0) } else { s }
                        }),
                )
        },
    );
    let content = move |field: fn(&TreeListItemData) -> Option<NodeContent>,
                        suffix: &'static str| {
        let slot = format!("tree:{}:{suffix}", id);
        let value = computed(move || data.with(field));
        dynamic(move || value.get().map(|c| c.render(tree.host, &slot)))
    };
    let label_action = activate.clone();
    let item = tree
        .focus
        .row(node)
        .role(AccessibilityRole::TreeItem)
        .label(move || name.get())
        .optional_accessibility_description(move || data.with(|i| i.description.clone()))
        .accessibility_level((depth + 1) as u32)
        .disabled(disabled)
        .accessibility_state(move || AccessibilityState {
            disabled: disabled.get(),
            selected: selected.get(),
            expanded: folder.get().then(|| expanded.get()),
            ..Default::default()
        })
        .on_press(move |press: &PressEvent| activate(press, false));
    let fill = move || {
        if selected.get() {
            theme::accent_muted()
        } else {
            AdaptiveColor::TRANSPARENT
        }
    };
    let interactive_row = move || {
        folder.get() || data.with(|i| i.on_click.is_some() || i.href.is_some())
    };
    let desc_color = move || {
        if selected.get() {
            theme::secondary_foreground_elevated()
        } else {
            theme::secondary_foreground()
        }
    };
    let row = view()
        .style_with(|s| inline_row(s, effective_rtl()))
        .items_center()
        .gap(px(8.))
        .rounded(theme::radius_element())
        .my(px(1.))
        .style_with(move |s| {
            let start = 8.
                + 16. * depth as f32
                + if !folder.get() && tree.expandable.get() {
                    24.
                } else {
                    0.
                };
            if effective_rtl() {
                s.pl(px(8.)).pr(px(start))
            } else {
                s.pl(px(start)).pr(px(8.))
            }
        })
        .py(move || {
            px(match tree.props.density.get() {
                TreeListDensity::Compact => 4.,
                TreeListDensity::Balanced => 8.,
                TreeListDensity::Spacious => 12.,
            })
        })
        .bg(fill)
        .style_with(|s| theme::transition_colors(s, theme::MotionSpec::FAST))
        .style_when(move || !disabled.get() && interactive_row(), |s| s.cursor_pointer())
        .hover(move |s| {
            s.bg(move || {
                if !disabled.get() && interactive_row() {
                    theme::button_hover(fill())
                } else {
                    fill()
                }
            })
        })
        .disabled_style(|s| s.opacity(0.5))
        .text_color(theme::foreground)
        .app_class(move || data.with(|i| i.class_name.clone()))
        .inline_style(move || data.with(|i| i.style.clone()))
        .child(when(
            move || tree.props.variant.get() != TreeListVariant::NoGuides,
            move || guides(&ancestors, last),
        ))
        .child(toggle_button)
        .child(content(|i| i.start_content.clone(), "start"))
        .child(
            view()
                .flex_1()
                .min_w(px(0.))
                .role(move || {
                    data.with(|i| {
                        if i.href.is_some() {
                            AccessibilityRole::Link
                        } else if i.on_click.is_some() {
                            AccessibilityRole::Button
                        } else {
                            AccessibilityRole::None
                        }
                    })
                })
                .optional_label(move || {
                    data.with(|i| (i.href.is_some() || i.on_click.is_some()).then(|| name.get()))
                })
                .optional_accessibility_description(move || data.with(|i| i.description.clone()))
                .__link_href(move || {
                    data.with(|i| {
                        i.href
                            .clone()
                            .filter(|url| !i.is_disabled && super::valid_destination(url))
                    })
                })
                .focusable(false)
                .disabled(disabled)
                .style_when(move || !disabled.get() && interactive_row(), |s| s.cursor_pointer())
                .on_press(move |p: &PressEvent| label_action(p, true))
                .child(
                    view()
                        .element_ref(&label_ref)
                        .style_with(move |s| {
                            s.font_weight(if selected.get() {
                                FontWeight::SEMIBOLD
                            } else {
                                FontWeight::NORMAL
                            })
                        })
                        .style_when(effective_rtl, |s| s.items_end())
                        .on_layout(move |_: &Bounds<Points>| {
                            refresh();
                        })
                        .child(content(|i| Some(i.label.clone()), "label")),
                )
                .child(dynamic(move || {
                    data.with(|i| i.description.clone()).map(|d| {
                        text(d)
                            .text_size(px(12.))
                            .line_height(LineHeight::Points(px(20.)))
                            .text_color(desc_color)
                    })
                })),
        )
        .child(content(|i| i.end_content.clone(), "end"));
    let child_rows = computed(move || data.with(|i| i.children.clone()));
    let item = item.child(dynamic(move || {
        let pos = index.get() + 1;
        let size = set_size.get();
        view()
            .size(px(0.))
            .invisible()
            .pointer_events(PointerEvents::None)
            .accessibility_elements_hidden(true)
            .test_id(&format!("astryx-tree-item:{pos}:{size}"))
    }));
    item.child(view().element_ref(&subtree).child(row).child(when(
        move || {
            let visible = folder.get() && expanded.get();
            if !visible && focus_within.get_untracked() && !disabled.get_untracked() {
                restore.go(node);
                after_answer(move || node.focus());
            }
            visible
        },
        move || {
            view()
                .element_ref(&descendants)
                .role(AccessibilityRole::Group)
                .child(branch(
                    children.clone(),
                    child_rows,
                    Some(node),
                    child_ancestors.clone(),
                ))
        },
    )))
}

fn guides(ancestors: &[Memo<bool>], last: Memo<bool>) -> View {
    let _ = last;
    let mut guides = view()
        .absolute()
        .inset_0()
        .pointer_events(PointerEvents::None)
        .accessibility_elements_hidden(true);
    let guide_color = theme::adaptive(
        "astryx-border-emphasized",
        AdaptiveColor::rgb(0xd4d4d4, 0x525252),
    );
    for (level, _ancestor) in ancestors.iter().copied().enumerate() {
        let current = level + 1 == ancestors.len();
        let next_ancestor = ancestors.get(level + 1).copied();
        let line = view()
            .absolute()
            .style_with(move |s| {
                if effective_rtl() {
                    s.right(px(15. + level as f32 * 16.))
                } else {
                    s.left(px(15. + level as f32 * 16.))
                }
            })
            .top(px(0.))
            .w(px(1.))
            .bg(guide_color);
        if current {
            guides = guides.child(line.bottom(px(0.)));
        } else {
            guides = guides.child(
                line.bottom(px(0.))
                    .style_when(move || next_ancestor.is_some_and(|next| next.get()), |s| s.hidden()),
            );
        }
    }
    guides
}
