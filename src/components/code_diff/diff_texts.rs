//! Myers line/token diff engine aligned with upstream Astryx `diffTexts.ts`.
use super::types::{DiffFile, DiffFileStatus, DiffHunk, DiffLine, DiffLineKind};
use std::collections::HashMap;

pub(super) const MAX_EDIT_DISTANCE: usize = 10_000;
const MAX_SEARCH_WORK: usize = 1_000_000_000;
const TRACED_SEARCH_LIMIT: usize = 1_000;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum EditOp {
    Context { old_idx: usize, new_idx: usize },
    Removed { old_idx: usize },
    Added { new_idx: usize },
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) struct EditScript {
    pub ops: Vec<EditOp>,
    pub is_replaced_block: bool,
}

pub(super) fn split_lines(value: &str) -> Vec<&str> {
    if value.is_empty() {
        return Vec::new();
    }
    let mut lines: Vec<&str> = value
        .split('\n')
        .map(|line| line.strip_suffix('\r').unwrap_or(line))
        .collect();
    if lines.last() == Some(&"") {
        lines.pop();
    }
    lines
}

/// Compute a shortest edit script between `old_items` and `new_items`, or fall
/// back to removing the old middle and adding the new middle when the bounded
/// search budget is exceeded.
pub(super) fn edit_script(old_items: &[&str], new_items: &[&str]) -> EditScript {
    let mut head = 0;
    while head < old_items.len() && head < new_items.len() && old_items[head] == new_items[head] {
        head += 1;
    }
    let mut tail_old = old_items.len();
    let mut tail_new = new_items.len();
    while tail_old > head && tail_new > head && old_items[tail_old - 1] == new_items[tail_new - 1] {
        tail_old -= 1;
        tail_new -= 1;
    }

    let mut ops = Vec::with_capacity(head + (old_items.len() - tail_old));
    for idx in 0..head {
        ops.push(EditOp::Context {
            old_idx: idx,
            new_idx: idx,
        });
    }

    let is_one_sided = tail_old == head || tail_new == head;
    let middle_len = (tail_old - head) + (tail_new - head);
    let edit_limit = if middle_len == 0 {
        MAX_EDIT_DISTANCE
    } else {
        MAX_EDIT_DISTANCE.min(MAX_SEARCH_WORK / middle_len)
    };
    let middle = if is_one_sided {
        None
    } else {
        traced_edit_script(
            old_items,
            new_items,
            head,
            tail_old,
            tail_new,
            TRACED_SEARCH_LIMIT.min(edit_limit),
        )
        .or_else(|| {
            shortest_edit_script(old_items, new_items, head, tail_old, tail_new, edit_limit)
        })
    };

    let is_replaced_block = middle.is_none() && !is_one_sided;
    if let Some(middle_ops) = middle {
        ops.extend(middle_ops);
    } else {
        for old_idx in head..tail_old {
            ops.push(EditOp::Removed { old_idx });
        }
        for new_idx in head..tail_new {
            ops.push(EditOp::Added { new_idx });
        }
    }
    let tail_len = old_items.len() - tail_old;
    for step in 0..tail_len {
        ops.push(EditOp::Context {
            old_idx: tail_old + step,
            new_idx: tail_new + step,
        });
    }
    EditScript {
        ops,
        is_replaced_block,
    }
}

fn traced_edit_script(
    old_items: &[&str],
    new_items: &[&str],
    start: usize,
    end_old: usize,
    end_new: usize,
    max_edits: usize,
) -> Option<Vec<EditOp>> {
    let old_len = end_old - start;
    let new_len = end_new - start;
    let max_sum = old_len + new_len;
    let offset = (max_sum + 1) as isize;
    let mut frontier = vec![0isize; 2 * max_sum + 3];
    let mut trace: Vec<Vec<isize>> = Vec::new();

    let mut found = false;
    for dist in 0..=max_sum {
        if dist > max_edits {
            return None;
        }
        let dist_i = dist as isize;
        let slice_start = (offset - dist_i) as usize;
        let slice_end = (offset + dist_i + 1) as usize;
        trace.push(frontier[slice_start..slice_end].to_vec());
        let mut diag = -dist_i;
        while diag <= dist_i {
            let choose_down = diag == -dist_i
                || (diag != dist_i
                    && frontier[(offset + diag - 1) as usize]
                        < frontier[(offset + diag + 1) as usize]);
            let mut pos_x = if choose_down {
                frontier[(offset + diag + 1) as usize]
            } else {
                frontier[(offset + diag - 1) as usize] + 1
            };
            let mut pos_y = pos_x - diag;
            while pos_x >= 0
                && pos_y >= 0
                && (pos_x as usize) < old_len
                && (pos_y as usize) < new_len
                && old_items[start + pos_x as usize] == new_items[start + pos_y as usize]
            {
                pos_x += 1;
                pos_y += 1;
            }
            frontier[(offset + diag) as usize] = pos_x;
            if pos_x >= old_len as isize && pos_y >= new_len as isize {
                found = true;
                break;
            }
            diag += 2;
        }
        if found {
            break;
        }
    }

    if !found {
        return None;
    }

    let mut ops = Vec::new();
    let mut pos_x = old_len as isize;
    let mut pos_y = new_len as isize;
    for dist in (0..trace.len()).rev() {
        let dist_i = dist as isize;
        let snapshot = &trace[dist];
        let read_diag = |diag: isize| -> isize {
            let idx = diag + dist_i;
            if idx < 0 || idx as usize >= snapshot.len() {
                0
            } else {
                snapshot[idx as usize]
            }
        };
        let diag = pos_x - pos_y;
        let prev_diag = if diag == -dist_i
            || (diag != dist_i && read_diag(diag - 1) < read_diag(diag + 1))
        {
            diag + 1
        } else {
            diag - 1
        };
        let prev_x = read_diag(prev_diag);
        let prev_y = prev_x - prev_diag;
        while pos_x > prev_x && pos_y > prev_y {
            pos_x -= 1;
            pos_y -= 1;
            ops.push(EditOp::Context {
                old_idx: start + pos_x as usize,
                new_idx: start + pos_y as usize,
            });
        }
        if dist > 0 {
            if pos_x == prev_x {
                ops.push(EditOp::Added {
                    new_idx: start + prev_y as usize,
                });
            } else {
                ops.push(EditOp::Removed {
                    old_idx: start + prev_x as usize,
                });
            }
        }
        pos_x = prev_x;
        pos_y = prev_y;
    }
    ops.reverse();
    Some(ops)
}

struct LinearMyers<'a> {
    old_ids: &'a [i32],
    new_ids: &'a [i32],
    start: usize,
    offset: isize,
    forward: Vec<isize>,
    backward: Vec<isize>,
    ops: Vec<EditOp>,
}

impl<'a> LinearMyers<'a> {
    fn meeting_point(
        &mut self,
        old_lo: usize,
        old_hi: usize,
        new_lo: usize,
        new_hi: usize,
        limit: usize,
    ) -> Option<(usize, usize)> {
        let old_len = old_hi - old_lo;
        let new_len = new_hi - new_lo;
        let delta = old_len as isize - new_len as isize;
        let is_odd = (delta & 1) != 0;
        self.forward[(self.offset + 1) as usize] = 0;
        self.backward[(self.offset + 1) as usize] = 0;
        let max_dist = (old_len + new_len).div_ceil(2);

        for dist in 0..=max_dist {
            let dist_i = dist as isize;
            if 2 * dist > 0 && 2 * dist - 1 > limit {
                return None;
            }
            let mut diag = -dist_i;
            while diag <= dist_i {
                let choose_down = diag == -dist_i
                    || (diag != dist_i
                        && self.forward[(self.offset + diag - 1) as usize]
                            < self.forward[(self.offset + diag + 1) as usize]);
                let mut pos_x = if choose_down {
                    self.forward[(self.offset + diag + 1) as usize]
                } else {
                    self.forward[(self.offset + diag - 1) as usize] + 1
                };
                let mut pos_y = pos_x - diag;
                while pos_x >= 0
                    && pos_y >= 0
                    && (pos_x as usize) < old_len
                    && (pos_y as usize) < new_len
                    && self.old_ids[old_lo + pos_x as usize]
                        == self.new_ids[new_lo + pos_y as usize]
                {
                    pos_x += 1;
                    pos_y += 1;
                }
                self.forward[(self.offset + diag) as usize] = pos_x;
                let back_diag = delta - diag;
                if is_odd
                    && pos_x <= old_len as isize
                    && pos_y <= new_len as isize
                    && back_diag >= 1 - dist_i
                    && back_diag <= dist_i - 1
                    && pos_x + self.backward[(self.offset + back_diag) as usize]
                        >= old_len as isize
                {
                    return Some((old_lo + pos_x as usize, new_lo + pos_y as usize));
                }
                diag += 2;
            }
            if 2 * dist > limit {
                return None;
            }
            let mut diag = -dist_i;
            while diag <= dist_i {
                let choose_down = diag == -dist_i
                    || (diag != dist_i
                        && self.backward[(self.offset + diag - 1) as usize]
                            < self.backward[(self.offset + diag + 1) as usize]);
                let mut pos_x = if choose_down {
                    self.backward[(self.offset + diag + 1) as usize]
                } else {
                    self.backward[(self.offset + diag - 1) as usize] + 1
                };
                let mut pos_y = pos_x - diag;
                while pos_x >= 0
                    && pos_y >= 0
                    && (pos_x as usize) < old_len
                    && (pos_y as usize) < new_len
                    && self.old_ids[old_hi - 1 - pos_x as usize]
                        == self.new_ids[new_hi - 1 - pos_y as usize]
                {
                    pos_x += 1;
                    pos_y += 1;
                }
                self.backward[(self.offset + diag) as usize] = pos_x;
                let front_diag = delta - diag;
                if !is_odd
                    && pos_x <= old_len as isize
                    && pos_y <= new_len as isize
                    && front_diag >= -dist_i
                    && front_diag <= dist_i
                    && pos_x + self.forward[(self.offset + front_diag) as usize]
                        >= old_len as isize
                {
                    let meet_x = self.forward[(self.offset + front_diag) as usize];
                    return Some((
                        old_lo + meet_x as usize,
                        new_lo + (meet_x - front_diag) as usize,
                    ));
                }
                diag += 2;
            }
        }
        None
    }

    fn solve(
        &mut self,
        mut old_lo: usize,
        old_hi: usize,
        mut new_lo: usize,
        new_hi: usize,
        limit: usize,
    ) -> bool {
        while old_lo < old_hi
            && new_lo < new_hi
            && self.old_ids[old_lo] == self.new_ids[new_lo]
        {
            self.ops.push(EditOp::Context {
                old_idx: self.start + old_lo,
                new_idx: self.start + new_lo,
            });
            old_lo += 1;
            new_lo += 1;
        }
        let mut tail = 0;
        while old_hi - tail > old_lo
            && new_hi - tail > new_lo
            && self.old_ids[old_hi - 1 - tail] == self.new_ids[new_hi - 1 - tail]
        {
            tail += 1;
        }
        let old_end = old_hi - tail;
        let new_end = new_hi - tail;
        if old_lo == old_end || new_lo == new_end {
            if (old_end - old_lo) + (new_end - new_lo) > limit {
                return false;
            }
            for old_idx in old_lo..old_end {
                self.ops.push(EditOp::Removed {
                    old_idx: self.start + old_idx,
                });
            }
            for new_idx in new_lo..new_end {
                self.ops.push(EditOp::Added {
                    new_idx: self.start + new_idx,
                });
            }
        } else {
            let Some((mid_old, mid_new)) =
                self.meeting_point(old_lo, old_end, new_lo, new_end, limit)
            else {
                return false;
            };
            if !self.solve(old_lo, mid_old, new_lo, mid_new, usize::MAX)
                || !self.solve(mid_old, old_end, mid_new, new_end, usize::MAX)
            {
                return false;
            }
        }
        for step in (1..=tail).rev() {
            self.ops.push(EditOp::Context {
                old_idx: self.start + old_hi - step,
                new_idx: self.start + new_hi - step,
            });
        }
        true
    }
}

fn shortest_edit_script<'a>(
    old_items: &[&'a str],
    new_items: &[&'a str],
    start: usize,
    end_old: usize,
    end_new: usize,
    max_edits: usize,
) -> Option<Vec<EditOp>> {
    let mut ids: HashMap<&'a str, i32> = HashMap::new();
    let mut encode = |items: &[&'a str], end: usize| -> Vec<i32> {
        let mut out = Vec::with_capacity(end - start);
        for item in &items[start..end] {
            let next_id = ids.len() as i32;
            let id = *ids.entry(*item).or_insert(next_id);
            out.push(id);
        }
        out
    };
    let old_ids = encode(old_items, end_old);
    let new_ids = encode(new_items, end_new);

    let mut surplus = vec![0i32; ids.len()];
    for &id in &old_ids {
        surplus[id as usize] += 1;
    }
    for &id in &new_ids {
        surplus[id as usize] -= 1;
    }
    let min_edits: usize = surplus
        .iter()
        .map(|count| count.unsigned_abs() as usize)
        .sum();
    if min_edits > max_edits {
        return None;
    }

    let offset = (old_ids.len() + new_ids.len() + 1) as isize;
    let buf_len = (2 * offset + 1) as usize;
    let mut solver = LinearMyers {
        old_ids: &old_ids,
        new_ids: &new_ids,
        start,
        offset,
        forward: vec![0; buf_len],
        backward: vec![0; buf_len],
        ops: Vec::new(),
    };
    if !solver.solve(0, old_ids.len(), 0, new_ids.len(), max_edits) {
        return None;
    }
    Some(removals_first(solver.ops))
}

fn removals_first(ops: Vec<EditOp>) -> Vec<EditOp> {
    let mut sorted = Vec::with_capacity(ops.len());
    let mut added = Vec::new();
    for op in ops {
        match op {
            EditOp::Added { .. } => added.push(op),
            EditOp::Context { .. } => {
                sorted.append(&mut added);
                sorted.push(op);
            }
            EditOp::Removed { .. } => sorted.push(op),
        }
    }
    sorted.append(&mut added);
    sorted
}

fn format_range(start: u32, count: u32) -> String {
    if count == 1 {
        start.to_string()
    } else {
        format!("{start},{count}")
    }
}

/// Compute the internal file diff model for two text versions.
pub(super) fn diff_texts(
    before: Option<&str>,
    after: Option<&str>,
    path: Option<&str>,
    old_path_option: Option<&str>,
    context_lines: Option<f64>,
) -> DiffFile {
    let new_path = path.map(str::to_owned);
    let old_path = old_path_option
        .map(str::to_owned)
        .or_else(|| new_path.clone());
    let raw_context = match context_lines {
        Some(value) if value.is_finite() => value.floor().max(0.0),
        _ => 3.0,
    };

    let status = if before.is_none() && after.is_some() {
        DiffFileStatus::Added
    } else if after.is_none() && before.is_some() {
        DiffFileStatus::Deleted
    } else if old_path.is_some() && new_path.is_some() && old_path != new_path {
        DiffFileStatus::Renamed
    } else {
        DiffFileStatus::Modified
    };

    let old_lines = split_lines(before.unwrap_or(""));
    let new_lines = split_lines(after.unwrap_or(""));
    let script = edit_script(&old_lines, &new_lines);
    let max_context = script.ops.len();
    let context = if raw_context >= max_context as f64 {
        max_context
    } else {
        raw_context as usize
    };

    let changed: Vec<usize> = script
        .ops
        .iter()
        .enumerate()
        .filter_map(|(idx, op)| (!matches!(op, EditOp::Context { .. })).then_some(idx))
        .collect();

    let mut hunks = Vec::new();
    let mut group_start = 0;
    while group_start < changed.len() {
        let mut last = changed[group_start];
        let mut group_end = group_start + 1;
        while group_end < changed.len()
            && changed[group_end] - last - 1 <= context.saturating_mul(2)
        {
            last = changed[group_end];
            group_end += 1;
        }
        let start = changed[group_start].saturating_sub(context);
        let end = last.saturating_add(context).min(script.ops.len() - 1);

        let mut lines = Vec::with_capacity(end - start + 1);
        let mut old_count = 0u32;
        let mut new_count = 0u32;
        for op in &script.ops[start..=end] {
            match *op {
                EditOp::Context { old_idx, new_idx } => {
                    lines.push(DiffLine {
                        kind: DiffLineKind::Context,
                        content: old_lines[old_idx].to_owned(),
                        old_line_number: Some((old_idx + 1) as u32),
                        new_line_number: Some((new_idx + 1) as u32),
                    });
                    old_count += 1;
                    new_count += 1;
                }
                EditOp::Removed { old_idx } => {
                    lines.push(DiffLine {
                        kind: DiffLineKind::Removed,
                        content: old_lines[old_idx].to_owned(),
                        old_line_number: Some((old_idx + 1) as u32),
                        new_line_number: None,
                    });
                    old_count += 1;
                }
                EditOp::Added { new_idx } => {
                    lines.push(DiffLine {
                        kind: DiffLineKind::Added,
                        content: new_lines[new_idx].to_owned(),
                        old_line_number: None,
                        new_line_number: Some((new_idx + 1) as u32),
                    });
                    new_count += 1;
                }
            }
        }

        let mut old_before = 0u32;
        let mut new_before = 0u32;
        for op in &script.ops[..start] {
            if !matches!(op, EditOp::Added { .. }) {
                old_before += 1;
            }
            if !matches!(op, EditOp::Removed { .. }) {
                new_before += 1;
            }
        }
        let old_start = if old_count == 0 {
            old_before
        } else {
            old_before + 1
        };
        let new_start = if new_count == 0 {
            new_before
        } else {
            new_before + 1
        };

        hunks.push(DiffHunk {
            header: format!(
                "@@ -{} +{} @@",
                format_range(old_start, old_count),
                format_range(new_start, new_count)
            ),
            old_start,
            old_lines: old_count,
            new_start,
            new_lines: new_count,
            lines,
            is_replaced_block: script.is_replaced_block,
        });
        group_start = group_end;
    }

    DiffFile {
        old_path: if status == DiffFileStatus::Added {
            None
        } else {
            old_path
        },
        new_path: if status == DiffFileStatus::Deleted {
            None
        } else {
            new_path
        },
        status,
        is_binary: false,
        hunks,
    }
}
