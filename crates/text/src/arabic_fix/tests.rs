//! The fixer's rules, one test a rule: what changes, what the counts say, and what is left alone.

use super::*;

/// Apply edits from the end, as a caller must, and give back the text.
fn apply(before: &str, edits: &[Edit]) -> String {
    let mut out = before.to_owned();
    for e in edits.iter().rev() {
        out.replace_range(e.start..e.end, &e.insert);
    }
    out
}

fn opts(punctuation: bool, double_spaces: bool, line_edges: bool) -> Options {
    Options { punctuation, double_spaces, line_edges, ..Options { warnings: false, ..Default::default() } }
}

#[test]
fn a_space_before_punctuation_goes_and_one_after_it_comes() {
    let o = opts(true, false, false);
    assert_eq!(clean("مرحبا ,العالم", &o).text, "مرحبا,العالم");
    assert_eq!(clean("ما هذا ؟", &o).text, "ما هذا؟");
    assert_eq!(clean("لماذا ؟نعم", &o).text, "لماذا؟ نعم");
    assert_eq!(clean("قلت:نعم", &o).text, "قلت: نعم");
}

#[test]
fn a_dot_keeps_its_space_before_a_file_extension_or_a_decimal() {
    let o = opts(true, false, false);
    assert_eq!(clean("افتح ملف .pdf", &o).text, "افتح ملف .pdf");
    assert_eq!(clean("النسخة 3 .5", &o).text, "النسخة 3 .5");
    assert_eq!(clean("انتهى .ثم", &o).text, "انتهى.ثم");
}

#[test]
fn a_colon_takes_a_space_only_between_arabic_letters() {
    let o = opts(true, false, false);
    assert_eq!(clean("الوقت:الثالثة", &o).text, "الوقت: الثالثة");
    assert_eq!(clean("الرابط: https://x.test", &o).text, "الرابط: https://x.test");
    assert_eq!(clean("mailto:info@x.test", &o).text, "mailto:info@x.test");
}

#[test]
fn doubled_spaces_collapse_but_a_tab_and_a_no_break_space_stay() {
    let o = opts(false, true, false);
    let report = clean("أ  ب\tج\u{a0}د", &o);
    assert_eq!(report.text, "أ ب\tج\u{a0}د");
    assert_eq!(report.counts.spaces, 1);
}

#[test]
fn line_edges_lose_their_spaces_and_tabs_and_a_soft_break_counts_as_a_line_end() {
    let o = opts(false, false, true);
    let report = clean("  سطر  \n\tآخر\u{3} ثالث ", &o);
    assert_eq!(report.text, "سطر\nآخر\u{3}ثالث");
    assert_eq!(report.counts.edges, 3);
}

#[test]
fn persian_and_urdu_letter_forms_become_arabic() {
    let o = Options { letter_forms: true, ..Options { warnings: false, ..Default::default() } };
    let report = clean("یک ھ ۀ ۃ ے ۆ", &o);
    assert_eq!(report.text, "يك ه ة ة ي و");
    assert_eq!(report.counts.letters, 7);
}

#[test]
fn quotation_marks_open_or_close_by_what_stands_before_them() {
    let o = Options { quotes: true, ..Options { warnings: false, ..Options::default() } };
    assert_eq!(clean("\"مرحبا\" قال", &o).text, "«مرحبا» قال");
    assert_eq!(clean("قال: \"نعم\"", &o).text, "قال: «نعم»");
    // A mark that closes a number stays a closing mark, so an inch sign does not open a quote.
    assert_eq!(clean("5\" عرض", &o).text, "5» عرض");
}

#[test]
fn digits_change_only_when_asked_and_never_against_a_latin_letter() {
    let arabic = Options { digits: Digits::Arabic, ..Options { warnings: false, ..Default::default() } };
    let western = Options { digits: Digits::Western, ..Options { warnings: false, ..Default::default() } };
    assert_eq!(clean("٢٠٢٦", &western).text, "2026");
    assert_eq!(clean("2026", &arabic).text, "٢٠٢٦");
    assert_eq!(clean("A4 و H2O", &arabic).text, "A4 و H2O");
    assert_eq!(clean("٢٠٢٦", &Options { digits: Digits::Keep, ..Options { warnings: false, ..Default::default() } }).text, "٢٠٢٦");
}

#[test]
fn a_run_of_tatweels_becomes_one() {
    let o = Options { tatweel: true, ..Options { warnings: false, ..Default::default() } };
    let report = clean("بـــت", &o);
    assert_eq!(report.text, "بـت");
    assert_eq!(report.counts.tatweel, 1);
}

#[test]
fn dots_become_an_ellipsis_and_a_dash_between_two_words_an_em_dash() {
    let o = Options { ellipsis_dash: true, ..Options { warnings: false, ..Default::default() } };
    assert_eq!(clean("انتظر...", &o).text, "انتظر…");
    assert_eq!(clean("كلمة - كلمة", &o).text, "كلمة — كلمة");
    assert_eq!(clean("a--b", &o).text, "a—b");
    // A dash across a line break is left alone: the fixer never joins two lines.
    assert_eq!(clean("كلمة -\nكلمة", &o).text, "كلمة -\nكلمة");
}

#[test]
fn a_word_written_twice_becomes_one() {
    let o = Options { repeated_words: true, ..Options { warnings: false, ..Default::default() } };
    assert_eq!(clean("في في البيت", &o).text, "في البيت");
    assert_eq!(clean("قال قال قال", &o).text, "قال ");
}

#[test]
fn a_doubled_mark_goes_a_hanging_mark_goes_and_shadda_moves_before_its_vowel() {
    let o = Options { diacritics: true, ..Options { warnings: false, ..Default::default() } };
    assert_eq!(clean("بََ", &o).text, "بَ");
    assert_eq!(clean("ب َت", &o).text, "ب ت");
    assert_eq!(clean("ب\u{64E}\u{651}", &o).text, "ب\u{651}\u{64E}");
}

#[test]
fn the_word_list_changes_whole_words_only_and_only_where_its_switch_is_on() {
    let tamarbuta = Options { tamarbuta: true, ..Options { warnings: false, ..Default::default() } };
    let hamza = Options { hamza: true, ..Options { warnings: false, ..Default::default() } };
    assert_eq!(clean("مدرسه", &tamarbuta).text, "مدرسة");
    assert_eq!(clean("انا", &hamza).text, "أنا");
    assert_eq!(clean("انا", &tamarbuta).text, "انا");
    // Not inside another word.
    assert_eq!(clean("مدرسهما", &tamarbuta).text, "مدرسهما");
}

#[test]
fn a_phrase_is_matched_before_the_words() {
    let o = Options { spelling: true, ..Options { warnings: false, ..Default::default() } };
    assert_eq!(clean("ان شاء الله", &o).text, "إن شاء الله");
    assert_eq!(clean("انشاء الله", &o).text, "إن شاء الله");
}

#[test]
fn warnings_report_and_change_nothing() {
    let o = Options { warnings: true, ..Default::default() };
    let report = clean("قال،، ثم الي", &o);
    assert_eq!(report.text, "قال،، ثم الي");
    assert!(report.warnings.iter().any(|w| matches!(w, Warning::RepeatedPunctuation(t) if t == "،،")));
    assert!(report.warnings.iter().any(|w| matches!(w, Warning::ColloquialYeh)));
    let missing = clean("قال،ثم", &Options { warnings: true, ..Options { punctuation: false, ..Default::default() } });
    assert!(missing.warnings.iter().any(|w| matches!(w, Warning::MissingSpaceAfterPunctuation(_))));
    let hint = clean("مدرسه", &Options { warnings: true, ..Options { tamarbuta: false, ..Default::default() } });
    assert!(hint.warnings.iter().any(|w| matches!(w, Warning::PossibleTamarbuta(t) if t == "مدرسه")));
}

#[test]
fn a_corrections_file_parses_its_lines_and_skips_the_rest() {
    let file = "# تعليق\nلاكن = لكن\nhamza: مسئول = مسؤول\nmaqsura: معني → معنى\nسطر بلا فاصل\n\n";
    let fixes = parse_corrections(file);
    assert_eq!(fixes.len(), 3);
    assert_eq!(fixes[0], ("لاكن".to_owned(), "لكن".to_owned(), Category::Typo));
    assert_eq!(fixes[1].2, Category::Hamza);
    assert_eq!(fixes[2], ("معني".to_owned(), "معنى".to_owned(), Category::Maqsura));
}

#[test]
fn edits_rebuild_the_fixed_text_and_leave_the_other_lines_alone() {
    let samples = [
        ("مدرسه جميله", Options::all()),
        ("  سطر  \nآخر ", Options::all()),
        ("قال \"نعم\" ... ثم في في البيت", Options::all()),
        ("یک کلمه، ثم ٢٠٢٦", Options::all()),
        ("بـــت\n\nمشكله تانيه", Options::all()),
    ];
    for (before, o) in samples {
        let after = clean(before, &o).text;
        let edits = diff_edits(before, &after);
        assert_eq!(apply(before, &edits), after, "{before:?} -> {after:?}");
        for e in &edits {
            assert!(before.is_char_boundary(e.start), "start on a char boundary in {before:?}");
            assert!(before.is_char_boundary(e.end), "end on a char boundary in {before:?}");
        }
    }
}

#[test]
fn an_edit_stays_inside_the_line_it_changes() {
    let before = "السطر الأول\nمدرسه تانيه\nالسطر الثالث";
    let after = clean(before, &Options::all()).text;
    let edits = diff_edits(before, &after);
    assert_eq!(edits.len(), 1, "one line changed, one edit");
    let line_two = before.find("مدرسه").expect("the line");
    assert!(edits[0].start >= line_two, "the edit starts in the line that changed");
    assert!(edits[0].end <= line_two + "مدرسه تانيه".len(), "and ends in it");
}

#[test]
fn nothing_to_change_means_no_edits() {
    assert!(diff_edits("نص سليم", "نص سليم").is_empty());
    let o = opts(true, true, true);
    let report = clean("نص سليم", &o);
    assert_eq!(report.counts.total(), 0);
    assert!(report.warnings.is_empty());
}

#[test]
fn each_change_is_its_own_edit_so_a_style_boundary_between_them_stays() {
    let before = "مدرسه شركه";
    let after = clean(before, &Options::all()).text;
    let edits = diff_edits(before, &after);
    assert_eq!(edits.len(), 2, "one edit per changed letter: {edits:?}");
    assert_eq!(apply(before, &edits), after);
    assert!(edits[0].end <= edits[1].start, "neither edit reaches into the other's word");
}

#[test]
fn a_letter_for_a_letter_edit_covers_only_that_letter() {
    let before = "مدرسه";
    let after = clean(before, &Options { tamarbuta: true, ..Options { warnings: false, ..Default::default() } }).text;
    let edits = diff_edits(before, &after);
    assert_eq!(edits.len(), 1);
    assert_eq!(&before[edits[0].start..edits[0].end], "ه");
    assert_eq!(edits[0].insert, "ة");
}
