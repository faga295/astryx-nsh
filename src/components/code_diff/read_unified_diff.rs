//! Tolerant unified-diff parser and `split_unified_diff` aligned with upstream Astryx.
use super::types::{
    DiffFile, DiffFileStatus, DiffHunk, DiffLine, DiffLineKind, UnifiedDiffEntry, UnifiedDiffFile,
    UnifiedDiffFileChange,
};

const GIT_HEADER_PREFIX: &str = "diff --git ";
const BINARY_PREFIX: &str = "Binary files ";
const BINARY_SUFFIX: &str = " differ";
const BINARY_SEPARATOR: &str = " and ";

fn is_mail_start(line: &str) -> bool {
    let Some(rest) = line.strip_prefix("From ") else {
        return false;
    };
    let bytes = rest.as_bytes();
    bytes.len() > 40 && bytes[40] == b' ' && bytes[..40].iter().all(u8::is_ascii_hexdigit)
}

fn parse_hunk_header(line: &str) -> Option<(u32, u32, u32, u32)> {
    let rest = line.strip_prefix("@@ -")?;
    let (old_part, rest) = rest.split_once(" +")?;
    let (new_part, _) = rest.split_once(" @@")?;
    let parse_side = |part: &str| -> Option<(u32, u32)> {
        if let Some((start, count)) = part.split_once(',') {
            if start.is_empty()
                || count.is_empty()
                || !start.bytes().all(|b| b.is_ascii_digit())
                || !count.bytes().all(|b| b.is_ascii_digit())
            {
                return None;
            }
            Some((start.parse().ok()?, count.parse().ok()?))
        } else {
            if part.is_empty() || !part.bytes().all(|b| b.is_ascii_digit()) {
                return None;
            }
            Some((part.parse().ok()?, 1))
        }
    };
    let (old_start, old_lines) = parse_side(old_part)?;
    let (new_start, new_lines) = parse_side(new_part)?;
    Some((old_start, old_lines, new_start, new_lines))
}

fn parse_binary_line(line: &str) -> Option<(&str, &str)> {
    let middle = line.strip_prefix(BINARY_PREFIX)?.strip_suffix(BINARY_SUFFIX)?;
    let split = middle.rfind(BINARY_SEPARATOR)?;
    if split == 0 || split + BINARY_SEPARATOR.len() >= middle.len() {
        return None;
    }
    Some((&middle[..split], &middle[split + BINARY_SEPARATOR.len()..]))
}

fn read_quoted(text: &str, start: usize) -> Option<(String, usize)> {
    let bytes_in = text.as_bytes();
    if bytes_in.get(start) != Some(&b'"') {
        return None;
    }
    let mut out = Vec::new();
    let mut idx = start + 1;
    while idx < bytes_in.len() {
        let byte = bytes_in[idx];
        if byte == b'"' {
            let value = String::from_utf8_lossy(&out).into_owned();
            return Some((value, idx + 1));
        }
        if byte == b'\\' && idx + 1 < bytes_in.len() {
            if idx + 3 < bytes_in.len()
                && (b'0'..=b'7').contains(&bytes_in[idx + 1])
                && (b'0'..=b'7').contains(&bytes_in[idx + 2])
                && (b'0'..=b'7').contains(&bytes_in[idx + 3])
            {
                let octal = ((bytes_in[idx + 1] - b'0') as u16) * 64
                    + ((bytes_in[idx + 2] - b'0') as u16) * 8
                    + ((bytes_in[idx + 3] - b'0') as u16);
                out.push((octal & 0xff) as u8);
                idx += 4;
                continue;
            }
            let escaped = match bytes_in[idx + 1] {
                b'a' => Some(0x07),
                b'b' => Some(0x08),
                b't' => Some(0x09),
                b'n' => Some(0x0a),
                b'v' => Some(0x0b),
                b'f' => Some(0x0c),
                b'r' => Some(0x0d),
                b'"' => Some(b'"'),
                b'\\' => Some(b'\\'),
                _ => None,
            };
            if let Some(code) = escaped {
                out.push(code);
                idx += 2;
                continue;
            }
        }
        out.push(byte);
        idx += 1;
    }
    None
}

fn unquote_path(raw: &str) -> String {
    if raw.starts_with('"')
        && let Some((value, _)) = read_quoted(raw, 0)
    {
        return value;
    }
    raw.to_owned()
}

fn strip_prefix_once(path: &str, prefix: &str) -> String {
    path.strip_prefix(prefix).unwrap_or(path).to_owned()
}

fn parse_git_header(line: &str) -> Option<(String, String)> {
    let rest = line.strip_prefix(GIT_HEADER_PREFIX)?;
    let make_paths = |left: &str, right: &str| {
        (
            strip_prefix_once(left, "a/"),
            strip_prefix_once(right, "b/"),
        )
    };

    if rest.starts_with('"')
        && let Some((left, end)) = read_quoted(rest, 0)
        && rest.as_bytes().get(end) == Some(&b' ')
    {
        let right = unquote_path(&rest[end + 1..]);
        return Some(make_paths(&left, &right));
    }
    if rest.ends_with('"') {
        let mut search_end = rest.len();
        while let Some(split) = rest[..search_end].rfind(" \"") {
            if split == 0 {
                break;
            }
            if let Some((right, end)) = read_quoted(rest, split + 1)
                && end == rest.len()
            {
                return Some(make_paths(&rest[..split], &right));
            }
            search_end = split;
        }
    }
    if rest.len() % 2 == 1 {
        let middle = (rest.len() - 1) / 2;
        if rest.as_bytes().get(middle) == Some(&b' ')
            && rest.is_char_boundary(middle)
            && rest.is_char_boundary(middle + 1)
        {
            let left = &rest[..middle];
            let right = &rest[middle + 1..];
            if strip_prefix_once(left, "a/") == strip_prefix_once(right, "b/") {
                return Some(make_paths(left, right));
            }
        }
    }
    let space = rest.find(' ')?;
    if space == 0 {
        return None;
    }
    Some(make_paths(&rest[..space], &rest[space + 1..]))
}

struct MutableFile {
    line_start: usize,
    content_end: usize,
    git_header: bool,
    ended: bool,
    old_path: Option<String>,
    new_path: Option<String>,
    status: Option<DiffFileStatus>,
    is_binary: bool,
    hunks: Vec<DiffHunk>,
}

impl MutableFile {
    fn new(line_start: usize, content_end: usize) -> Self {
        Self {
            line_start,
            content_end,
            git_header: false,
            ended: false,
            old_path: None,
            new_path: None,
            status: None,
            is_binary: false,
            hunks: Vec::new(),
        }
    }

    fn has_content(&self) -> bool {
        !self.hunks.is_empty()
            || self.is_binary
            || self.old_path.is_some()
            || self.new_path.is_some()
            || self.status.is_some()
    }

    fn finalize(self) -> DiffFile {
        let status = self.status.unwrap_or_else(|| {
            if self.old_path.is_none() && self.new_path.is_some() {
                DiffFileStatus::Added
            } else if self.new_path.is_none() && self.old_path.is_some() {
                DiffFileStatus::Deleted
            } else {
                DiffFileStatus::Modified
            }
        });
        DiffFile {
            old_path: if status == DiffFileStatus::Added {
                None
            } else {
                self.old_path
            },
            new_path: if status == DiffFileStatus::Deleted {
                None
            } else {
                self.new_path
            },
            status,
            is_binary: self.is_binary,
            hunks: self.hunks,
        }
    }
}

fn clean_path(raw: &str, prefix: &str) -> Option<String> {
    let head = raw.split('\t').next().unwrap_or(raw).trim();
    let path = unquote_path(head);
    if path == "/dev/null" {
        return None;
    }
    Some(strip_prefix_once(&path, prefix))
}

/// Tolerantly parse unified-diff text into one entry per file, in order.
pub(super) fn read_unified_diff(text: &str) -> Vec<UnifiedDiffEntry> {
    let lines: Vec<&str> = text
        .split('\n')
        .map(|line| line.strip_suffix('\r').unwrap_or(line))
        .collect();
    let mut files = Vec::new();
    let mut current: Option<MutableFile> = None;
    let mut in_hunk = false;
    let mut old_remaining = 0u32;
    let mut new_remaining = 0u32;
    let mut old_line = 0u32;
    let mut new_line = 0u32;
    let mut command_line: Option<usize> = None;

    let flush = |current: &mut Option<MutableFile>,
                 in_hunk: &mut bool,
                 files: &mut Vec<UnifiedDiffEntry>| {
        if let Some(file) = current.take()
            && file.has_content()
        {
            let line_start = file.line_start;
            let line_end = file.content_end;
            files.push(UnifiedDiffEntry {
                file: file.finalize(),
                line_start,
                line_end,
            });
        }
        *in_hunk = false;
    };

    let mut idx = 0usize;
    while idx < lines.len() {
        let line = lines[idx];

        if in_hunk && (old_remaining > 0 || new_remaining > 0) {
            let first = line.as_bytes().first().copied();
            if first == Some(b'\\') {
                if let Some(file) = current.as_mut() {
                    file.content_end = idx + 1;
                }
                idx += 1;
                continue;
            }
            if first == Some(b'+') {
                if let Some(hunk) = current.as_mut().and_then(|file| file.hunks.last_mut()) {
                    hunk.lines.push(DiffLine {
                        kind: DiffLineKind::Added,
                        content: line[1..].to_owned(),
                        old_line_number: None,
                        new_line_number: Some(new_line),
                    });
                }
                new_line += 1;
                new_remaining = new_remaining.saturating_sub(1);
                if let Some(file) = current.as_mut() {
                    file.content_end = idx + 1;
                }
                idx += 1;
                continue;
            }
            if first == Some(b'-') {
                if let Some(hunk) = current.as_mut().and_then(|file| file.hunks.last_mut()) {
                    hunk.lines.push(DiffLine {
                        kind: DiffLineKind::Removed,
                        content: line[1..].to_owned(),
                        old_line_number: Some(old_line),
                        new_line_number: None,
                    });
                }
                old_line += 1;
                old_remaining = old_remaining.saturating_sub(1);
                if let Some(file) = current.as_mut() {
                    file.content_end = idx + 1;
                }
                idx += 1;
                continue;
            }
            if first == Some(b' ') || line.is_empty() {
                if line.is_empty() && idx + 1 == lines.len() {
                    idx += 1;
                    continue;
                }
                let content = if line.is_empty() { "" } else { &line[1..] };
                if let Some(hunk) = current.as_mut().and_then(|file| file.hunks.last_mut()) {
                    hunk.lines.push(DiffLine {
                        kind: DiffLineKind::Context,
                        content: content.to_owned(),
                        old_line_number: Some(old_line),
                        new_line_number: Some(new_line),
                    });
                }
                old_line += 1;
                new_line += 1;
                old_remaining = old_remaining.saturating_sub(1);
                new_remaining = new_remaining.saturating_sub(1);
                if let Some(file) = current.as_mut() {
                    file.content_end = idx + 1;
                }
                idx += 1;
                continue;
            }
            in_hunk = false;
        }
        if in_hunk && line.starts_with('\\') {
            if let Some(file) = current.as_mut() {
                file.content_end = idx + 1;
            }
            idx += 1;
            continue;
        }

        if let Some((old_path, new_path)) = parse_git_header(line) {
            flush(&mut current, &mut in_hunk, &mut files);
            let mut file = MutableFile::new(idx, idx + 1);
            file.git_header = true;
            file.old_path = Some(old_path);
            file.new_path = Some(new_path);
            current = Some(file);
            idx += 1;
            continue;
        }

        if line.starts_with("--- ")
            && lines
                .get(idx + 1)
                .is_some_and(|next| next.starts_with("+++ "))
        {
            let needs_new = current
                .as_ref()
                .is_none_or(|file| !file.hunks.is_empty() || file.is_binary);
            if needs_new {
                flush(&mut current, &mut in_hunk, &mut files);
                current = Some(MutableFile::new(command_line.unwrap_or(idx), idx));
            }
            command_line = None;
            let file = current.as_mut().expect("current file created");
            file.content_end = idx + 2;
            file.old_path = clean_path(&line[4..], "a/");
            file.new_path = clean_path(&lines[idx + 1][4..], "b/");
            if file.old_path.is_none() && file.status.is_none() {
                file.status = Some(DiffFileStatus::Added);
            } else if file.new_path.is_none() && file.status.is_none() {
                file.status = Some(DiffFileStatus::Deleted);
            }
            idx += 2;
            continue;
        }

        if let Some((old_start, old_lines, new_start, new_lines)) = parse_hunk_header(line) {
            let file = current.get_or_insert_with(|| MutableFile::new(idx, idx));
            file.content_end = idx + 1;
            file.hunks.push(DiffHunk {
                header: line.to_owned(),
                old_start,
                old_lines,
                new_start,
                new_lines,
                lines: Vec::new(),
                is_replaced_block: false,
            });
            in_hunk = true;
            old_remaining = old_lines;
            new_remaining = new_lines;
            old_line = if old_lines == 0 {
                old_start + 1
            } else {
                old_start
            };
            new_line = if new_lines == 0 {
                new_start + 1
            } else {
                new_start
            };
            idx += 1;
            continue;
        }

        if let Some((old_raw, new_raw)) = parse_binary_line(line)
            && current
                .as_ref()
                .is_none_or(|file| !file.hunks.is_empty() || file.is_binary)
        {
            flush(&mut current, &mut in_hunk, &mut files);
            let mut own = MutableFile::new(idx, idx + 1);
            own.old_path = clean_path(old_raw, "a/");
            own.new_path = clean_path(new_raw, "b/");
            own.is_binary = true;
            current = Some(own);
            idx += 1;
            continue;
        }

        if line.starts_with("diff ") {
            command_line = Some(idx);
            idx += 1;
            continue;
        }
        command_line = None;

        let Some(file) = current.as_mut() else {
            idx += 1;
            continue;
        };
        if line == "-- " || is_mail_start(line) {
            file.ended = true;
            idx += 1;
            continue;
        }
        if file.ended {
            idx += 1;
            continue;
        }
        if !line.is_empty() && file.hunks.is_empty() && (file.git_header || !file.is_binary) {
            file.content_end = idx + 1;
        }
        if line.starts_with("new file mode") {
            file.status = Some(DiffFileStatus::Added);
        } else if line.starts_with("deleted file mode") {
            file.status = Some(DiffFileStatus::Deleted);
        } else if let Some(rest) = line.strip_prefix("rename from ") {
            file.old_path = Some(unquote_path(rest));
            file.status = Some(DiffFileStatus::Renamed);
        } else if let Some(rest) = line.strip_prefix("rename to ") {
            file.new_path = Some(unquote_path(rest));
            file.status = Some(DiffFileStatus::Renamed);
        } else if let Some(rest) = line.strip_prefix("copy from ") {
            file.old_path = Some(unquote_path(rest));
        } else if let Some(rest) = line.strip_prefix("copy to ") {
            file.new_path = Some(unquote_path(rest));
        } else if line.starts_with(BINARY_PREFIX) || line == "GIT binary patch" {
            file.is_binary = true;
            file.content_end = idx + 1;
        }
        idx += 1;
    }

    flush(&mut current, &mut in_hunk, &mut files);
    files
}

fn count_lines(file: &DiffFile, kind: DiffLineKind) -> u32 {
    file.hunks
        .iter()
        .flat_map(|hunk| hunk.lines.iter())
        .filter(|line| line.kind == kind)
        .count() as u32
}

/// Split a multi-file unified diff into one `UnifiedDiffFile` entry per file, in order.
pub fn split_unified_diff(text: &str) -> Vec<UnifiedDiffFile> {
    let lines: Vec<&str> = text.split('\n').collect();
    read_unified_diff(text)
        .into_iter()
        .map(|entry| {
            let patch = format!("{}\n", lines[entry.line_start..entry.line_end].join("\n"));
            let change = if entry.file.is_binary {
                UnifiedDiffFileChange::Binary
            } else {
                match entry.file.status {
                    DiffFileStatus::Added => UnifiedDiffFileChange::Added,
                    DiffFileStatus::Deleted => UnifiedDiffFileChange::Deleted,
                    DiffFileStatus::Renamed => UnifiedDiffFileChange::Renamed,
                    DiffFileStatus::Modified => UnifiedDiffFileChange::Modified,
                }
            };
            let added = count_lines(&entry.file, DiffLineKind::Added);
            let removed = count_lines(&entry.file, DiffLineKind::Removed);
            UnifiedDiffFile {
                patch: patch.into(),
                path: entry.file.new_path.map(Into::into),
                old_path: entry.file.old_path.map(Into::into),
                change,
                added,
                removed,
            }
        })
        .collect()
}
