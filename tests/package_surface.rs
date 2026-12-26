//! Contract tests for the Astryx NSH Package Surface vs. the internal Native UI Set.
use nsh_core::element::description::{ExportKind, SetDescription};
use serde_json::Value;
use std::collections::BTreeSet;
use std::fs;
use std::path::Path;

fn extract_export_blocks(source: &str) -> (BTreeSet<String>, BTreeSet<String>) {
    let mut values = BTreeSet::new();
    let mut types = BTreeSet::new();
    let mut rest = source;
    while let Some(idx) = rest.find("export ") {
        let after = &rest[idx + "export ".len()..];
        let (type_only, body_start) = if let Some(stripped) = after.strip_prefix("type {") {
            (true, stripped)
        } else if let Some(stripped) = after.strip_prefix('{') {
            (false, stripped)
        } else {
            rest = after;
            continue;
        };
        let Some(end) = body_start.find('}') else {
            break;
        };
        let block = &body_start[..end];
        for raw in block.split(',') {
            let item = raw
                .lines()
                .map(|line| line.split("//").next().unwrap_or(""))
                .collect::<Vec<_>>()
                .join(" ");
            let item = item.trim();
            if item.is_empty() {
                continue;
            }
            let (item_type_only, spec) = match item.strip_prefix("type ") {
                Some(s) => (true, s.trim()),
                None => (type_only, item),
            };
            let exported = spec.split(" as ").last().unwrap_or(spec).trim().to_owned();
            if item_type_only {
                types.insert(exported);
            } else {
                values.insert(exported);
            }
        }
        rest = &body_start[end + 1..];
    }
    (values, types)
}

#[test]
fn package_ui_sets_mount_single_native_specifier() {
    let native = astryx_nsh::registry();
    assert_eq!(native.specifier(), Some("astryx-nsh/native"));

    let sets = astryx_nsh::package_ui_sets();
    let specifiers: Vec<_> = sets.iter().map(|set| set.specifier()).collect();
    assert_eq!(
        specifiers,
        vec![Some("nsh/base"), Some("astryx-nsh/native")]
    );
}

#[test]
fn package_surface_hides_runtime_bridges_and_covers_all_public_native_controls() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    let manifest: Value =
        serde_json::from_str(&fs::read_to_string(root.join("nsh.json")).expect("nsh.json"))
            .expect("valid nsh.json");
    let exports = manifest["exports"].as_object().expect("exports map");
    assert!(exports.contains_key("astryx-nsh"));

    let forbidden_public: BTreeSet<&str> = [
        "NativeFunctionBridge",
        "AbortProbeBridge",
        "LanguageBridge",
        "NativeContentBridge",
        "NativeRendererBridge",
        "MarkdownDiagnostics",
        "NativeRouterLink",
        "AvatarLinkContent",
        "NativeLayerSurface",
        "ComponentIconProvider",
        "NativeIndicatorProvider",
        "LabelFieldHost",
        "TableRowStatusMarker",
        "ColumnSettingsTransform",
        "ColumnSettingsTarget",
        "ColumnSettingsActions",
        "RowIndexTarget",
        "TableRowSelectionBinding",
        "TableDetailBinding",
        "TableTreeBinding",
        "TableGeometry",
        "TableColumnGeometry",
        "CommandPaletteActions",
        "tablePluginSlots",
        "tableCollationRanks",
    ]
    .into_iter()
    .collect();

    let type_only_handles: BTreeSet<&str> = [
        "Animator",
        "AppShellMobileContextValue",
        "DragToSnapPoints",
        "PanGesture",
        "Reorderable",
        "SnapPaging",
        "BaseTypeaheadHandle",
        "ButtonClickEvent",
        "CalendarHandle",
        "CarouselHandle",
        "ChatEditorControl",
        "CheckboxChangeEvent",
        "CheckboxEventTarget",
        "CheckboxFocusEvent",
        "ComplexSelectorHandle",
        "MultiSelectorHandle",
        "PowerSearchCustomEditorProps",
        "PowerSearchHandle",
        "RichTextEditorHandle",
        "SearchContext",
        "SideNavImperativeCollapseHandle",
        "StaticSearchSource",
        "TabListState",
        "TextClipboardData",
        "TextEntryEvent",
        "ToastContent",
        "TokenizerHandle",
    ]
    .into_iter()
    .collect();

    let mut all_public_values = BTreeSet::new();
    let mut all_public_types = BTreeSet::new();

    for (specifier, rel_path) in exports {
        let rel = rel_path.as_str().expect("string export path");
        let entry_path = root.join(rel);
        assert!(
            entry_path.is_file(),
            "missing entry file {rel} for {specifier}"
        );
        let source = fs::read_to_string(&entry_path).expect("read entry source");
        assert!(
            !source.contains("export *"),
            "{rel} must not use wildcard re-exports"
        );
        let (vals, tys) = extract_export_blocks(&source);
        for name in vals.iter().chain(tys.iter()) {
            assert!(
                !forbidden_public.contains(name.as_str()),
                "internal bridge or helper `{name}` leaked onto `{specifier}` ({rel})"
            );
        }
        for val in &vals {
            assert!(
                !type_only_handles.contains(val.as_str()),
                "control handle/event `{val}` must be exported with `export type`, not as a runtime value in `{specifier}` ({rel})"
            );
        }
        if specifier == "astryx-nsh" {
            all_public_values.extend(vals);
            all_public_types.extend(tys);
            if source.contains("export const BaseTypeahead") {
                all_public_values.insert("BaseTypeahead".into());
            }
        }
    }

    // Every runtime component/function registered on astryx-nsh/native must either be
    // exported on the root Package Surface or explicitly classified as internal.
    let set = SetDescription::of(&astryx_nsh::registry()).expect("native UI set description");
    for export in &set.exports {
        if export.kind == ExportKind::Class {
            assert!(
                forbidden_public.contains(export.name.as_str())
                    || type_only_handles.contains(export.name.as_str()),
                "unclassified native class `{}`: mark as internal in test or type-only handle",
                export.name
            );
            if type_only_handles.contains(export.name.as_str()) {
                assert!(
                    all_public_types.contains(&export.name),
                    "public handle/event type `{}` is missing from src/index.ts `export type`",
                    export.name
                );
            }
            continue;
        }
        if forbidden_public.contains(export.name.as_str()) {
            continue;
        }
        assert!(
            all_public_values.contains(&export.name),
            "public native export `{}` ({:?}) is registered in src/lib.rs but missing from src/index.ts",
            export.name,
            export.kind
        );
    }
}
