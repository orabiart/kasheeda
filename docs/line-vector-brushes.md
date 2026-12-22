# Line Vector's brush catalogue, and how it sits beside ours

Read out of the shipped app (the JSON brush catalogue inside the 1.0.2 trial build). 46 brushes in
seven groups. This is the whole catalogue, nothing picked out.

Ours is `crates/brush/src/lib.rs`: `BrushKind` of Calligraphic (an elliptical nib swept along the
path), Art, Scatter, Pattern and Bristle. Line Vector's `basic`, `blob`, `art`, `scatter` and
`pattern` types have a counterpart; its `calligraphic` type is ours, with two fields we do not
have yet: a nib **shape** (`rect`) and **dryness**.

## The catalogue

`size` in points, `roundness` a fraction (1 is round), `angle` in degrees.

### أساسي — basic (7)

| id | name | values | ours |
| --- | --- | --- | --- |
| basic | أساسي (بلا فرشاة) | type basic | none: no brush |
| blob | فرشاة الكتلة | size 4, profile lens, width 1 | Art brush, lens profile: **needs the profile drawn** |
| line-lens | عدسة | line, profile lens, width 1 | Art brush: needs art |
| line-ends | مدبب الطرفين | line, profile ends, width 1 | Art brush: needs art |
| line-narrow | يضيق للنهاية | line, profile narrow, width 1 | Art brush: needs art |
| line-widen | يتسع للنهاية | line, profile widen, width 1 | Art brush: needs art |
| line-waist | مخصر | line, profile waist, width 1 | Art brush: needs art |
| line-wave | متموج | line, profile wave, width 1 | Art brush: needs art |

### خطية — linear (6)

| id | name | values | ours |
| --- | --- | --- | --- |
| cal-round3 | مربع ٣ | size 3, roundness 1, angle 0 | **added**: مربع ٣ |
| cal-round6 | مربع ٦ | size 6, roundness 1, angle 0 | **added**: مربع ٦ |
| cal-flat45 | مسطح ٤٥° | size 10, roundness 0.2, angle 45 | **added** |
| cal-flat0 | مسطح أفقي | size 10, roundness 0.2, angle 0 | **added** |
| cal-flat90 | مسطح رأسي | size 10, roundness 0.2, angle 90 | **added** |
| cal-var | فرشاة متغيرة | size 9, roundness 0.6, angle 30, variation 0.55 | **added**, variation read as size variation |

### أقلام عربية — Arabic pens (8)

| id | name | values | ours |
| --- | --- | --- | --- |
| qalam-naskh | قلم نسخ | size 11, roundness 0.16, angle 80 | **added** |
| qalam-naskh-rect | قلم نسخ مستطيل | same, **nib rect** | **not representable**: no nib shape |
| qalam-thuluth | قلم ثلث | size 18, roundness 0.14, angle 80 | **added** |
| qalam-diwani | قلم ديواني | size 13, roundness 0.18, angle 90 | **added** |
| qalam-ruqaa | قلم رقعة | size 11, roundness 0.22, angle 65 | **added** |
| qalam-farsi | قلم فارسي | size 13, roundness 0.15, angle 50 | **added** |
| qalam-kufi | قلم كوفي | size 10, roundness 1, angle 0, **nib rect** | **not representable**: no nib shape |
| qalam-maghribi | قلم مغربي | size 8, roundness 0.7, angle 20, variation 0.25 | **added** |

### أقلام جافة — dry pens (8)

| id | name | values | ours |
| --- | --- | --- | --- |
| dry-naskh | قلم نسخ جاف | 11 / 0.16 / 80, **dry 0.65** | **not representable**: no dryness |
| dry-thuluth | قلم ثلث جاف | 18 / 0.14 / 80, dry 0.65 | same |
| dry-diwani | قلم ديواني جاف | 13 / 0.18 / 90, dry 0.65 | same |
| dry-ruqaa | قلم رقعة جاف | 11 / 0.22 / 65, dry 0.65 | same |
| dry-farsi | قلم فارسي جاف | 13 / 0.15 / 50, dry 0.65 | same |
| dry-kufi | قلم كوفي جاف | 10 / 1 / 0, nib rect, dry 0.65 | same, and a rect nib |
| dry-broad | فرشاة عريضة جاف | 26 / 0.18 / 70, dry 0.65 | same |

### فنية — artistic (8)

| id | name | values | ours |
| --- | --- | --- | --- |
| art-taper | مدبب الطرفين | profile taper, width 10 | Art brush (`Tapered Stroke`), width as a scale range |
| art-start | مدبب البداية | profile start, width 10 | needs art drawn for the start taper |
| art-end | مدبب النهاية | profile end, width 10 | needs art drawn for the end taper |
| art-ink | حبر | profile ink, width 12 | needs art |
| art-dry | حبر جاف | profile taper, width 11, rough 0.25 | needs art, and `rough` is not in our model |
| art-chalk | طباشير | profile flat, width 9, rough 0.45 | Art brush `Charcoal` is close; rough is not a parameter of ours |
| art-feather | ريشة | profile feather, width 8 | needs art |
| art-ribbon | شريط | profile flat, width 8 | needs art |

### مبعثرة — scatter (5)

| id | name | values | ours |
| --- | --- | --- | --- |
| sc-dots | نقاط | shape dot, size 1, spacing 1.6, scatter 0, rotation 0, rand 0 | Scatter brush: needs the dot art and the ranges converted |
| sc-stars | نجوم | shape star, size 1, spacing 1.4, scatter 0.6, rotation 180, rand 0.5 | same, star art |
| sc-leaves | أوراق | shape leaf, size 1, spacing 1.1, scatter 0.3, rotation 40, rand 0.3, relative | same, leaf art |
| sc-confetti | دوائر عشوائية | shape dot, size 1.2, spacing 1, scatter 1.4, rotation 0, rand 0.8 | same |
| sc-hearts | قلوب | shape heart, size 1, spacing 1.5, scatter 0.2, rotation 20, rand 0.3, relative | same, heart art |

### نقشية — pattern (4)

| id | name | values | ours |
| --- | --- | --- | --- |
| pt-dash | سلسلة شرطات | shape dash, size 1, spacing 0.4 | Pattern brush: needs the dash tile |
| pt-rope | حبل متعرج | shape zig, size 1, spacing 0 | needs the zig tile |
| pt-star8 | نجمة ثمانية | shape star8, size 1, spacing 0 | needs the star8 tile |
| pt-pattern | معينات | shape diamond, size 1, spacing 0 | needs the diamond tile |

## What the conversion changes, and what it does not

- **roundness**: theirs is a fraction, ours a percentage — multiplied by 100, not copied.
- **variation**: theirs is one number; ours is a range for angle, roundness and size. Read as a size
  variation, and that reading is written next to the code.
- **angle**: copied, but theirs may be measured from the other side of the horizontal; a stroke drawn
  with each decides it, and that check has not been done.
- **nib rect** and **dry**: not convertible. Our calligraphic brush is an elliptical nib with no
  shape and no dryness, so those eight brushes are left out rather than faked.
- **art / scatter / pattern**: our versions carry drawn art where theirs name a profile or a shape.
  Those need the art drawn in `defaults.rs`, then the numbers converted.

## How the panel is divided

The Brushes panel already draws a group per brush type, in the order Calligraphic, Scatter, Art,
Pattern, Bristle. With both models in it, the division is:

1. **أقلام الحروف (كشيدة)** — our letterform pens: the Arabic Pen presets (نسخ، ثلث، رقعة، كوفي) and
   the qalam letterform brushes. These are the ones the kashida engine drives.
2. **أقلام بارامترية** — the catalogue above: a nib angle, a roundness, a size and, once the model
   has them, a nib shape and a dryness. Ours (3 pt. Round, 6 pt. Flat, 10 pt. Oval) sit here too,
   because they are the same kind of thing.
3. **فنية / مبعثرة / نقشية** — the art, scatter and pattern groups, as they are today.

Both kinds stroke the same path and both go through the kashida engine; the difference is what the
brush knows about itself, not what it can draw on.
