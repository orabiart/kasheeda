# The four differences Line Vector 1.0.1 has and Kasheeda does not

The tool set is not a difference: Kasheeda has 92 tools in the same families (charts, symbol
sprayer, perspective grid, type on a path, image trace, blend, live paint, envelope, puppet warp).
`docs/line-vector-inventory.md` is where the macOS app's own features were read from.

This page answers one question per difference: is it a gap to close, or a difference that is
closed on purpose? Two are gaps, two are closed. Both gaps need a decision before any code,
because each one changes what the program does for the person using it, and one of them spends
money or reaches a third party.

## 1. Voice assistant — a real gap, and a decision

**In Line Vector.** The app asks for the microphone and for speech recognition in Arabic, and its
own Arabic text says it takes what you say to «المساعد الذكي»: a text-to-assistant dictation, in
the application.

**In Kasheeda.** Nothing. There is no assistant, no microphone permission and no audio dependency
anywhere in the workspace (`cpal`, `wasapi`, `hound`, `symphonia`: none).

**What closing it takes.** Audio capture on Windows, a transcription service, and a decision about
what the assistant does with the text. Two of those are engineering; the third and the service are
not ours to choose.

**Decisions needed.**

- *What does the assistant do?* The smallest honest slice is dictation into the type tools: speak,
  and the text becomes a text object or goes into the Arabic Word panel. A conversational assistant
  that runs commands is a much larger piece and a different product.
- *Which transcription service?* Arabic quality and cost are the whole question:
  - **Groq (Whisper large-v3, free tier)** — Arabic is good, the free tier is 2,000 requests a
    day, and it needs an API key that belongs to Mohammed. Nothing on the user's machine changes
    except that key.
  - **OpenAI (Whisper / gpt-4o-transcribe)** — the best Arabic of the hosted ones, paid per minute.
  - **On-device** — no key, no network, no cost per use, but a model of a few hundred MB and Arabic
    quality below the hosted ones; it also fights the size work Mohammed asked for.
- *Where does the key live?* The engine already has the system key store (`grant_keys.rs` over
  `keyring-core`: Credential Manager on Windows, Keychain on macOS, Secret Service on Linux), so a
  key would sit there, never in a file in the repository and never in the build.

**My pick.** Dictation only, Groq's free tier, the key in the system key store and entered once in
Settings. It is the only shape that costs Mohammed nothing, sends nothing until he enters a key,
and can be built and measured in one slice. The mic button would sit in the type tools' options,
where the other type controls already are.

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

1. Voice assistant, dictation slice (needs the service decision).
2. Licence and trial (needs the policy decision).

Nothing else in the four is open.
