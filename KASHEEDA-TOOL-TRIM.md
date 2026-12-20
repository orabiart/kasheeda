# What can go, and what it buys (20 Dec 2026)

Mohammed, 20 Dec: «عقبال الـui ما يبقى احترافي. احتمال نحذف أدوات وقوائم علشان التطبيق يخف وعلشان
مش بستعملهم.»

This is the inventory he asked for, measured on the shipped v0.1.7 build and the code, in three
parts: the lists, the size numbers, and what removing the lists actually saves.

## 1. What the interface carries now

- **9 menus, 382 rows**: File 28, Edit 41, Object 125, Type 35, Select 43, Effect ~6, View 65,
  Window ~95 (43 panels + 7 Type panels + 4 library submenus + window rows), Help 11.
- **28 tool groups, 102 tools** in the toolbar (`crates/tools/src/catalog.rs`), plus **13 add-on
  tools** listed in the All Tools drawer (`crates/tools/src/addons.rs`).
- **43 docked panels** in Window (3D and Materials, Actions, Align, Appearance, Artboards, Asset
  Export, Attributes, Blend, Brushes, Color, Color Guide, Color Themes, Color Wheel, CSS
  Properties, Document Info, Flattener Preview, Gradient, Graphic Styles, History, Image Trace,
  Info, Layers, Learn, Libraries, Links, Arabic Word, Magic Wand, Navigator, Pathfinder, Pattern
  Options, Properties, Production Preflight, Retype, Script Console, Separations Preview, Stroke,
  SVG Interactivity, Swatches, Symbols, Transform, Transparency, Variables, + Type's 7).

## 2. The lists, ranked

### A. Certain: dead, mislabelled, or not his work at all

| # | What | Where | Who uses it | What breaks if it goes |
| --- | --- | --- | --- | --- |
| A1 | **Join Our Discord** | Help menu, and the macOS app menu | nobody: there is no `help.discord` command, so the row opens nothing | nothing; it is a VectorCraft leftover |
| A2 | **ArtCraft Website** | Help menu | it opens `github.com/orabiart/kasheeda` under a VectorCraft name | nothing; `help.website` also supplies the second "Kasheeda on GitHub" row, so the two collapse into one |
| A3 | **Graph tools**, 9 (Column, Stacked Column, Bar, Stacked Bar, Line, Area, Scatter, Pie, Radar) | tool group 25, shortcut J | data charts; Mohammed draws identity, lettering and print | frees J; the graph data dialog, `graph.*` commands and the graph panel rows go with them |
| A4 | **Symbol tools**, 8 (Sprayer, Shifter, Scruncher, Sizer, Spinner, Stainer, Screener, Styler) | group 24, shortcut Shift+S | symbol scattering; not his work | frees Shift+S; Symbols panel and Symbol Libraries submenu |
| A5 | **Perspective tools**, 2 (Grid, Selection) | group 18, shortcuts Shift+P and Shift+V | 3D perspective drawing; not his work | frees Shift+P, which the Properties Card now wants, and Shift+V; the three Perspective submenus |
| A6 | **Slice tools**, 2 (Slice, Slice Selection) | group 26, shortcut Shift+K | web export slicing | frees Shift+K; the Slice rows in Select and View |
| A7 | **3D Box** tool + **3D and Materials** panel | add-ons, Window | nobody doing identity or calligraphy | nothing else references them |
| A8 | **CSS Properties**, **SVG Interactivity**, **Variables** panels | Window | web/interactive documents | the panels only; their commands are unused by the rest of the UI |
| A9 | **Show Video Rulers** | View | video timelines | nothing |
| A10 | **Flare Tool** | group 9 | lens flares; a 2005 affordance | nothing; the row is the only place it appears |

### B. Ask him: plausible but not certain

| What | Where | Why it is a question |
| --- | --- | --- |
| Live Paint (4 tools) | group 17, shortcuts K, Shift+L | filling overlapping calligraphy shapes is a real use; the tool is not cheap to re-add |
| Mesh Tool (U) | group 19 | mesh gradients for soft shading in logos |
| Blend Tool (W) | group 22 | step-and-repeat blends in identity work |
| Puppet Warp | group 16 | bends art; rarely used outside illustration |
| Image Trace | Window panel | he traces his own letterforms; this is how an image becomes paths |
| Pattern Options | Window | patterns in identity work |
| Production Preflight, Separations Preview, Flattener Preview | Window | print preparation, which he does; they matter at output time |
| Print Tiling | group 27 | large-format printing |
| Rasterize, Object Mosaic, Vector Halftone, Envelope, Warp | Object menu | illustration effects; identity work uses some |

### C. Do not touch

Selection, Direct Selection, Group Selection, Lasso, Pen (all five forms), Curvature, Type (all
seven), all shape tools except Flare, Paintbrush, **Arabic Pen**, Blob Brush, Pencil, Smooth, Join,
Eraser, Scissors, Knife, Rotate, Reflect, Scale, Shear, Reshape, Width, Free Transform, Shape
Builder, Gradient, Eyedropper, Artboard, Hand, Zoom, Rotate View, Magic Wand, Measure; and the
panels Properties, Layers, Appearance, Stroke, Gradient, Color, Swatches, Brushes, Character,
Paragraph, Glyphs, OpenType, Transform, Align, Pathfinder, Artboards, History, **Arabic Word**,
Links; and everything in File (New, Open, Save, Export, Print, Package, Document Setup, Colour Mode)
and Edit (Undo, Cut, Copy, Paste).

## 3. The size, measured on the shipped build

From the v0.1.7 release asset (`kasheeda-windows-x64.zip`, 63,196,733 bytes): the program inside is
`kasheeda.exe`, **158,640,640 bytes**.

| Part | Bytes | MB |
| --- | --- | --- |
| `.text` (machine code: every crate, statically linked) | 105,231,360 | 100.4 |
| `.rdata` (read-only data: strings, tables, embedded assets) | 49,822,720 | 47.5 |
| `.pdata` (unwind tables) | 2,687,488 | 2.6 |
| `.reloc` | 567,808 | 0.5 |
| `.data` | 307,712 | 0.3 |
| `.rsrc` (icon, manifest) | 22,016 | 0.02 |

Inside `.rdata`, **32.75 MB in 473 files are embedded at compile time**:

| What | MB | Note |
| --- | --- | --- |
| Translations, 31 `.tsv` | **21.72** | `ar.tsv` alone 0.88; they deflate to 6.30 MB, so they are ~10% of the download |
| Fonts, 13 files | 3.75 | Inter, SourceSans3, SourceSerif4, JetBrainsMono |
| ICC profiles | 3.08 | `craft-coated-fogra39.icc` alone 2.85 |
| Collation/dates tables (`i18n`) | 1.14 | |
| Hyphenation and proof dictionaries | 0.74 | en-US only, plus an English word list |
| `google-fonts.json.gz` index | 0.71 | the font picker's catalogue |
| Everything else (icons, cursors, brand, sample docs) | ~1.6 | |

## 4. Does removing tools save space? Essentially no.

A tool row is a `ToolInfo { id, label, shortcut, icon }` and a menu row is a command id and a
label. They are strings: 382 menu rows and 102 tool rows across 31 translation catalogues is at
most about **0.8 MB of the 151 MB**, and the code behind each tool stays linked because the
command table references it — removing the row does not remove the implementation.

The evidence from the builds themselves: v0.1.5 and v0.1.7 differ by a whole UI pass and their
downloads differ by **14 KB** (63,182,605 → 63,196,733).

What actually moves the number:

| Win | Exe | Download | Risk |
| --- | --- | --- | --- |
| Ship Arabic and English only (the other 30 catalogues are 20.8 MB) | −20.8 MB | −6.0 MB | none: the catalogues are data, and a language can be added back in a commit |
| One CMYK profile instead of five ICC profiles | −2.85 MB | −2.8 MB | the other profiles' soft proofs go |
| Subset the four font families to the Latin and Arabic glyphs the interface uses | −2.5 MB | −1.2 MB | none for the UI; the font picker's previews are unaffected |
| Fat LTO with one codegen unit instead of the thin/16 the Windows workflow forces | unknown, needs one build | | the fat pass took four hours and timed out once |
| Drop the 30 hyphenation and proof dictionaries and the Google-font index | −1.9 MB | −1.0 MB | spell check in other languages, the font catalogue |

Realistic total without losing a function: **about 27 MB of the executable and 8 MB of the
download**, i.e. the zip goes from 63 MB to about 55 MB. Removing every tool in list A changes the
download by well under 0.1 MB.
