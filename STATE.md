# State

- `crates/ui-egui/src/i18n.rs` carries `EMBEDDED` twice: the shipped build's is `SHIPPED` (Arabic alone), and a test build's is every catalog still in the tree, because the tests check translation itself against real catalogs. `the_shipped_build_carries_arabic_and_english_only` guards the shipped set.
- Kasheeda ships in Arabic and English only (Mohammed approved dropping the other 29 catalogs on 20 Dec): English is the source language and has no catalog, so the binary carries `ar` and nothing else, and a preference in a dropped language opens in Arabic.
- The windows-thin workflow's "The Arabic catalog loads every row" step has a thirty-minute timeout and `continue-on-error`: on 26 Dec it held the job for over two hours twice and the UI suite behind it never ran; five minutes was too short, because the step builds ui-egui's test binary first.
