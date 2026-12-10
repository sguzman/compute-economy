# C06F — Front end and player entry

Owner feedback 2026-12-09: launching directly into the full management dashboard is unacceptable; a game needs organized menus and gradual entry. Accepted in-game visual style remains intact. Do not equate the previous HQ prototype with the product's front end.

| Stage | Scope | Exit evidence |
|---|---|---|
| F01 | Title, New Game, load, resume, Settings, How to Play, Quit | Actual cold startup shows title, no automatic clock; explicit selection enters game; safe replacement and save loading; small and large native QA |
| F02 | In-game organization and pause flow | Separate management navigation from session actions and settings; accessible pause/resume, confirm destructive changes, preserve all accepted functionality |
| F03 | Onboarding and scenario presentation | Clear scenario selection, optional first-day guided lesson, settings persistence and understandable first-run defaults; no mandatory tutorial or automatic economy decisions |
| F04 | Front-end visual/audio integration | Inspect captures at target sizes and test title music transition; batch owner review of new menus only |

F01 implemented in this increment, CI pending. Existing facility artwork is reused as a title candidate; no new artwork is asserted. Development fixture flags remain available, with explicit --direct-play to bypass title. Production default is title. In-game tabs and duplicate settings remain until F02. One existing save slot remains; no new multi-slot system unless approved. Normal app quit from window manager is not yet protected; F02 addresses it.

## C06A — Audio production campaign

Owner direction: lo-fi, ambient, and slightly foreboding on the start menu. No static/noise loop, irritating drones, conspicuous synth beeps or gratuitous sound on every frame. Music must create a coherent game atmosphere rather than fill silence.

| Stage | Scope | Exit evidence |
|---|---|---|
| A01 | Sound map, aesthetic references and rights criteria | Define intended listening experience per game state and shortlist candidate sources/composition methods |
| A02 | Candidate track and SFX auditions | Real playable candidate assets with exact rights/provenance; curated shortlist, no claim of quality from waveform tests |
| A03 | Music/effects playback and mixer | Separate volume/mute, persistent settings, reliable local/offline playback, transitions between title/game/pause/outcomes, no hard-loop clicks, graceful missing-device behavior |
| A04 | Listening and release acceptance | Batch owner choice and actual host listening, verify licenses and packaging, reject unsuitable tracks |

Title direction: restrained minor/modal harmony, warm lo-fi keys, low sustained but pitched textures, sparse slow pulse, unresolved tension and space; not a horror jump scare, not broadband hiss. Gameplay: subdued ambient bed with more neutral harmony and sparse progression, little/no percussion; should tolerate long sessions. Pause/settings: keep a quiet related atmosphere or fade; don't restart track on every tab. Victory/failure: brief musical stingers. UI SFX: short restrained tactile confirmation, reject/alert only when meaningful; avoid repeated cues during accelerated time.

Prefer original or clearly commercial-redistributable assets (CC0 or explicit permissive license; CC-BY with attribution when compatible). Verify exact source, author, license text and redistribution terms before bundling; no copyrighted track copying, unclear "royalty free" claims, streaming dependency, or paid asset without permission. Candidate sources and actual tracks are pending; do not treat procedural tone tests as subjective listening. Aim for seamless loops or composed transitions, not arbitrary repeated short clips. Current cue-only baseline remains until candidate review; music is absent in F01.

Front-end and audio are parallel workstreams within C06; C07 remains gated on both plus remaining owner gameplay acceptance. No economy change approved.

## F01 / A01 progress

## C06F F01 early verification / C06A research
bfa3ba3 UI run 48434930001 reference and Forge builds, unit tests, theme matrix and facility checks passed; native cold title/settings/help/new-game path passed, then failed on fresh expanded texture load expectation because title preloads it. Replaced that assertion with an actual rendered HQ stage trace independent of cache load. Full native run and small-window menu test still pending. F02 pause/settings separation remains pending: attempted combined edit aborted before commit due to an exact-match script-edit guard; do not claim implementation. A01 research shortlist at docs/C06_AUDIO_CANDIDATES.md: nine track candidates, two effect packs, no files auditioned/imported. OpenGameArt direct access blocked; Incompetech opened JS shell; Kenney primary license listing accessible. Exact source bytes/license/listening still A02. Next proceed with F02 once F01 is green and acquire verifiable audio assets. No economy changes; no repeated owner visual approval required.

Audio research: [candidate listening shortlist](C06_AUDIO_CANDIDATES.md).

## C06F F01 verified / F02 session organization
96b6d18 core 48435504434 and graphical 48435504363 passed, including full native regression and 960x540 title entry. F02 adds dedicated paused screen (Menu or Escape), resume, save/load, settings/help, return to title, guarded replacement and quit. Theme, density and effects controls moved off economic toolbar into settings. Settings/help/new-game back returns to invoking screen; pause load preserves economic page. Native QA updated for these paths, pause capture and hover on Menu. Mission launcher remains as in-game shortcut; OS window close guard and settings persistence remain outstanding. No economy change or new audio assets. CI pending.

## C06A A02 source bank acquisition
Accessible primary repository facebookincubator/Meta-open-sound pinned at 514c926efecdb3c7812bf00eedf8e5c8d61dd681 explicitly licenses the Meta Piano collection CC0; copied 10 soft-velocity OGG piano samples and collection-specific LICENSE into research/audio/meta-piano (non-release). Exact upstream and destination Git blob IDs matched for each file, with pinned manifest. These are instrument samples, not finished music. Original composition direction: slow, restrained D-minor title music, warm piano and evolving pitched pads with no static; contrasting subdued gameplay harmony. Other discovered collection btahir/open-lofi at 49a4aa7266a5974ea721007db1349d5cde2a6c44 claims CC0 for 166 Suno v5 generated tracks; treat commercial rights as uncertain pending review, no import. Next compose/render actual candidates, validate audio decoding/loop and prepare subjective audition. F02 pending CI. No user action yet.

## C06F F02 verified / F03 persistent preferences
26cde05 core 48438858634 and UI 48438858639 passed. Added independent versioned local settings (XDG_CONFIG_HOME/compute-economy/settings.ce or explicit COMPUTE_ECONOMY_SETTINGS), atomic write, bounded parser, default fallback on missing/invalid file with visible error, preference save on change, isolated QA and screenshot fixtures. Theme/density/effects persist; music settings await A03. Unit tests cover all preference combinations, malformed files and replacement. Native test changes theme/density then restarts process to verify startup values. Window close protection remains open. CI pending. No game save or economy format changes.

## C06A A02 original composition candidates
Added standalone Rust offline score renderer and separate audio audition workflow. Two original 32-bar candidates: Latent Capital (title, 64 BPM/120s, minor/modal), Quiet Infrastructure (gameplay, 72 BPM/~106.67s, open harmony). Uses ten recorded soft piano notes, original quiet pitched pads, circular stereo delay; no noise loop. CI will render 32kHz stereo WAV and OGG, validate sample decoding, finite/bounded peak/RMS/seam, OGG decode, record source and output hashes and package listening candidates. Local container lacks rustc and cannot resolve GitHub raw hostname, so no local audio render/listen claimed. Source and score are durable; actual render outputs pending CI and subjective audition. No soundtrack runtime integration yet. Next inspect audio artifact and F03 CI, continue window-close protection and music mixer after candidates are ready.

## F03 verified / F04 menu visual correction / A02 renders
Settings runtime 7acbd1c graphical 48440797723 passed, including restart persistence, native scenario and tutorial regressions. The superseding core run 48440995946 passed. Inspected actual archived title, new-game, pause, small-title and lesson captures from job 148791631257: small-title image clipped at right, menu controls too small/sparse at large size, pause right column empty. Added centered responsive width capped at actual available width, larger uniform menu-only controls, larger title art and live pause summary, conservative OS close cancellation for active in-memory session with explicit Quit authorization. Existing management controls unchanged. CI pending; visual improvement and window-manager close behavior not yet verified. Audio workflow 48440995913 passed, artifact 16352133060 (28.7 MB), title 120s peak .300 RMS .060614 seam .003513; gameplay 106.667s peak .300 RMS .058342 seam .000844. WAV/OGG rendered and OGG decoded. Subjective listening and durable OGG asset import remain pending; artifact is downloadable but expires. No production music playback yet.

## C06A A03 provisional playback implementation
Added independent soundtrack worker using canonical generated 32kHz stereo WAVs, one paplay stream, smooth gain and one-second scene crossfade, looping sample positions, bounded stop/child cleanup, graceful error status. Separate persistent effects and music levels; v1 settings migrate to v2, music defaults muted pending owner audition. Settings offers explicit 30% opt-in and mute. Title/new-game/menus from title use title music, playing/pause/settings from pause use gameplay music. Existing SFX worker retained with level scaling. Offline cached render script compiles existing original score and renders from local CC0 bank; playtest uses pinned ffmpeg/pulseaudio Nix packages, no network needed by renderer, optional render failure does not prevent launch. CI renders candidates and exercises stereo backend through paced ffmpeg mock; mixer tests check gain, crossfade and wrap. No accepted soundtrack claim; real device listening, menu layout, window-close and latest native tests pending. Candidate bytes are reproducible from durable source, not committed production masters. Next verify CI and inspect visual evidence, refine sound assets/SFX and prepare batched review.
