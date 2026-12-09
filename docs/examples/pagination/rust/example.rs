use astryx_nsh::{PaginationVariant, pagination};
use nsh_core::prelude::*;

pub fn scene() -> impl IntoElement {
    let page = signal(1u32);
    view().p(px(24.0)).child(
        pagination()
            .page(page)
            .total_items(Some(100))
            .page_size(Some(10))
            .variant(PaginationVariant::Pages)
            .on_change(move |next: &u32| page.set(*next)),
    )
}
