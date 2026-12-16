use astryx_nsh::{
    SnapPageMode, SnapPagingOptions, StackDirection, SyncCallbackProp, TextColor, button, card,
    create_snap_paging, stack, text as astryx_text,
};
use nsh_core::{prelude::*, TouchEvent, TouchPhase};

const VIEWPORT: f32 = 336.0;
const CARD_WIDTH: f32 = 160.0;
const GAP: f32 = 12.0;
const CONTENT_WIDTH: f32 = 6.0 * CARD_WIDTH + 5.0 * GAP;

pub fn scene() -> impl IntoElement {
    let page = signal(0_u32);
    let page_count = signal(3_u32);
    let mode = signal(SharedString::from("view"));
    let settled = signal(SharedString::from("Ready"));

    let paging = create_snap_paging(SnapPagingOptions {
        pages: Some(SnapPageMode::View),
        item_count: Some(6),
        item_width: Some(CARD_WIDTH),
        gap: Some(GAP),
        viewport_width: Some(VIEWPORT),
        padding_start: None,
        padding_end: None,
        on_page_change: Some(SyncCallbackProp::sync(move |next: u32| {
            page.set(next);
            settled.set("Moving".into());
        })),
        on_settle: Some(SyncCallbackProp::sync(move |next: u32| {
            page.set(next);
            settled.set(format!("Settled on page {}", next + 1).into());
        })),
    });

    let refresh = {
        let paging = paging.clone();
        move || {
            page.set(paging.current_page().max(0) as u32);
            page_count.set(paging.page_count().max(1) as u32);
        }
    };

    let start_x = stored(0.0_f32);
    let last_x = stored(0.0_f32);
    let last_time = stored(0.0_f64);
    let velocity = stored(0.0_f32);
    let touch = {
        let paging = paging.clone();
        move |event: &TouchEvent| {
            let Some(point) = event.points.first() else {
                return;
            };
            match event.phase {
                TouchPhase::Start => {
                    start_x.replace(point.page.x.0);
                    last_x.replace(point.page.x.0);
                    last_time.replace(event.timestamp);
                    velocity.replace(0.0);
                    settled.set("Dragging".into());
                    paging.begin_pan();
                }
                TouchPhase::Move => {
                    let dt = (event.timestamp - last_time.get()).max(1.0) as f32;
                    let finger_velocity = (point.page.x.0 - last_x.get()) / dt * 1000.0;
                    velocity.replace(-finger_velocity);
                    last_x.replace(point.page.x.0);
                    last_time.replace(event.timestamp);
                    paging.pan_to(point.page.x.0 - start_x.get());
                }
                TouchPhase::End => {
                    paging.end_pan(velocity.get());
                }
                TouchPhase::Cancel => {
                    paging.cancel_pan();
                }
            }
        }
    };

    let cards = [
        ("Design", "Create wireframes and prototypes."),
        ("Develop", "Build components and pages."),
        ("Test", "Write tests and fix bugs."),
        ("Deploy", "Ship to production."),
        ("Monitor", "Track performance and errors."),
        ("Iterate", "Learn and improve."),
    ]
    .into_iter()
    .map(|(title, body)| {
        card()
            .width(Some(astryx_nsh::CodeBlockLength::Points(CARD_WIDTH)))
            .padding(Some(astryx_nsh::SpacingStep::from(3.0)))
            .child(
            stack()
                .direction(StackDirection::Vertical)
                .gap(1.0)
                .child(astryx_text(title).weight(Some(astryx_nsh::TextWeight::Semibold)))
                .child(astryx_text(body).color(Some(TextColor::Secondary))),
        )
    });
    let mut track = view()
        .flex_row()
        .gap(px(GAP))
        .w(px(CONTENT_WIDTH))
        .bind_translate_x(&paging.x());
    for card in cards {
        track = track.child(card);
    }

    let previous = {
        let paging = paging.clone();
        let refresh = refresh.clone();
        move || {
            paging.prev(Some(true));
            refresh();
        }
    };
    let next = {
        let paging = paging.clone();
        let refresh = refresh.clone();
        move || {
            paging.next(Some(true));
            refresh();
        }
    };
    let reset = {
        let paging = paging.clone();
        let refresh = refresh.clone();
        move || {
            paging.go_to_page(0, Some(true));
            refresh();
            settled.set("Reset to page 1".into());
        }
    };
    let view_mode = {
        let paging = paging.clone();
        let refresh = refresh.clone();
        move || {
            mode.set("view".into());
            paging.set_pages(SnapPageMode::View);
            refresh();
            settled.set("View paging".into());
        }
    };
    let item_mode = {
        let paging = paging.clone();
        let refresh = refresh.clone();
        move || {
            mode.set("item".into());
            paging.set_pages(SnapPageMode::Item);
            refresh();
            settled.set("Item paging".into());
        }
    };

    view().p(px(24.)).child(
        stack()
            .direction(StackDirection::Vertical)
            .gap(4.0)
            .width(DefiniteLength::from(px(380.0)))
            .child(
                astryx_text("Swipe the row or use the page buttons. Choose view or item paging.")
                    .color(Some(TextColor::Secondary)),
            )
            .child(
                view()
                    .relative()
                    .w(px(VIEWPORT))
                    .h(px(140.0))
                    .overflow_hidden()
                    .on_touch(touch)
                    .child(track),
            )
            .child(
                stack()
                    .direction(StackDirection::Horizontal)
                    .gap(2.0)
                    .wrap(astryx_nsh::StackWrap::Wrap)
                    .child(button("Previous page").on_click(previous))
                    .child(button("Next page").on_click(next))
                    .child(button("Reset").on_click(reset))
                    .child(button("View paging").on_click(view_mode))
                    .child(button("Item paging").on_click(item_mode)),
            )
            .child(astryx_text(move || {
                format!(
                    "Page {} of {} · {}",
                    page.get() + 1,
                    page_count.get(),
                    settled.get()
                )
            }))
            .child(astryx_text(move || format!("Mode: {}", mode.get()))),
    )
}
