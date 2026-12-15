use astryx_nsh::{
    PanAxis, PanGestureOptions, PanGestureEvent, PanGestureState, StackDirection, SyncCallbackProp,
    TextColor, button, card, create_pan_gesture, stack, text as astryx_text,
};
use nsh_core::{prelude::*, TouchEvent, TouchPhase};

pub fn scene() -> impl IntoElement {
    let offset = animated_value(0.0);
    let status = signal(SharedString::from("idle"));
    let velocity = signal(0_i32);
    let base = stored(0.0_f32);
    let current = stored(0.0_f32);

    let pan = create_pan_gesture(PanGestureOptions {
        axis: Some(PanAxis::X),
        on_pan: SyncCallbackProp::sync({
            move |event: PanGestureEvent| {
                match event.state {
                    PanGestureState::Began => {
                        base.replace(current.get());
                        status.set("began".into());
                    }
                    PanGestureState::Changed => {
                        let next = base.get() + event.translation.x;
                        current.replace(next);
                        offset.set(next);
                        velocity.set(event.velocity.x as i32);
                        status.set(format!("changed {}px", event.translation.x as i32).into());
                    }
                    PanGestureState::Ended => {
                        let next = base.get() + event.translation.x;
                        current.replace(next);
                        offset.set(next);
                        velocity.set(event.velocity.x as i32);
                        status.set(format!("ended {}px", event.translation.x as i32).into());
                    }
                    PanGestureState::Cancelled => {
                        current.replace(base.get());
                        offset.set(base.get());
                        velocity.set(0);
                        status.set("cancelled".into());
                    }
                }
            }
        }),
        hysteresis: None,
        axis_ratio: None,
        lock_axis: None,
    });
    let last_time = stored(0.0_f64);
    let touch = {
        let pan = pan.clone();
        move |event: &TouchEvent| {
            let Some(point) = event.points.first() else {
                return;
            };
            match event.phase {
                TouchPhase::Start => {
                    last_time.replace(event.timestamp);
                    pan.start(point.page.x.0, point.page.y.0, Some(event.timestamp));
                }
                TouchPhase::Move => {
                    last_time.replace(event.timestamp);
                    pan.move_to(point.page.x.0, point.page.y.0, Some(event.timestamp));
                }
                TouchPhase::End => {
                    let stamp = if event.timestamp > 0.0 {
                        event.timestamp
                    } else {
                        last_time.get()
                    };
                    pan.end(Some(stamp));
                }
                _ => {}
            }
        }
    };
    let reset = {
        let pan = pan.clone();
        move || {
            pan.cancel();
            base.replace(0.0);
            current.replace(0.0);
            offset.set(0.0);
            velocity.set(0);
            status.set("idle".into());
        }
    };

    view().p(px(24.)).child(
        stack()
            .direction(StackDirection::Vertical)
            .gap(4.0)
            .width(DefiniteLength::from(px(380.0)))
            .child(
                astryx_text("Drag the card horizontally. Vertical drags are filtered by the x axis.")
                    .color(Some(TextColor::Secondary)),
            )
            .child(
                view()
                    .relative()
                    .w(px(340.0))
                    .h(px(150.0))
                    .overflow_hidden()
                    .child(
                        view()
                            .bind_translate_x(&offset)
                            .on_touch(touch)
                            .child(
                                card().padding(Some(astryx_nsh::SpacingStep::from(4.0))).child(
                                    stack()
                                        .direction(StackDirection::Vertical)
                                        .gap(1.0)
                                        .child(astryx_text("Drag me sideways"))
                                        .child(astryx_text(move || {
                                            format!("velocity {} px/s", velocity.get())
                                        })),
                                ),
                            ),
                    ),
            )
            .child(
                stack()
                    .direction(StackDirection::Horizontal)
                    .gap(2.0)
                    .child(button("Reset position").on_click(reset))
                    .child(astryx_text(move || format!("State: {}", status.get()))),
            ),
    )
}
