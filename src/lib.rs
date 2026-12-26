//! Astryx Neutral for Rust and NSH TSX.
mod components;
pub mod theme;

pub use components::action_group::*;
pub use components::alert_dialog::*;
pub use components::animator::*;
pub use components::app_shell::*;
pub use components::aspect_ratio::*;
pub use components::avatar::*;
pub use components::avatar_group::*;
pub use components::badge::*;
pub use components::banner::{
    Banner, BannerCollapsible, BannerContainer, BannerElement, BannerEvent, BannerProps,
    BannerStatus, CollapsibleConfig,
};
pub use components::blockquote::*;
pub use components::bottom_sheet::*;
pub use components::bottom_sheet_switcher::*;
pub use components::breadcrumbs::*;
pub use components::button::{
    Button, ButtonClickEvent, ButtonClickHandler, ButtonElement, ButtonElevation, ButtonEvent,
    ButtonProps, ButtonSize, ButtonVariant,
};
pub use components::calendar::*;
pub use components::callback::{CallbackProp, SyncCallbackProp, UiAction};
pub use components::card::*;
pub use components::carousel::*;
pub use components::center::*;
pub use components::chat::{ChatDensity, ChatRequiredHandler};
pub use components::chat_composer::*;
pub use components::chat_composer_input::*;
pub use components::chat_dictation::*;
pub use components::chat_input_ref::{ChatEditorControl, ChatInputHandleRef};
pub use components::chat_layout::*;
pub use components::chat_message::*;
pub use components::chat_tokens::*;
pub use components::chat_tool_calls::{
    ChatToolCallContent, ChatToolCallData, ChatToolCallItem, ChatToolCallStatus, ChatToolCalls,
    ChatToolCallsElement, ChatToolCallsEvent, ChatToolCallsProps,
};
pub use components::checkbox::{
    Checkbox, CheckboxElement, CheckboxEvent, CheckboxInput, CheckboxInputApi,
    CheckboxInputElement, CheckboxInputProps, CheckboxProps, CheckboxSize,
};
pub use components::checkbox_list::*;
pub use components::checkbox_types::*;
pub use components::citation::*;
pub use components::comment_pin::*;
pub use components::code::{Code, CodeColor, CodeDirection, CodeElement, CodeProps, CodeSize};
pub use components::code_block::languages as code_languages;
pub use components::code_block::tokenizer::*;
pub use components::code_block::{
    CodeBlock, CodeBlockContainer, CodeBlockElement, CodeBlockEvent, CodeBlockLength,
    CodeBlockProps, CodeBlockSize, HighlightMode, SyntaxThemeDefinition,
};
pub use components::code_diff::*;
pub use components::collapsible::*;
pub use components::command_palette::*;
pub use components::complex_selector::*;
pub use components::content_renderer::{ContentRenderer, PairRenderer};
pub use components::context_menu::*;
pub use components::date_input::*;
pub use components::date_range_input::*;
pub use components::date_time_core::*;
pub use components::date_time_input::*;
pub use components::dialog::{
    Dialog, DialogElement, DialogEvent, DialogHeader, DialogHeaderEdgeCompensation,
    DialogHeaderElement, DialogHeaderProps, DialogPosition, DialogProps, DialogPurpose,
    DialogVariant, dialog_header,
};
pub use components::divider::*;
pub use components::drag_to_snap_points::*;
pub use components::drawer::*;
pub use components::dropdown_menu::{
    DropdownMenu, DropdownMenuButtonProps, DropdownMenuCheckboxItem,
    DropdownMenuCheckboxItemElement, DropdownMenuCheckboxItemEvent, DropdownMenuCheckboxItemProps,
    DropdownMenuDivider, DropdownMenuDividerElement, DropdownMenuElement, DropdownMenuEvent,
    DropdownMenuGroup, DropdownMenuGroupElement, DropdownMenuGroupProps, DropdownMenuItem,
    DropdownMenuItemElement, DropdownMenuItemEvent, DropdownMenuItemProps, DropdownMenuItemVariant,
    DropdownMenuOption, DropdownMenuPresentation, DropdownMenuProps, DropdownMenuRadioGroup,
    DropdownMenuRadioGroupElement, DropdownMenuRadioGroupEvent, DropdownMenuRadioGroupProps,
    DropdownMenuRadioItem, DropdownMenuRadioItemElement, DropdownMenuRadioItemProps,
    DropdownMenuSubMenu, DropdownMenuSubMenuElement, DropdownMenuSubMenuEvent,
    DropdownMenuSubMenuPresentation, DropdownMenuSubMenuProps, DropdownMenuTriggerAction,
    DropdownMenuTriggerEvent, DropdownMenuTriggerProps, DropdownMenuTriggerRef, dropdown_menu,
    dropdown_menu_checkbox_item, dropdown_menu_divider, dropdown_menu_group, dropdown_menu_item,
    dropdown_menu_radio_group, dropdown_menu_radio_item, dropdown_menu_sub_menu,
};
pub use components::empty_state::{
    EmptyState, EmptyStateElement, EmptyStateHeadingLevel, EmptyStateProps,
};
pub use components::field::{AutoCapitalize, *};
pub use components::field_status::{
    FieldStatus, FieldStatusElement, FieldStatusProps, FieldStatusVariant, field_status,
};
pub use components::file_input::*;
pub use components::form_layout::*;
pub use components::grid::*;
pub use components::heading::{
    Heading, HeadingColor, HeadingElement, HeadingLevel, HeadingProps, HeadingType,
};
pub use components::hover_layer::*;
pub use components::i18n::*;
pub use components::icon::{
    ComponentIconProvider, ComponentIconProviderProps, Icon, IconColor, IconElement, IconProps,
    IconSize, ThemeIconRequest,
};
pub use components::icon_button::{IconButton, IconButtonElement, IconButtonProps};
pub use components::indicator::*;
pub use components::info_tip::*;
pub use components::input_clear_button::*;
pub use components::input_group::{
    InputGroup, InputGroupElement, InputGroupProps, InputGroupSize, InputGroupText,
    InputGroupTextElement, InputGroupTextProps, input_group, input_group_text,
};
pub use components::interactive_card::*;
pub use components::item::*;
pub use components::kbd::*;
pub use components::layer::{
    LayerAlignment, LayerInset, LayerProvider, LayerProviderElement, LayerProviderProps,
    LayerToastConfig, LayerToastInset, LayerToastPosition, layer_provider,
};
pub use components::layout::*;
pub use components::lightbox::*;
pub use components::link::{
    Link, LinkClick, LinkComponentType, LinkDownload, LinkElement, LinkProps, LinkProvider,
    LinkProviderElement, LinkProviderProps, LinkReferrerPolicy, LinkRenderProps, LinkTextType,
    link_provider, use_link_component,
};
pub use components::link_destination::LinkDestination;
pub use components::linkify::{LinkifyPattern, UseLinkifyOptions, use_linkify};
pub use components::list::{
    List, ListDensity, ListEdge, ListEdgeCompensation, ListElement, ListItem, ListItemAlign,
    ListItemElement, ListItemEvent, ListItemProps, ListProps, ListStyle,
};
pub use components::list_input::*;
pub use components::list_swipe::{
    CreateSwipeOptions, ItemSwipeAction, ItemSwipeActionVariant, ItemSwipeActions,
    ItemSwipeBehavior, ListItemKey, Swipe, SwipeAction, SwipeActivateEvent, create_swipe,
};
pub use components::markdown::{
    Markdown, MarkdownAutolink, MarkdownContentAlign, MarkdownDensity, MarkdownDisplay,
    MarkdownElement, MarkdownEvent, MarkdownHeadingLevel, MarkdownLinkDecision, MarkdownProps,
    OutlineItem, ParseOutlineFromMarkdownOptions, parse_outline_from_markdown,
};
pub use components::markdown_plugin_node_renderer::*;
pub use components::markdown_plugins::{
    MarkdownCodeLanguage, MarkdownCodeLanguages, MarkdownCodeToken, MarkdownExtensionProps,
    MarkdownInlineMatchProps, MarkdownInlinePlugin, MarkdownInlinePlugins, MarkdownMatch,
    MarkdownMatchEnd, MarkdownPlugin, MarkdownPlugins, MarkdownTokenizerInput,
    MarkdownTransformContext,
};
pub use components::markdown_renderers::*;
pub use components::media_theme::*;
pub use components::metadata_list::*;
pub use components::mobile_nav::*;
pub use components::more_menu::*;
pub use components::multi_selector::*;
pub use components::nav_icon::{NavIcon, NavIconElement, NavIconProps};
pub use components::nav_menu::{
    NavHeadingMenu, NavHeadingMenuElement, NavHeadingMenuItem, NavHeadingMenuItemElement,
    NavHeadingMenuItemProps, NavHeadingMenuProps, NavHeadingMenuSize, nav_heading_menu,
    nav_heading_menu_item,
};
pub use components::navigation_context::*;
pub use components::node_content::NodeContent;
pub use components::number_input::*;
pub use components::outline::*;
pub use components::overflow_list::*;
pub use components::overlay::{
    Overlay, OverlayElement, OverlayPosition, OverlayProps, OverlayScrim, OverlayShowOn, overlay,
};
pub use components::pagination::*;
pub use components::pan_gesture::*;
pub use components::popover::{
    LayerPlacement, Popover, PopoverChildren, PopoverElement, PopoverEvent, PopoverPresentation,
    PopoverProps, PopoverReason, PopoverRole, PopoverTriggerRenderProps, popover,
};
pub use components::power_search::*;
pub use components::progress_bar::*;
pub use components::radio_list::*;
pub use components::reorderable::*;
pub use components::resize_handle::{
    PillPlacement, ResizableProps, ResizableRegion, ResizeController, ResizeHandle,
    ResizeHandleElement, ResizeHandleEvent, ResizeHandlePosition, ResizeHandleProps,
};
pub use components::rich_text::*;
pub use components::rich_text_core::*;
pub use components::scrollable_area::{
    ScrollableArea, ScrollableAreaAxis, ScrollableAreaElement, ScrollableAreaOverscroll,
    ScrollableAreaProps, ScrollableAreaRole, ScrollableAreaStickyContainment,
};
pub use components::search_source::*;
pub use components::section::*;
pub use components::selectable_card::*;
pub use components::selectable_card_group::*;
pub use components::segmented_control::*;
pub use components::selector::*;
pub use components::side_nav::*;
pub use components::skeleton::*;
pub use components::slider::*;
pub use components::snap_paging::*;
pub use components::spinner::{
    Spinner, SpinnerElement, SpinnerProps, SpinnerShade, SpinnerSize, spinner,
};
pub use components::stack::{
    HStack, HStackElement, HStackProps, SpacingStep, Stack, StackAlignment, StackCrossAlignment,
    StackDirection, StackElement, StackItem, StackItemElement, StackItemProps, StackItemSize,
    StackMainAlignment, StackProps, StackTag, StackWrap, VStack, VStackElement, VStackProps,
    h_stack, stack, stack_item, v_stack,
};
pub use components::status_dot::*;
pub use components::stepper::*;
pub use components::switch::*;
pub use components::syntax_theme::*;
pub use components::tab_list::*;
pub use components::tab_panel::*;
pub use components::table::*;
pub use components::table_selection_toolbar::*;
pub use components::text::{
    Text, TextAs, TextColor, TextDisplay, TextElement, TextJustify, TextProps, TextSize,
    TextTruncateTooltip, TextType, TextWeight, TextWrap, ThemedTextColor,
};
pub use components::text_entry::*;
pub use components::theme_provider::*;
pub use components::thumbnail::*;
pub use components::time_input::*;
pub use components::timer::*;
pub use components::timestamp::*;
pub use components::toast::*;
pub use components::toggle_button::*;
pub use components::transfer_list::*;
pub use components::transfer_list_selector::*;
pub use components::token::*;
pub use components::tokenizer::*;
pub use components::top_nav::*;
pub use components::tree_list::*;
pub use components::typeahead::*;
pub use components::typeahead_item::*;
pub use components::typeahead_menu::*;
pub use components::visually_hidden::{
    IgnoredHiddenStyle, ReservedHiddenStyle, VisuallyHidden, VisuallyHiddenElement,
    VisuallyHiddenProps, VisuallyHiddenTag,
};
/// The Rust name used before the item type adopted the upstream name.
pub type ChatToolCall = ChatToolCallItem;

use nsh_core::{element::IntoProp, prelude::*};

/// Build a labeled Field using the native Field implementation.
pub fn field<M>(label: impl IntoProp<SharedString, M>) -> FieldElement {
    components::field::field().label(label)
}

/// Build a labeled TextInput using the native TextInput implementation.
pub fn text_input<M>(label: impl IntoProp<SharedString, M>) -> TextInputElement {
    components::text_entry::text_input().label(label)
}

/// Build a labeled TextArea using the native TextArea implementation.
pub fn text_area<M>(label: impl IntoProp<SharedString, M>) -> TextAreaElement {
    components::text_entry::text_area().label(label)
}

/// Build a labeled Selector using the native Selector implementation.
pub fn selector<M>(label: impl IntoProp<SharedString, M>) -> SelectorElement {
    components::selector::selector().label(label)
}

/// A persistent notice with a required title and status.
pub fn banner<M>(title: impl IntoProp<SharedString, M>, status: BannerStatus) -> BannerElement {
    components::banner::banner()
        .title(NodeContent::element(nsh_core::element::text(
            title.into_prop(),
        )))
        .status(status)
}

/// A heading at the requested outline level.
pub fn heading<M>(
    level: impl Into<HeadingLevel>,
    children: impl IntoProp<NodeContent, M>,
) -> HeadingElement {
    components::heading::heading()
        .level(level.into())
        .children(children)
}

/// Content for assistive technology outside normal layout.
pub fn visually_hidden<M>(children: impl IntoProp<NodeContent, M>) -> VisuallyHiddenElement {
    components::visually_hidden::visually_hidden().children(children)
}

/// Inline source code with rich or plain children.
pub fn code<M>(children: impl IntoProp<NodeContent, M>) -> CodeElement {
    components::code::code().children(children)
}

/// Scoped theme provider (color mode and token overrides).
pub fn theme_provider() -> ThemeElement {
    components::theme_provider::theme()
}

/// A labeled button, secondary and medium by default.
pub fn button<M>(label: impl IntoProp<SharedString, M>) -> ButtonElement {
    components::button::button().label(label)
}

/// A checkbox whose checked value belongs to the application.
pub fn checkbox<M>(label: impl IntoProp<SharedString, M>) -> CheckboxElement {
    components::checkbox::checkbox().label(label)
}

/// A controlled checkbox using the upstream value and callback contract.
pub fn checkbox_input<M>(label: impl IntoProp<SharedString, M>) -> CheckboxInputElement {
    components::checkbox::checkbox_input().label(label)
}

/// A read-only code block with an exact-source copy action.
pub fn code_block<M>(code: impl IntoProp<SharedString, M>) -> CodeBlockElement {
    components::code_block::code_block().code(code)
}

/// A modal dialog. Set open and handle dismiss in the owner.
pub fn dialog<M>(title: impl IntoProp<SharedString, M>) -> DialogElement {
    components::dialog::dialog().title(title)
}

/// Tool activity for an assistant message, in caller order.
pub fn chat_tool_calls<M>(calls: impl IntoProp<Vec<ChatToolCallItem>, M>) -> ChatToolCallsElement {
    components::chat_tool_calls::chat_tool_calls().calls(calls)
}

/// An empty content area with a heading and optional description, icon and actions.
pub fn empty_state<M>(title: impl IntoProp<SharedString, M>) -> EmptyStateElement {
    components::empty_state::empty_state().title(title)
}

/// A Lucide icon selected by its Astryx Neutral name.
pub fn icon<M>(name: impl IntoProp<SharedString, M>) -> IconElement {
    components::icon::icon().icon(name)
}

/// Circular accent icon container for navigation headings.
pub fn nav_icon<M>(icon: impl IntoProp<NodeContent, M>) -> NavIconElement {
    components::nav_icon::nav_icon().icon(icon)
}

/// Square button with a required accessible name and decorative content.
pub fn icon_button<M, I>(
    label: impl IntoProp<SharedString, M>,
    icon: impl IntoProp<NodeContent, I>,
) -> IconButtonElement {
    components::icon_button::icon_button()
        .label(label)
        .icon(icon)
}

/// Inline navigation or button-like action with visible content.
pub fn link<M>(children: impl IntoProp<NodeContent, M>) -> LinkElement {
    components::link::link().children(children)
}

/// A vertical collection of ListItems.
pub fn list() -> ListElement {
    components::list::list()
}

/// A labeled row for a List.
pub fn list_item<M>(label: impl IntoProp<NodeContent, M>) -> ListItemElement {
    components::list::list_item().label(label)
}

/// A labeled resize grip. Set its size and bounds and apply each resize request.
pub fn resize_handle<M>(label: impl IntoProp<SharedString, M>) -> ResizeHandleElement {
    components::resize_handle::resize_handle().label(label)
}

/// A named viewport for native scrolling. Constrain it along its scroll axis.
pub fn scrollable_area<M>(label: impl IntoProp<SharedString, M>) -> ScrollableAreaElement {
    components::scrollable_area::scrollable_area().label(label)
}

/// Render Markdown from a string or reactive source.
pub fn markdown<M>(source: impl IntoProp<SharedString, M>) -> MarkdownElement {
    components::markdown::markdown().children(source)
}

/// Themed static text.
pub fn text<M>(content: impl IntoProp<SharedString, M>) -> TextElement {
    components::text::text().content(content)
}

/// Live elapsed duration timer.
pub fn timer() -> TimerElement {
    components::timer::timer()
}

/// UI sets for a host that loads the package ES modules and their native controls.
pub fn package_ui_sets() -> Vec<Registry> {
    vec![nsh_base::registry(), registry()]
}

#[native_module("astryx-nsh/native")]
fn native(registry: &mut Registry) {
    components::callback::register_callback_types(registry);
    register_checkbox_types(registry);
    components::text_entry::register_entry_types(registry);
    components::button::register_button_types(registry);
    registry
        .module::<components::code_block::tokenizer::TokenizerFunctions>()
        .class::<components::code_block::tokenizer::AbortProbeBridge>()
        .class::<components::markdown_plugins::LanguageBridge>()
        .module::<components::list_swipe::SwipeFunctions>()
        .register::<ListInput>()
        .module::<components::pan_gesture::PanGestureFunctions>()
        .class::<components::pan_gesture::PanGesture>()
        .module::<components::reorderable::ReorderableFunctions>()
        .class::<components::reorderable::Reorderable>()
        .class::<components::node_content::NativeContentBridge>()
        .class::<components::content_renderer::NativeRendererBridge>()
        .class::<components::markdown_plugins::MarkdownDiagnostics>()
        .module::<components::markdown::OutlineFunctions>()
        .register::<Outline>()
        .register::<OutlineTarget>()
        .register::<Skeleton>()
        .register::<StatusDot>()
        .register::<Badge>()
        .register::<Divider>()
        .register::<Card>()
        .register::<ClickableCard>()
        .register::<LabelFieldHost>()
        .register::<SelectableCard>()
        .register::<Section>()
        .register::<Grid>()
        .register::<GridSpan>()
        .register::<Switch>()
        .register::<Collapsible>()
        .register::<CollapsibleGroup>()
        .register::<Overlay>()
        .register::<InfoTip>()
        .register::<Tooltip>()
        .register::<HoverCard>()
        .register::<RadioList>()
        .register::<RadioListItem>()
        .register::<Token>()
        .register::<SegmentedControl>()
        .register::<SegmentedControlItem>()
        .register::<ProgressBar>()
        .register::<FileInput>()
        .register::<Citation>()
        .register::<CommentPin>()
        .register::<InputClearButton>()
        .register::<SelectableCardGroup>()
        .register::<Theme>()
        .register::<Avatar>()
        .register::<components::avatar::AvatarLinkContent>()
        .register::<AvatarStatusDot>()
        .register::<AvatarGroup>()
        .register::<AvatarGroupOverflow>()
        .register::<AspectRatio>()
        .register::<Blockquote>()
        .register::<Timer>()
        .class::<CarouselHandle>()
        .register::<Carousel>()
        .module::<PaginationFunctions>()
        .register::<Pagination>()
        .register::<Stepper>()
        .register::<Step>()
        .register::<Slider>()
        .register::<BottomSheet>()
        .register::<BottomSheetSwitcher>()
        .register::<TransferList>()
        .register::<TransferListSelector>()
        .register::<Lightbox>()
        .class::<ComplexSelectorHandle>()
        .register::<ComplexSelector>()
        .register::<TopNav>()
        .register::<TopNavHeading>()
        .register::<TopNavItem>()
        .register::<TopNavMenu>()
        .register::<TopNavMegaMenu>()
        .register::<TopNavMegaMenuItem>()
        .register::<TopNavMegaMenuFeaturedCard>()
        .module::<CalendarFunctions>()
        .class::<CalendarHandle>()
        .register::<Calendar>()
        .register::<DateInput>()
        .register::<DateRangeInput>()
        .register::<TimeInput>()
        .register::<DateTimeInput>()
        .module::<RichTextFunctions>()
        .class::<RichTextEditorHandle>()
        .register::<RichTextView>()
        .register::<RichTextEditor>()
        .register::<RichTextEditorToolbar>()
        .register::<RichTextEditorAutoLinkPlugin>()
        .register::<RichTextEditorTablePlugin>()
        .register::<RichTextEditorLinkPopoverPlugin>()
        .register::<RichTextEditorSelectionToolbar>()
        .module::<components::code_diff::CodeDiffFunctions>()
        .register::<CodeDiff>()
        .register::<Thumbnail>()
        .register::<MetadataList>()
        .register::<MetadataListItem>()
        .register::<FormLayout>()
        .register::<ToggleButtonGroup>()
        .register::<ToggleButton>()
        .register::<BreadcrumbItem>()
        .register::<Breadcrumbs>()
        .register::<NumberInput>()
        .register::<DrawerHeader>()
        .register::<Drawer>()
        .register::<TableSelectionToolbar>()
        .register::<TableRowStatusMarker>()
        .module::<components::search_source::static_source::SearchSourceFunctions>()
        .class::<components::search_source::static_source::StaticSearchSource>()
        .class::<components::search_handles::BaseTypeaheadHandle>()
        .class::<components::search_handles::TokenizerHandle>()
        .class::<components::search_handles::PowerSearchHandle>()
        .class::<SearchContext>()
        .register::<TypeaheadResultList>()
        .register::<TypeaheadItem>()
        .register::<BaseTypeahead>()
        .register::<Typeahead>()
        .register::<Layout>()
        .register::<LayoutHeader>()
        .register::<LayoutFooter>()
        .register::<LayoutPanel>()
        .register::<LayoutContent>()
        .class::<ToastContent>()
        .register::<Toast>()
        .register::<ToastViewport>()
        .register::<CommandPaletteList>()
        .register::<CommandPaletteItem>()
        .register::<CommandPaletteFooter>()
        .register::<CommandPaletteEmpty>()
        .register::<CommandPaletteGroup>()
        .register::<CommandPaletteInput>()
        .register::<CommandPalette>()
        .class::<CommandPaletteActions>()
        .register::<MultiSelector>()
        .class::<MultiSelectorHandle>()
        .register::<Timestamp>()
        .register::<OverflowList>()
        .register::<Tokenizer>()
        .class::<SideNavImperativeCollapseHandle>()
        .register::<SideNav>()
        .register::<SideNavItem>()
        .register::<SideNavSection>()
        .register::<SideNavHeading>()
        .register::<SideNavCollapseButton>()
        .module::<TableFunctions>()
        .class::<components::table::ColumnSettingsTransform>()
        .class::<components::table::ColumnSettingsTarget>()
        .class::<components::table::RowIndexTarget>()
        .class::<components::table::ColumnSettingsActions>()
        .class::<TableRowSelectionBinding>()
        .class::<TableDetailBinding>()
        .class::<TableTreeBinding>()
        .class::<TableGeometry>()
        .class::<TableColumnGeometry>()
        .register::<components::table::host::Table>()
        .register::<components::table::context_host::TableContext>()
        .register::<TableContextProvider>()
        .register::<TableRow>()
        .register::<TableCell>()
        .register::<TableHeaderCell>()
        .register::<TableHeader>()
        .register::<TableBody>()
        .register::<TableFooter>()
        .class::<PowerSearchCustomEditorProps>()
        .register::<PowerSearch>()
        .register::<PowerSearchToken>()
        .register::<PowerSearchFilterEditor>()
        .register::<Kbd>()
        .register::<MoreMenu>()
        .register::<Heading>()
        .register::<VisuallyHidden>()
        .register::<Code>()
        .register::<Banner>()
        .register::<Button>()
        .register::<ButtonGroup>()
        .register::<Toolbar>()
        .class::<ChatEditorControl>()
        .register::<ChatComposer>()
        .register::<ChatComposerInput>()
        .register::<ChatComposerDrawer>()
        .register::<ChatDictationButton>()
        .register::<ChatSendButton>()
        .register::<ChatComposerTokenElement>()
        .register::<ChatTokenizedText>()
        .register::<ChatLayout>()
        .register::<ChatLayoutScrollButton>()
        .register::<ChatMessageList>()
        .register::<ChatMessage>()
        .register::<ChatMessageBubble>()
        .register::<ChatMessageMetadata>()
        .register::<ChatSystemMessage>()
        .register::<ChatToolCalls>()
        .register::<Checkbox>()
        .register::<CheckboxInput>()
        .register::<CheckboxList>()
        .register::<CheckboxListItem>()
        .register::<Center>()
        .register::<FieldStatus>()
        .register::<CheckboxIndicator>()
        .register::<RadioIndicator>()
        .register::<CheckIndicator>()
        .register::<InputGroup>()
        .register::<InputGroupText>()
        .register::<Item>()
        .register::<CodeBlock>()
        .register::<AlertDialog>()
        .register::<Dialog>()
        .register::<DialogHeader>()
        .register::<InternationalizationProvider>()
        .register::<LayerProvider>()
        .register::<components::layer::NativeLayerSurface>()
        .register::<MediaTheme>()
        .register::<SyntaxTheme>()
        .register::<ContextMenu>()
        .register::<DropdownMenu>()
        .register::<DropdownMenuDivider>()
        .register::<DropdownMenuItem>()
        .register::<DropdownMenuSubMenu>()
        .register::<DropdownMenuCheckboxItem>()
        .register::<DropdownMenuGroup>()
        .register::<DropdownMenuRadioGroup>()
        .register::<DropdownMenuRadioItem>()
        .register::<EmptyState>()
        .register::<Field>()
        .register::<FieldLabel>()
        .register::<TextInput>()
        .register::<TextArea>()
        .register::<Selector>()
        .register::<SelectorOption>()
        .register::<ComponentIconProvider>()
        .register::<Icon>()
        .register::<IconButton>()
        .register::<Link>()
        .register::<LinkProvider>()
        .register::<components::link::NativeRouterLink>()
        .register::<Spinner>()
        .register::<List>()
        .register::<ListItem>()
        .register::<Markdown>()
        .register::<MarkdownPluginNodeRenderer>()
        .register::<Popover>()
        .register::<ResizeHandle>()
        .register::<ScrollableArea>()
        .register::<Stack>()
        .register::<HStack>()
        .register::<VStack>()
        .register::<StackItem>()
        .class::<AppShellMobileContextValue>()
        .class::<TabListState>()
        .register::<AppShellMobileContext>()
        .register::<TabListContext>()
        .register::<TabPanel>()
        .register::<TreeList>()
        .register::<AppShell>()
        .register::<MobileNav>()
        .register::<MobileNavToggle>()
        .register::<NavIcon>()
        .register::<NavHeadingMenu>()
        .register::<NavHeadingMenuItem>()
        .register::<TabList>()
        .register::<Tab>()
        .register::<TabMenu>()
        .register::<Text>();
}
