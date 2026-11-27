pub mod button;
pub mod checkbox;
pub mod dialog;
pub mod list;

fn valid_destination(href: &str) -> bool {
    if href.is_empty() || href.chars().any(|c| c.is_whitespace() || c.is_control()) {
        return false;
    }
    let first = href.split(['/', '?', '#']).next().unwrap_or_default();
    !first.contains(':') || nsh_core::open_url::check_url(href).is_ok()
}
