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
