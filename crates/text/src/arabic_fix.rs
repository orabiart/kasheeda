//! Arabic text fixing: the rules of Midad's «مُصلح النص العربي» (Arabic Text Fixer) as pure
//! functions over a string, so the Type panel and the automation interface share one behaviour.
//!
//! The rules come from Midad's Illustrator script, version 1.1 (meddad.pages.dev/resource/
//! arabic-text-fixer, Midad's own work, free to use), restated here in our words: punctuation
//! spacing, doubled spaces, line-edge spaces, Persian and Urdu letter forms, quotation marks from
//! context, ellipsis and dashes, repeated tatweels, doubled diacritics and shadda order, repeated
//! words, and a word list for common misspellings (hamza, taa marbuta, alef maqsura) — each one a
//! switch of its own. Warnings report what the fixer will not change.
//!
//! Nothing here touches a document: [`clean`] returns the fixed text and what it changed, and
//! [`diff_edits`] turns before/after into the smallest character edits, so an editor can apply
//! them without losing mixed formatting inside a frame.
//!
//! Deliberate difference from the script: its dash rule reads `\s-\s` as any whitespace, which
//! could join two lines into one. Here a dash between two spaces becomes an em dash and a dash
//! across a line break is left alone, because a text fixer must not reflow a frame.

/// The numeral system the digits are drawn in.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Digits {
    /// Leave every digit as it was typed.
    #[default]
    Keep,
    /// Arabic-Indic digits (٠١٢٣).
    Arabic,
    /// Western digits (0123).
    Western,
}

/// Which fixes run. The defaults are the script's: preview first, and only the shape and spacing
/// fixes on.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Options {
    /// Spaces around punctuation.
    pub punctuation: bool,
    /// Runs of two or more spaces become one.
    pub double_spaces: bool,
    /// Spaces and tabs at the start and end of every line go.
    pub line_edges: bool,
    /// Persian and Urdu letter forms become Arabic ones.
    pub letter_forms: bool,
    /// Straight and curly quotation marks become « ».
    pub quotes: bool,
    /// Three or more dots become an ellipsis, and a dash between two words an em dash.
    pub ellipsis_dash: bool,
    /// Runs of two or more tatweels become one.
    pub tatweel: bool,
    /// A word repeated twice in a row becomes one word.
    pub repeated_words: bool,
    /// A doubled mark goes, a mark left hanging after a space or punctuation goes, and shadda
    /// moves before the vowel it belongs with.
    pub diacritics: bool,
    /// The common misspellings in the word list.
    pub spelling: bool,
    /// The word list's hamza corrections.
    pub hamza: bool,
    /// The word list's taa marbuta corrections.
    pub tamarbuta: bool,
    /// The word list's alef maqsura corrections.
    pub maqsura: bool,
    /// The numeral system, when the digits should change.
    pub digits: Digits,
    /// Collect the warnings: what looks wrong and is not changed.
    pub warnings: bool,
}

impl Default for Options {
    fn default() -> Self {
        Self {
            punctuation: true,
            double_spaces: true,
            line_edges: true,
            letter_forms: true,
            quotes: true,
            ellipsis_dash: true,
            tatweel: false,
            repeated_words: false,
            diacritics: false,
            spelling: true,
            hamza: false,
            tamarbuta: false,
            maqsura: false,
            digits: Digits::Keep,
            warnings: true,
        }
    }
}

impl Options {
    /// Every switch on, for a caller that wants the whole fixer in one pass.
    pub fn all() -> Self {
        Self {
            punctuation: true,
            double_spaces: true,
            line_edges: true,
            letter_forms: true,
            quotes: true,
            ellipsis_dash: true,
            tatweel: true,
            repeated_words: true,
            diacritics: true,
            spelling: true,
            hamza: true,
            tamarbuta: true,
            maqsura: true,
            digits: Digits::Keep,
            warnings: true,
        }
    }
}

/// How many of each kind of fix one run made.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Counts {
    /// Punctuation spaces removed or added.
    pub punct: usize,
    /// Runs of doubled spaces collapsed.
    pub spaces: usize,
    /// Lines whose ends were trimmed.
    pub edges: usize,
    /// Letters changed to their Arabic form.
    pub letters: usize,
    /// Quotation marks changed.
    pub quotes: usize,
    /// Digits changed.
    pub digits: usize,
    /// Runs of tatweels collapsed.
    pub tatweel: usize,
    /// Ellipses and dashes changed.
    pub dashes: usize,
    /// Repeated words removed.
    pub repeated: usize,
    /// Diacritics removed or reordered.
    pub diacritics: usize,
    /// Words replaced from the word list.
    pub words: usize,
}

impl Counts {
    /// Every fix this run made.
    pub fn total(&self) -> usize {
        self.punct
            + self.spaces
            + self.edges
            + self.letters
            + self.quotes
            + self.digits
            + self.tatweel
            + self.dashes
            + self.repeated
            + self.diacritics
            + self.words
    }

    /// Add another report's counts to these, for a run over many type objects.
    pub fn add(&mut self, other: &Counts) {
        self.punct += other.punct;
        self.spaces += other.spaces;
        self.edges += other.edges;
        self.letters += other.letters;
        self.quotes += other.quotes;
        self.digits += other.digits;
        self.tatweel += other.tatweel;
        self.dashes += other.dashes;
        self.repeated += other.repeated;
        self.diacritics += other.diacritics;
        self.words += other.words;
    }
}

/// Something that looks wrong and is reported only. The UI translates [`Warning::kind`]; the
/// `text` is the stretch of text the warning is about.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Warning {
    /// Punctuation repeated, such as «،،».
    RepeatedPunctuation(String),
    /// Punctuation with no space after it.
    MissingSpaceAfterPunctuation(String),
    /// A word ending in ه that may want a taa marbuta.
    PossibleTamarbuta(String),
    /// «الي», which is usually «التي» or «الذي».
    ColloquialYeh,
    /// «الذى», which is written «الذي».
    ColloquialDhal,
    /// «اللذي», which is written «الذي».
    DoubledLam,
}

impl Warning {
    /// The stable name the UI translates.
    pub fn kind(&self) -> &'static str {
        match self {
            Self::RepeatedPunctuation(_) => "repeatedPunctuation",
            Self::MissingSpaceAfterPunctuation(_) => "missingSpaceAfterPunctuation",
            Self::PossibleTamarbuta(_) => "possibleTamarbuta",
            Self::ColloquialYeh => "colloquialYeh",
            Self::ColloquialDhal => "colloquialDhal",
            Self::DoubledLam => "doubledLam",
        }
    }

    /// The text the warning is about, or empty when the word itself is the warning.
    pub fn text(&self) -> &str {
        match self {
            Self::RepeatedPunctuation(t) | Self::MissingSpaceAfterPunctuation(t) | Self::PossibleTamarbuta(t) => t,
            Self::ColloquialYeh => "الي",
            Self::ColloquialDhal => "الذى",
            Self::DoubledLam => "اللذي",
        }
    }
}

/// The result of one [`clean`]: the text, what changed, and the warnings.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Report {
    pub text: String,
    pub counts: Counts,
    pub warnings: Vec<Warning>,
}

/// One character edit, in byte offsets of the plain text: `start..end` is replaced by `insert`.
/// `start == end` inserts, and an empty `insert` deletes.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Edit {
    pub start: usize,
    pub end: usize,
    pub insert: String,
}

/// The categories the word list keeps, so a panel can switch each one on its own.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Category {
    Typo,
    Hamza,
    Tamarbuta,
    Maqsura,
}

/// One correction: `from` becomes `to` when its category is on.
#[derive(Clone, Copy, Debug)]
pub struct WordFix {
    pub from: &'static str,
    pub to: &'static str,
    pub category: Category,
}

/// Words that only ever get a warning.
const TAMARBUTA_HINTS: &[&str] =
    &["مدرسه", "جامعه", "كليه", "شركه", "فكره", "مشكله", "نتيجه", "طريقه", "قصه", "لجنه", "خطه", "تجربه", "مرحله", "صفحه"];

/// The built-in corrections. A `from` with a space in it is a phrase, matched before words.
pub const WORD_FIXES: &[WordFix] = &[
    // Phrases.
    WordFix { from: "انشاء الله", to: "إن شاء الله", category: Category::Typo },
    WordFix { from: "إنشاء الله", to: "إن شاء الله", category: Category::Typo },
    WordFix { from: "ان شاء الله", to: "إن شاء الله", category: Category::Typo },
    WordFix { from: "لا اله الا الله", to: "لا إله إلا الله", category: Category::Typo },
    WordFix { from: "بأذن الله", to: "بإذن الله", category: Category::Typo },
    // Common misspellings.
    WordFix { from: "لاكن", to: "لكن", category: Category::Typo },
    WordFix { from: "هاذا", to: "هذا", category: Category::Typo },
    WordFix { from: "هاذه", to: "هذه", category: Category::Typo },
    WordFix { from: "هذة", to: "هذه", category: Category::Typo },
    WordFix { from: "الذى", to: "الذي", category: Category::Typo },
    WordFix { from: "التى", to: "التي", category: Category::Typo },
    WordFix { from: "اللذى", to: "الذي", category: Category::Typo },
    WordFix { from: "اللتى", to: "التي", category: Category::Typo },
    // Hamza.
    WordFix { from: "شئ", to: "شيء", category: Category::Hamza },
    WordFix { from: "شيئ", to: "شيء", category: Category::Hamza },
    WordFix { from: "مسئول", to: "مسؤول", category: Category::Hamza },
    WordFix { from: "مسئولية", to: "مسؤولية", category: Category::Hamza },
    WordFix { from: "هيئه", to: "هيئة", category: Category::Hamza },
    WordFix { from: "رؤيه", to: "رؤية", category: Category::Hamza },
    WordFix { from: "الى", to: "إلى", category: Category::Hamza },
    WordFix { from: "انا", to: "أنا", category: Category::Hamza },
    WordFix { from: "انت", to: "أنت", category: Category::Hamza },
    WordFix { from: "اكثر", to: "أكثر", category: Category::Hamza },
    WordFix { from: "افضل", to: "أفضل", category: Category::Hamza },
    WordFix { from: "اهم", to: "أهم", category: Category::Hamza },
    WordFix { from: "اذا", to: "إذا", category: Category::Hamza },
    WordFix { from: "ايضا", to: "أيضا", category: Category::Hamza },
    WordFix { from: "اول", to: "أول", category: Category::Hamza },
    WordFix { from: "اخر", to: "آخر", category: Category::Hamza },
    WordFix { from: "الا", to: "إلا", category: Category::Hamza },
    WordFix { from: "احيانا", to: "أحيانا", category: Category::Hamza },
    WordFix { from: "اجمل", to: "أجمل", category: Category::Hamza },
    WordFix { from: "اسهل", to: "أسهل", category: Category::Hamza },
    WordFix { from: "اقوى", to: "أقوى", category: Category::Hamza },
    WordFix { from: "اروع", to: "أروع", category: Category::Hamza },
    WordFix { from: "اكبر", to: "أكبر", category: Category::Hamza },
    WordFix { from: "اصغر", to: "أصغر", category: Category::Hamza },
    WordFix { from: "اقدم", to: "أقدم", category: Category::Hamza },
    // Taa marbuta.
    WordFix { from: "مدرسه", to: "مدرسة", category: Category::Tamarbuta },
    WordFix { from: "جامعه", to: "جامعة", category: Category::Tamarbuta },
    WordFix { from: "كليه", to: "كلية", category: Category::Tamarbuta },
    WordFix { from: "شركه", to: "شركة", category: Category::Tamarbuta },
    WordFix { from: "فكره", to: "فكرة", category: Category::Tamarbuta },
    WordFix { from: "مشكله", to: "مشكلة", category: Category::Tamarbuta },
    WordFix { from: "نتيجه", to: "نتيجة", category: Category::Tamarbuta },
    WordFix { from: "طريقه", to: "طريقة", category: Category::Tamarbuta },
    WordFix { from: "قصه", to: "قصة", category: Category::Tamarbuta },
    WordFix { from: "لجنه", to: "لجنة", category: Category::Tamarbuta },
    WordFix { from: "خطه", to: "خطة", category: Category::Tamarbuta },
    WordFix { from: "تجربه", to: "تجربة", category: Category::Tamarbuta },
    WordFix { from: "مرحله", to: "مرحلة", category: Category::Tamarbuta },
    WordFix { from: "صفحه", to: "صفحة", category: Category::Tamarbuta },
    WordFix { from: "علاقه", to: "علاقة", category: Category::Tamarbuta },
    WordFix { from: "ثقافه", to: "ثقافة", category: Category::Tamarbuta },
    WordFix { from: "خدمه", to: "خدمة", category: Category::Tamarbuta },
    WordFix { from: "قيمه", to: "قيمة", category: Category::Tamarbuta },
    WordFix { from: "فائده", to: "فائدة", category: Category::Tamarbuta },
    // Alef maqsura.
    WordFix { from: "مصطفي", to: "مصطفى", category: Category::Maqsura },
    WordFix { from: "مستشفي", to: "مستشفى", category: Category::Maqsura },
    WordFix { from: "معني", to: "معنى", category: Category::Maqsura },
    WordFix { from: "محتوي", to: "محتوى", category: Category::Maqsura },
    WordFix { from: "مستوي", to: "مستوى", category: Category::Maqsura },
    WordFix { from: "اخري", to: "أخرى", category: Category::Maqsura },
    WordFix { from: "الاخري", to: "الأخرى", category: Category::Maqsura },
    WordFix { from: "اولي", to: "أولى", category: Category::Maqsura },
    WordFix { from: "مبني", to: "مبنى", category: Category::Maqsura },
    WordFix { from: "مغني", to: "مغنى", category: Category::Maqsura },
];

/// The most warnings one run collects.
const MAX_WARNINGS: usize = 40;

/// Is `c` an Arabic letter (the letters, the tatweel, and the Persian and Urdu additions)?
fn is_arabic_letter(c: char) -> bool {
    matches!(c as u32, 0x0621..=0x064A | 0x066E..=0x06D3)
}

fn is_latin_letter(c: char) -> bool {
    c.is_ascii_alphabetic()
}

fn is_letter(c: char) -> bool {
    is_arabic_letter(c) || is_latin_letter(c)
}

/// The plain space only: a tab and a no-break space are left as the user set them.
fn is_space(c: char) -> bool {
    c == ' '
}

/// The marks the fixer arranges: fatha, damma, kasra, the tanwins, sukun, shadda and the
/// superscript alef.
fn is_mark(c: char) -> bool {
    matches!(c, '\u{064B}'..='\u{0652}' | '\u{0670}')
}

/// Punctuation that always takes a space after it.
fn is_strong_punct(c: char) -> bool {
    matches!(c, '،' | '؛' | '؟' | '!')
}

/// Every punctuation mark the spacing rule knows.
fn is_any_punct(c: char) -> bool {
    matches!(c, '،' | '؛' | '؟' | '!' | ':' | '.' | ',')
}

/// A line separator, kept as it is.
fn is_line_break(c: char) -> bool {
    matches!(c, '\r' | '\n' | '\u{3}')
}

fn digit_value(c: char) -> Option<u32> {
    match c as u32 {
        0x30..=0x39 => Some(c as u32 - 0x30),
        0x0660..=0x0669 => Some(c as u32 - 0x0660),
        0x06F0..=0x06F9 => Some(c as u32 - 0x06F0),
        _ => None,
    }
}

/// Spaces around punctuation: no space before it, one space after it where the script puts one.
fn fix_punctuation(s: &str, counts: &mut Counts) -> String {
    let chars: Vec<char> = s.chars().collect();
    let mut out: Vec<char> = Vec::with_capacity(chars.len() + 8);
    let (mut removed, mut added) = (0usize, 0usize);
    let mut i = 0;
    while i < chars.len() {
        let ch = chars[i];
        if !is_any_punct(ch) {
            out.push(ch);
            i += 1;
            continue;
        }
        let prev = out.last().copied();
        // A dot keeps the space before it when a file extension or a decimal follows.
        let keep_before = ch == '.' && chars.get(i + 1).is_some_and(|n| n.is_ascii_digit() || is_latin_letter(*n));
        if !keep_before {
            while out.last().is_some_and(|c| is_space(*c)) {
                out.pop();
                removed += 1;
            }
        }
        out.push(ch);
        let mut j = i + 1;
        let mut had_space = false;
        while chars.get(j).is_some_and(|c| is_space(*c)) {
            j += 1;
            had_space = true;
        }
        let next = chars.get(j).copied();
        let wants_space = match ch {
            // A colon takes a space only between two Arabic letters.
            ':' => prev.is_some_and(is_arabic_letter) && next.is_some_and(is_arabic_letter),
            c if is_strong_punct(c) => next.is_some_and(is_letter),
            _ => false,
        };
        if wants_space {
            out.push(' ');
            if !had_space {
                added += 1;
            }
        } else if had_space {
            out.push(' ');
        }
        i = j;
    }
    counts.punct += removed + added;
    out.into_iter().collect()
}

/// Runs of two or more spaces become one.
fn fix_double_spaces(s: &str, counts: &mut Counts) -> String {
    let mut out = String::with_capacity(s.len());
    let mut run = 0usize;
    let mut found = 0usize;
    for c in s.chars() {
        if is_space(c) {
            run += 1;
            if run == 1 {
                out.push(' ');
            }
            continue;
        }
        if run >= 2 {
            found += 1;
        }
        run = 0;
        out.push(c);
    }
    if run >= 2 {
        found += 1;
    }
    counts.spaces += found;
    out
}

/// Spaces and tabs at the start and end of every line go, a soft break counting as a line end.
fn fix_line_edges(s: &str, counts: &mut Counts) -> String {
    let mut out = String::with_capacity(s.len());
    let mut line = String::new();
    let mut changed = 0usize;
    let flush = |line: &mut String, out: &mut String, changed: &mut usize| {
        let trimmed = line.trim_matches(|c| c == ' ' || c == '\t');
        if trimmed.len() != line.len() {
            *changed += 1;
        }
        out.push_str(trimmed);
        line.clear();
    };
    let mut it = s.chars().peekable();
    while let Some(c) = it.next() {
        if is_line_break(c) {
            flush(&mut line, &mut out, &mut changed);
            out.push(c);
            if c == '\r' && it.peek() == Some(&'\n') {
                out.push('\n');
                it.next();
            }
            continue;
        }
        line.push(c);
    }
    flush(&mut line, &mut out, &mut changed);
    counts.edges += changed;
    out
}

/// Persian and Urdu letter forms become their Arabic ones.
fn fix_letter_forms(s: &str, counts: &mut Counts) -> String {
    let mut out = String::with_capacity(s.len());
    let mut changed = 0usize;
    for c in s.chars() {
        let to = match c {
            '\u{06CC}' | '\u{06D2}' => '\u{064A}',
            '\u{06A9}' => '\u{0643}',
            '\u{06BE}' => '\u{0647}',
            '\u{06C0}' | '\u{06C3}' => '\u{0629}',
            '\u{06C6}' => '\u{0648}',
            other => other,
        };
        if to != c {
            changed += 1;
        }
        out.push(to);
    }
    counts.letters += changed;
    out
}

/// Quotation marks become « » by context: after a space, a line start or an opening bracket the
/// mark opens, otherwise it closes.
fn fix_quotes(s: &str, counts: &mut Counts) -> String {
    let chars: Vec<char> = s.chars().collect();
    let mut out = String::with_capacity(s.len());
    let mut changed = 0usize;
    for (i, c) in chars.iter().copied().enumerate() {
        if !matches!(c, '"' | '\u{201C}' | '\u{201D}') {
            out.push(c);
            continue;
        }
        let prev = i.checked_sub(1).map(|p| chars[p]);
        let opens = match prev {
            None => true,
            Some(p) => is_space(p) || p == '\t' || is_line_break(p) || matches!(p, '(' | '[' | '{' | '«' | '،' | '؛' | ':'),
        };
        out.push(if opens { '«' } else { '»' });
        changed += 1;
    }
    counts.quotes += changed;
    out
}

/// Digits in the chosen numeral system, leaving a number that sits against a Latin letter (A4,
/// H2O) as it is.
fn map_digits(s: &str, digits: Digits, counts: &mut Counts) -> String {
    if digits == Digits::Keep {
        return s.to_owned();
    }
    let chars: Vec<char> = s.chars().collect();
    let mut out = String::with_capacity(s.len());
    let mut changed = 0usize;
    let mut i = 0;
    while i < chars.len() {
        if digit_value(chars[i]).is_none() {
            out.push(chars[i]);
            i += 1;
            continue;
        }
        let start = i;
        let mut end = i;
        while end + 1 < chars.len() && digit_value(chars[end + 1]).is_some() {
            end += 1;
        }
        let before = start.checked_sub(1).map(|p| chars[p]);
        let after = chars.get(end + 1).copied();
        if before.is_some_and(is_latin_letter) || after.is_some_and(is_latin_letter) {
            out.extend(&chars[start..=end]);
            i = end + 1;
            continue;
        }
        for c in &chars[start..=end] {
            let v = digit_value(*c).unwrap_or(0);
            let target = match digits {
                Digits::Arabic => char::from_u32(0x0660 + v),
                _ => char::from_u32(0x30 + v),
            }
            .unwrap_or(*c);
            if target != *c {
                changed += 1;
            }
            out.push(target);
        }
        i = end + 1;
    }
    counts.digits += changed;
    out
}

/// Runs of two or more tatweels become one.
fn fix_tatweel(s: &str, counts: &mut Counts) -> String {
    let mut out = String::with_capacity(s.len());
    let mut run = 0usize;
    let mut found = 0usize;
    for c in s.chars() {
        if c == '\u{0640}' {
            run += 1;
            if run == 1 {
                out.push(c);
            }
            continue;
        }
        if run >= 2 {
            found += 1;
        }
        run = 0;
        out.push(c);
    }
    if run >= 2 {
        found += 1;
    }
    counts.tatweel += found;
    out
}

/// Three or more dots become an ellipsis, and a dash standing between two words becomes an em
/// dash.
fn fix_ellipsis_dash(s: &str, counts: &mut Counts) -> String {
    let chars: Vec<char> = s.chars().collect();
    let mut out = String::with_capacity(s.len());
    let mut changed = 0usize;
    let mut i = 0;
    while i < chars.len() {
        let c = chars[i];
        // Dots: a run of two or more, or of ellipses, becomes one ellipsis.
        if c == '.' || c == '\u{2026}' {
            let mut j = i;
            while chars.get(j) == Some(&c) {
                j += 1;
            }
            let run = j - i;
            if (c == '.' && run >= 2) || (c == '\u{2026}' && run >= 2) {
                out.push('\u{2026}');
                changed += 1;
            } else {
                out.extend(&chars[i..j]);
            }
            i = j;
            continue;
        }
        // A dash between two spaces, with no line break either side.
        if c == '-' && i > 0 && i + 1 < chars.len() && is_space(chars[i - 1]) && is_space(chars[i + 1]) {
            out.push('\u{2014}');
            changed += 1;
            i += 1;
            continue;
        }
        // Dashes: a run of hyphens or en dashes becomes one em dash.
        if c == '-' || c == '\u{2013}' {
            let mut j = i;
            while chars.get(j) == Some(&c) {
                j += 1;
            }
            if j - i >= 2 {
                out.push('\u{2014}');
                changed += 1;
            } else {
                out.push(c);
            }
            i = j;
            continue;
        }
        out.push(c);
        i += 1;
    }
    counts.dashes += changed;
    out
}

/// A word written twice in a row becomes one.
fn fix_repeated_words(s: &str, counts: &mut Counts) -> String {
    let chars: Vec<char> = s.chars().collect();
    let mut out: Vec<char> = Vec::with_capacity(chars.len());
    let mut last = String::new();
    let mut skip_space = false;
    let mut removed = 0usize;
    let mut i = 0;
    while i < chars.len() {
        let c = chars[i];
        if skip_space && is_space(c) {
            i += 1;
            continue;
        }
        if !is_arabic_letter(c) {
            out.push(c);
            skip_space = false;
            i += 1;
            continue;
        }
        let start = i;
        while i < chars.len() && is_arabic_letter(chars[i]) {
            i += 1;
        }
        let word: String = chars[start..i].iter().collect();
        if !last.is_empty() && word == last && word.chars().count() > 1 {
            while out.last().is_some_and(|c| is_space(*c)) {
                out.pop();
            }
            out.push(' ');
            skip_space = true;
            removed += 1;
            continue;
        }
        out.extend(&chars[start..i]);
        last = word;
        skip_space = false;
    }
    counts.repeated += removed;
    out.into_iter().collect()
}

/// Doubled marks go, a mark left hanging after a space or punctuation goes, and a shadda moves
/// before the vowel it belongs with.
fn fix_diacritics(s: &str, counts: &mut Counts) -> String {
    const SHADDA: char = '\u{0651}';
    let mut out: Vec<char> = Vec::with_capacity(s.len());
    let mut prev: Option<char> = None;
    let mut changed = 0usize;
    for c in s.chars() {
        if is_mark(c) {
            let hanging = match prev {
                None => true,
                Some(p) => is_space(p) || is_line_break(p) || is_any_punct(p),
            };
            if hanging {
                changed += 1;
                continue;
            }
            if prev == Some(c) {
                changed += 1;
                continue;
            }
            if prev != Some(SHADDA)
                && c == SHADDA
                && let Some(last) = out.last().copied()
                && is_mark(last)
            {
                out.pop();
                out.push(SHADDA);
                out.push(last);
                changed += 1;
                prev = Some(c);
                continue;
            }
        }
        out.push(c);
        prev = Some(c);
    }
    counts.diacritics += changed;
    out.into_iter().collect()
}

/// Does the category's switch allow its corrections?
fn category_on(category: Category, opts: &Options) -> bool {
    match category {
        Category::Typo => opts.spelling,
        Category::Hamza => opts.hamza,
        Category::Tamarbuta => opts.tamarbuta,
        Category::Maqsura => opts.maqsura,
    }
}

/// Every correction the options allow: the built-in list, then the caller's own.
fn allowed_fixes<'a>(extra: &'a [(String, String, Category)]) -> Vec<(&'a str, &'a str, Category)> {
    let mut fixes: Vec<(&str, &str, Category)> = WORD_FIXES.iter().map(|f| (f.from, f.to, f.category)).collect();
    fixes.extend(extra.iter().map(|(from, to, category)| (from.as_str(), to.as_str(), *category)));
    fixes
}

/// Replace the phrases (corrections that hold a space), then the single words as whole words.
fn apply_word_list(s: &str, opts: &Options, extra: &[(String, String, Category)], counts: &mut Counts) -> String {
    let fixes = allowed_fixes(extra);
    let mut text = s.to_owned();
    for (from, to, _) in fixes.iter().filter(|(from, _, category)| from.contains(' ') && category_on(*category, opts)) {
        if text.contains(*from) {
            counts.words += text.matches(*from).count();
            text = text.replace(*from, to);
        }
    }
    // Whole words only: a correction never reaches into the middle of a word.
    let mut out = String::with_capacity(text.len());
    let mut word = String::new();
    let flush = |word: &mut String, out: &mut String, counts: &mut Counts| {
        if word.is_empty() {
            return;
        }
        let found = fixes.iter().find(|(from, _, category)| !from.contains(' ') && category_on(*category, opts) && *from == word.as_str());
        match found {
            Some((_, to, _)) => {
                out.push_str(to);
                counts.words += 1;
            }
            None => out.push_str(word),
        }
        word.clear();
    };
    for c in text.chars() {
        if is_arabic_letter(c) {
            word.push(c);
        } else {
            flush(&mut word, &mut out, counts);
            out.push(c);
        }
    }
    flush(&mut word, &mut out, counts);
    out
}

/// The warnings: what looks wrong and the fixer leaves alone.
fn collect_warnings(s: &str, warnings: &mut Vec<Warning>) {
    let chars: Vec<char> = s.chars().collect();
    // Punctuation repeated, and punctuation with no space after it.
    let mut i = 0;
    while i < chars.len() && warnings.len() < MAX_WARNINGS {
        if is_strong_punct(chars[i]) {
            let mut j = i;
            while chars.get(j).is_some_and(|c| is_strong_punct(*c)) {
                j += 1;
            }
            if j - i >= 2 {
                warnings.push(Warning::RepeatedPunctuation(chars[i..j].iter().collect()));
            }
            i = j;
            continue;
        }
        i += 1;
    }
    let mut i = 0;
    while i < chars.len() && warnings.len() < MAX_WARNINGS {
        if is_strong_punct(chars[i])
            && let Some(next) = chars.get(i + 1).copied()
            && !is_space(next)
            && !is_line_break(next)
            && next != '\t'
            && !is_strong_punct(next)
            && !matches!(next, '.' | ')' | '»')
        {
            warnings.push(Warning::MissingSpaceAfterPunctuation(chars[i..=i + 1].iter().collect()));
        }
        i += 1;
    }
    // The words that may want a taa marbuta, and the colloquial forms.
    let mut word = String::new();
    let mut words: Vec<String> = Vec::new();
    for c in s.chars() {
        if is_arabic_letter(c) {
            word.push(c);
        } else if !word.is_empty() {
            words.push(std::mem::take(&mut word));
        }
    }
    if !word.is_empty() {
        words.push(word);
    }
    for w in words {
        if warnings.len() >= MAX_WARNINGS {
            break;
        }
        if TAMARBUTA_HINTS.contains(&w.as_str()) {
            warnings.push(Warning::PossibleTamarbuta(w.clone()));
        }
        match w.as_str() {
            "الي" => warnings.push(Warning::ColloquialYeh),
            "الذى" => warnings.push(Warning::ColloquialDhal),
            "اللذي" => warnings.push(Warning::DoubledLam),
            _ => {}
        }
    }
}

/// Fix `text` with the options given. Nothing is changed in a document here: the caller applies
/// [`Report::text`] (or the edits [`diff_edits`] makes from it).
pub fn clean(text: &str, opts: &Options) -> Report {
    clean_with(text, opts, &[])
}

/// [`clean`] with corrections of the caller's own on top of the built-in list, for a corrections
/// file the user keeps.
pub fn clean_with(text: &str, opts: &Options, extra: &[(String, String, Category)]) -> Report {
    let mut counts = Counts::default();
    let mut s = text.to_owned();
    if opts.letter_forms {
        s = fix_letter_forms(&s, &mut counts);
    }
    if opts.diacritics {
        // Twice: moving a shadda can leave a second one to move.
        s = fix_diacritics(&s, &mut counts);
        s = fix_diacritics(&s, &mut counts);
    }
    if opts.punctuation {
        s = fix_punctuation(&s, &mut counts);
    }
    if opts.double_spaces {
        s = fix_double_spaces(&s, &mut counts);
    }
    if opts.line_edges {
        s = fix_line_edges(&s, &mut counts);
    }
    if opts.quotes {
        s = fix_quotes(&s, &mut counts);
    }
    if opts.ellipsis_dash {
        s = fix_ellipsis_dash(&s, &mut counts);
    }
    if opts.digits != Digits::Keep {
        s = map_digits(&s, opts.digits, &mut counts);
    }
    if opts.tatweel {
        s = fix_tatweel(&s, &mut counts);
    }
    if opts.repeated_words {
        s = fix_repeated_words(&s, &mut counts);
    }
    if opts.spelling || opts.hamza || opts.tamarbuta || opts.maqsura {
        s = apply_word_list(&s, opts, extra, &mut counts);
    }
    let mut warnings = Vec::new();
    if opts.warnings {
        collect_warnings(&s, &mut warnings);
    }
    Report { text: s, counts, warnings }
}

/// Parse a corrections file: one correction a line, `from = to` or `from → to`, optionally
/// prefixed by `typo:`, `hamza:`, `tamarbuta:` or `maqsura:`. Blank lines and lines starting with
/// `#` are skipped. The returned fixes own their strings, so [`WordFix`] takes borrowed ones; a
/// caller passes `&[WordFix]` built from these (see the panel) or joins them into a list of its
/// own.
pub fn parse_corrections(text: &str) -> Vec<(String, String, Category)> {
    let mut out = Vec::new();
    for raw in text.lines() {
        let line = raw.trim();
        if line.is_empty() || line.starts_with('#') {
            continue;
        }
        let (mut category, mut body) = (Category::Typo, line);
        for (prefix, cat) in
            [("typo:", Category::Typo), ("hamza:", Category::Hamza), ("tamarbuta:", Category::Tamarbuta), ("maqsura:", Category::Maqsura)]
        {
            if let Some(rest) = body.strip_prefix(prefix) {
                category = cat;
                body = rest.trim();
                break;
            }
        }
        let split = body.split_once('=').map(|(a, b)| (a, b)).or_else(|| body.split_once('→'));
        let Some((from, to)) = split else { continue };
        let (from, to) = (from.trim(), to.trim());
        if from.is_empty() || to.is_empty() || from == to {
            continue;
        }
        out.push((from.to_owned(), to.to_owned(), category));
    }
    out
}

/// The smallest character edits that turn `before` into `after`, line by line so that a change in
/// one line leaves the formatting of every other line alone. Byte offsets into `before`.
///
/// When the line structure itself changed (a rule that joins lines), one edit covers the change.
pub fn diff_edits(before: &str, after: &str) -> Vec<Edit> {
    if before == after {
        return Vec::new();
    }
    let a = split_lines(before);
    let b = split_lines(after);
    if a.len() != b.len() || a.iter().zip(&b).any(|(x, y)| x.0 != y.0) {
        return one_edit(before, after).into_iter().collect();
    }
    let mut edits = Vec::new();
    let mut offset = 0usize;
    for ((sep_a, old), (_, new)) in a.iter().zip(&b) {
        for (start, end, insert) in line_edits(old, new) {
            edits.push(Edit { start: offset + start, end: offset + end, insert });
        }
        offset += old.len() + sep_a.len();
    }
    edits
}

/// `(separator, text)` for every stretch of a text split at its line breaks.
fn split_lines(s: &str) -> Vec<(String, String)> {
    let mut out = Vec::new();
    let mut text = String::new();
    let mut it = s.chars().peekable();
    while let Some(c) = it.next() {
        if !is_line_break(c) {
            text.push(c);
            continue;
        }
        let mut sep = String::new();
        sep.push(c);
        if c == '\r' && it.peek() == Some(&'\n') {
            sep.push('\n');
            it.next();
        }
        out.push((sep, std::mem::take(&mut text)));
    }
    out.push((String::new(), text));
    out
}

/// The edits inside a line: the changed characters only, so a style boundary in the middle of a
/// line is never crossed by an edit that has nothing to change there.
///
/// The fixer makes small, local changes (a letter for a letter, a space added or removed), so the
/// scan resyncs a few characters ahead and reports one edit per change. The result is checked by
/// rebuilding `new` from `old`; when that fails, one edit replaces the changed middle, which is
/// always correct even if it takes the formatting of the whole stretch with it.
fn line_edits(old: &str, new: &str) -> Vec<(usize, usize, String)> {
    if old == new {
        return Vec::new();
    }
    let a: Vec<char> = old.chars().collect();
    let b: Vec<char> = new.chars().collect();
    let edits = scan_edits(&a, &b);
    let rebuilt: String = apply_char_edits(&a, &edits);
    if rebuilt == new {
        return edits.iter().map(|(start, end, insert)| (byte_at(&a, *start), byte_at(&a, *end), insert.clone())).collect();
    }
    match line_edit(old, new) {
        Some(e) => vec![e],
        None => Vec::new(),
    }
}

/// How far the scan looks for the next character that matches again.
const RESYNC: usize = 24;
/// How many characters must line up after a resync for it to count.
const CONFIRM: usize = 3;

/// The changed stretches of `a` that turn it into `b`, as char ranges: `(start, end, insert)`.
fn scan_edits(a: &[char], b: &[char]) -> Vec<(usize, usize, String)> {
    let mut edits: Vec<(usize, usize, String)> = Vec::new();
    let (mut i, mut j) = (0usize, 0usize);
    while i < a.len() && j < b.len() {
        if a[i] == b[j] {
            i += 1;
            j += 1;
            continue;
        }
        // The nearest pair of steps after which the two agree again.
        let mut best: Option<(usize, usize)> = None;
        for total in 1..=2 * RESYNC {
            for skip_a in 0..=total.min(RESYNC) {
                let skip_b = total - skip_a;
                if skip_b > RESYNC || i + skip_a > a.len() || j + skip_b > b.len() {
                    continue;
                }
                if i + skip_a == a.len() && j + skip_b == b.len() {
                    best = Some((skip_a, skip_b));
                    break;
                }
                let agree = (0..CONFIRM).all(|t| match (a.get(i + skip_a + t), b.get(j + skip_b + t)) {
                    (Some(x), Some(y)) => x == y,
                    _ => false,
                });
                if agree {
                    best = Some((skip_a, skip_b));
                    break;
                }
            }
            if best.is_some() {
                break;
            }
        }
        let Some((skip_a, skip_b)) = best else {
            // Nothing lines up again: one edit covers the rest.
            edits.push((i, a.len(), b[j..].iter().collect()));
            return edits;
        };
        if skip_a > 0 || skip_b > 0 {
            edits.push((i, i + skip_a, b[j..j + skip_b].iter().collect()));
        }
        i += skip_a;
        j += skip_b;
    }
    if i < a.len() {
        edits.push((i, a.len(), String::new()));
    } else if j < b.len() {
        edits.push((i, i, b[j..].iter().collect()));
    }
    edits
}

/// Rebuild the text from the edits, for the check that the scan got it right.
fn apply_char_edits(a: &[char], edits: &[(usize, usize, String)]) -> String {
    let mut out = String::new();
    let mut at = 0usize;
    for (start, end, insert) in edits {
        out.extend(&a[at..*start]);
        out.push_str(insert);
        at = *end;
    }
    out.extend(&a[at..]);
    out
}

/// The byte offset of char `at` in `chars`.
fn byte_at(chars: &[char], at: usize) -> usize {
    chars[..at].iter().map(|c| c.len_utf8()).sum()
}

/// The one edit inside a line by common prefix and suffix: the changed middle, replaced whole.
fn line_edit(old: &str, new: &str) -> Option<(usize, usize, String)> {
    if old == new {
        return None;
    }
    let a: Vec<char> = old.chars().collect();
    let b: Vec<char> = new.chars().collect();
    let mut prefix = 0;
    while prefix < a.len() && prefix < b.len() && a[prefix] == b[prefix] {
        prefix += 1;
    }
    let mut suffix = 0;
    while suffix < a.len() - prefix && suffix < b.len() - prefix && a[a.len() - 1 - suffix] == b[b.len() - 1 - suffix] {
        suffix += 1;
    }
    let start = byte_at(&a, prefix);
    let end = byte_at(&a, a.len() - suffix);
    let insert: String = b[prefix..b.len() - suffix].iter().collect();
    Some((start, end, insert))
}

/// The one edit over a whole text that changed shape: common prefix and suffix, the rest replaced.
fn one_edit(before: &str, after: &str) -> Option<Edit> {
    let (start, end, insert) = line_edit(before, after)?;
    Some(Edit { start, end, insert })
}

#[cfg(test)]
mod tests;
