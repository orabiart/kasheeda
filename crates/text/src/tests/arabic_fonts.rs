//! Arabic faces in the states a real font can be in: letters that join with no `GSUB` table, letters
//! that cannot join at all, a face with no tatweel, a tatweel whose glyph takes no room, and a
//! `GSUB` table whose substitutions point where a broken one does (glyph 0, a glyph id past the
//! face's glyph count, a glyph substituted by itself). The faces are built in code (`test_fonts`);
//! the installed Arabic face is used when this machine has one.

use kurbo::Point;
use vectorcraft_doc::CharStyle;

use crate::test_fonts::{ArabicFont, BROKEN_ALTERNATES_FAMILY, arabic_font, broken_alternates_font};
use crate::*;

const BEH: char = '\u{0628}';
const TEH: char = '\u{062A}';
const TATWEEL: char = '\u{0640}';

fn db(kind: ArabicFont) -> FontDb {
    let db = FontDb::with_font_dirs(vec![]);
    db.add_font(arabic_font(kind).expect("the test font builds"));
    db
}

fn style(kind: ArabicFont) -> CharStyle {
    CharStyle { font_family: kind.family().into(), size: 100.0, ..CharStyle::default() }
}

/// The glyph the layout draws for the character at byte `byte` of `text`.
fn drawn(db: &FontDb, kind: ArabicFont, text: &str, byte: usize) -> u32 {
    let t = TextObject::point(Point::ZERO, text, style(kind));
    layout(db, &t).glyphs.iter().find(|g| g.byte <= byte && byte < g.byte + g.len.max(1)).map_or(0, |g| g.gid)
}

/// A font with the letters' presentation forms and no `GSUB` still joins: HarfBuzz's own fallback
/// shaping reaches the forms through the `cmap`, so a kashida has a join to lengthen.
#[test]
fn presentation_forms_join_a_word_without_a_gsub_table() {
    let kind = ArabicFont::PresentationForms;
    let db = db(kind);
    let face = db.face(kind.family(), "Regular").expect("the test face");
    let alone = drawn(&db, kind, "ب", 0);
    assert_eq!(alone, face.glyph_for('\u{FE8F}'), "the isolated form on its own");
    let first = drawn(&db, kind, "بت", 0);
    assert_eq!(first, face.glyph_for('\u{FE91}'), "the initial form at the start of a word");
    assert_ne!(first, alone, "the letter took another form: the two letters join");
    assert!(face.covers(TATWEEL) && face.advance(face.glyph_for(TATWEEL)) > 0.0, "and the face has a tatweel that takes room");
}

/// A face with no presentation forms and no `GSUB` cannot join: every letter keeps its one glyph,
/// so there is no join for a kashida, even though the face has a tatweel to draw.
#[test]
fn a_face_without_forms_does_not_join_and_still_has_a_tatweel() {
    let kind = ArabicFont::NoForms;
    let db = db(kind);
    let face = db.face(kind.family(), "Regular").expect("the test face");
    let alone = drawn(&db, kind, "ب", 0);
    assert_eq!(drawn(&db, kind, "بت", 0), alone, "ب keeps its only glyph in a word");
    assert_ne!(alone, 0, "the face draws ب");
    assert!(face.covers(TATWEEL) && face.glyph_for(TATWEEL) != 0, "the face has a tatweel");
    assert!(face.advance(face.glyph_for(TATWEEL)) > 0.0, "and it takes room");
}

/// A face whose letters join but which has no tatweel: a kashida has no character to be written
/// with, so the user is told the font does not support stretching instead of a silent .notdef.
#[test]
fn a_face_without_a_tatweel_joins_but_cannot_be_stretched() {
    let kind = ArabicFont::NoTatweel;
    let db = db(kind);
    let face = db.face(kind.family(), "Regular").expect("the test face");
    assert_eq!(face.glyph_for(TATWEEL), 0, "no tatweel glyph");
    assert!(!face.covers(TATWEEL), "and the character is not covered");
    let alone = drawn(&db, kind, "ب", 0);
    assert_ne!(drawn(&db, kind, "بت", 0), alone, "the letters join all the same");
}

/// A tatweel whose glyph takes no room adds nothing to the line: a kashida made of it would be
/// invisible, so it must not count as one.
#[test]
fn a_tatweel_with_no_advance_takes_no_room() {
    let kind = ArabicFont::ZeroTatweel;
    let db = db(kind);
    let face = db.face(kind.family(), "Regular").expect("the test face");
    let gid = face.glyph_for(TATWEEL);
    assert_ne!(gid, 0, "the face maps the tatweel");
    assert!(face.covers(TATWEEL), "and covers the character");
    assert_eq!(face.advance(gid), 0.0, "but its glyph takes no room");
}

/// A `GSUB` table that points at glyph 0, past the face's glyphs, and at a glyph itself lists no
/// alternate the face cannot draw: every glyph reported is one the face has, and none is the
/// character's own glyph.
#[test]
fn broken_alternates_list_no_glyph_the_face_lacks() {
    let db = FontDb::with_font_dirs(vec![]);
    db.add_font(broken_alternates_font().expect("the test font builds"));
    let face = db.face(BROKEN_ALTERNATES_FAMILY, "Regular").expect("the test face");
    let count = face.glyph_count();
    let listed: Vec<u32> = face.alternates('a').into_iter().map(|a| a.gid).collect();
    assert!(count > 0, "the face has glyphs");
    assert!(listed.iter().all(|g| *g != 0), "glyph 0 is .notdef, never an alternate: {listed:?}");
    assert!(listed.iter().all(|g| *g < count), "no glyph id past the face's {count} glyphs: {listed:?}");
    assert!(!listed.contains(&face.glyph_for('a')), "a glyph substituted by itself is not an alternate");
    assert_eq!(listed, [face.glyph_for('b')], "the one alternate the table really gives");
}

/// The installed Arabic face, when there is one: its letters join and its tatweel takes room, which
/// is what a kashida needs of a real font.
#[test]
fn an_installed_arabic_face_joins_and_carries_a_tatweel() {
    let db = FontDb::global();
    let face = ["Noto Sans Arabic", "Noto Naskh Arabic", "Arial", "Geeza Pro"]
        .into_iter()
        .filter_map(|f| db.face(f, "Regular"))
        .find(|f| f.covers(BEH) && f.covers(TEH) && f.covers(TATWEEL));
    let Some(face) = face else {
        eprintln!("SKIPPED: an_installed_arabic_face_joins_and_carries_a_tatweel; no installed Arabic face");
        return;
    };
    eprintln!("ASSERTIONS RUN: an_installed_arabic_face_joins_and_carries_a_tatweel; {} {}", face.family, face.style);
    let st = CharStyle { font_family: face.family.clone(), font_style: face.style.clone(), size: 100.0, ..CharStyle::default() };
    let alone = {
        let t = TextObject::point(Point::ZERO, "ب", st.clone());
        layout(db, &t).glyphs.iter().map(|g| g.gid).next().unwrap_or(0)
    };
    let in_word = {
        let t = TextObject::point(Point::ZERO, "بت", st);
        layout(db, &t).glyphs.iter().find(|g| g.byte == 0).map_or(0, |g| g.gid)
    };
    assert_ne!(in_word, alone, "{}: the letters join", face.family);
    assert!(face.advance(face.glyph_for(TATWEEL)) > 0.0, "{}: the tatweel takes room", face.family);
}
