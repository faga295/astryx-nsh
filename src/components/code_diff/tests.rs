use super::{
    diff_texts::diff_texts,
    format_icu_simple, infer_language,
    inline_diff::{InlineDiffGranularity, diff_inline_ranges},
    read_unified_diff::{read_unified_diff, split_unified_diff},
    types::{DiffFileStatus, DiffLineKind, UnifiedDiffFileChange},
};

#[test]
fn diff_texts_handles_identical_and_empty() {
    let same = diff_texts(Some("a\nb\n"), Some("a\nb\n"), Some("f.rs"), None, None);
    assert_eq!(same.status, DiffFileStatus::Modified);
    assert!(same.hunks.is_empty());

    let empty = diff_texts(Some(""), Some(""), None, None, None);
    assert!(empty.hunks.is_empty());
}

#[test]
fn diff_texts_detects_added_deleted_and_renamed() {
    let added = diff_texts(None, Some("hello\nworld\n"), Some("new.txt"), None, None);
    assert_eq!(added.status, DiffFileStatus::Added);
    assert_eq!(added.old_path, None);
    assert_eq!(added.new_path.as_deref(), Some("new.txt"));
    assert_eq!(added.hunks.len(), 1);
    assert_eq!(added.hunks[0].header, "@@ -0,0 +1,2 @@");
    assert_eq!(added.hunks[0].lines.len(), 2);

    let deleted = diff_texts(Some("gone\n"), None, Some("old.txt"), None, None);
    assert_eq!(deleted.status, DiffFileStatus::Deleted);
    assert_eq!(deleted.old_path.as_deref(), Some("old.txt"));
    assert_eq!(deleted.new_path, None);
    assert_eq!(deleted.hunks[0].header, "@@ -1 +0,0 @@");

    let renamed = diff_texts(
        Some("x\n"),
        Some("y\n"),
        Some("src/new.rs"),
        Some("src/old.rs"),
        None,
    );
    assert_eq!(renamed.status, DiffFileStatus::Renamed);
    assert_eq!(renamed.old_path.as_deref(), Some("src/old.rs"));
    assert_eq!(renamed.new_path.as_deref(), Some("src/new.rs"));
}

#[test]
fn diff_texts_respects_context_lines_and_nan_fallback() {
    let before = (1..=12)
        .map(|num| format!("line {num}"))
        .collect::<Vec<_>>()
        .join("\n");
    let after = before
        .replace("line 2", "LINE 2")
        .replace("line 11", "LINE 11");

    let split = diff_texts(Some(&before), Some(&after), None, None, Some(1.0));
    assert_eq!(split.hunks.len(), 2);
    assert_eq!(split.hunks[0].header, "@@ -1,3 +1,3 @@");
    assert_eq!(split.hunks[1].header, "@@ -10,3 +10,3 @@");

    let zero = diff_texts(Some(&before), Some(&after), None, None, Some(0.0));
    assert_eq!(zero.hunks.len(), 2);
    assert_eq!(zero.hunks[0].lines.len(), 2);

    let merged = diff_texts(Some(&before), Some(&after), None, None, Some(f64::NAN));
    assert_eq!(merged.hunks.len(), 2);
    assert_eq!(merged.hunks[0].old_lines, 5);
}

#[test]
fn diff_texts_clamps_huge_finite_context_lines_without_overflow() {
    for ctx in [1e20_f64, f64::MAX] {
        let diff = diff_texts(
            Some("a\nb\nc\nd\n"),
            Some("a\nB\nc\nD\n"),
            Some("overflow.txt"),
            None,
            Some(ctx),
        );
        assert_eq!(diff.hunks.len(), 1);
        assert_eq!(diff.hunks[0].old_start, 1);
        assert_eq!(diff.hunks[0].old_lines, 4);
        assert_eq!(diff.hunks[0].new_start, 1);
        assert_eq!(diff.hunks[0].new_lines, 4);
    }
}

#[test]
fn diff_texts_normalizes_crlf_and_trailing_newline() {
    let diff = diff_texts(Some("a\r\nb\r\n"), Some("a\nc\n"), None, None, None);
    assert_eq!(diff.hunks.len(), 1);
    assert_eq!(diff.hunks[0].lines[0].content, "a");
    assert_eq!(diff.hunks[0].lines[1].kind, DiffLineKind::Removed);
    assert_eq!(diff.hunks[0].lines[1].content, "b");
    assert_eq!(diff.hunks[0].lines[2].kind, DiffLineKind::Added);
    assert_eq!(diff.hunks[0].lines[2].content, "c");
}

#[test]
fn inline_diff_word_and_char_modes() {
    assert!(
        diff_inline_ranges("same line", "same line", InlineDiffGranularity::Word)
            .old
            .is_empty()
    );

    let word = diff_inline_ranges(
        "const value = fooBar + 1;",
        "const value = bazQux + 1;",
        InlineDiffGranularity::Word,
    );
    assert_eq!(word.old, vec![(14, 20)]);
    assert_eq!(word.new, vec![(14, 20)]);

    let bridged = diff_inline_ranges(
        "let result = alpha beta gamma;",
        "let result = delta epsilon gamma;",
        InlineDiffGranularity::Word,
    );
    assert_eq!(bridged.old, vec![(13, 23)]);
    assert_eq!(bridged.new, vec![(13, 26)]);

    let indent_only = diff_inline_ranges(
        "  return ok;",
        "    return ok;",
        InlineDiffGranularity::Word,
    );
    assert!(indent_only.old.is_empty());
    assert!(indent_only.new.is_empty());

    let unrelated = diff_inline_ranges("abcdefg", "1234567", InlineDiffGranularity::Char);
    assert!(unrelated.old.is_empty());
    assert!(unrelated.new.is_empty());

    let ch = diff_inline_ranges("colour_value", "color_value", InlineDiffGranularity::Char);
    assert_eq!(ch.old, vec![(4, 5)]);
    assert!(ch.new.is_empty());

    let utf16 = diff_inline_ranges(
        "const icon = '🎉' + oldName;",
        "const icon = '🎉' + newName;",
        InlineDiffGranularity::Word,
    );
    assert_eq!(utf16.old, vec![(20, 27)]);
    assert_eq!(utf16.new, vec![(20, 27)]);
}

#[test]
fn read_unified_diff_parses_bare_hunk_and_no_newline() {
    let patch = "@@ -1,2 +1,2 @@ fn demo()\n-old\n\\ No newline at end of file\n+new\n keep\n";
    let entries = read_unified_diff(patch);
    assert_eq!(entries.len(), 1);
    let file = &entries[0].file;
    assert_eq!(file.old_path, None);
    assert_eq!(file.new_path, None);
    assert_eq!(file.hunks.len(), 1);
    assert_eq!(file.hunks[0].lines.len(), 3);
    assert_eq!(file.hunks[0].lines[0].old_line_number, Some(1));
    assert_eq!(file.hunks[0].lines[1].new_line_number, Some(1));
    assert_eq!(file.hunks[0].lines[2].old_line_number, Some(2));
    assert_eq!(file.hunks[0].lines[2].new_line_number, Some(2));
}

#[test]
fn read_unified_diff_parses_optional_counts_and_zero_length() {
    let patch = "\
diff --git a/a.txt b/a.txt
--- a/a.txt
+++ b/a.txt
@@ -0,0 +1 @@
+first
@@ -5 +6,0 @@
-gone
";
    let entries = read_unified_diff(patch);
    assert_eq!(entries.len(), 1);
    let hunks = &entries[0].file.hunks;
    assert_eq!(hunks.len(), 2);
    assert_eq!(hunks[0].lines[0].new_line_number, Some(1));
    assert_eq!(hunks[1].lines[0].old_line_number, Some(5));
}

#[test]
fn split_unified_diff_multi_file_git_diff() {
    let diff = "\
diff --git a/src/mod.rs b/src/mod.rs
index 1111111..2222222 100644
--- a/src/mod.rs
+++ b/src/mod.rs
@@ -1,2 +1,2 @@
-let a = 1;
+let a = 2;
 let b = 3;
diff --git a/new.txt b/new.txt
new file mode 100644
--- /dev/null
+++ b/new.txt
@@ -0,0 +1,2 @@
+one
+two
diff --git a/old.txt b/old.txt
deleted file mode 100644
--- a/old.txt
+++ /dev/null
@@ -1 +0,0 @@
-bye
diff --git a/from.rs b/to.rs
similarity index 90%
rename from from.rs
rename to to.rs
--- a/from.rs
+++ b/to.rs
@@ -1 +1 @@
-x
+y
diff --git a/img.png b/img.png
Binary files a/img.png and b/img.png differ
";
    let files = split_unified_diff(diff);
    assert_eq!(files.len(), 5);

    assert_eq!(files[0].change, UnifiedDiffFileChange::Modified);
    assert_eq!(files[0].path.as_deref(), Some("src/mod.rs"));
    assert_eq!(files[0].added, 1);
    assert_eq!(files[0].removed, 1);

    assert_eq!(files[1].change, UnifiedDiffFileChange::Added);
    assert_eq!(files[1].old_path, None);
    assert_eq!(files[1].path.as_deref(), Some("new.txt"));
    assert_eq!(files[1].added, 2);
    assert_eq!(files[1].removed, 0);

    assert_eq!(files[2].change, UnifiedDiffFileChange::Deleted);
    assert_eq!(files[2].old_path.as_deref(), Some("old.txt"));
    assert_eq!(files[2].path, None);
    assert_eq!(files[2].removed, 1);

    assert_eq!(files[3].change, UnifiedDiffFileChange::Renamed);
    assert_eq!(files[3].old_path.as_deref(), Some("from.rs"));
    assert_eq!(files[3].path.as_deref(), Some("to.rs"));

    assert_eq!(files[4].change, UnifiedDiffFileChange::Binary);
    assert_eq!(files[4].path.as_deref(), Some("img.png"));
}

#[test]
fn split_unified_diff_decodes_quoted_utf8_and_skips_only_in() {
    let diff = "\
Only in old: extra.txt
diff -ru old/a.txt new/a.txt
--- old/a.txt\t2026-01-01
+++ new/a.txt\t2026-01-02
@@ -1 +1 @@
-foo
+bar
diff --git \"a/caf\\303\\251.md\" \"b/caf\\303\\251.md\"
--- \"a/caf\\303\\251.md\"
+++ \"b/caf\\303\\251.md\"
@@ -1 +1 @@
-hi
+hey
Binary files a/foo and bar.bin and b/baz.bin differ
";
    let files = split_unified_diff(diff);
    assert_eq!(files.len(), 3);
    assert!(files[0].patch.starts_with("diff -ru old/a.txt new/a.txt\n"));
    assert_eq!(files[1].path.as_deref(), Some("café.md"));
    assert_eq!(files[2].change, UnifiedDiffFileChange::Binary);
    assert_eq!(files[2].old_path.as_deref(), Some("foo and bar.bin"));
    assert_eq!(files[2].path.as_deref(), Some("baz.bin"));
    assert!(split_unified_diff("just plain text").is_empty());
}

#[test]
fn read_unified_diff_handles_format_patch_boundaries_and_crlf() {
    let patch = "\
diff --git a/one.rs b/one.rs\r
--- a/one.rs\r
+++ b/one.rs\r
@@ -1 +1 @@\r
-a\r
+b\r
-- \r
2.45.0\r
From 0123456789abcdef0123456789abcdef01234567 Mon Sep 17 00:00:00 2001\r
diff --git a/two.rs b/two.rs\r
GIT binary patch\r
literal 4\r
";
    let entries = read_unified_diff(patch);
    assert_eq!(entries.len(), 2);
    assert_eq!(entries[0].file.new_path.as_deref(), Some("one.rs"));
    assert_eq!(entries[1].file.new_path.as_deref(), Some("two.rs"));
    assert!(entries[1].file.is_binary);
}

#[test]
fn language_inference_and_icu_formatting() {
    assert_eq!(
        infer_language(Some("src/app.tsx"), None),
        crate::CodeLanguageInput::Identifier("tsx".into())
    );
    assert_eq!(
        infer_language(Some("lib/main.rs"), None),
        crate::CodeLanguageInput::Identifier("rust".into())
    );
    assert_eq!(
        infer_language(Some("README"), None),
        crate::CodeLanguageInput::Identifier("plaintext".into())
    );
    assert_eq!(
        format_icu_simple(
            "Large change: {count, plural, one {# line} other {# lines}}",
            &[("count", "1")],
            "en"
        ),
        "Large change: 1 line"
    );
    assert_eq!(
        format_icu_simple(
            "Large change: {count, plural, one {# line} other {# lines}}",
            &[("count", "4")],
            "en"
        ),
        "Large change: 4 lines"
    );
    assert_eq!(
        format_icu_simple(
            "{side, select, old {Original line {line, number}} other {Changed line {line, number}}}",
            &[("side", "old"), ("line", "12")],
            "en"
        ),
        "Original line 12"
    );
}

#[cfg(not(target_arch = "wasm32"))]
mod headless {
    use crate::{
        CodeDiffAnnotationRenderer, CodeDiffLineRef, CodeDiffSide, CodeDiffSource,
        CodeDiffViewMode, code_diff,
    };
    use nsh_core::{
        geometry::{px, size},
        platform::{ColorScheme, Idiom, Os},
        prelude::*,
    };
    use nsh_engine::{Bundle, EngineConfig};
    use nsh_testing::{Headless, windowed_root};

    fn start_js(source: &str, viewport: (f32, f32)) -> Result<Headless, String> {
        let mut config = EngineConfig::new(Bundle::source(source.to_owned()));
        config.ui_sets = crate::package_ui_sets();
        config.environment.os = Os::MacOs;
        config.environment.idiom = Idiom::Desktop;
        config.environment.color_scheme = ColorScheme::Light;
        config.viewport = size(px(viewport.0), px(viewport.1));
        Headless::start(config).map_err(|err| err.to_string())
    }

    fn start_rust<C: Component + 'static>(viewport: (f32, f32)) -> Result<Headless, String>
    where
        C::Props: Default,
    {
        let mut config = EngineConfig::new(windowed_root::<C>());
        config.environment.os = Os::MacOs;
        config.environment.idiom = Idiom::Desktop;
        config.environment.color_scheme = ColorScheme::Light;
        config.viewport = size(px(viewport.0), px(viewport.1));
        Headless::start(config).map_err(|err| err.to_string())
    }

    fn node_text(node: &nsh_testing::LayoutNode) -> Option<&str> {
        node.text.as_ref().map(|t| t.text.text.as_str())
    }

    fn text_y_positions(app: &mut Headless, target: &str) -> Vec<(f32, f32)> {
        let mut out: Vec<(f32, f32)> = app
            .screen()
            .layout_nodes()
            .into_iter()
            .filter(|node| node_text(node) == Some(target))
            .map(|node| (node.bounds.origin.x.0, node.bounds.origin.y.0))
            .collect();
        out.sort_by(|a, b| a.0.total_cmp(&b.0));
        out
    }

    #[test]
    fn c1_split_unwrapped_scroll_stays_synced_without_snapback() -> Result<(), String> {
        let long_line = "x".repeat(400);
        let source = format!(
            r#"
import {{ mount, View }} from 'nsh';
import {{ CodeDiff }} from 'astryx-nsh/native';
mount(() => View({{
  style: {{ width: 400 }},
  children: CodeDiff({{
    source: {{ before: '{long_line}\nsecond\n', after: 'short\nshort2\n' }},
    viewMode: 'split',
    isWrapped: false,
  }}),
}}));
"#
        );
        let mut app = start_js(&source, (400.0, 400.0))?;
        app.wait_for("role:group[Original code]")?;
        app.wait_for("role:group[Changed code]")?;

        let old_id = app.screen().id("role:group[Original code]")?;
        let new_id = app.screen().id("role:group[Changed code]")?;
        let nodes = app.screen().layout_nodes();
        let old_content_w = nodes
            .iter()
            .find(|n| n.id == old_id)
            .and_then(|n| n.scroll.as_ref()?.content_size.map(|c| c.width.0))
            .ok_or("missing old content width")?;
        let new_content_w = nodes
            .iter()
            .find(|n| n.id == new_id)
            .and_then(|n| n.scroll.as_ref()?.content_size.map(|c| c.width.0))
            .ok_or("missing new content width")?;
        assert!(
            (old_content_w - new_content_w).abs() < 2.0,
            "expected matching scrollWidth, got old={old_content_w} new={new_content_w}"
        );

        let before_x = app
            .screen()
            .layout_nodes()
            .into_iter()
            .find(|n| node_text(n).is_some_and(|t| t.starts_with("xxxx")))
            .map(|n| n.bounds.origin.x.0)
            .ok_or("missing long line before scroll")?;

        app.scroll("role:group[Original code]", px(300.))?;
        app.settle();
        app.settle();

        let after_x = app
            .screen()
            .layout_nodes()
            .into_iter()
            .find(|n| node_text(n).is_some_and(|t| t.starts_with("xxxx")))
            .map(|n| n.bounds.origin.x.0)
            .ok_or("missing long line after scroll")?;

        assert!(
            after_x < before_x - 200.0,
            "expected wider pane to stay scrolled (before={before_x}, after={after_x})"
        );
        Ok(())
    }

    #[test]
    fn c2_split_unwrapped_annotations_keep_rows_aligned() -> Result<(), String> {
        #[component]
        fn OldOnlyScene() -> impl IntoElement {
            view().w(px(800.)).child(
                code_diff()
                    .source(CodeDiffSource::Text {
                        before: Some("lineA\nlineB\nlineC\nlineD\n".into()),
                        after: Some("lineA\nlineB2\nlineC\nlineD\n".into()),
                        path: Some("demo.txt".into()),
                        old_path: None,
                        context_lines: Some(3.0),
                    })
                    .view_mode(CodeDiffViewMode::Split)
                    .is_wrapped(false)
                    .render_line_annotation(Some(CodeDiffAnnotationRenderer::new(
                        |line_ref: &CodeDiffLineRef| {
                            if line_ref.side == CodeDiffSide::Old && line_ref.line_number == 2 {
                                Some(view().h(px(60.)).child(text("ONLY_OLD_COMMENT")))
                            } else {
                                None
                            }
                        },
                    ))),
            )
        }

        let mut app = start_rust::<OldOnlyScene>((800.0, 600.0))?;
        app.wait_for("text:ONLY_OLD_COMMENT")?;
        app.settle();
        app.settle();

        for label in ["lineC", "lineD"] {
            let positions = text_y_positions(&mut app, label);
            assert_eq!(positions.len(), 2, "expected 2 copies of {label}, got {positions:?}");
            assert!(
                (positions[0].1 - positions[1].1).abs() < 1.0,
                "{label} drifted vertically: old_y={} new_y={}",
                positions[0].1,
                positions[1].1
            );
        }

        #[component]
        fn ContextAnnotationScene() -> impl IntoElement {
            view().w(px(800.)).child(
                code_diff()
                    .source(CodeDiffSource::Text {
                        before: Some("ctx1\nold2\nctx3\nctx4\n".into()),
                        after: Some("ctx1\nnew2\nctx3\nctx4\n".into()),
                        path: Some("ctx.txt".into()),
                        old_path: None,
                        context_lines: Some(3.0),
                    })
                    .view_mode(CodeDiffViewMode::Split)
                    .is_wrapped(false)
                    .render_line_annotation(Some(CodeDiffAnnotationRenderer::new(
                        |line_ref: &CodeDiffLineRef| {
                            if line_ref.side == CodeDiffSide::New && line_ref.line_number == 1 {
                                Some(view().h(px(48.)).child(text("CTX_COMMENT")))
                            } else {
                                None
                            }
                        },
                    ))),
            )
        }

        let mut app2 = start_rust::<ContextAnnotationScene>((800.0, 600.0))?;
        app2.wait_for("text:CTX_COMMENT")?;
        app2.settle();
        app2.settle();

        for label in ["ctx3", "ctx4"] {
            let positions = text_y_positions(&mut app2, label);
            assert_eq!(positions.len(), 2, "expected 2 copies of {label}, got {positions:?}");
            assert!(
                (positions[0].1 - positions[1].1).abs() < 1.0,
                "{label} drifted vertically after context annotation: old_y={} new_y={}",
                positions[0].1,
                positions[1].1
            );
        }

        let tsx_source = r#"
import { mount, View, Text } from 'nsh';
import { CodeDiff } from 'astryx-nsh/native';
mount(() => View({
  style: { width: 800 },
  children: CodeDiff({
    source: { before: 'a\nb\nc\nd\n', after: 'a\nB\nc\nd\n' },
    viewMode: 'split',
    isWrapped: false,
    renderLineAnnotation: (ref) => {
      if (ref.side === 'old' && ref.lineNumber === 2) {
        return View({ style: { height: 60 }, children: Text({ children: 'TSX_COMMENT' }) });
      }
      return null;
    },
  }),
}));
"#;
        let mut app3 = start_js(tsx_source, (800.0, 600.0))?;
        app3.wait_for("text:TSX_COMMENT")?;
        app3.settle();
        app3.settle();

        for label in ["c", "d"] {
            let positions = text_y_positions(&mut app3, label);
            assert_eq!(positions.len(), 2, "expected 2 copies of {label}, got {positions:?}");
            assert!(
                (positions[0].1 - positions[1].1).abs() < 1.0,
                "TSX {label} drifted vertically: old_y={} new_y={}",
                positions[0].1,
                positions[1].1
            );
        }

        Ok(())
    }

    #[test]
    fn c3_split_unwrapped_has_single_fold_button_and_aligned_rows() -> Result<(), String> {
        #[component]
        fn Scene() -> impl IntoElement {
            let before: String = (0..5001).map(|i| format!("old_{i}\n")).collect();
            let after: String = (0..5001).map(|i| format!("new_{i}\n")).collect();
            view().w(px(900.)).child(
                code_diff()
                    .source(CodeDiffSource::Text {
                        before: Some(before.into()),
                        after: Some(after.into()),
                        path: Some("big_replace.txt".into()),
                        old_path: None,
                        context_lines: Some(3.0),
                    })
                    .view_mode(CodeDiffViewMode::Split)
                    .is_wrapped(false),
            )
        }

        let mut app = start_rust::<Scene>((900.0, 600.0))?;
        app.wait_for("text:Show full diff")?;
        app.settle();

        assert_eq!(
            app.screen().count("role:button[Show full diff]")?,
            1,
            "expected only one Show full diff button in split mode"
        );
        let show_text_count = app
            .screen()
            .texts()
            .into_iter()
            .filter(|t| *t == "Show full diff")
            .count();
        assert_eq!(
            show_text_count, 1,
            "expected only one Show full diff text node in split mode"
        );

        // Only the single left-pane button should exist after expanding too.
        app.press("role:button[Show full diff]")?;
        app.wait_for("text:Hide full diff")?;
        app.settle();
        assert_eq!(
            app.screen().count("role:button[Hide full diff]")?,
            1,
            "expected only one Hide full diff button when expanded"
        );
        Ok(())
    }

    #[test]
    fn c3_split_unwrapped_fold_placeholder_aligns_following_rows() -> Result<(), String> {
        #[component]
        fn Scene() -> impl IntoElement {
            let mut before = String::from("head_ctx\n");
            let mut after = String::from("head_ctx\n");
            for i in 0..5001 {
                before.push_str(&format!("old_{i}\n"));
                after.push_str(&format!("new_{i}\n"));
            }
            before.push_str("tail_ctx\n");
            after.push_str("tail_ctx\n");
            view().w(px(900.)).child(
                code_diff()
                    .source(CodeDiffSource::Text {
                        before: Some(before.into()),
                        after: Some(after.into()),
                        path: Some("r.txt".into()),
                        old_path: None,
                        context_lines: Some(3.0),
                    })
                    .view_mode(CodeDiffViewMode::Split)
                    .is_wrapped(false),
            )
        }
        let mut app = start_rust::<Scene>((900.0, 600.0))?;
        app.wait_for("text:Show full diff")?;
        app.settle();
        app.settle();
        assert_eq!(app.screen().count("role:button[Show full diff]")?, 1);
        let positions = text_y_positions(&mut app, "tail_ctx");
        assert_eq!(
            positions.len(),
            2,
            "expected 2 copies of tail_ctx, got {positions:?}"
        );
        assert!(
            (positions[0].1 - positions[1].1).abs() < 1.0,
            "tail_ctx drifted vertically after fold banner: old_y={} new_y={}",
            positions[0].1,
            positions[1].1
        );
        Ok(())
    }

    #[test]
    fn c4_annotated_large_file_and_replaced_block_start_expanded_and_collapse() -> Result<(), String>
    {
        #[component]
        fn LargeFileAnnotated() -> impl IntoElement {
            let mut p = String::from(
                "diff --git a/huge.txt b/huge.txt\n--- a/huge.txt\n+++ b/huge.txt\n@@ -1,1 +1,2005 @@\n-old\n",
            );
            for i in 1..=2005 {
                p.push_str(&format!("+line_{i}\n"));
            }
            view().w(px(800.)).child(
                code_diff()
                    .source(CodeDiffSource::Patch {
                        patch: p.into(),
                        path: Some("huge.txt".into()),
                        old_path: None,
                    })
                    .view_mode(CodeDiffViewMode::Unified)
                    .render_line_annotation(Some(CodeDiffAnnotationRenderer::new(
                        |line_ref: &CodeDiffLineRef| {
                            if line_ref.side == CodeDiffSide::New && line_ref.line_number == 10 {
                                Some(text("HIDDEN_FILE_ANNOTATION"))
                            } else {
                                None
                            }
                        },
                    ))),
            )
        }

        let mut app = start_rust::<LargeFileAnnotated>((800.0, 600.0))?;
        app.settle();
        app.wait_for("text:Hide full diff")?;
        assert!(
            app.screen().shows("HIDDEN_FILE_ANNOTATION"),
            "expected large file with annotation to start expanded"
        );
        app.press("role:button[Hide full diff]")?;
        app.wait_for("text:Show full diff")?;
        assert!(
            !app.screen().shows("HIDDEN_FILE_ANNOTATION"),
            "expected user to be able to collapse annotated large file"
        );

        #[component]
        fn LargeFileUnannotated() -> impl IntoElement {
            let mut p = String::from(
                "diff --git a/huge.txt b/huge.txt\n--- a/huge.txt\n+++ b/huge.txt\n@@ -1,1 +1,2005 @@\n-old\n",
            );
            for i in 1..=2005 {
                p.push_str(&format!("+line_{i}\n"));
            }
            view().w(px(800.)).child(
                code_diff()
                    .source(CodeDiffSource::Patch {
                        patch: p.into(),
                        path: Some("huge.txt".into()),
                        old_path: None,
                    })
                    .view_mode(CodeDiffViewMode::Unified)
                    .render_line_annotation(Some(CodeDiffAnnotationRenderer::new(
                        |_: &CodeDiffLineRef| None::<View>,
                    ))),
            )
        }

        let mut app_un = start_rust::<LargeFileUnannotated>((800.0, 600.0))?;
        app_un.wait_for("text:Show full diff")?;
        app_un.settle();
        app_un.settle();
        assert!(
            app_un.screen().shows("Show full diff"),
            "expected unannotated large file to stay collapsed"
        );

        #[component]
        fn ReplacedBlockAnnotated() -> impl IntoElement {
            let before: String = (0..5001).map(|i| format!("old_{i}\n")).collect();
            let after: String = (0..5001).map(|i| format!("new_{i}\n")).collect();
            view().w(px(800.)).child(
                code_diff()
                    .source(CodeDiffSource::Text {
                        before: Some(before.into()),
                        after: Some(after.into()),
                        path: Some("rep.txt".into()),
                        old_path: None,
                        context_lines: Some(3.0),
                    })
                    .view_mode(CodeDiffViewMode::Unified)
                    .render_line_annotation(Some(CodeDiffAnnotationRenderer::new(
                        |line_ref: &CodeDiffLineRef| {
                            if line_ref.side == CodeDiffSide::New && line_ref.line_number == 5 {
                                Some(text("HIDDEN_BLOCK_ANNOTATION"))
                            } else {
                                None
                            }
                        },
                    ))),
            )
        }

        let mut app_rep = start_rust::<ReplacedBlockAnnotated>((800.0, 600.0))?;
        app_rep.settle();
        app_rep.wait_for("text:Hide full diff")?;
        assert!(
            app_rep.screen().shows("HIDDEN_BLOCK_ANNOTATION"),
            "expected replaced block with annotation to start expanded"
        );
        app_rep.press("role:button[Hide full diff]")?;
        app_rep.wait_for("text:Show full diff")?;
        assert!(
            !app_rep.screen().shows("HIDDEN_BLOCK_ANNOTATION"),
            "expected user to be able to collapse annotated replaced block"
        );

        #[component]
        fn ReplacedBlockUnannotated() -> impl IntoElement {
            let before: String = (0..5001).map(|i| format!("old_{i}\n")).collect();
            let after: String = (0..5001).map(|i| format!("new_{i}\n")).collect();
            view().w(px(800.)).child(
                code_diff()
                    .source(CodeDiffSource::Text {
                        before: Some(before.into()),
                        after: Some(after.into()),
                        path: Some("rep.txt".into()),
                        old_path: None,
                        context_lines: Some(3.0),
                    })
                    .view_mode(CodeDiffViewMode::Unified)
                    .render_line_annotation(Some(CodeDiffAnnotationRenderer::new(
                        |_: &CodeDiffLineRef| None::<View>,
                    ))),
            )
        }

        let mut app_rep_un = start_rust::<ReplacedBlockUnannotated>((800.0, 600.0))?;
        app_rep_un.wait_for("text:Show full diff")?;
        app_rep_un.settle();
        app_rep_un.settle();
        assert!(
            app_rep_un.screen().shows("Show full diff"),
            "expected unannotated replaced block to stay collapsed"
        );

        #[component]
        fn ReplacedBlockContextOnlyAnnotation() -> impl IntoElement {
            let mut before = String::from("keep_top\n");
            let mut after = String::from("keep_top\n");
            for i in 0..5001 {
                before.push_str(&format!("old_{i}\n"));
                after.push_str(&format!("new_{i}\n"));
            }
            view().w(px(800.)).child(
                code_diff()
                    .source(CodeDiffSource::Text {
                        before: Some(before.into()),
                        after: Some(after.into()),
                        path: Some("ctx_rep.txt".into()),
                        old_path: None,
                        context_lines: Some(3.0),
                    })
                    .view_mode(CodeDiffViewMode::Unified)
                    .render_line_annotation(Some(CodeDiffAnnotationRenderer::new(
                        |line_ref: &CodeDiffLineRef| {
                            if line_ref.side == CodeDiffSide::New && line_ref.line_number == 1 {
                                Some(text("CTX_ONLY_NOTE"))
                            } else {
                                None
                            }
                        },
                    ))),
            )
        }

        let mut app_ctx = start_rust::<ReplacedBlockContextOnlyAnnotation>((800.0, 600.0))?;
        app_ctx.wait_for("text:CTX_ONLY_NOTE")?;
        app_ctx.settle();
        app_ctx.settle();
        assert!(
            app_ctx.screen().shows("Show full diff"),
            "expected replaced block with context-only annotation to stay collapsed"
        );
        Ok(())
    }

    #[test]
    fn c4_js_large_file_annotation_expands() -> Result<(), String> {
        let mut patch = String::from(
            "diff --git a/huge.txt b/huge.txt\n--- a/huge.txt\n+++ b/huge.txt\n@@ -1,1 +1,2005 @@\n-old\n",
        );
        for i in 1..=2005 {
            patch.push_str(&format!("+line_{i}\n"));
        }
        let source = format!(
            r#"
import {{ mount, View, Text }} from 'nsh';
import {{ CodeDiff }} from 'astryx-nsh/native';
const patch = {patch:?};
mount(() => View({{
  style: {{ width: 800 }},
  children: CodeDiff({{
    source: {{ patch }},
    viewMode: 'unified',
    renderLineAnnotation: (ref) => {{
      if (ref.side === 'new' && ref.lineNumber === 10) {{
        return Text({{ children: 'JS_HIDDEN_FILE_NOTE' }});
      }}
      return null;
    }},
  }}),
}}));
"#
        );
        let mut app = start_js(&source, (800.0, 600.0))?;
        app.wait_for("text:Hide full diff")?;
        app.settle();
        assert!(
            app.screen().shows("JS_HIDDEN_FILE_NOTE"),
            "expected JS large file with annotation to start expanded"
        );
        Ok(())
    }

    #[test]
    fn s4_large_file_unannotated_js_mounts_o1_nodes() -> Result<(), String> {
        let mut patch = String::from(
            "diff --git a/huge.txt b/huge.txt\n--- a/huge.txt\n+++ b/huge.txt\n@@ -1,1 +1,3000 @@\n-old\n",
        );
        for i in 1..=3000 {
            patch.push_str(&format!("+line_{i}\n"));
        }
        let source = format!(
            r#"
import {{ mount, View }} from 'nsh';
import {{ CodeDiff }} from 'astryx-nsh/native';
const patch = {patch:?};
mount(() => View({{
  style: {{ width: 800 }},
  children: CodeDiff({{
    source: {{ patch }},
    viewMode: 'unified',
    renderLineAnnotation: () => null,
  }}),
}}));
"#
        );
        let mut app = start_js(&source, (800.0, 600.0))?;
        app.wait_for("text:Show full diff")?;
        app.settle();
        app.settle();
        assert!(
            app.screen().shows("Show full diff"),
            "expected unannotated 3000-line JS diff to stay folded"
        );
        let node_count = app.screen().layout_nodes().len();
        assert!(
            node_count < 100,
            "expected O(1) layout nodes for folded 3000-line diff, got {node_count}"
        );
        Ok(())
    }

    #[test]
    fn s4_js_zero_height_annotation_expands_and_removal_refolds() -> Result<(), String> {
        let mut patch = String::from(
            "diff --git a/huge.txt b/huge.txt\n--- a/huge.txt\n+++ b/huge.txt\n@@ -1,1 +1,2005 @@\n-old\n",
        );
        for i in 1..=2005 {
            patch.push_str(&format!("+line_{i}\n"));
        }
        let source = format!(
            r#"
import {{ mount, signal, View }} from 'nsh';
import {{ Button, CodeDiff }} from 'astryx-nsh/native';
const patch = {patch:?};
const hasAnnotation = signal(true);
const withZeroHeightNote = (ref) => {{
  if (ref.side === 'new' && ref.lineNumber === 10) {{
    return View({{}});
  }}
  return null;
}};
const withoutNote = () => null;
mount(() => View({{
  style: {{ width: 800 }},
  children: [
    Button({{
      label: 'Toggle annotation',
      onClick: () => hasAnnotation.set(!hasAnnotation()),
    }}),
    CodeDiff({{
      source: {{ patch }},
      viewMode: 'unified',
      get renderLineAnnotation() {{
        return hasAnnotation() ? withZeroHeightNote : withoutNote;
      }},
    }}),
  ],
}}));
"#
        );
        let mut app = start_js(&source, (800.0, 600.0))?;
        app.wait_for("text:Hide full diff")?;
        app.settle();
        assert!(
            app.screen().shows("Hide full diff"),
            "expected zero-height non-null annotation to expand large diff"
        );

        app.press("role:button[Toggle annotation]")?;
        app.wait_for("text:Show full diff")?;
        app.settle();
        assert!(
            app.screen().shows("Show full diff"),
            "expected removing annotation to re-fold large diff"
        );
        Ok(())
    }
}
