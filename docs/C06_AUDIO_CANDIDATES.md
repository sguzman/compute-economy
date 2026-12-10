# C06A — Candidate listening shortlist (A01)

Status: research shortlist, **not yet auditioned or imported**. Search index returned the following asset-page descriptions and license claims on 2026-12-09. Direct inspection of OpenGameArt pages was blocked by robots; Incompetech pages returned a JS loading shell when opened. Therefore exact files, author/license metadata and audio quality remain unverified. Do not bundle from these rows until A02 verifies the primary source/license and downloads the exact asset. No paid assets or streaming dependency.

| ID | Intended role | Candidate and source | Why shortlist | License claim (preliminary) |
|---|---|---|---|---|
| T01 | Title | [Vintage Menu](https://opengameart.org/content/vintage-menu) | Five-minute lo-fi synthwave arrangement; described as loopable. Check mood for sufficient tension. | CC0 |
| T02 | Title | [Legend of One — Kevin MacLeod](https://incompetech.com/music/royalty-free/index.html?Search=Search&isrc=USUAN1100177) | Dark electronic piano-led music; test whether too dramatic. | CC BY 4.0 |
| T03 | Title | [Unnatural Situation — Kevin MacLeod](https://www.incompetech.com/music/royalty-free/index.html?isrc=USUAN1100464) | Dark tape-delay piano; potential foreboding and lo-fi character. | CC BY 4.0 |
| T04 | Title | [Lost somewhere](https://opengameart.org/content/lost-somewhere) | Dark atmospheric loop; reject if noise/drone dominated. | CC0 |
| G01 | Gameplay | [November Snow](https://opengameart.org/node/79558) | Downtempo ambient, tape-recorded lo-fi texture; check for distracting hiss. | CC0 |
| G02 | Gameplay | [First Light Particles — Yoiyami](https://opengameart.org/content/first-light-particles-%E2%80%93-cc0-atmospheric-pianoambient-track) | Atmospheric piano, less threatening counterpart to title. | CC0 |
| G03 | Gameplay | [Osmotic Memory](https://opengameart.org/content/osmotic-memory) | Ambient loop candidate; check repetition and timbre. | CC0 |
| G04 | Gameplay | [Sunset Plains](https://opengameart.org/content/sunset-plains) | Calm modal ambient guitar/pads; evaluate fit with technology setting. | CC0 |
| G05 | Gameplay | [Comfortable Mystery — Kevin MacLeod](https://incompetech.com/music/royalty-free/index.html?Search=Search&isrc=USUAN1100287) | Vintage electric piano; potentially gentle backdrop. | CC BY 4.0 |
| S01 | Interface SFX | [Kenney Interface Sounds](https://kenney.nl/assets/interface-sounds) | 100 effects for audition; favor tactile soft sounds. | CC0 on accessible primary listing |
| S02 | Interface SFX | [Kenney UI Audio](https://kenney.nl/assets/ui-audio) | 50 effects; fallback selection. | CC0 on accessible primary listing |

A02 audition criteria: title should communicate uncertainty, scale and latent tension without horror; gameplay should support long sessions with subdued harmonic movement. Reject dominant static, loop clicks, intrusive percussion, aggressive peaks or monotonous sustained drones. Compare candidates by perceived mood, fatigue, dynamics, duration, loop behavior and fit with effects; evaluate real listening, not only peak/RMS. Establish creator identity, exact asset URL, version/license notice and file hash before importing. Store only approved assets in release directory; keep auditions separate. Candidate set is not final; original composition remains an alternative if external tracks do not fit.

Mixer target: separate music and effects level/mute; no restart on tab navigation; pause/settings fade or continue appropriately; offline decoding and no external service. Victory/failure stingers require their own selection after core atmosphere. No soundtrack playback added yet.

## Acquisition sequence
1. Obtain verifiable primary source pages/asset bundles. Prefer sources with stable downloadable files and included license text over search-index-only evidence.
2. Download into a non-release audition area; record exact origin, author, license, size and SHA-256. Do not download a copyrighted reference track just because its sound fits.
3. Produce a small ranked-by-fit listening shortlist for owner review, without requiring owner to review every candidate. Record subjective listening as unverified until actual listening occurs.
4. Import only approved, verified files and credits into production assets, then integrate playback.

## C06A A02 source bank acquisition
Accessible primary repository facebookincubator/Meta-open-sound pinned at 514c926efecdb3c7812bf00eedf8e5c8d61dd681 explicitly licenses the Meta Piano collection CC0; copied 10 soft-velocity OGG piano samples and collection-specific LICENSE into research/audio/meta-piano (non-release). Exact upstream and destination Git blob IDs matched for each file, with pinned manifest. These are instrument samples, not finished music. Original composition direction: slow, restrained D-minor title music, warm piano and evolving pitched pads with no static; contrasting subdued gameplay harmony. Other discovered collection btahir/open-lofi at 49a4aa7266a5974ea721007db1349d5cde2a6c44 claims CC0 for 166 Suno v5 generated tracks; treat commercial rights as uncertain pending review, no import. Next compose/render actual candidates, validate audio decoding/loop and prepare subjective audition. F02 pending CI. No user action yet.

## C06A A02 original composition candidates
Added standalone Rust offline score renderer and separate audio audition workflow. Two original 32-bar candidates: Latent Capital (title, 64 BPM/120s, minor/modal), Quiet Infrastructure (gameplay, 72 BPM/~106.67s, open harmony). Uses ten recorded soft piano notes, original quiet pitched pads, circular stereo delay; no noise loop. CI will render 32kHz stereo WAV and OGG, validate sample decoding, finite/bounded peak/RMS/seam, OGG decode, record source and output hashes and package listening candidates. Local container lacks rustc and cannot resolve GitHub raw hostname, so no local audio render/listen claimed. Source and score are durable; actual render outputs pending CI and subjective audition. No soundtrack runtime integration yet. Next inspect audio artifact and F03 CI, continue window-close protection and music mixer after candidates are ready.
