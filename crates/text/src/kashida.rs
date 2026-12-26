//! Paragraph panel › Insert Kashidas: justified lines lengthen their Arabic words with kashidas.
//!
//! [`plan`] picks, in each Arabic word of a justified line, the place between its last pair of
//! joined letters, and shares the line's room among those places, each kashida up to its
//! [`Kashida::max_em`]. The layout draws each kashida as tatweels (U+0640) in the face of the
//! letter after it, and the word spaces take the room the kashidas leave.
//!
//! Behavior reference (public documentation):
//! <https://web.archive.org/web/20260906105741/https://helpx.adobe.com/illustrator/desktop/design-with-text/fonts-and-scripts/justify-text-using-kashida-and-hyphenation.html>
//! and <https://web.archive.org/web/20250816144754/https://helpx.adobe.com/illustrator/using/arabic-hebrew.html>.

use std::ops::Range;

use vectorcraft_doc::text::Kashida;

use crate::shape::SGlyph;

/// The tatweel (kashida) character.
pub(crate) const TATWEEL: char = '\u{0640}';

/// How a character joins its neighbors in cursive Arabic, from the Unicode Character Database's
/// `ArabicShaping.txt` for the Arabic block (U+0600 to U+06FF). Other characters do not join,
/// except the zero width joiner, and the nonspacing and enclosing marks and format characters
/// that the file does not list, which joining goes across.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Joining {
    /// Joins the letters on both sides.
    Dual,
    /// Joins the letter before it only.
    Right,
    /// Joins both sides without changing its own form (the tatweel, the zero width joiner).
    Causing,
    /// Skipped over: joining goes on across it (nonspacing and enclosing marks, format
    /// characters).
    Transparent,
    None,
}

fn joining(c: char) -> Joining {
    use unicode_general_category::{GeneralCategory, get_general_category};
    match c {
        '\u{0620}'
        | '\u{0626}'
        | '\u{0628}'
        | '\u{062A}'..='\u{062E}'
        | '\u{0633}'..='\u{063F}'
        | '\u{0641}'..='\u{0647}'
        | '\u{0649}'
        | '\u{064A}' => Joining::Dual,
        '\u{066E}' | '\u{066F}' | '\u{0678}'..='\u{0687}' | '\u{069A}'..='\u{06BF}' | '\u{06C1}' | '\u{06C2}' | '\u{06CC}' | '\u{06CE}' => {
            Joining::Dual
        }
        '\u{06D0}' | '\u{06D1}' | '\u{06FA}'..='\u{06FC}' | '\u{06FF}' => Joining::Dual,
        '\u{0622}'..='\u{0625}'
        | '\u{0627}'
        | '\u{0629}'
        | '\u{062F}'..='\u{0632}'
        | '\u{0648}'
        | '\u{0671}'..='\u{0673}'
        | '\u{0675}'..='\u{0677}' => Joining::Right,
        '\u{0688}'..='\u{0699}'
        | '\u{06C0}'
        | '\u{06C3}'..='\u{06CB}'
        | '\u{06CD}'
        | '\u{06CF}'
        | '\u{06D2}'
        | '\u{06D3}'
        | '\u{06D5}'
        | '\u{06EE}'
        | '\u{06EF}' => Joining::Right,
        TATWEEL | '\u{200D}' => Joining::Causing,
        '\u{0600}'..='\u{0605}' | '\u{06DD}' | '\u{200C}' => Joining::None,
        _ if matches!(get_general_category(c), GeneralCategory::NonspacingMark | GeneralCategory::EnclosingMark | GeneralCategory::Format) => {
            Joining::Transparent
        }
        _ => Joining::None,
    }
}

/// Is the cluster of glyph `a` joined to the cluster of glyph `b` that follows it in `text`: both
/// right to left in one face and set as joining letters (not by a Standard composer), `a`'s last
/// character other than a mark joining the letter after it, and `b` starting with a letter that
/// joins the one before it?
fn joined(text: &str, a: &SGlyph, b: &SGlyph) -> bool {
    if a.face.id() != b.face.id() || a.level != b.level || !a.level.is_rtl() || a.byte + a.len != b.byte || !(a.cursive && b.cursive) {
        return false;
    }
    let last = text.get(a.byte..a.byte + a.len).and_then(|s| s.chars().rev().find(|&c| joining(c) != Joining::Transparent));
    let first = text.get(b.byte..b.byte + b.len).and_then(|s| s.chars().next());
    matches!(last.map(joining), Some(Joining::Dual | Joining::Causing))
        && matches!(first.map(joining), Some(Joining::Dual | Joining::Right | Joining::Causing))
}

/// The tatweel of `g`'s face and its advance in points at `g`'s scale; None when the face has
/// no tatweel.
pub(crate) fn tatweel(g: &SGlyph) -> Option<(u32, f64)> {
    let gid = g.face.glyph_for(TATWEEL);
    let advance = g.face.advance(gid) * g.sx;
    (gid != 0 && advance.is_finite() && advance > 0.0).then_some((gid, advance))
}

/// The most tatweels one Stylistic kashida is drawn with.
pub(crate) const MAX_TATWEELS: f64 = 64.0;

/// Does a letter whose character is `c` join the letter after it in the text (a dual-joining letter,
/// or one that joins both sides without a form of its own, the tatweel and the zero width joiner)?
pub fn joins_after(c: char) -> bool {
    matches!(joining(c), Joining::Dual | Joining::Causing)
}

/// Does a letter whose character is `c` join the letter before it in the text?
pub fn joins_before(c: char) -> bool {
    matches!(joining(c), Joining::Dual | Joining::Right | Joining::Causing)
}

/// May a kashida go at byte `at` of `text`, by the characters alone: the text before it ends with a
/// letter (or with the marks that go with one) that joins the letter after it, and the text at it
/// starts with a letter that joins the letter before it. The caller owns the cluster boundaries:
/// `at` must start a cluster, so that no mark is cut off its letter.
pub fn gap_at(text: &str, at: usize) -> bool {
    if at == 0 || at >= text.len() || !text.is_char_boundary(at) {
        return false;
    }
    let before = text.get(..at).and_then(|s| s.chars().rev().find(|&c| joining(c) != Joining::Transparent));
    let after = text.get(at..).and_then(|s| s.chars().next());
    before.is_some_and(joins_after) && after.is_some_and(joins_before)
}

/// The glyph index that starts each cluster of the glyphs `sg` (a paragraph's glyphs in logical
/// order) within `line`, in text order.
fn clusters(sg: &[SGlyph], line: Range<usize>) -> Vec<usize> {
    let mut out = Vec::new();
    let mut j = line.start;
    while j < line.end {
        let Some(g) = sg.get(j) else { break };
        out.push(j);
        j = (j + 1..line.end).find(|&e| sg.get(e).is_none_or(|n| n.byte != g.byte)).unwrap_or(line.end);
    }
    out
}

/// The words of the glyphs `sg` in `line`, as ranges of glyph indices: a word ends at a space, an
/// inline graphic, a warichu block (set as one piece at the length its lines set), or a character
/// other than a letter and the marks that go with one (punctuation, digits, symbols).
fn words(text: &str, sg: &[SGlyph], line: Range<usize>) -> Vec<Range<usize>> {
    let mut out = Vec::new();
    let mut start: Option<usize> = None;
    for j in clusters(sg, line.clone()) {
        let Some(g) = sg.get(j) else { continue };
        let first = text.get(g.byte..g.byte + g.len).and_then(|s| s.chars().next());
        let not_a_letter = first.is_some_and(|c| !c.is_alphabetic() && joining(c) != Joining::Transparent);
        if g.is_space() || g.inline.is_some() || g.wari.is_some() || not_a_letter {
            if let Some(s) = start.take() {
                out.push(s..j);
            }
        } else if start.is_none() {
            start = Some(j);
        }
    }
    if let Some(s) = start {
        out.push(s..line.end);
    }
    out
}

/// The clusters of `sg` in `line` that follow a join a kashida may go in, as glyph indices, in text
/// order: two letters that really join in the layout, `allows` permitting the kashida on both sides
/// of the join, and the face of the letter after the join having a tatweel glyph.
fn joint_clusters(text: &str, sg: &[SGlyph], line: Range<usize>, allows: &impl Fn(usize) -> bool) -> Vec<usize> {
    let mut out = Vec::new();
    let mut prev: Option<usize> = None;
    for j in clusters(sg, line) {
        let Some(g) = sg.get(j) else { continue };
        let first = text.get(g.byte..g.byte + g.len).and_then(|s| s.chars().next());
        let not_a_letter = first.is_some_and(|c| !c.is_alphabetic() && joining(c) != Joining::Transparent);
        if g.is_space() || g.inline.is_some() || g.wari.is_some() || not_a_letter {
            prev = None;
            continue;
        }
        if let Some(p) = prev
            && let Some(a) = sg.get(p)
            && joined(text, a, g)
            && allows(a.byte)
            && allows(g.byte)
            && tatweel(g).is_some()
        {
            out.push(j);
        }
        prev = Some(j);
    }
    out
}

/// The kashidas of the glyphs `line` (indices into `sg`, a paragraph's glyphs in logical order;
/// `text` is the plain text) of a justified line with `room` points to fill: for each Arabic
/// word with joined letters, at its last pair of them, the byte offset of the cluster after the kashida and
/// the kashida's length, in text order. Words end at spaces, inline graphics, warichu blocks, and characters other
/// than letters and marks (punctuation, digits, symbols). Every kashida takes an equal share of `room`, up to
/// `kind`'s longest in ems of the letter after it (as wide as its horizontal scale draws it); a
/// Stylistic kashida is a whole number of tatweels, at most [`MAX_TATWEELS`], and a word whose
/// share is shorter than one tatweel gets none. A line of words without joined letters, or whose
/// font has no tatweel, gets none.
pub(crate) fn plan(text: &str, sg: &[SGlyph], line: Range<usize>, kind: Kashida, room: f64, allows: impl Fn(usize) -> bool) -> Vec<(usize, f64)> {
    if kind == Kashida::None || !room.is_finite() || room <= 0.0 {
        return vec![];
    }
    let joints = joint_clusters(text, sg, line.clone(), &allows);
    if joints.is_empty() {
        return vec![];
    }
    // The last joint of each word: one kashida in a word.
    let mut picks: Vec<usize> = Vec::new();
    for word in words(text, sg, line) {
        if let Some(&k) = joints.iter().rev().find(|k| word.contains(k)) {
            picks.push(k);
        }
    }
    if picks.is_empty() {
        return vec![];
    }
    let share = room / picks.len() as f64;
    let mut out = Vec::with_capacity(picks.len());
    for g in picks.iter().filter_map(|&k| sg.get(k)) {
        let Some((_, t)) = tatweel(g) else { continue };
        let longest = kind.max_em() * g.face.units_per_em() * g.sx;
        let mut len = share.min(longest);
        if kind == Kashida::Stylistic {
            len = (len / t).floor().min(MAX_TATWEELS) * t;
        }
        if len.is_finite() && len > 1e-6 {
            out.push((g.byte, len));
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Beh joins on both sides, alef and waw only to the letter before them, hamza to neither;
    /// marks and the format characters the file does not list are skipped, the number signs and
    /// the end of ayah it lists join neither side, and the tatweel and the zero width joiner join
    /// both sides.
    /// A kashida goes only between a letter that joins the one after it and a letter that joins the
    /// one before it, across the marks that go with the first letter and no other character.
    #[test]
    fn a_kashida_goes_between_two_letters_that_join() {
        let word = "كتب";
        // Between ب and ت, and between ت and ك: both pairs join.
        assert!(gap_at(word, 2) && gap_at(word, 4), "the joins of كتب");
        // Not before the first letter, not after the last one, not in the middle of a character.
        assert!(!gap_at(word, 0) && !gap_at(word, word.len()) && !gap_at(word, 1));
        // A mark goes with its letter: the kashida goes after it, not between it and its letter.
        let marked = "بَـت";
        assert!(!gap_at(marked, 2), "no kashida between ب and its fatha");
        assert!(gap_at(marked, 4), "a kashida after the fatha");
        // A space, a digit and a full stop end the joining.
        for text in ["ب ت", "ب1", "ب.", "ب\u{060C}"] {
            assert!(!gap_at(text, 2), "{text:?}");
        }
        // Alef, dal and waw join the letter before them but not the one after.
        assert!(gap_at("با", 2) && !gap_at("اب", 2), "alef");
        assert!(gap_at("بد", 2) && !gap_at("دب", 2), "dal");
        // A tatweel joins both sides, so a join already stretched takes more.
        assert!(gap_at("بـت", 2) && gap_at("بـت", 4), "either side of a tatweel");
        // Latin letters and an empty text have no joins.
        assert!(!gap_at("ab", 1) && !gap_at("", 0) && !gap_at("ب", 1));
    }

    /// The joining classes a caller asks about without shaping anything.
    #[test]
    fn joining_answers_by_letter() {
        assert!(joins_after('ب') && joins_before('ب'));
        assert!(joins_after('ا') && !joins_before('ا'), "alef joins only the letter before it");
        assert!(!joins_after('د') && joins_before('د'));
        assert!(joins_after('\u{0640}') && joins_before('\u{0640}'), "the tatweel joins both sides");
        assert!(!joins_after(' ') && !joins_before(' ') && !joins_after('a'));
    }

    #[test]
    fn arabic_letters_join_as_arabic_shaping_lists_them() {
        assert_eq!(joining('ب'), Joining::Dual);
        assert_eq!(joining('ي'), Joining::Dual);
        assert_eq!(joining('ک'), Joining::Dual);
        assert_eq!(joining('ا'), Joining::Right);
        assert_eq!(joining('و'), Joining::Right);
        assert_eq!(joining('ة'), Joining::Right);
        assert_eq!(joining('ء'), Joining::None);
        assert_eq!(joining('\u{064E}'), Joining::Transparent);
        assert_eq!(joining('\u{061C}'), Joining::Transparent);
        assert_eq!(joining('\u{0600}'), Joining::None);
        assert_eq!(joining('\u{0605}'), Joining::None);
        assert_eq!(joining('\u{06DD}'), Joining::None);
        assert_eq!(joining(TATWEEL), Joining::Causing);
        assert_eq!(joining('\u{200D}'), Joining::Causing);
        assert_eq!(joining('\u{200C}'), Joining::None);
        assert_eq!(joining('a'), Joining::None);
    }
}
