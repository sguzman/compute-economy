# Development campaigns

Ordered by gates; C02 and C03 can overlap but C04 requires both. The IDs refer to development work, not in-game story mode.

| ID | Campaign | Exit evidence |
|---|---|---|
| C00 | Bootstrap | License, repository policy, design, roadmap, initial Rust kernel, CI and verified persistence; report CI results or explicit blocker. |
| C01 | Playable loop | Headless day advance, compute purchase/allocation, energy cost and two revenue channels; one meaningful choice, insolvency rules, ledger and deterministic replay tests; sample run. |
| C02 | Visual system | Three original art/UI directions reviewed by owner; chosen palette, font licenses, components, charts and native rendering spike at 1080p and 720p; screenshots and input/keyboard test. |
| C03 | Economy | All seven systems interact; finite rival policies, causal news, no negative inventories, balanced ledger, seeded replay and stress runs; baseline economic report. |
| C04 | Integrated vertical slice | Native UI displays live snapshots, commands affect engine, save/load, one complete scenario from start to outcome; owner gameplay-experience acceptance (successful local launch alone is insufficient). Address D06 game-feeling interaction and facility-centered experience before closing C04. |
| C05 | Modes and balance | Sandbox and three guided scenarios, objective/failure predicates, onboarding, settings, deterministic save/load, multi-seed strategy and balance report. |
| C06 | Art/audio and polish | Approved original art and licensed fonts/audio; consistent responsive UI, tooltips, keyboard/navigation and readability; provenance manifest; substantial redesign of rejected C02 prototype styling; owner approval of actual production screenshots in both themes at target resolutions; no placeholders or generic prototype UI in release. |
| C06F | Front-end and entry flow | Title menu, organized settings/session actions, scenario selection, onboarding, native tests and owner menu acceptance. See [campaign](C06_FRONTEND_AUDIO.md). |
| C06A | Audio production | Lo-fi ambient title/game tracks, licensed or original assets, distinct music/SFX mix, actual listening acceptance. See [campaign](C06_FRONTEND_AUDIO.md). |
| C07 | Release candidate | Clean packaged build, smoke tests, performance budget, crash-free scripted sessions, external playtest fixes, credits and licensing, storefront materials. Owner approves publishing separately. |

## C00 task order
1. Establish docs, licensing, repository state and initial kernel.
2. Verify Cargo and Forge CI. If Forge fails, diagnose separately; do not lose Cargo baseline.
3. Record results and begin C01 when the foundation gate is satisfied.

## Release gate
A fresh player can launch offline, learn core decisions, run a sandbox and finish every guided scenario without developer assistance. All automated gates pass on reference backend, Forge status documented, no known critical defects, saves survive reload, art/audio rights recorded, actual human gameplay and explicit production visual acceptance completed (C02 technical acceptance does not qualify). First commercial launch needs owner approval. Do not extend scope after passing gate.
