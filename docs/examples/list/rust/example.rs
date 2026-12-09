use astryx_nsh::{list, list_item};
use nsh_core::prelude::*;

pub fn scene() -> impl IntoElement {
    view().p(px(24.)).child(
        list()
            .child(list_item("Notifications").description("Manage your alerts"))
            .child(list_item("Privacy").description("Control your data"))
            .child(list_item("Security").description("Password and 2FA")),
    )
}
