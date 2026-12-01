pub mod app_shell;
pub mod banner;
pub mod button;
pub mod callback;
pub(crate) mod chat;
pub mod chat_composer;
pub mod chat_composer_input;
pub mod chat_input_ref;
pub mod chat_layout;
pub mod chat_message;
pub mod chat_tokens;
pub mod chat_tool_calls;
pub mod checkbox;
pub mod checkbox_types;
pub mod code;
pub mod code_block;
mod collection_focus;
pub mod content_renderer;
pub mod dialog;
pub mod dropdown_menu;
pub mod empty_state;
pub mod field;
pub mod heading;
pub mod icon;
pub mod icon_button;
pub mod link;
pub mod link_destination;
pub mod linkify;
pub mod list;
pub mod list_swipe;
pub mod markdown;
pub mod markdown_plugins;
pub mod markdown_renderers;
pub(crate) mod menu_surface;
pub mod navigation_context;
pub mod node_content;
pub mod popover;
pub mod resize_handle;
pub mod scrollable_area;
pub mod selector;
pub mod spinner;
pub mod stack;
pub mod tab_list;
pub mod tab_panel;
pub mod text;
pub mod text_entry;
mod theme_variant;
pub mod tree_list;
pub mod visually_hidden;

fn valid_destination(href: &str) -> bool {
    if href.is_empty() || href.chars().any(|c| c.is_whitespace() || c.is_control()) {
        return false;
    }
    let first = href.split(['/', '?', '#']).next().unwrap_or_default();
    !first.contains(':') || nsh_core::open_url::check_url(href).is_ok()
}
