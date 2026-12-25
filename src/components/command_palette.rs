mod context;
mod input;
mod item_mouse;
pub use input::*;
pub use item_mouse::CommandPaletteItemMouseEvent;
mod parts;
mod search;
pub use context::{
    CommandPaletteActions, CommandPaletteOption, CommandPaletteSnapshot, PaletteObserver,
};
pub use parts::*;

use super::{field::local, interaction, search_source::Suggestions};
use crate::{
    CodeBlockLength, NodeContent, PairRenderer, SearchSource, SearchableItem, theme,
};
use nsh_core::prelude::*;

#[derive(Clone, Debug, PartialEq, Props)]
pub struct CommandPaletteProps {
    pub is_open: Prop<bool>,
    #[prop(default)]
    pub is_inline: Prop<bool>,
    pub search_source: Prop<SearchSource>,
    #[doc(hidden)]
    #[prop(default, rename = "__externalSourceLifetime")]
    pub external_source_lifetime: Prop<bool>,
    /// Native list identifier shared with TSX context consumers.
    pub context_list_id: Prop<Option<SharedString>>,
    /// Publish the state and actions of this instance to its TSX provider.
    pub on_context_change: Prop<Option<PaletteObserver>>,
    pub input: Prop<Option<NodeContent>>,
    pub footer: Prop<Option<NodeContent>>,
    pub render_item: Prop<Option<PairRenderer<SearchableItem, bool>>>,
    pub empty_search_text: Prop<Option<NodeContent>>,
    pub empty_bootstrap_text: Prop<Option<NodeContent>>,
    pub value: Prop<Option<SharedString>>,
    pub label: Prop<Option<SharedString>>,
    pub width: Prop<Option<CodeBlockLength>>,
    pub max_height: Prop<Option<CodeBlockLength>>,
}
#[derive(Clone, Debug, PartialEq, Event)]
pub enum CommandPaletteEvent {
    #[args(event)]
    OpenChange(bool),
    #[args(event)]
    ValueChange(SharedString),
}
#[derive(Clone, PartialEq)]
struct Highlight {
    id: SharedString,
    reveal: bool,
}

#[derive(Clone, Copy)]
struct Palette {
    query: Signal<SharedString>,
    rows: Memo<Vec<SearchableItem>>,
    active: Memo<Option<usize>>,
    highlighted: Signal<Option<Highlight>>,
    refs: Signal<Vec<ElementRef>>,
    list: ElementRef,
    open: Prop<bool>,
    inline: Prop<bool>,
    search: Suggestions,
    closed_clear: Signal<bool>,
    committed: Signal<(SharedString, Vec<SearchableItem>)>,
    message: Signal<String>,
    source: Prop<SearchSource>,
    own: Signal<SharedString>,
    value: Prop<Option<SharedString>>,
    cx: Scope<CommandPaletteEvent>,
}
impl Palette {
    fn selected(self) -> SharedString {
        self.value.get().unwrap_or_else(|| self.own.get())
    }
    fn set_query(self, term: SharedString) {
        self.closed_clear.set(false);
        self.query.set(term);
    }
    fn set_value(self, value: SharedString) {
        if self.value.get_untracked().is_none() {
            self.own.set(value.clone());
        }
        self.cx.emit(CommandPaletteEvent::ValueChange(value));
    }
    fn select(self, index: usize) {
        if let Some(id) = self
            .rows
            .with_untracked(|rows| rows.get(index).map(|row| row.id.clone()))
        {
            self.set_value(id);
            self.close();
        }
    }
    fn close(self) {
        self.closed_clear.set(true);
        self.committed.set(Default::default());
        self.message.set(String::new());
        self.query.set(SharedString::default());
        self.own.set(SharedString::default());
        self.highlighted.set(None);
        self.source.get_untracked().cancel();
        self.cx.emit(CommandPaletteEvent::OpenChange(false));
    }
    fn input_key(self, key: &str) {
        match key {
            "Enter" => {
                if let Some(index) = self.active.get_untracked() {
                    self.select(index);
                }
            }
            "Escape" => {
                if self.inline.get_untracked() {
                    self.close();
                }
            }
            "Tab" => self.highlight(None),
            "ArrowUp" | "ArrowDown" | "PageUp" | "PageDown" => {
                let len = self.rows.with_untracked(Vec::len);
                if len == 0 {
                    return;
                }
                let current = self.active.get_untracked().filter(|&i| i < len);
                let index = match key {
                    "ArrowUp" => current.unwrap_or(0).saturating_sub(1),
                    "ArrowDown" => current.map_or(0, |i| (i + 1).min(len - 1)),
                    "PageUp" => 0,
                    _ => len - 1,
                };
                self.highlight(Some(index));
            }
            _ => {}
        }
    }
    fn highlight(self, index: Option<usize>) {
        self.highlighted.set(index.and_then(|i| {
            self.rows.with_untracked(|rows| {
                rows.get(i).map(|row| Highlight {
                    id: row.id.clone(),
                    reveal: true,
                })
            })
        }));
    }
}
/// Search and choose commands in a modal or embedded palette.
#[component]
pub fn CommandPalette(
    props: CommandPaletteProps,
    cx: Scope<CommandPaletteEvent>,
) -> impl IntoElement {
    let enabled = computed(move || props.is_open.get());
    let query = signal(SharedString::default());
    let own = signal(SharedString::default());
    let highlighted = signal(None);
    let answers = search::PaletteResults::new(
        props.search_source,
        props.external_source_lifetime,
        query,
        enabled,
        highlighted,
        move || {
            let id = props
                .value
                .get_untracked()
                .unwrap_or_else(|| own.get_untracked());
            (!id.is_empty()).then(|| Highlight {
                id,
                reveal: !props.is_inline.get_untracked(),
            })
        },
    );
    let rows = answers.rows;
    let active = computed(move || {
        highlighted.with(|highlight| {
            highlight
                .as_ref()
                .and_then(|h| rows.with(|items| items.iter().position(|item| item.id == h.id)))
        })
    });
    let palette = Palette {
        query,
        rows,
        open: props.is_open,
        inline: props.is_inline,
        search: answers.search,
        closed_clear: answers.closed_clear,
        committed: answers.committed,
        message: answers.message,
        source: props.search_source,
        active,
        highlighted,
        refs: signal(vec![]),
        list: element_ref(),
        own,
        value: props.value,
        cx,
    };
    let reveal_target = computed(move || {
        if !props.is_open.get() || !highlighted.with(|h| h.as_ref().is_some_and(|h| h.reveal)) {
            return None;
        }
        active
            .get()
            .and_then(|i| palette.refs.with(|refs| refs.get(i).copied()))
    });
    // A TSX renderer can supply its text after the option wrappers have mounted.
    let content_size = signal(None);
    effect(move || {
        if let Some(node) = reveal_target.get()
            && content_size.get().is_some()
        {
            after_answer(move || {
                if reveal_target.get_untracked() == Some(node) {
                    super::collection_focus::reveal(node);
                }
            });
        }
    });
    provide_context(palette);
    provide_context(super::text_entry::ObserveEditorKeys);
    context::publish(props.on_context_change, palette, answers.results);
    let list_id = stored(
        props
            .context_list_id
            .get_untracked()
            .unwrap_or_else(|| format!("astryx-commands-{}", cx.__host()).into()),
    );
    let name = move || {
        props
            .label
            .get()
            .unwrap_or_else(|| local("Command palette", "命令面板").into())
    };
    let announcements = super::announcements::Announcements::provide_modal(move || {
        props.is_open.get() && !props.is_inline.get()
    });
    super::table::reset_table_context();
    super::app_shell::reset_app_shell_top_nav_slot();
    provide_context(None::<super::form_layout::FormDefaults>);
    super::scrollable_area::reset_container_padding();
    super::list::provide_list_padding(|| px(0.), || px(0.));
    let card = move || {
        view()
            .on_press(|| {})
            .role(AccessibilityRole::Group)
            .optional_label(move || props.is_inline.get().then(name))
            .focusable(false)
            .w(move || {
                props
                    .width
                    .get()
                    .and_then(|v| v.length())
                    .unwrap_or_else(|| px(640.).into())
            })
            .max_w(relative(1.))
            .max_h(move || {
                props
                    .max_height
                    .get()
                    .and_then(|v| v.length())
                    .unwrap_or_else(|| {
                        let cap = if props.is_inline.get() {
                            480.0
                        } else {
                            480_f32.min(window().height.0)
                        };
                        px(cap).into()
                    })
            })
            .rounded(theme::radius_container)
            .border(px(1.))
            .border_color(theme::border)
            .shadow_lg()
            .overflow_hidden()
            .min_w(px(0.))
            .min_h(px(0.))
            .bg(theme::surface)
            .text_color(theme::foreground)
            .child(
                view()
                    .flex_shrink_0()
                    .border_b(px(1.))
                    .border_color(theme::border)
                    .child(dynamic(move || {
                        props.input.get().map_or_else(
                            || command_palette_input().into_element(),
                            |input| input.render(cx.__host(), "input"),
                        )
                    })),
            )
            .child(
                parts::list_surface(Prop::new(None), Some(palette))
                    .native_id(&list_id.get())
                    .element_ref(&palette.list)
                    .flex_shrink(1.0_f32)
                    .child(when(
                        move || rows.with(Vec::is_empty),
                        move || {
                            parts::empty_surface()
                                .element_ref(&answers.empty_node)
                                .child(dynamic(move || {
                                    if answers.empty_state.get() == search::EmptyState::Bootstrap {
                                        props.empty_bootstrap_text.get().unwrap_or_else(|| {
                                            local("Type to search", "输入以搜索").into()
                                        })
                                    } else if answers.empty_state.get()
                                        == search::EmptyState::NoResults
                                    {
                                        props
                                            .empty_search_text
                                            .get()
                                            .unwrap_or_else(|| local("No results", "无结果").into())
                                    } else {
                                        return text("\u{a0}")
                                            .accessibility_elements_hidden(true)
                                            .into_element();
                                    }
                                    .render(cx.__host(), "empty")
                                }))
                        },
                    ))
                    .child(dynamic(move || {
                        let items = rows.get();
                        let refs = items.iter().map(|_| element_ref()).collect::<Vec<_>>();
                        palette.refs.set(refs.clone());
                        super::search_groups::grouped_options(
                            &items,
                            0,
                            super::search_groups::command_group,
                            |i, item| {
                                let node = refs[i];
                                let id = item.id.clone();
                                let selected = computed(move || {
                                    props.value.get().unwrap_or_else(|| palette.own.get()) == id
                                });
                                let body = item.clone();
                                let hover_id = item.id.clone();
                                interaction::non_focusable_option_press(
                                    parts::option_surface(
                                        move || selected.get(),
                                        move || palette.active.get() == Some(i),
                                        Prop::new(false),
                                    )
                                    .native_id(&format!("{}-item-{i}", list_id.get()))
                                    .element_ref(&node)
                                    .optional_label({
                                        let label = item.label.clone();
                                        move || {
                                            props.render_item.get().is_none().then(|| label.clone())
                                        }
                                    }),
                                    || false,
                                    move |_| palette.select(i),
                                )
                                .on_mouse_enter(move |_: &MouseEvent| {
                                    palette.highlighted.set(Some(Highlight {
                                        id: hover_id.clone(),
                                        reveal: false,
                                    }))
                                })
                                .child(dynamic(move || {
                                    if let Some(render) = props.render_item.get() {
                                        view()
                                            .style_with(move |s| {
                                                s.font_weight(if selected.get() {
                                                    FontWeight::SEMIBOLD
                                                } else {
                                                    FontWeight::NORMAL
                                                })
                                            })
                                            .child(render.render(
                                                cx.__host(),
                                                format!("item:{}", body.id),
                                                body.clone(),
                                                selected.get(),
                                            ))
                                            .into_element()
                                    } else {
                                        text(body.label.clone())
                                            .style_with(move |s| {
                                                s.font_weight(if selected.get() {
                                                    FontWeight::SEMIBOLD
                                                } else {
                                                    FontWeight::NORMAL
                                                })
                                            })
                                            .into_element()
                                    }
                                }))
                            },
                        )
                        .on_layout(move |bounds: &Bounds<Points>| {
                            content_size.set(Some(bounds.size));
                        })
                    })),
            )
            .child(
                crate::visually_hidden(move || answers.message.get())
                    .role(AccessibilityRole::Summary)
                    .accessibility_live_region(nsh_core::LiveRegion::Polite),
            )
            .child(dynamic(move || match props.footer.get() {
                None => view()
                    .flex_shrink_0()
                    .border_t(px(1.))
                    .border_color(theme::border)
                    .child(command_palette_footer())
                    .into_element(),
                Some(footer)
                    if !matches!(footer, NodeContent::Empty | NodeContent::Bool(false)) =>
                {
                    view()
                        .flex_shrink_0()
                        .border_t(px(1.))
                        .border_color(theme::border)
                        .child(footer.render(cx.__host(), "footer"))
                        .into_element()
                }
                Some(_) => view().into_element(),
            }))
    };
    when(
        move || props.is_open.get(),
        move || {
            dynamic(move || {
                if props.is_inline.get() {
                    return card().into_element();
                }

                nsh_base::dialog()
                    .role(AccessibilityRole::Dialog)
                    .animation(ModalAnimation::None)
                    .close_on_escape(false)
                    .close_on_backdrop_press(false)
                    .close_on_swipe(false)
                    .label(name)
                    .on_cancel(move || palette.close())
                    .flex_1()
                    .items_center()
                    .justify_center()
                    .child(
                        view()
                            .absolute()
                            .inset_0()
                            .accessibility_elements_hidden(true)
                            .bg(theme::overlay_scrim())
                            .on_press(move || palette.close())
                            .focusable(false),
                    )
                    .child(card())
                    .child(announcements.region())
                    .into_element()
            })
        },
    )
}

#[derive(Clone, Debug, PartialEq, Props)]
pub struct CommandPaletteGroupProps {
    /// Name announced for this group of commands.
    pub heading: Prop<SharedString>,
    pub children: Prop<NodeContent>,
}

/// A named group of command options with a visible heading.
#[component]
pub fn CommandPaletteGroup(
    props: CommandPaletteGroupProps,
    cx: Scope<NoEvent>,
) -> impl IntoElement {
    super::search_groups::command_group(props.heading).child(dynamic(move || {
        props.children.get().render(cx.__host(), "children")
    }))
}
