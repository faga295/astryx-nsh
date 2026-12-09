use astryx_nsh::{FieldStatusVariant, InputStatusType, field_status, v_stack};
use nsh_core::prelude::*;

pub fn scene() -> impl IntoElement {
    view().p(px(24.)).child(
        v_stack()
            .gap(4.0)
            .child(
                field_status()
                    .status_type(InputStatusType::Error)
                    .message("This field is required")
                    .variant(FieldStatusVariant::Detached),
            )
            .child(
                field_status()
                    .status_type(InputStatusType::Warning)
                    .message("This username is already taken by another team")
                    .variant(FieldStatusVariant::Detached),
            )
            .child(
                field_status()
                    .status_type(InputStatusType::Success)
                    .message("Your changes have been saved")
                    .variant(FieldStatusVariant::Detached),
            ),
    )
}
