use astryx_nsh::{PaginationVariant, StackAlignment, StackDirection, pagination, stack};
use nsh_core::prelude::*;

pub fn scene() -> impl IntoElement {
    let pages_page = signal(3u32);
    let count_page = signal(2u32);
    let compact_page = signal(5u32);
    let dots_page = signal(3u32);

    view().p(px(24.0)).child(
        stack()
            .direction(StackDirection::Vertical)
            .gap(5.0)
            .h_align(Some(StackAlignment::Center))
            .width(Some(DefiniteLength::from(relative(1.0))))
            .child(
                pagination()
                    .label("Dots pagination")
                    .page(dots_page)
                    .on_change(move |next: &u32| dots_page.set(*next))
                    .total_pages(Some(8))
                    .variant(PaginationVariant::Dots),
            )
            .child(
                pagination()
                    .label("Compact pagination")
                    .page(compact_page)
                    .on_change(move |next: &u32| compact_page.set(*next))
                    .total_pages(Some(10))
                    .variant(PaginationVariant::Compact),
            )
            .child(
                pagination()
                    .label("Count pagination")
                    .page(count_page)
                    .on_change(move |next: &u32| count_page.set(*next))
                    .total_items(Some(200))
                    .page_size(Some(20))
                    .variant(PaginationVariant::Count),
            )
            .child(
                pagination()
                    .label("Pages pagination")
                    .page(pages_page)
                    .on_change(move |next: &u32| pages_page.set(*next))
                    .total_items(Some(200))
                    .page_size(Some(10))
                    .variant(PaginationVariant::Pages),
            ),
    )
}
