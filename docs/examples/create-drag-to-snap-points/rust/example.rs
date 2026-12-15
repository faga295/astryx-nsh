use astryx_nsh::{
    DragToSnapPointsOptions, SnapAxis, StackDirection, button, card, create_drag_to_snap_points,
    stack, text as astryx_text,
};
use nsh_core::{prelude::*, TouchEvent, TouchPhase};

pub fn scene() -> impl IntoElement {
    let settled = signal(SharedString::from("0"));
    let settled_cb = settled;
    let drag = create_drag_to_snap_points(DragToSnapPointsOptions {
        axis: SnapAxis::Y,
        snap_points: vec![0.0, 110.0, 220.0],
        flick_threshold: None,
        on_settle: astryx_nsh::CallbackProp::sync(move |index: i32| {
            settled_cb.set(index.to_string().into());
        }),
        rubber_band: None,
    });
    let start_y = stored(0.0_f32);
    let last_y = stored(0.0_f32);
    let last_time = stored(0.0_f64);
    let velocity = stored(0.0_f32);

    let touch = {
        let drag = drag.clone();
        move |event: &TouchEvent| {
            let Some(point) = event.points.first() else {
                return;
            };
            match event.phase {
                TouchPhase::Start => {
                    start_y.replace(point.page.y.0);
                    last_y.replace(point.page.y.0);
                    last_time.replace(event.timestamp);
                    velocity.replace(0.0);
                    drag.begin();
                }
                TouchPhase::Move => {
                    let dt = (event.timestamp - last_time.get()).max(1.0) as f32;
                    let v = (point.page.y.0 - last_y.get()) / dt * 1000.0;
                    velocity.replace(v);
                    last_y.replace(point.page.y.0);
                    last_time.replace(event.timestamp);
                    drag.move_to(point.page.y.0 - start_y.get());
                }
                TouchPhase::End => {
                    drag.end(last_y.get() - start_y.get(), velocity.get());
                }
                _ => {}
            }
        }
    };

    view().p(px(24.)).child(
        stack()
            .direction(StackDirection::Vertical)
            .gap(4.0)
            .width(DefiniteLength::from(px(320.0)))
            .child(
                astryx_text("Drag the card vertically or use the snap-point buttons.")
                    .color(Some(astryx_nsh::TextColor::Secondary)),
            )
            .child(
                view()
                    .relative()
                    .w(px(300.0))
                    .h(px(250.0))
                    .overflow_hidden()
                    .child(
                        view()
                            .bind_translate_y(&drag.value())
                            .on_touch(touch)
                            .child(
                                card().padding(Some(astryx_nsh::SpacingStep::from(3.0))).child(
                                    stack()
                                        .direction(StackDirection::Vertical)
                                        .gap(1.0)
                                        .child(
                                            astryx_text("Drag me").weight(Some(
                                                astryx_nsh::TextWeight::Semibold,
                                            )),
                                        )
                                        .child(astryx_text("Snap points 0 / 110 / 220")),
                                ),
                            ),
                    ),
            )
            .child(
                stack()
                    .direction(StackDirection::Horizontal)
                    .gap(2.0)
                    .wrap(astryx_nsh::StackWrap::Wrap)
                    .child(button("Settle 0").on_click({
                        let drag = drag.clone();
                        move || drag.settle_to(0)
                    }))
                    .child(button("Settle 1").on_click({
                        let drag = drag.clone();
                        move || drag.settle_to(1)
                    }))
                    .child(button("Settle 2").on_click({
                        let drag = drag.clone();
                        move || drag.settle_to(2)
                    })),
            )
            .child(astryx_text(move || format!("Settled on {}", settled.get()))),
    )
}
