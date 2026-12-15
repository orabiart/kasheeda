# كشيدة

برنامج رسم متجهي عربي: مسارات وأشكال ونصوص، وألوان تُدار بمساحاتها (RGB وCMYK وLab)، ولوحات أدوات عربية تعمل من اليمين إلى اليسار.

## التحميل

نسخة ويندوز (x64) في صفحة الإصدار:

**https://github.com/orabiart/kasheeda/releases/tag/v0.1.2-arabic**

- `kasheeda-windows-x64.zip` — فك الضغط وشغّل التطبيق، لا يحتاج تثبيت.

## الملفات والصيغ

- الملف الأصلي: `.ka` (JSON موثّق)، والقالب: `.katemp`.
- تُفتح أيضاً ملفات `.vectorcraft` و`.kashida` و`.drawcraft` القديمة، وكذلك SVG وPDF وAI/EPS وDXF والصور النقطية.

## البناء

مستودع Rust متعدد الحِزم. تفاصيل الأدوات والاختبارات في [`docs/development.md`](docs/development.md).

```sh
cargo run --release -p vectorcraft        # التطبيق المكتبي
```

## الترخيص والاعتمادات

كشيدة مبنية على إطار عمل مفتوح المصدر `craft-libs` برخصة MIT أو Apache-2.0 (اختيارك)، مع تعديلات كشيدة موثّقة في `vendor/craft-libs/KASHEEDA-PATCHES.md`. النصوص الكاملة في [`LICENSE-MIT`](LICENSE-MIT) و[`LICENSE-APACHE`](LICENSE-APACHE)، وإشعارات الجهات الأصلية في [`NOTICE`](NOTICE).

---

# Kasheeda

An Arabic-first vector illustration app: paths, shapes and type, colour managed in RGB, CMYK and Lab, with a right-to-left interface.

**Download (Windows x64):** https://github.com/orabiart/kasheeda/releases/tag/v0.1.2-arabic

- Native documents use `.ka`, templates `.katemp`; legacy `.vectorcraft`, `.kashida` and `.drawcraft` files open too, as do SVG, PDF, AI/EPS, DXF and common raster images.
- Built on the open-source `craft-libs` framework (MIT or Apache-2.0); Kasheeda's changes are listed in `vendor/craft-libs/KASHEEDA-PATCHES.md`, and the original notices are kept in [`NOTICE`](NOTICE).
