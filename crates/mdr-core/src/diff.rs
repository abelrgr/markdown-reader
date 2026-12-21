//! What changed between two versions of a document, block by block.
//!
//! Blocks are compared by fingerprint (the longest common subsequence keeps the order). Between
//! two unchanged blocks, a new block that resembles an old one of the same kind counts as changed,
//! and gets a word-level diff; the rest are added or removed.

use crate::notes::similarity;
use crate::render::{Block, BlockKind};
use serde::{Deserialize, Serialize};

/// A block as it was in an earlier version.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct OldBlock {
    pub kind: BlockKind,
    pub hash: String,
    pub text: String,
}

impl From<&Block> for OldBlock {
    fn from(b: &Block) -> Self {
        Self {
            kind: b.kind,
            hash: b.hash.clone(),
            text: b.text.clone(),
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum ChangeKind {
    Added,
    Changed,
    Removed,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum Op {
    Same,
    Del,
    Ins,
}

/// A run of words of a word-level diff.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct Seg {
    pub op: Op,
    pub text: String,
}

#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct Change {
    pub kind: ChangeKind,
    /// `data-sourcepos` of the block in the new version: the added or changed block, or the block
    /// removed ones stood before (`None`: they were at the end).
    pub pos: Option<String>,
    /// Id of the heading the change is under.
    pub section: Option<String>,
    /// For a changed block, its text from the old version to the new one.
    pub segs: Vec<Seg>,
    /// For removed blocks, their text.
    pub removed: Vec<String>,
}

/// Counts for a summary line.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Counts {
    pub added: usize,
    pub changed: usize,
    pub removed: usize,
}

pub fn counts(changes: &[Change]) -> Counts {
    let mut c = Counts::default();
    for ch in changes {
        match ch.kind {
            ChangeKind::Added => c.added += 1,
            ChangeKind::Changed => c.changed += 1,
            ChangeKind::Removed => c.removed += ch.removed.len(),
        }
    }
    c
}

/// Above this many cells the middle of the documents is not aligned (it all becomes one gap).
const MAX_CELLS: usize = 4_000_000;

/// The changes from `old` to `new`, in document order.
pub fn diff(old: &[OldBlock], new: &[Block]) -> Vec<Change> {
    // Pairs (old index, new index) of unchanged blocks, in order.
    let mut same: Vec<(usize, usize)> = Vec::new();
    let prefix = old
        .iter()
        .zip(new)
        .take_while(|(o, n)| o.hash == n.hash)
        .count();
    let suffix = old[prefix..]
        .iter()
        .rev()
        .zip(new[prefix..].iter().rev())
        .take_while(|(o, n)| o.hash == n.hash)
        .count();
    same.extend((0..prefix).map(|i| (i, i)));
    let (o_mid, n_mid) = (
        &old[prefix..old.len() - suffix],
        &new[prefix..new.len() - suffix],
    );
    if !o_mid.is_empty() && !n_mid.is_empty() && o_mid.len() * n_mid.len() <= MAX_CELLS {
        for (a, b) in lcs(o_mid.len(), n_mid.len(), |i, j| {
            o_mid[i].hash == n_mid[j].hash
        }) {
            same.push((prefix + a, prefix + b));
        }
    }
    same.extend((0..suffix).map(|k| (old.len() - suffix + k, new.len() - suffix + k)));

    let mut out = Vec::new();
    let (mut o, mut n) = (0, 0);
    for &(a, b) in same.iter().chain(std::iter::once(&(old.len(), new.len()))) {
        if a > o || b > n {
            gap(&old[o..a], new, n..b, &mut out);
        }
        (o, n) = (a + 1, b + 1);
    }
    out
}

/// The changes inside one stretch between unchanged blocks.
fn gap(old: &[OldBlock], new: &[Block], range: std::ops::Range<usize>, out: &mut Vec<Change>) {
    let mut used = vec![false; old.len()];
    let mut pairs: Vec<Option<usize>> = Vec::with_capacity(range.len());
    for j in range.clone() {
        let mut best: Option<(usize, f32)> = None;
        for (i, ob) in old.iter().enumerate() {
            if used[i] || ob.kind != new[j].kind {
                continue;
            }
            let s = similarity(&ob.text, &new[j].text);
            if s >= 0.3 && best.is_none_or(|(_, bs)| s > bs) {
                best = Some((i, s));
            }
        }
        if let Some((i, _)) = best {
            used[i] = true;
        }
        pairs.push(best.map(|(i, _)| i));
    }
    // Removed blocks go before the first new block paired with a later old block.
    let mut removed_at: Vec<(usize, String)> = Vec::new();
    for (i, b) in old.iter().enumerate() {
        if used[i] {
            continue;
        }
        let at = range
            .clone()
            .zip(&pairs)
            .find(|(_, p)| p.is_some_and(|k| k > i))
            .map(|(j, _)| j)
            .unwrap_or(range.end);
        removed_at.push((at, b.text.clone()));
    }
    let push_removed = |at: usize, out: &mut Vec<Change>| {
        let texts: Vec<String> = removed_at
            .iter()
            .filter(|(j, _)| *j == at)
            .map(|(_, t)| t.clone())
            .collect();
        if texts.is_empty() {
            return;
        }
        let anchor = new.get(at);
        out.push(Change {
            kind: ChangeKind::Removed,
            pos: anchor.map(|b| b.pos.clone()),
            section: anchor
                .and_then(|b| b.section.clone())
                .or_else(|| at.checked_sub(1).and_then(|k| new[k].section.clone())),
            segs: Vec::new(),
            removed: texts,
        });
    };
    for (j, pair) in range.clone().zip(pairs.iter().copied()) {
        push_removed(j, out);
        let b = &new[j];
        out.push(Change {
            kind: if pair.is_some() {
                ChangeKind::Changed
            } else {
                ChangeKind::Added
            },
            pos: Some(b.pos.clone()),
            section: b.section.clone(),
            segs: pair
                .map(|i| words(&old[i].text, &b.text))
                .unwrap_or_default(),
            removed: Vec::new(),
        });
    }
    push_removed(range.end, out);
}

/// Longest common subsequence of two sequences given by length and an equality test.
fn lcs(n: usize, m: usize, eq: impl Fn(usize, usize) -> bool) -> Vec<(usize, usize)> {
    let w = m + 1;
    let mut t = vec![0u32; (n + 1) * w];
    for i in (0..n).rev() {
        for j in (0..m).rev() {
            t[i * w + j] = if eq(i, j) {
                t[(i + 1) * w + j + 1] + 1
            } else {
                t[(i + 1) * w + j].max(t[i * w + j + 1])
            };
        }
    }
    let (mut i, mut j) = (0, 0);
    let mut out = Vec::new();
    while i < n && j < m {
        if eq(i, j) {
            out.push((i, j));
            i += 1;
            j += 1;
        } else if t[(i + 1) * w + j] >= t[i * w + j + 1] {
            i += 1;
        } else {
            j += 1;
        }
    }
    out
}

/// Word-level diff of two texts.
pub fn words(old: &str, new: &str) -> Vec<Seg> {
    let a: Vec<&str> = old.split_whitespace().collect();
    let b: Vec<&str> = new.split_whitespace().collect();
    let mut ops: Vec<(Op, &str)> = Vec::new();
    if a.len() * b.len() > 250_000 {
        ops.extend(a.iter().map(|w| (Op::Del, *w)));
        ops.extend(b.iter().map(|w| (Op::Ins, *w)));
    } else {
        let common = lcs(a.len(), b.len(), |i, j| a[i] == b[j]);
        let (mut i, mut j) = (0, 0);
        for (ci, cj) in common
            .into_iter()
            .chain(std::iter::once((a.len(), b.len())))
        {
            ops.extend(a[i..ci].iter().map(|w| (Op::Del, *w)));
            ops.extend(b[j..cj].iter().map(|w| (Op::Ins, *w)));
            if ci < a.len() {
                ops.push((Op::Same, a[ci]));
            }
            (i, j) = (ci + 1, cj + 1);
        }
    }
    let mut segs: Vec<Seg> = Vec::new();
    for (op, w) in ops {
        match segs.last_mut() {
            Some(s) if s.op == op => {
                s.text.push(' ');
                s.text.push_str(w);
            }
            _ => segs.push(Seg {
                op,
                text: w.to_string(),
            }),
        }
    }
    segs
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::render::render;

    fn blocks(md: &str) -> Vec<Block> {
        render(md, &Default::default()).blocks
    }

    fn old(md: &str) -> Vec<OldBlock> {
        blocks(md).iter().map(OldBlock::from).collect()
    }

    #[test]
    fn unchanged_documents_have_no_changes() {
        let md = "# T\n\nOne.\n\nTwo.\n";
        assert!(diff(&old(md), &blocks(md)).is_empty());
    }

    #[test]
    fn finds_added_changed_and_removed_blocks() {
        let before = "# Roasting\n\nGreen beans turn brown.\n\nA medium roast needs ninety seconds of development.\n\nCool the beans quickly.\n\nThe end.\n";
        let after = "# Roasting\n\nGreen beans turn brown.\n\nA light roast needs sixty to ninety seconds of development.\n\nThe end.\n\nA new closing paragraph.\n";
        let changes = diff(&old(before), &blocks(after));
        let kinds: Vec<_> = changes.iter().map(|c| c.kind).collect();
        assert_eq!(
            kinds,
            [ChangeKind::Changed, ChangeKind::Removed, ChangeKind::Added]
        );
        assert_eq!(changes[1].removed, ["Cool the beans quickly."]);
        let segs = &changes[0].segs;
        assert!(segs.iter().any(|s| s.op == Op::Del && s.text == "medium"));
        assert!(segs.iter().any(|s| s.op == Op::Ins && s.text == "light"));
        assert_eq!(
            counts(&changes),
            Counts {
                added: 1,
                changed: 1,
                removed: 1
            }
        );
    }

    #[test]
    fn removed_at_the_end_has_no_anchor() {
        let changes = diff(&old("One.\n\nTwo.\n"), &blocks("One.\n"));
        assert_eq!(changes.len(), 1);
        assert_eq!(changes[0].kind, ChangeKind::Removed);
        assert_eq!(changes[0].pos, None);
    }

    #[test]
    fn word_diff_keeps_common_words() {
        let segs = words("a b c d", "a x c d e");
        let shown: Vec<_> = segs.iter().map(|s| (s.op, s.text.as_str())).collect();
        assert_eq!(
            shown,
            [
                (Op::Same, "a"),
                (Op::Del, "b"),
                (Op::Ins, "x"),
                (Op::Same, "c d"),
                (Op::Ins, "e")
            ]
        );
    }
}
