use astryx_nsh::{BannerStatus, NodeContent, SpacingStep, StackDirection, banner, stack};
use nsh_core::prelude::*;

pub fn scene() -> impl IntoElement {
    view().p(px(24.)).child(
        stack()
            .direction(StackDirection::Vertical)
            .gap(SpacingStep::from(3.))
            .max_width(DefiniteLength::from(px(800.)))
            .child(banner(
                "A new software update is available.",
                BannerStatus::Info,
            ))
            .child(banner(
                "Your changes have been saved.",
                BannerStatus::Success,
            ))
            .child(
                banner("Your trial expires in 3 days.", BannerStatus::Warning)
                    .description(NodeContent::from("Upgrade to keep access to all features.")),
            )
            .child(
                banner("Payment failed.", BannerStatus::Error).description(NodeContent::from(
                    "Update your billing information to continue.",
                )),
            ),
    )
}
