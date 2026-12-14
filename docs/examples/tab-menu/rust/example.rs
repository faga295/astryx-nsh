use astryx_nsh::{
    IconSize, NodeContent, StackDirection, TabMenuOption, TextColor, icon, stack, tab, tab_list,
    tab_menu, text,
};
use nsh_core::prelude::*;

fn description(value: &str) -> &'static str {
    match value {
        "activity" => "Recent deploys, commits, and audit events.",
        "settings" => "General configuration and workspace defaults.",
        "security" => "Access policies, SSO, and audit retention.",
        "billing" => "Invoices, seat usage, and payment methods.",
        _ => "Workspace summary and health metrics.",
    }
}

pub fn scene() -> impl IntoElement {
    let value = signal(SharedString::new_static("overview"));

    view().p(px(24.)).child(
        stack()
            .direction(StackDirection::Vertical)
            .gap(4.0)
            .child(
                tab_list()
                    .value(move || value.get())
                    .on_change(move |next: &SharedString| value.set(next.clone()))
                    .has_divider(true)
                    .accessibility_label(Some(SharedString::from("Workspace sections")))
                    .child(tab().value("overview").label("Overview"))
                    .child(tab().value("activity").label("Activity"))
                    .child(tab_menu().label("More").options(vec![
                        TabMenuOption {
                            value: "settings".into(),
                            label: "Settings".into(),
                            icon: Some(NodeContent::new(|| icon("settings").size(IconSize::Sm))),
                        },
                        TabMenuOption {
                            value: "security".into(),
                            label: "Security".into(),
                            icon: Some(NodeContent::new(|| icon("shield").size(IconSize::Sm))),
                        },
                        TabMenuOption {
                            value: "billing".into(),
                            label: "Billing".into(),
                            icon: Some(NodeContent::new(|| icon("document").size(IconSize::Sm))),
                        },
                    ])),
            )
            .child(
                text(move || SharedString::from(description(value.get().as_ref())))
                    .color(Some(TextColor::Secondary)),
            ),
    )
}
