# Line Vector 1.0.1 (macOS) — what is in the shipped app, and what Kasheeda has

Read on 22 Dec 2026 from the trial download on the site:
`https://linestudiodl.b-cdn.net/LineVector-1.0.1-Mac-2.dmg` (6,173,562 bytes).

The file is a UDIF disk image: 22 zlib chunks and a `blkx` block table at the end. `7z` on this
machine cannot open it (no HFS+ support in that build), so the image was rebuilt by hand from the
block table into a 56,623,104-byte GPT disk with one HFS+ partition (`disk image`, 110,512
sectors). The volume's own metadata did not come out cleanly, so **the app bundle's file tree —
Resources, fonts, icons — could not be listed**. Everything below comes from what is readable
inside the image: the `Info.plist`, the Swift class and method names, and the app's string
tables. No Swift source can be recovered from a compiled binary; nothing here is inferred from
"how such an app usually works".

## The app

| | |
| --- | --- |
| Name | Line Vector Native |
| Bundle id | `art.linestudio.linevector.native` |
| Version | 1.0.1, build `202612221216` (built 22 Dec 2026, 12:16) |
| Minimum macOS | 14.0 |
| Development region | `ar` |
| Written in | Swift + AppKit (class names `_TtC4main…`, `main.Canvas init(frame:device:)`, `NSApplication`, `libswift`); Metal renderer (MTL4 pipeline strings) |
| Geometry | Clipper, Earcut and Paper.js (their licence files ship in Resources/Licenses) |
| Documents | `.lv` (own format, `.lvtmp` written beside it while saving), opens `.ai`, `.svg`, `.json`; UTIs `art.linestudio.linevector.*` |
| CLI | `--render <in> <out.png> [width]`, `--export-png`, `--export-pdf`, `--export-svg` |

**It is not built from the Kasheeda repo.** The image contains no `vectorcraft`, no `kasheeda`, no
`shape.arabicWord`, no `file.new`, no `crates/` paths and no Rust panic machinery; its own build
path, visible in the binary, is `/native-app/build/`.

## Inventory

### Tools (the app's own menu strings, with their shortcuts)

Selection (free, magic wand), curvature pen, brush, blob brush, pencil, path eraser, eraser,
join, rectangle, rounded rectangle, ellipse, rectangular grid, polar grid, type in an area, type
on a path, vertical type, scale, free transform, puppet warp, free distort, perspective distort,
twirl, pucker, bloat, shape builder, live paint bucket, gradient, eyedropper, perspective grid,
perspective selection, artboard, hand, zoom, rotate view, image trace, envelope distort, blend,
symbol sprayer family, and a chart family: column, stacked column, bar, line, pie, area.

Also visible: anchor add/delete/convert, path offset, outline stroke (plain and with cuts),
expand appearance, and the effect list (outer glow, grain, frosted glass, drop shadow).

### Brushes

A JSON brush catalogue ships inside the binary. Every entry has `id`, `name`, `type`
(`calligraphic`), `size`, `roundness`, `angle`, `nib` (`rect` on some) and `lib`. The Arabic pens
are `qalam-naskh`, `qalam-naskh-rect`, `qalam-thuluth`, `qalam-diwani`, `qalam-ruqaa`,
`qalam-farsi`, `qalam-kufi`, `qalam-maghribi`; there is a second library of dry pens. This is a
**parametric nib model** (a pen is a size, a roundness, an angle and a nib shape), which is a
different way of drawing from Kasheeda's letterform-based qalam.

### The assistant

The app asks for the microphone and for speech recognition, in Arabic: the microphone is used
"when you dictate your message to the smart assistant", and speech is turned into text to send to
it. So there is an in-app assistant that takes voice, not only typing.

### Languages

25 resource files: ar, az, bn, de, el, en, es, fa, fr, hi, id, it, ja, kk, ko, ms, pt, ru, th, tr,
uk, ur, uz, zh-Hans, zh-Hant. (The site's card says 26.)

### Licensing

`License` is a Swift class; the keychain service is `art.linestudio.vector.license`, the stored
blob starts `line-vector-license-v1:`, and the app checks it against
`https://myckfbqmpuyybjehnria.supabase.co/functions/v1/lv-license` — the same Supabase project
that serves the site. The trial build says, in so many words, "Line Vector: activate the app to
save or export", so an unactivated copy opens and draws but cannot save or export.

## Against Kasheeda today

Checked in this repo, not from memory.

| Line Vector | Kasheeda | |
| --- | --- | --- |
| 90-odd tools incl. charts, perspective grid, type on path, image trace, blend, live paint, shape builder, envelope, puppet warp | 92 tools in `crates/tools/src/catalog.rs`, the same families incl. the nine chart tools and the symbol family | same |
| 25 languages incl. Arabic | 29 locales in `crates/ui-egui/src/i18n/` incl. `ar` | same, more |
| `.lv` document, opens `.ai`/`.svg`/`.json` | `.vectorcraft` (and `.ai`, `.svg`, `.pdf` …); no `.lv` | **missing** |
| Voice assistant | nothing, and none wanted: the dictation slice was built and removed at Mohammed's word (24 December 2026, «غير مهم خالص، ياريت تشيله») | **declined, not missing** |
| Licence key, trial gate, server check | nothing: no licensing or activation code | **missing** |
| `--render`, `--export-png/pdf/svg` | `kasheeda-cli` (`run --in … --export …`, `mcp`, `bench`) | different shape |
| Parametric pen brushes (size/roundness/angle/nib) | Arabic Pen Tool plus the qalam letterforms in `vectorcraft-brush` | different model |
| Metal renderer | wgpu | different, same job |

What this means for the plan: **the tool set is not the gap.** Kasheeda already carries the same
families, including the ones that look like the Mac app's specialities (charts, perspective
grid, type on path, image trace). What the Mac app has and Kasheeda has not is four things: a
document format of its own, a voice assistant, a licence and trial system, and a command-line
export shape.

## What could not be read

- The bundle's file tree and every resource in it (fonts, icons, the i18n JSON contents): the
  HFS+ volume metadata did not extract with the tools here.
- Any Swift source, and therefore the real behaviour of any tool: a compiled binary does not
  give it back.
- What the assistant actually is (which service, what it can do) beyond the permissions and the
  strings around it.
- Whether the Mac app's tools behave the same as ours beyond their names.
