use astryx_nsh::{
    BreadcrumbMenu, ButtonClickHandler, DropdownMenuOption, IconSize, NodeContent, SpacingStep,
    TextType, breadcrumb_item, breadcrumbs, icon, v_stack,
};
use nsh_core::prelude::*;

pub fn scene() -> impl IntoElement {
    let project = signal("Atlas");
    let location = signal(SharedString::from("Atlas / Settings"));

    let project_option = move |name: &'static str| DropdownMenuOption {
        label: NodeContent::from(name),
        on_click: Some(ButtonClickHandler::new(move |_| {
            project.set(name);
            location.set(SharedString::from(format!("{name} / Settings")));
        })),
        ..Default::default()
    };

    view().p(px(24.)).child(
        v_stack()
            .gap(SpacingStep::from(3.))
            .child(
                breadcrumbs()
                    .label(Some("Project trail".into()))
                    .child(
                        breadcrumb_item()
                            .href("/")
                            .start_icon(Some(NodeContent::new(|| icon("home").size(IconSize::Sm))))
                            .click_handler(Some(ButtonClickHandler::new(move |event| {
                                event.prevent_default();
                                location.set(SharedString::from("Workspace"));
                            })))
                            .children("Workspace"),
                    )
                    .child(
                        breadcrumb_item()
                            .menu(Some(BreadcrumbMenu::Items(vec![
                                project_option("Atlas"),
                                project_option("Beacon"),
                                project_option("Cobalt"),
                            ])))
                            .children(move || NodeContent::from(project.get())),
                    )
                    .child(breadcrumb_item().is_current(true).children("Settings")),
            )
            .child(
                astryx_nsh::text(move || SharedString::from(format!("Location: {}", location.get())))
                    .text_type(TextType::Supporting),
            ),
    )
}
