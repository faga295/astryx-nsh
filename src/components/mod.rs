pub mod banner;
pub mod button;
pub mod chat_tool_calls;
pub mod checkbox;
pub mod checkbox_types;
pub mod dialog;
pub mod dropdown_menu;
pub mod empty_state;
pub mod list;
pub mod markdown;
pub mod popover;
pub mod resize_handle;
pub mod scrollable_area;
pub mod stack;
pub mod text;

fn valid_destination(href: &str) -> bool {
    if href.is_empty() || href.chars().any(|c| c.is_whitespace() || c.is_control()) {
        return false;
    }
    let first = href.split(['/', '?', '#']).next().unwrap_or_default();
    !first.contains(':') || nsh_core::open_url::check_url(href).is_ok()
}
