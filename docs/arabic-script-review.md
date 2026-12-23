# The Arabic script, reviewed: what is wrong, what was fixed, what is left

Reviewed 23 Dec 2026 on `kasheeda/line-vector-parity`. Every claim here is either a picture from the
program or a line of code, and says which. Nothing is a matter of taste: a join that steps, a space
that disappears and a bar that necks down are wrong whatever one's taste is.

The words are drawn by `shape.arabicWord` (`crates/engine/src/cmd/create.rs`, ~line 662): the Qalam
letterforms, joined on one baseline, as one filled path in the current fill. The letterform data and
the joining are `crates/brush/src/qalam.rs`.

## Ranked by what a calligrapher would notice first

### 1. A space between two words disappeared (fixed, 59d1fe2)
**What.** `tokens()` filtered the text to characters with an Arabic letterform, so every space was
dropped before layout. «بسم الله» was laid out as one word: the م of بسم joined straight into the ا of
الله, with no gap at all.
**Evidence.** The code, `crates/brush/src/qalam.rs::tokens` before the change:
`word.chars().filter(|c| family(*c).is_some())`.
**Fix.** A space is a token now: it ends the join and leaves a gap of `SPACE_ADVANCE` (12.5
letterform units, about a quarter em). The letter picker draws it as a gap so the letter numbers stay
aligned. Test: `a_space_between_two_words_breaks_the_join`.
**Left open.** The gap is a constant, not adjustable.

### 2. A thin neck between the kashida and the meem's head (open; not a joining defect)
**What.** At the join where a kashida meets the meem, the bar comes down to a thin neck before the
head flares out. At 8× this reads as the kashida breaking the letter.
**Evidence.** `ar_shots/kashida-after.png`, cropped to 470..620 × 150..230 and enlarged 8×
(`ar_shots/kashida_join_zoom.png`).
**What was tried (86b855d).** The bar used to take its thickness from one stub only, so I made it
measure both and taper between them.
**What that did: nothing measurable.** The before and after pictures are the same at normal size
(`ar_shots/kashida_normal_size.png`), and the per-column ink thickness across the join is identical
before and after (median 8 px both; the biggest step between neighbouring columns is 13 px at the same
x both times). The 8× difference is antialiasing. So the neck is not the bar's end: it is the meem's
own entry stub in the letterform data, and it is in both pictures.
**Left open.** Whether the kashida should keep the bar's full weight into the head is a letterform
decision, not a joining one: it would mean the bar running into the letter and covering the stub, and
it changes every meem in the program.

### 3. A spike at an ordinary join (open, small)
**What.** Where two letters meet, the two outlines overlap by `DEFAULT_OVERLAP` = 1.5 units and are
filled by winding. Where the stubs differ in thickness, a corner of the thicker one pokes out of the
thinner one: a spike on the top edge and a step on the bottom edge.
**Evidence.** `ar_shots/arabic_word_window.png`, cropped to 645..725 × 430..480 and enlarged 14×
(`ar_shots/word_notch_zoom.png`).
**Size.** About a unit and a half at 100%: roughness rather than a break. Not fixed yet, because the
fix (a tapered patch over every join, as the kashida now has) changes every word and wants a picture
at 1× before and after.

### 0. The dots: ق drew four and ح drew none above it (fixed)
**What.** Two letters come out with the wrong nuqta. Isolated, at 8×:
- **ق** has **four** dots where it has two: two in the letterform data and two more added by
  `dots()` (`dot_spec` maps ق to two above).
- **ح** has **no dot above** at all: `dot_spec` (`crates/brush/src/qalam.rs:317`) has no entry for ح, so
  nothing is added, and the dot the data carries sits inside the belly, where a ج's dot belongs.

**Evidence.** `ar_shots/letters_check.png` (ق ح ف ك at 8×, rendered from the program's own outlines),
and the same shapes in `ar_shots/dots_check.png` (بت جح ن ق شمس).
**Every other letter checked out**: ب one below, ت two above, ث three, ج one in the belly, خ/ذ/ز/ض/ظ/غ
/ف/ن one above, ش three, ي two below — the counts match the alphabet.
**Fixed.** The table in `dots()` (`dot_spec`) is now the only owner: the letterform data's own dots
are dropped as the glyph is drawn (`is_data_dot`, a contour about six units across in both axes), ح
was added to the table above the letter, and ق keeps its two. A test walks all twenty-eight letters
and checks each one's dot count and placement (`every_letter_has_its_dots_once_and_where_they_belong`).
The whole brush suite runs on this machine: 151 passed. Before and after: `ar_shots/dots_before_after.png`.

## Not a defect, a structure to know about

The word command has no nib: `text`, `style` (naskh | thuluth), `size`, `x`, `y`, `kashidas`,
`alternates`, `id`. Its shape is the letterform data's. The nib, angle, taper and smoothing live in
the pen: `path.arabicPen` (`crates/engine/src/cmd/draw2/arabicpen.rs`) takes a preset (naskh, thuluth,
ruqaa, kufi, dot), `angleStart`, `angleEnd`, `size`, `roundness`, `entryTaper`, `exitTaper`,
`hairline`, `entryFloor`, `fidelity`, `fit`. So a complaint about the nib is a complaint about the
Arabic Pen tool, not the word.

## Compared against a reference

Line Vector's own output could not be used: its store entry publishes no screenshots (`"shots": []`),
the Gumroad page shows placeholder covers only, and the app is an arm64 Mac binary that cannot run
here. The reference is therefore a canonical naskh (Amiri, OFL, shaped with HarfBuzz through PIL's
Raqm layout), rendered at the same ink width as ours, with the numbers below.

Measured on «بسم الله», both scaled to the same ink width of 314 px:

| | ours | Amiri, same width |
| --- | --- | --- |
| ink height | 202 px | 239 px (ours 18% shorter) |
| ink area | 7198 px² | 6597 px² |
| stroke thickness, median / max | 19 / 83 px | 17 / 91 px |
| separate ink blobs | 4 | 6 |
| widest gap inside the ink (the word space) | 44 px (14% of the width) | 61 px (19%) |

Read as comparisons, not as defects: our word is flatter (shorter for its width), its strokes are a
little thicker in the middle and its word space is narrower than a text naskh's. The blob count
differs because the reference separates pieces ours joins.

The overlay (`ar_shots/overlay.png`) puts ours in red, the reference in dark grey and the overlap in
purple, both on the bottom of their ink.
