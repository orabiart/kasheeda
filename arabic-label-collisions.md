# تشابه التسميات العربية في كشيدة

مرشّحون للمراجعة، مستخرجين من `crates/ui-egui/src/i18n/ar.tsv` (١٠٤٤١ سطر، ٥١١٤ مفتاح):
كل قيمة عربية مستخدمة لأكتر من نص إنجليزي مختلف. أصل الحالات ١٣٢، أغلبها فروق حالة أحرف
(`No document` / `no document`) مش تعارض حقيقي؛ الجدول تحت للمعنى المختلف فعلًا.

**اتقرر واتنفّذ:** `Dimension Tool` = «أداة الأبعاد» و`Measure Tool` = «أداة القياس»
(كانوا الاتنين «أداة القياس»، وكانت مكسّرة `shortcut_editor::no_two_entries_have_the_same_name_in_any_language`).

**مش قرار مني:** الاقتراحات تحت بدائل للعرض، ومحمد هو اللي يختار. متتعدّلش من غير قراره.

| العربي الحالي | الإنجليزي | اقتراح للتفريق |
|---|---|---|
| الأرقام | Digits / Figures / Numbers / Numerals | Numbers = «أرقام»، Figures = «أشكال الأرقام»، Digits = «خانات»، Numerals = «نظام عددي» |
| الدقة | Resolution / Precision / Fidelity | Resolution = «الدقة»، Precision = «الإحكام»، Fidelity = «الأمانة» |
| الإضاءة | Lightness / Lighting / Luminosity | Lightness = «السطوع»، Lighting = «الإضاءة»، Luminosity = «اللمعان» |
| استبعاد | Exclude / Omit / Exclusion | Exclude = «استبعاد»، Omit = «إسقاط»، Exclusion = «قناع استبعاد» |
| رسم | Draw / Graphic / Paint | Draw = «رسم»، Graphic = «شكل»، Paint = «تلوين» |
| نص | Type / Text | Type = «نص»، Text = «كتابة» |
| الحجم | Size / Volume | Size = «الحجم»، Volume = «الضخامة» |
| إلغاء | Cancel / Release | Cancel = «إلغاء»، Release = «تحرير» |
| إمالة | Shear / Skew | Shear = «قصّ»، Skew = «إمالة» |
| الخصائص | Properties / Attributes | Properties = «الخصائص»، Attributes = «السمات» |
| الكل | All / Everything | All = «الكل»، Everything = «كل العناصر» |
| تلقائي | Auto / Automatic | Auto = «تلقائي»، Automatic = «آلي» |
| عادي | Normal / Regular | Normal = «عادي»، Regular = «قياسي» |
| الشاشة | Display / Screen | Display = «العرض»، Screen = «الشاشة» |
| عام | General / Global | General = «عام»، Global = «شامل» |
| إيقاف | Off / Stop | Off = «مغلق»، Stop = «إيقاف» |
| تصغير | Zoom Out / Minimize | Zoom Out = «تصغير العرض»، Minimize = «تصغير النافذة» |
| قوس | Arch / Arc | Arch = «عقد»، Arc = «قوس» |
| إنشاء | Create / Make | Create = «إنشاء»، Make = «تكوين» |
| توزيع | Distribute / Scatter | Distribute = «توزيع»، Scatter = «نثر» |
| الزوايا | Corners / Angles | Corners = «الأركان»، Angles = «الزوايا» |
| الاتجاه | Orientation / Direction | Orientation = «الاتجاه»، Direction = «المسار» |
| اقتصاص | Clip / Crop | Clip = «قصّ»، Crop = «اقتصاص» |
| الوضع | Mode / Placement | Mode = «الوضع»، Placement = «الموضع» |
| توهج | Flare / Glow | Flare = «وهج»، Glow = «توهج» |
| المشكلات | Issues / Problems | Issues = «الملاحظات»، Problems = «المشكلات» |
| أساسي | Basic / Primary | Basic = «أساسي»، Primary = «رئيسي» |
| زخرفي | Decorative / Ornamental | Decorative = «زخرفي»، Ornamental = «مُزخرف» |
| كشيدة | Kasheeda / Kashida | يتوحّد على واحدة — قرار محمد |
| المحارف | Glyphs / Characters | Glyphs = «المحارف»، Characters = «الحروف» |
| تنقيط | Dither / Stipple | Dither = «تنقيط»، Stipple = «تنبير» |
| الموضع | Location / Position | Location = «الموقع»، Position = «الموضع» |
| تباعد الكلمات | Word Gap / Word Spacing | Word Gap = «المسافة بين الكلمات»، Word Spacing = «تباعد الكلمات» |
| تباعد الأسطر | Line Gap / Leading | Leading = «المسافة بين الأسطر»، Line Gap = «تباعد الأسطر» |
| التتبع | Image Tracing / Tracing | Image Tracing = «تتبع الصور»، Tracing = «التتبع» |
| محيط | Contour / Outline | Contour = «كنتور»، Outline = «محيط» |
| علامات الجدولة | Tabs / Tab Stops | Tabs = «علامات الجدولة»، Tab Stops = «مواضع الجدولة» |
| المستند كله | Full Document / Entire Document | واحدة «المستند بالكامل»، والتانية «كل المستند» |
| افحص المستند | Check Document / Inspect Document | Check = «تحقّق من المستند»، Inspect = «افحص المستند» |
| إعادة ترتيب مساحات العمل | Rearrange Artboards / Reorder Artboards | Rearrange = «إعادة ترتيب»، Reorder = «إعادة تسلسل» |
| احذف النمط | Delete Pattern / Delete Style | Pattern = «النقش»، Style = «النمط» |
| داخل / خارج | Incoming / In و Outgoing / Out | صياغة حسب مكانها في القائمة |
