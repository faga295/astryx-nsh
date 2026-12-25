//! Public and internal types for `CodeDiff` and `split_unified_diff`.
use crate::CollapsibleConfig;
use nsh_core::{
    element::{IntoProp, JsHost, JsIn, JsOwned, PropError, TsTypes},
    prelude::*,
};

/// What one line of a hunk does: adds, removes, or keeps a line.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PropEnum)]
pub enum DiffLineKind {
    Added,
    Removed,
    Context,
}

/// How a file changed as a whole.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PropEnum)]
pub enum DiffFileStatus {
    Added,
    Deleted,
    Modified,
    Renamed,
}

/// Change category reported by `split_unified_diff`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PropEnum)]
pub enum UnifiedDiffFileChange {
    Modified,
    Added,
    Deleted,
    Renamed,
    Binary,
}

/// One file of a multi-file unified diff. Assignable directly as a `CodeDiff` patch source.
#[derive(Clone, Debug, PartialEq, Eq, JsObject)]
pub struct UnifiedDiffFile {
    /// The file's own unified-diff text, header included.
    pub patch: SharedString,
    /// Path after the change; absent when the file was deleted.
    #[prop(skip_none)]
    pub path: Option<SharedString>,
    /// Path before the change; absent when the file was added.
    #[prop(skip_none)]
    pub old_path: Option<SharedString>,
    /// Kind of change (`binary`, `added`, `deleted`, `renamed`, or `modified`).
    pub change: UnifiedDiffFileChange,
    /// Number of added lines in the file's hunks.
    pub added: u32,
    /// Number of removed lines in the file's hunks.
    pub removed: u32,
}

/// One line of a hunk, without its leading `+`, `-`, or space glyph.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct DiffLine {
    pub kind: DiffLineKind,
    pub content: String,
    pub old_line_number: Option<u32>,
    pub new_line_number: Option<u32>,
}

/// One `@@` hunk: a run of changed lines with their surrounding context.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct DiffHunk {
    pub header: String,
    pub old_start: u32,
    pub old_lines: u32,
    pub new_start: u32,
    pub new_lines: u32,
    pub lines: Vec<DiffLine>,
    pub is_replaced_block: bool,
}

/// Internal model for one file's changes.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct DiffFile {
    pub old_path: Option<String>,
    pub new_path: Option<String>,
    pub status: DiffFileStatus,
    pub is_binary: bool,
    pub hunks: Vec<DiffHunk>,
}

/// One file of a unified diff with its half-open input line span `[line_start, line_end)`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct UnifiedDiffEntry {
    pub file: DiffFile,
    pub line_start: usize,
    pub line_end: usize,
}

/// How hunks are laid out: one column, or old and new side by side.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PropEnum)]
pub enum CodeDiffViewMode {
    #[default]
    Unified,
    Split,
}

/// How a changed line is marked beside its code.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PropEnum)]
pub enum CodeDiffChangeIndicator {
    #[default]
    Classic,
    Bars,
    None,
}

/// How finely to highlight what changed inside a removed/added line pair.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PropEnum)]
pub enum CodeDiffInlineHighlight {
    #[default]
    Word,
    Char,
    None,
}

/// Which version of the file a line number belongs to.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PropEnum)]
pub enum CodeDiffSide {
    Old,
    New,
}

/// Stable identifier for one line of a rendered diff (same in unified and split view).
#[derive(Clone, Debug, PartialEq, Eq, JsObject)]
pub struct CodeDiffLineRef {
    /// `old` is the original file (left in split view), `new` is the changed one.
    pub side: CodeDiffSide,
    /// 1-based line number on `side`.
    pub line_number: u32,
    /// Whether the line was added, removed, or kept unchanged.
    pub kind: DiffLineKind,
    /// The line's text without its diff glyph.
    pub text: SharedString,
}

/// Input source for `CodeDiff`: either two text versions or one file's unified diff patch.
#[derive(Clone, Debug, PartialEq)]
pub enum CodeDiffSource {
    Text {
        before: Option<SharedString>,
        after: Option<SharedString>,
        path: Option<SharedString>,
        old_path: Option<SharedString>,
        context_lines: Option<f64>,
    },
    Patch {
        patch: SharedString,
        path: Option<SharedString>,
        old_path: Option<SharedString>,
    },
}

impl Default for CodeDiffSource {
    fn default() -> Self {
        Self::Patch {
            patch: SharedString::new_static(""),
            path: None,
            old_path: None,
        }
    }
}

impl CodeDiffSource {
    pub fn text(
        before: Option<impl Into<SharedString>>,
        after: Option<impl Into<SharedString>>,
    ) -> Self {
        Self::Text {
            before: before.map(Into::into),
            after: after.map(Into::into),
            path: None,
            old_path: None,
            context_lines: None,
        }
    }

    pub fn patch(patch: impl Into<SharedString>) -> Self {
        Self::Patch {
            patch: patch.into(),
            path: None,
            old_path: None,
        }
    }
}

impl JsValue for CodeDiffSource {
    fn ts_type(types: &mut TsTypes) -> String {
        types.declare("CodeDiffSource", |_| {
            "export type CodeDiffSource = { before: string | null; after: string | null; path?: string; oldPath?: string; contextLines?: number; patch?: never } | { patch: string; path?: string; oldPath?: string; before?: never; after?: never; contextLines?: never };".into()
        })
    }

    fn from_js(value: JsIn<'_>) -> Result<Self, PropError> {
        let patch_field = value.field("patch")?.get();
        let path = Option::<SharedString>::from_js(value.field("path")?.get())?;
        let old_path = Option::<SharedString>::from_js(value.field("oldPath")?.get())?;
        if !patch_field.is_nullish() {
            let patch = SharedString::from_js(patch_field)?;
            return Ok(Self::Patch {
                patch,
                path,
                old_path,
            });
        }
        let before = Option::<SharedString>::from_js(value.field("before")?.get())?;
        let after = Option::<SharedString>::from_js(value.field("after")?.get())?;
        let context_lines = Option::<f64>::from_js(value.field("contextLines")?.get())?;
        Ok(Self::Text {
            before,
            after,
            path,
            old_path,
            context_lines,
        })
    }

    fn to_js<'a>(&self, host: &'a dyn JsHost) -> Result<JsOwned<'a>, PropError> {
        let obj = JsOwned::new(host, host.new_object()?);
        match self {
            Self::Text {
                before,
                after,
                path,
                old_path,
                context_lines,
            } => {
                host.set_field(obj.get().raw(), "before", before.to_js(host)?.into_raw())?;
                host.set_field(obj.get().raw(), "after", after.to_js(host)?.into_raw())?;
                if let Some(path) = path {
                    host.set_field(obj.get().raw(), "path", path.to_js(host)?.into_raw())?;
                }
                if let Some(old_path) = old_path {
                    host.set_field(
                        obj.get().raw(),
                        "oldPath",
                        old_path.to_js(host)?.into_raw(),
                    )?;
                }
                if let Some(context_lines) = context_lines {
                    host.set_field(
                        obj.get().raw(),
                        "contextLines",
                        context_lines.to_js(host)?.into_raw(),
                    )?;
                }
            }
            Self::Patch {
                patch,
                path,
                old_path,
            } => {
                host.set_field(obj.get().raw(), "patch", patch.to_js(host)?.into_raw())?;
                if let Some(path) = path {
                    host.set_field(obj.get().raw(), "path", path.to_js(host)?.into_raw())?;
                }
                if let Some(old_path) = old_path {
                    host.set_field(
                        obj.get().raw(),
                        "oldPath",
                        old_path.to_js(host)?.into_raw(),
                    )?;
                }
            }
        }
        Ok(obj)
    }
}

/// Whether the file header is a disclosure that hides and shows the hunks.
#[derive(Clone, Debug, PartialEq)]
pub enum CodeDiffCollapsible {
    Enabled(bool),
    Config(CollapsibleConfig),
}

impl Default for CodeDiffCollapsible {
    fn default() -> Self {
        Self::Enabled(true)
    }
}

impl CodeDiffCollapsible {
    pub(super) fn enabled(&self) -> bool {
        !matches!(self, Self::Enabled(false))
    }

    pub(super) fn config(&self) -> Option<&CollapsibleConfig> {
        match self {
            Self::Config(config) => Some(config),
            Self::Enabled(_) => None,
        }
    }
}

impl JsValue for CodeDiffCollapsible {
    fn ts_type(types: &mut TsTypes) -> String {
        format!("boolean | {}", CollapsibleConfig::ts_type(types))
    }

    fn from_js(value: JsIn<'_>) -> Result<Self, PropError> {
        match value.as_bool() {
            Some(enabled) => Ok(Self::Enabled(enabled)),
            None => CollapsibleConfig::from_js(value).map(Self::Config),
        }
    }

    fn to_js<'a>(&self, host: &'a dyn JsHost) -> Result<JsOwned<'a>, PropError> {
        match self {
            Self::Enabled(value) => value.to_js(host),
            Self::Config(config) => config.to_js(host),
        }
    }
}

#[doc(hidden)]
pub struct CodeDiffCollapsibleBool;
impl IntoProp<CodeDiffCollapsible, CodeDiffCollapsibleBool> for bool {
    fn into_prop(self) -> Reactive<CodeDiffCollapsible> {
        Reactive::Static(CodeDiffCollapsible::Enabled(self))
    }
}

#[doc(hidden)]
pub struct CodeDiffCollapsibleOptions;
impl IntoProp<CodeDiffCollapsible, CodeDiffCollapsibleOptions> for CollapsibleConfig {
    fn into_prop(self) -> Reactive<CodeDiffCollapsible> {
        Reactive::Static(CodeDiffCollapsible::Config(self))
    }
}
