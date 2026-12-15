use astryx_nsh::{
    AnimatorChannel, AnimatorValues, CodeBlockLength, CreateAnimatorOptions, NodeContent,
    SpacingStep, StackDirection, button, card, create_animator, stack, text as astryx_text,
};
use nsh_core::prelude::*;

pub fn scene() -> impl IntoElement {
    let animator = create_animator(Some(CreateAnimatorOptions { initial: None }));
    let status = signal(SharedString::from("At rest"));

    let animate = {
        let animator = animator.clone();
        let status = status;
        move || {
            let animator = animator.clone();
            status.set("Springing".into());
            spawn(async move {
                animator
                    .animate_async(
                        AnimatorValues {
                            x: Some(92.0),
                            scale: Some(1.16),
                            rotate: Some(8.0),
                            ..Default::default()
                        },
                        None,
                    )
                    .await;
                status.set("Settled at target".into());
            });
        }
    };
    let fling = {
        let animator = animator.clone();
        let status = status;
        move || {
            let animator = animator.clone();
            status.set("Coasting".into());
            spawn(async move {
                animator
                    .decay_async(AnimatorValues {
                        x: Some(540.0),
                        ..Default::default()
                    })
                    .await;
                status.set("Coast ended".into());
            });
        }
    };
    let reset = {
        let animator = animator.clone();
        let status = status;
        move || {
            animator.stop();
            animator.set(AnimatorValues {
                x: Some(0.0),
                y: Some(0.0),
                scale: Some(1.0),
                rotate: Some(0.0),
                opacity: Some(1.0),
            });
            status.set("At rest".into());
        }
    };

    view().p(px(24.)).child(
        stack()
            .direction(StackDirection::Vertical)
            .gap(4.0)
            .width(DefiniteLength::from(px(420.0)))
            .child(
                card().padding(Some(SpacingStep::from(5.0))).children(Some(
                    NodeContent::new(move || {
                        view()
                            .bind_opacity(&animator.animated(AnimatorChannel::Opacity))
                            .bind_translate_x(&animator.animated(AnimatorChannel::X))
                            .bind_translate_y(&animator.animated(AnimatorChannel::Y))
                            .bind_scale(&animator.animated(AnimatorChannel::Scale))
                            .bind_rotate(&animator.animated(AnimatorChannel::Rotate))
                            .child(
                                card()
                                    .padding(Some(SpacingStep::from(3.0)))
                                    .width(Some(CodeBlockLength::Points(160.0)))
                                    .children(Some(NodeContent::new(move || {
                                        stack()
                                            .direction(StackDirection::Vertical)
                                            .gap(1.0)
                                            .child(
                                                astryx_text("Animated card")
                                                    .weight(Some(
                                                        astryx_nsh::TextWeight::Semibold,
                                                    )),
                                            )
                                            .child(astryx_text(move || status.get()))
                                    }))),
                            )
                    }),
                )),
            )
            .child(
                stack()
                    .direction(StackDirection::Horizontal)
                    .gap(2.0)
                    .wrap(astryx_nsh::StackWrap::Wrap)
                    .child(button("Animate").on_click(animate))
                    .child(button("Fling").on_click(fling))
                    .child(button("Reset").on_click(reset)),
            ),
    )
}
