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
