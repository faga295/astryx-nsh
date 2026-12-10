use astryx_nsh::{
    CardVariant, CodeBlockLength, GridColumns, NodeContent, ScrollableAreaAxis, ScrollableAreaRole,
    SpacingStep, TextColor, TextType, TextWeight, card, grid, heading, scrollable_area,
    text as astryx_text, v_stack,
};
use nsh_core::prelude::*;

struct FileEntry {
    title: &'static str,
    meta: &'static str,
}

struct FileSection {
    label: &'static str,
    files: &'static [FileEntry],
}

const SECTIONS: &[FileSection] = &[
    FileSection {
        label: "Recently opened",
        files: &[
            FileEntry {
                title: "Q3 launch brief",
                meta: "Edited 2 days ago",
            },
            FileEntry {
                title: "Pricing rework",
                meta: "Edited 3 days ago",
            },
            FileEntry {
                title: "Onboarding flow v4",
                meta: "Edited 4 days ago",
            },
            FileEntry {
                title: "Support macros",
                meta: "Edited last week",
            },
        ],
    },
    FileSection {
        label: "Shared with you",
        files: &[
            FileEntry {
                title: "Brand refresh",
                meta: "Priya Raman",
            },
            FileEntry {
                title: "Checkout audit",
                meta: "Tomas Lindqvist",
            },
            FileEntry {
                title: "Partner deck",
                meta: "Ines Okafor",
            },
            FileEntry {
                title: "Research synthesis",
                meta: "Mei Watanabe",
            },
        ],
    },
    FileSection {
        label: "Archived",
        files: &[
            FileEntry {
                title: "2025 roadmap",
                meta: "Archived in March",
            },
            FileEntry {
                title: "Legacy pricing",
                meta: "Archived in March",
            },
            FileEntry {
                title: "Old brand kit",
                meta: "Archived in January",
            },
            FileEntry {
                title: "Beta feedback",
                meta: "Archived in January",
            },
        ],
    },
];

pub fn scene() -> impl IntoElement {
    let mut content = v_stack().gap(4.0).child(
        v_stack()
            .gap(0.5)
            .child(heading(3, "Workspace files"))
            .child(astryx_text("12 files across 3 sections").text_type(TextType::Supporting)),
    );

    for section in SECTIONS {
        let mut cards = grid()
            .columns(GridColumns::Fixed(2))
            .gap(SpacingStep::from(2.0));
        for file in section.files {
            cards = cards.child(
                card()
                    .variant(CardVariant::Muted)
                    .padding(Some(SpacingStep::from(3.0)))
                    .children(Some(NodeContent::element(
                        v_stack()
                            .gap(1.0)
                            .child(
                                astryx_text(file.title)
                                    .weight(TextWeight::Medium)
                                    .max_lines(1u32),
                            )
                            .child(
                                astryx_text(file.meta)
                                    .text_type(TextType::Supporting)
                                    .max_lines(1u32),
                            ),
                    ))),
            );
        }
        content = content.child(
            v_stack()
                .gap(2.0)
                .child(
                    astryx_text(section.label)
                        .text_type(TextType::Label)
                        .color(TextColor::Secondary),
                )
                .child(cards),
        );
    }

    view().p(px(24.0)).child(
        card()
            .width(Some(CodeBlockLength::Points(380.0)))
            .max_width(Some(CodeBlockLength::Css("100%".into())))
            .padding(Some(SpacingStep::from(0.0)))
            .children(Some(NodeContent::element(
                scrollable_area("Workspace files")
                    .axis(ScrollableAreaAxis::Block)
                    .role(ScrollableAreaRole::Region)
                    .height(Some(DefiniteLength::from(px(300.0))))
                    .padding(SpacingStep::from(4.0))
                    .child(content),
            ))),
    )
}
