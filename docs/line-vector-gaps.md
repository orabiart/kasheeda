# The four differences Line Vector 1.0.1 has and Kasheeda does not

The tool set is not a difference: Kasheeda has 92 tools in the same families (charts, symbol
sprayer, perspective grid, type on a path, image trace, blend, live paint, envelope, puppet warp).
`docs/line-vector-inventory.md` is where the macOS app's own features were read from.

This page answers one question per difference: is it a gap to close, or a difference that is
closed on purpose? One is a gap, two are closed, and one was removed at Mohammed's word. The gap
that is left needs a decision before any code, because it changes what the program does for the
person using it.

## 1. Voice assistant — removed at Mohammed's word

**In Line Vector.** The app asks for the microphone and for speech recognition in Arabic, and its
own Arabic text says it takes what you say to «المساعد الذكي»: a text-to-assistant dictation, in
the application.

**In Kasheeda.** A dictation slice was built on this branch: `crates/engine/src/dictate.rs`, the
microphone in `capture.rs`, the five `dictate.*` commands, a button in the Arabic Word panel, a key
row in Preferences, and the transcription key kept in the system key store. It ran green, and the
Windows build built it.

**Mohammed's decision (24 December 2026):** «غير مهم خالص، ياريت تشيله» — take it out. The
assistant is not a gap to close; it is a feature Line Vector has and Kasheeda will not. The code,
the commands, the panel button, the preference, the `cpal` and `ureq` dependencies and the
catalog's dictation rows are all gone, and the CI's dictation step with them.

Nothing here is open, and nothing comes back without a new decision from him.

## 2. Licence and trial — a real gap, and a decision

**In Line Vector.** A `License` class, a `line-vector-license-v1:` key stored in the keychain, a
check against a Supabase function (`lv-license`) on the site's own project, and a trial that opens
and draws but will not save or export.

**In Kasheeda.** No activation, no trial, no key: the program does everything it does. The only
key-adjacent code is the plug-in grant key store, which is a different thing.

**What closing it takes.** A key format, a place to keep it, a trial state, and a rule for what the
trial blocks. The engineering is small; the policy is not.

**Decisions needed.**

- *Does Kasheeda get activation at all?* He sells the macOS app for $50 on the site; if the Windows
  build is the same product, it needs the same protection, and if it is a build he uses himself it
  needs none. Nothing should be built until this is answered.
- *Which check?* Offline signed keys (an Ed25519 signature the app verifies with a public key baked
  in; Mohammed generates keys himself, no server, no cost, no network) or an online check against
  his Supabase, as Line Vector does (revocable, needs the service to answer).
- *What does the trial block?* Line Vector blocks saving and exporting. The alternative is a
  watermark on export, which is friendlier and weaker.
- *How long?* 14 days, 30 days, or a number of saves.

**My pick.** Offline signed keys, trial 14 days, save and export blocked after it with a clear
dialog. It needs no server, cannot fail on a plane, and Mohammed can make a key in a minute. If he
wants revocation later, the online check can be added on top without changing the key format.

## 3. The `.lv` file format — closed, on purpose

Mohammed's decision: Kasheeda writes its own document format and does not read or write Line
Vector's `.lv`. The format is a container for an app we do not ship, and a second document format
is a second thing to keep correct.

## 4. The command line's shape — closed, on purpose

Line Vector is one binary with `--render`, `--export-png`, `--export-pdf` and `--export-svg`.
Kasheeda's command line is a separate `kasheeda-cli` with `convert IN OUT`, `run`, `mcp` and
`bench`, and `convert` already writes PNG, PDF, SVG and AI at a scale and PPI it is given. The
function is there in a different shape, and Mohammed asked for the CLI executable to be dropped
from the shipped build for size. Nothing to port.

## Order

1. Licence and trial (needs the policy decision).

Nothing else in the four is open.
