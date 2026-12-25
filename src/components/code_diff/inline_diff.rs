//! Word- and character-level inline diff ranges aligned with upstream Astryx `inlineDiff.ts`.
use super::diff_texts::{EditOp, MAX_EDIT_DISTANCE, edit_script};

/// Half-open `[start, end)` UTF-16 code-unit range within a single line.
pub(super) type InlineRange = (usize, usize);

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum InlineDiffGranularity {
    Word,
    Char,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub(super) struct InlineDiffResult {
    pub old: Vec<InlineRange>,
    pub new: Vec<InlineRange>,
}

const MAX_CELLS: usize = 250_000;
const MIN_SHARED_RATIO: f64 = 0.5;

#[derive(Clone, Copy)]
struct Piece<'a> {
    text: &'a str,
    start: usize,
    end: usize,
}

fn is_word_char(ch: char) -> bool {
    ch.is_alphanumeric() || ch == '_'
}

fn split_pieces(line: &str, granularity: InlineDiffGranularity) -> Vec<Piece<'_>> {
    let mut pieces = Vec::new();
    if granularity == InlineDiffGranularity::Char {
        let mut utf16_offset = 0;
        for (byte_start, ch) in line.char_indices() {
            let byte_end = byte_start + ch.len_utf8();
            let start = utf16_offset;
            utf16_offset += ch.len_utf16();
            pieces.push(Piece {
                text: &line[byte_start..byte_end],
                start,
                end: utf16_offset,
            });
        }
        return pieces;
    }

    let mut iter = line.char_indices().peekable();
    let mut utf16_offset = 0;
    while let Some((byte_start, ch)) = iter.next() {
        let start_utf16 = utf16_offset;
        utf16_offset += ch.len_utf16();
        let mut byte_end = byte_start + ch.len_utf8();
        if is_word_char(ch) {
            while let Some(&(next_byte, next_ch)) = iter.peek() {
                if !is_word_char(next_ch) {
                    break;
                }
                iter.next();
                utf16_offset += next_ch.len_utf16();
                byte_end = next_byte + next_ch.len_utf8();
            }
        } else if ch.is_whitespace() {
            while let Some(&(next_byte, next_ch)) = iter.peek() {
                if !next_ch.is_whitespace() {
                    break;
                }
                iter.next();
                utf16_offset += next_ch.len_utf16();
                byte_end = next_byte + next_ch.len_utf8();
            }
        }
        pieces.push(Piece {
            text: &line[byte_start..byte_end],
            start: start_utf16,
            end: utf16_offset,
        });
    }
    pieces
}

fn is_blank(text: &str) -> bool {
    text.trim().is_empty()
}

fn content_length(pieces: &[Piece<'_>]) -> usize {
    pieces
        .iter()
        .filter(|piece| !is_blank(piece.text))
        .map(|piece| piece.text.encode_utf16().count())
        .sum()
}

fn to_ranges(
    pieces: &[Piece<'_>],
    changed: &[bool],
    granularity: InlineDiffGranularity,
) -> Vec<InlineRange> {
    let mut ranges = Vec::new();
    let mut idx = 0;
    while idx < pieces.len() {
        if !changed[idx] {
            idx += 1;
            continue;
        }
        let start = pieces[idx].start;
        let mut end = pieces[idx].end;
        idx += 1;
        while idx < pieces.len() {
            if changed[idx] {
                end = pieces[idx].end;
                idx += 1;
                continue;
            }
            if granularity == InlineDiffGranularity::Word
                && is_blank(pieces[idx].text)
                && idx + 1 < pieces.len()
                && changed[idx + 1]
            {
                end = pieces[idx + 1].end;
                idx += 2;
                continue;
            }
            break;
        }
        if pieces
            .iter()
            .any(|piece| piece.start >= start && piece.end <= end && !is_blank(piece.text))
        {
            ranges.push((start, end));
        }
    }
    ranges
}

/// Changed UTF-16 ranges between a removed line and the added line that replaced it.
pub(super) fn diff_inline_ranges(
    old_line: &str,
    new_line: &str,
    granularity: InlineDiffGranularity,
) -> InlineDiffResult {
    if old_line == new_line {
        return InlineDiffResult::default();
    }
    let old_pieces = split_pieces(old_line, granularity);
    let new_pieces = split_pieces(new_line, granularity);
    let old_len = old_pieces.len();
    let new_len = new_pieces.len();
    if old_len == 0 || new_len == 0 || old_len.saturating_mul(new_len) > MAX_CELLS {
        return InlineDiffResult::default();
    }

    let old_tokens: Vec<&str> = old_pieces.iter().map(|piece| piece.text).collect();
    let new_tokens: Vec<&str> = new_pieces.iter().map(|piece| piece.text).collect();
    let script = edit_script(&old_tokens, &new_tokens);
    if script.is_replaced_block {
        return InlineDiffResult::default();
    }

    let kept = script
        .ops
        .iter()
        .filter(|op| matches!(op, EditOp::Context { .. }))
        .count();
    if old_len + new_len - 2 * kept > MAX_EDIT_DISTANCE {
        return InlineDiffResult::default();
    }

    let mut old_changed = vec![true; old_len];
    let mut new_changed = vec![true; new_len];
    let mut shared = 0usize;
    for op in &script.ops {
        if let EditOp::Context { old_idx, new_idx } = *op {
            old_changed[old_idx] = false;
            new_changed[new_idx] = false;
            if !is_blank(old_pieces[old_idx].text) {
                shared += old_pieces[old_idx].text.encode_utf16().count();
            }
        }
    }
    let shorter = content_length(&old_pieces).min(content_length(&new_pieces));
    if shared == 0 || (shared as f64) < (shorter as f64) * MIN_SHARED_RATIO {
        return InlineDiffResult::default();
    }
    InlineDiffResult {
        old: to_ranges(&old_pieces, &old_changed, granularity),
        new: to_ranges(&new_pieces, &new_changed, granularity),
    }
}
