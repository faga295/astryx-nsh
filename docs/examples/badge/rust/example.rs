use astryx_nsh::{
    BadgeVariant, SpacingStep, StackAlignment, StackDirection, StackWrap, badge, stack,
};
use nsh_core::prelude::*;

pub fn scene() -> impl IntoElement {
    view().p(px(24.)).child(
        stack()
            .direction(StackDirection::Vertical)
            .gap(SpacingStep::from(4.))
            .h_align(Some(StackAlignment::Center))
            .child(
                stack()
                    .direction(StackDirection::Horizontal)
                    .gap(SpacingStep::from(2.))
                    .wrap(StackWrap::Wrap)
                    .child(badge().label("Neutral").variant(BadgeVariant::Neutral))
                    .child(badge().label("Info").variant(BadgeVariant::Info))
                    .child(badge().label("Success").variant(BadgeVariant::Success))
                    .child(badge().label("Warning").variant(BadgeVariant::Warning))
                    .child(badge().label("Error").variant(BadgeVariant::Error)),
            )
            .child(
                stack()
                    .direction(StackDirection::Horizontal)
                    .gap(SpacingStep::from(2.))
                    .wrap(StackWrap::Wrap)
                    .child(badge().label("Blue").variant(BadgeVariant::Blue))
                    .child(badge().label("Purple").variant(BadgeVariant::Purple))
                    .child(badge().label("Pink").variant(BadgeVariant::Pink))
                    .child(badge().label("Teal").variant(BadgeVariant::Teal))
                    .child(badge().label("Orange").variant(BadgeVariant::Orange)),
            ),
    )
}
