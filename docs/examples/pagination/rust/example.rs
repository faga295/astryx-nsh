use astryx_nsh::pagination;
use nsh_core::prelude::*;

pub fn scene() -> impl IntoElement {
    let page = signal(1u32);
    pagination()
        .page(page)
        .total_items(Some(95))
        .page_size(Some(10))
        .on_change(move |next: &u32| page.set(*next))
}
