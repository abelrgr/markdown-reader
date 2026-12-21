//! Sticky notes attached to blocks of a document, kept on this computer only.
//!
//! Notes live in `notes.json` in the settings folder, grouped by the document's absolute path. Each
//! note remembers the SHA-256 of the document when it was last placed, and a fingerprint of its
//! block (kind, hash of the text, position among blocks of that kind, an excerpt, the section). A
//! note on selected text also keeps the quote with a little context.
//!
//! When the document's SHA is unchanged every note is where it was. When it changed, each note
//! looks for its block: the same fingerprint anywhere means the block only moved ([`Placement::Exact`]);
//! its quote found in another block puts it there ([`Placement::Moved`]); a similar block of the
//! same kind is offered for review ([`Placement::Changed`]); otherwise it is [`Placement::Lost`],
//! and kept until the user places or deletes it.

use crate::render::{Block, BlockKind, normalize_space};
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, HashSet};
use std::path::Path;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum NoteColor {
    #[default]
    Yellow,
    Pink,
    Green,
    Blue,
}

impl NoteColor {
    pub const ALL: [NoteColor; 4] = [Self::Yellow, Self::Pink, Self::Green, Self::Blue];

    pub fn name(self) -> &'static str {
        match self {
            Self::Yellow => "yellow",
            Self::Pink => "pink",
            Self::Green => "green",
            Self::Blue => "blue",
        }
    }
}

/// The block a note belongs to, as it was when the note was last placed.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct BlockRef {
    pub kind: BlockKind,
    pub hash: String,
    /// Position among the document's blocks of the same kind.
    pub kind_index: usize,
    /// The start of the block's text, shown when the block changed or went away.
    pub excerpt: String,
    #[serde(default)]
    pub section: Option<String>,
}

/// Selected text a note is about, with some text around it to tell repeats apart.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Quote {
    pub exact: String,
    #[serde(default)]
    pub prefix: String,
    #[serde(default)]
    pub suffix: String,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Note {
    pub id: u64,
    #[serde(default)]
    pub text: String,
    #[serde(default)]
    pub color: NoteColor,
    #[serde(default)]
    pub block: Option<BlockRef>,
    #[serde(default)]
    pub quote: Option<Quote>,
    /// SHA-256 of the document when the note was last placed.
    #[serde(default)]
    pub doc_sha: String,
    /// Seconds since the Unix epoch.
    #[serde(default)]
    pub created: u64,
    #[serde(default)]
    pub updated: u64,
}

/// Where a note goes in the current version of its document. The numbers index `blocks`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Placement {
    /// Its block, unchanged (perhaps elsewhere in the document).
    Exact(usize),
    /// Its block changed, but its quote was found here.
    Moved(usize),
    /// Its block changed: this is the most likely one, to be confirmed by the user.
    Changed(usize),
    /// Nothing in the document matches any more.
    Lost,
}

impl Placement {
    pub fn block(self) -> Option<usize> {
        match self {
            Self::Exact(i) | Self::Moved(i) | Self::Changed(i) => Some(i),
            Self::Lost => None,
        }
    }
}

const EXCERPT_CHARS: usize = 160;
const CONTEXT_CHARS: usize = 32;

fn excerpt(text: &str) -> String {
    let mut e: String = text.chars().take(EXCERPT_CHARS).collect();
    if text.chars().count() > EXCERPT_CHARS {
        e.push('…');
    }
    e
}

fn kind_index(blocks: &[Block], i: usize) -> usize {
    blocks[..i]
        .iter()
        .filter(|b| b.kind == blocks[i].kind)
        .count()
}

/// The reference to `blocks[i]` a note stores.
pub fn block_ref(blocks: &[Block], i: usize) -> BlockRef {
    let b = &blocks[i];
    BlockRef {
        kind: b.kind,
        hash: b.hash.clone(),
        kind_index: kind_index(blocks, i),
        excerpt: excerpt(&b.text),
        section: b.section.clone(),
    }
}

/// A quote for `exact` inside `block_text`, with the text just before and after it. `None` when
/// the selection is not in the block's text (so the note is on the whole block).
pub fn make_quote(block_text: &str, exact: &str, prefix_hint: &str) -> Option<Quote> {
    let exact = normalize_space(exact);
    if exact.is_empty() {
        return None;
    }
    let starts: Vec<usize> = block_text.match_indices(&exact).map(|(i, _)| i).collect();
    // Of several occurrences, the one whose preceding text ends like the selection's.
    let hint = normalize_space(prefix_hint);
    let start = *starts
        .iter()
        .find(|&&i| !hint.is_empty() && block_text[..i].trim_end().ends_with(hint.trim_end()))
        .or(starts.first())?;
    let before = &block_text[..start];
    let after = &block_text[start + exact.len()..];
    let prefix: String = {
        let n = before.chars().count();
        before
            .chars()
            .skip(n.saturating_sub(CONTEXT_CHARS))
            .collect()
    };
    let suffix: String = after.chars().take(CONTEXT_CHARS).collect();
    Some(Quote {
        exact,
        prefix,
        suffix,
    })
}

fn words(s: &str) -> HashSet<String> {
    s.split(|c: char| !c.is_alphanumeric())
        .filter(|w| !w.is_empty())
        .map(str::to_lowercase)
        .collect()
}

/// Share of words two texts have in common (Jaccard), 0 to 1.
pub(crate) fn similarity(a: &str, b: &str) -> f32 {
    let (a, b) = (words(a), words(b));
    if a.is_empty() && b.is_empty() {
        return 1.0;
    }
    let common = a.intersection(&b).count() as f32;
    common / a.union(&b).count() as f32
}

/// Where `note` goes among `blocks`.
pub fn place(note: &Note, blocks: &[Block]) -> Placement {
    let Some(r) = &note.block else {
        return Placement::Lost;
    };
    let near = |i: &usize| kind_index(blocks, *i).abs_diff(r.kind_index);

    // The same block, wherever it is now.
    if let Some(i) = (0..blocks.len())
        .filter(|&i| blocks[i].kind == r.kind && blocks[i].hash == r.hash)
        .min_by_key(near)
    {
        return Placement::Exact(i);
    }

    // The quoted text, in whatever block holds it now.
    if let Some(q) = &note.quote {
        let mut hits: Vec<(usize, u8)> = blocks
            .iter()
            .enumerate()
            .filter_map(|(i, b)| {
                let at = b.text.find(&q.exact)?;
                let before = b.text[..at].trim_end();
                let after = b.text[at + q.exact.len()..].trim_start();
                let ctx = u8::from(!q.prefix.is_empty() && before.ends_with(q.prefix.trim()))
                    + u8::from(!q.suffix.is_empty() && after.starts_with(q.suffix.trim()));
                Some((i, ctx))
            })
            .collect();
        hits.sort_by_key(|&(i, ctx)| (std::cmp::Reverse(ctx), near(&i)));
        if let Some(&(i, _)) = hits.first() {
            return Placement::Moved(i);
        }
    }

    // A block of the same kind that reads alike, or that sits in the same place of the same section.
    let same_kind = (0..blocks.len()).filter(|&i| blocks[i].kind == r.kind);
    let best = same_kind
        .clone()
        .map(|i| (i, similarity(&blocks[i].text, &r.excerpt)))
        .filter(|&(i, sim)| {
            let same_section = blocks[i].section == r.section;
            (same_section && sim >= 0.35) || sim >= 0.6
        })
        .max_by(|a, b| a.1.total_cmp(&b.1).then(near(&b.0).cmp(&near(&a.0))));
    if let Some((i, _)) = best {
        return Placement::Changed(i);
    }
    let in_place = same_kind
        .filter(|&i| kind_index(blocks, i) == r.kind_index)
        .find(|&i| r.kind == BlockKind::Heading || blocks[i].section == r.section);
    match in_place {
        Some(i) => Placement::Changed(i),
        None => Placement::Lost,
    }
}

/// Every note, by document.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Notes {
    pub docs: BTreeMap<String, Vec<Note>>,
}

fn key(path: &Path) -> String {
    path.to_string_lossy().into_owned()
}

/// What placing a document's notes changed, for the notice shown above it.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Reconciled {
    /// Notes whose file changed but whose block is intact.
    pub in_place: usize,
    /// Notes that followed their quote into another block.
    pub moved: Vec<u64>,
    /// Notes whose block changed and wait for review.
    pub changed: usize,
    pub lost: usize,
}

impl Reconciled {
    pub fn needs_attention(&self) -> bool {
        !self.moved.is_empty() || self.changed > 0 || self.lost > 0
    }
}

impl Notes {
    /// The notes of a document, oldest first.
    pub fn of(&self, path: &Path) -> &[Note] {
        self.docs.get(&key(path)).map(Vec::as_slice).unwrap_or(&[])
    }

    pub fn count(&self, path: &Path) -> usize {
        self.of(path).len()
    }

    fn next_id(&self) -> u64 {
        self.docs
            .values()
            .flatten()
            .map(|n| n.id)
            .max()
            .map_or(1, |m| m + 1)
    }

    /// Adds an empty note on `blocks[block]` (and on `quote` inside it) of the document version
    /// `(blocks, doc_sha)`, and returns its id.
    pub fn add(
        &mut self,
        path: &Path,
        (blocks, doc_sha): (&[Block], &str),
        block: usize,
        quote: Option<Quote>,
        color: NoteColor,
        now: u64,
    ) -> u64 {
        let id = self.next_id();
        self.docs.entry(key(path)).or_default().push(Note {
            id,
            text: String::new(),
            color,
            block: Some(block_ref(blocks, block)),
            quote,
            doc_sha: doc_sha.to_string(),
            created: now,
            updated: now,
        });
        id
    }

    fn get_mut(&mut self, path: &Path, id: u64) -> Option<&mut Note> {
        self.docs
            .get_mut(&key(path))?
            .iter_mut()
            .find(|n| n.id == id)
    }

    /// Returns false when the note does not exist or already had this text.
    pub fn set_text(&mut self, path: &Path, id: u64, text: &str, now: u64) -> bool {
        match self.get_mut(path, id) {
            Some(n) if n.text != text => {
                n.text = text.to_string();
                n.updated = now;
                true
            }
            _ => false,
        }
    }

    pub fn set_color(&mut self, path: &Path, id: u64, color: NoteColor) -> bool {
        match self.get_mut(path, id) {
            Some(n) if n.color != color => {
                n.color = color;
                true
            }
            _ => false,
        }
    }

    /// Attaches a note to `blocks[block]` of the current document. Its quote stays only if the
    /// block still holds it.
    pub fn attach(
        &mut self,
        path: &Path,
        id: u64,
        blocks: &[Block],
        block: usize,
        doc_sha: &str,
    ) -> bool {
        let Some(n) = self.get_mut(path, id) else {
            return false;
        };
        let text = &blocks[block].text;
        if let Some(q) = &n.quote
            && !text.contains(&q.exact)
        {
            n.quote = None;
        }
        n.block = Some(block_ref(blocks, block));
        n.doc_sha = doc_sha.to_string();
        true
    }

    /// Removes a note and returns it, so it can be restored.
    pub fn remove(&mut self, path: &Path, id: u64) -> Option<Note> {
        let k = key(path);
        let list = self.docs.get_mut(&k)?;
        let i = list.iter().position(|n| n.id == id)?;
        let note = list.remove(i);
        if list.is_empty() {
            self.docs.remove(&k);
        }
        Some(note)
    }

    /// Places a document's notes in its current version. Notes that found their block are
    /// updated to it (and to `doc_sha`), so they need no work next time; the others are left as
    /// they are until the user decides. Returns what happened, and whether anything was updated.
    pub fn reconcile(
        &mut self,
        path: &Path,
        blocks: &[Block],
        doc_sha: &str,
    ) -> (Reconciled, bool) {
        let mut out = Reconciled::default();
        let mut updated = false;
        let Some(list) = self.docs.get_mut(&key(path)) else {
            return (out, false);
        };
        for n in list.iter_mut().filter(|n| n.doc_sha != doc_sha) {
            match place(n, blocks) {
                Placement::Exact(i) => {
                    out.in_place += 1;
                    n.block = Some(block_ref(blocks, i));
                    n.doc_sha = doc_sha.to_string();
                    updated = true;
                }
                Placement::Moved(i) => {
                    out.moved.push(n.id);
                    n.block = Some(block_ref(blocks, i));
                    n.doc_sha = doc_sha.to_string();
                    updated = true;
                }
                Placement::Changed(_) => out.changed += 1,
                Placement::Lost => out.lost += 1,
            }
        }
        (out, updated)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::render::{RenderOptions, render};

    fn doc(md: &str) -> (Vec<Block>, String) {
        let r = render(md, &RenderOptions::default());
        (r.blocks, r.sha)
    }

    const V1: &str = "# Roasting\n\nThe green and grassy bean turns aromatic.\n\n## Yield\n\n$$\nE = \\frac{TDS \\times beverage}{dose}\n$$\n\nBetween 18 % and 22 % comes out balanced.\n";

    fn find(blocks: &[Block], kind: BlockKind) -> usize {
        blocks.iter().position(|b| b.kind == kind).unwrap()
    }

    #[test]
    fn notes_stay_on_unchanged_blocks_when_the_file_changes() {
        let path = Path::new("/a.md");
        let (b1, sha1) = doc(V1);
        let mut notes = Notes::default();
        let title = notes.add(path, (&b1, &sha1), 0, None, NoteColor::Yellow, 1);
        let math = notes.add(
            path,
            (&b1, &sha1),
            find(&b1, BlockKind::Math),
            None,
            NoteColor::Green,
            2,
        );

        // A paragraph added at the top moves everything down.
        let v2 = V1.replace("# Roasting\n", "# Roasting\n\nA new prologue.\n");
        let (b2, sha2) = doc(&v2);
        let (r, updated) = notes.reconcile(path, &b2, &sha2);
        assert!(updated);
        assert_eq!(r.in_place, 2);
        assert!(!r.needs_attention());
        let n = notes.of(path);
        assert_eq!(place(&n[0], &b2), Placement::Exact(0));
        assert_eq!(
            place(&n[1], &b2),
            Placement::Exact(find(&b2, BlockKind::Math))
        );
        assert!(n.iter().all(|n| n.doc_sha == sha2));
        assert_eq!((n[0].id, n[1].id), (title, math));

        // Same file again: nothing to do.
        assert_eq!(
            notes.reconcile(path, &b2, &sha2),
            (Reconciled::default(), false)
        );
    }

    #[test]
    fn a_changed_formula_is_offered_for_review_and_kept() {
        let path = Path::new("/a.md");
        let (b1, sha1) = doc(V1);
        let mut notes = Notes::default();
        let i = find(&b1, BlockKind::Math);
        notes.add(path, (&b1, &sha1), i, None, NoteColor::Green, 1);

        let v2 = V1.replace("{dose}", "{dose} \\times 100");
        let (b2, sha2) = doc(&v2);
        let (r, _) = notes.reconcile(path, &b2, &sha2);
        assert_eq!(r.changed, 1);
        let n = &notes.of(path)[0];
        assert_eq!(
            place(n, &b2),
            Placement::Changed(find(&b2, BlockKind::Math))
        );
        assert_eq!(n.doc_sha, sha1, "left for the user to confirm");
        assert!(n.block.as_ref().unwrap().excerpt.contains("dose"));

        // "Still valid" attaches it to the new version.
        assert!(notes.attach(path, n.id, &b2, find(&b2, BlockKind::Math), &sha2));
        assert_eq!(
            place(&notes.of(path)[0], &b2),
            Placement::Exact(find(&b2, BlockKind::Math))
        );
    }

    #[test]
    fn a_quote_follows_its_text_into_an_edited_paragraph() {
        let path = Path::new("/a.md");
        let (b1, sha1) = doc(V1);
        let p = find(&b1, BlockKind::Paragraph);
        let quote = make_quote(&b1[p].text, "green and grassy bean", "The").unwrap();
        assert_eq!(quote.prefix, "The ");
        assert_eq!(quote.suffix, " turns aromatic.");
        let mut notes = Notes::default();
        notes.add(path, (&b1, &sha1), p, Some(quote), NoteColor::Pink, 1);

        let v2 = V1.replace("turns aromatic", "becomes something aromatic and sweet");
        let (b2, sha2) = doc(&v2);
        let (r, _) = notes.reconcile(path, &b2, &sha2);
        assert_eq!(r.moved.len(), 1);
        assert_eq!(
            place(&notes.of(path)[0], &b2),
            Placement::Exact(find(&b2, BlockKind::Paragraph))
        );
    }

    #[test]
    fn a_deleted_block_leaves_its_note_unplaced() {
        let path = Path::new("/a.md");
        let (b1, sha1) = doc("# A\n\n```mermaid\ngraph TD; Drying-->Maillard\n```\n\nText.\n");
        let mut notes = Notes::default();
        notes.add(
            path,
            (&b1, &sha1),
            find(&b1, BlockKind::Diagram),
            None,
            NoteColor::Blue,
            1,
        );
        let (b2, sha2) = doc("# A\n\nText.\n");
        let (r, _) = notes.reconcile(path, &b2, &sha2);
        assert_eq!(r.lost, 1);
        assert_eq!(place(&notes.of(path)[0], &b2), Placement::Lost);
        assert_eq!(notes.count(path), 1, "never deleted by itself");
    }

    #[test]
    fn repeated_quotes_use_the_text_before_them() {
        let text = "uno dos uno tres";
        assert_eq!(make_quote(text, "uno", "dos").unwrap().prefix, "uno dos ");
        assert_eq!(make_quote(text, "uno", "").unwrap().prefix, "");
        assert!(make_quote(text, "cuatro", "").is_none());
    }

    #[test]
    fn removing_drops_empty_documents() {
        let path = Path::new("/a.md");
        let (b, sha) = doc(V1);
        let mut notes = Notes::default();
        let id = notes.add(path, (&b, &sha), 0, None, NoteColor::Yellow, 1);
        assert!(notes.set_text(path, id, "hello", 2));
        assert!(!notes.set_text(path, id, "hello", 3));
        assert!(notes.set_color(path, id, NoteColor::Blue));
        assert!(notes.remove(path, id).is_some());
        assert!(notes.docs.is_empty());
    }

    #[test]
    fn reads_notes_without_newer_fields() {
        let json = r#"{"docs":{"/a.md":[{"id":4,"text":"hello"}]}}"#;
        let notes: Notes = serde_json::from_str(json).unwrap();
        let n = &notes.of(Path::new("/a.md"))[0];
        assert_eq!(
            (n.id, n.text.as_str(), n.color),
            (4, "hello", NoteColor::Yellow)
        );
        assert_eq!(place(n, &[]), Placement::Lost);
    }
}

/// A note that contains the text searched for.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct NoteHit {
    pub path: std::path::PathBuf,
    pub id: u64,
    pub before: String,
    pub matched: String,
    pub after: String,
    /// What it is attached to: the quoted text, else the start of the block.
    pub anchor: String,
    pub updated: u64,
}

impl Notes {
    /// Notes whose text (or quoted text) contains `query`, ignoring case, grouped by document and
    /// newest first within each.
    pub fn search(&self, query: &str) -> Vec<NoteHit> {
        let q = query.trim().to_lowercase();
        if q.is_empty() {
            return Vec::new();
        }
        let mut hits = Vec::new();
        for (path, notes) in &self.docs {
            let mut doc_hits: Vec<NoteHit> = notes
                .iter()
                .filter_map(|n| {
                    let anchor = n
                        .quote
                        .as_ref()
                        .map(|q| q.exact.clone())
                        .or_else(|| n.block.as_ref().map(|b| b.excerpt.clone()))
                        .unwrap_or_default();
                    let (before, matched, after) = cut(&n.text, &q).or_else(|| cut(&anchor, &q))?;
                    Some(NoteHit {
                        path: std::path::PathBuf::from(path),
                        id: n.id,
                        before,
                        matched,
                        after,
                        anchor,
                        updated: n.updated.max(n.created),
                    })
                })
                .collect();
            doc_hits.sort_by_key(|h| std::cmp::Reverse(h.updated));
            hits.extend(doc_hits);
        }
        hits
    }
}

/// `text` around the first match of the lowercase `q`, on one line and shortened.
fn cut(text: &str, q: &str) -> Option<(String, String, String)> {
    let flat = crate::render::normalize_space(text);
    let lower = flat.to_lowercase();
    // Lowercasing can change lengths; only use the match when it maps back cleanly.
    let at = lower.find(q).filter(|_| lower.len() == flat.len())?;
    let end = at + q.len();
    let before: String = {
        let b = &flat[..at];
        let n = b.chars().count();
        if n > 40 {
            format!("…{}", b.chars().skip(n - 40).collect::<String>())
        } else {
            b.to_string()
        }
    };
    let after: String = {
        let a = &flat[end..];
        if a.chars().count() > 80 {
            format!("{}…", a.chars().take(80).collect::<String>())
        } else {
            a.to_string()
        }
    };
    Some((before, flat[at..end].to_string(), after))
}

#[cfg(test)]
mod search_tests {
    use super::*;

    #[test]
    fn finds_notes_by_text_or_quote() {
        let r = crate::render::render("Use a refractometer.\n\nSecond.\n", &Default::default());
        let mut notes = Notes::default();
        let p = Path::new("/a.md");
        let id = notes.add(p, (&r.blocks, &r.sha), 0, None, NoteColor::Yellow, 1);
        notes.set_text(p, id, "Measure after cooling to 25 °C", 2);
        let id2 = notes.add(p, (&r.blocks, &r.sha), 1, None, NoteColor::Blue, 3);
        notes.set_text(p, id2, "Nothing", 4);
        let hits = notes.search("COOLING");
        assert_eq!(hits.len(), 1);
        assert_eq!(hits[0].matched, "cooling");
        assert_eq!(hits[0].before, "Measure after ");
        assert_eq!(notes.search("refractometer")[0].id, id);
        assert!(notes.search("  ").is_empty());
    }
}
