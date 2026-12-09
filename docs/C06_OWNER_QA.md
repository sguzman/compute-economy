# C06 owner review — production candidate

Tested source: daf6ec511bdc208f460724195331c0441af943b1; all automated gates passed on 2026-12-09. The later commits are documentation/evidence only except for a playtest save-slot selection. No release approval is implied.

## Launch once

From your existing checkout:

```sh
git pull --ff-only && CE_PLAYTEST_SLOT=c06 bash scripts/playtest.sh --large
```

The existing launcher uses the nix-pilot pinned revision (8ffbc60b79e394393670d18a3c9a6b3d72aac6eb), confirmed in its current flake.nix/flake.lock. Uses software Mesa and the Cargo reference build by default, no system changes. The C06 slot is separate from the previous C04 review and ordinary saves. Optional sound output uses paplay on the host PATH; if unavailable, the tooltip reports it. Do not install anything merely to approve the visuals. The modified launcher is not independently run on the owner's host.

## Single review, not a test suite

- Look at HQ, switch light/dark and try your ordinary tiled window. Assess typography, facility/equipment artwork, controls and whether the presentation feels like a game.
- Turn Sound on, install equipment or step a day; enable Ambience briefly and mute. Judge the actual sound; if there is no sound, report it separately.
- Play any guided scenario if convenient, or continue a short sandbox session. Judge clarity and enjoyment; no requirement to repeat the CI playthroughs.
- Record explicit visual acceptance or request revisions; separately report audio and any gameplay defects. No publishing decision needed.

## Automated evidence

- [Core](https://github.com/sguzman/compute-economy/actions/runs/48423396814)
- [Graphical](https://github.com/sguzman/compute-economy/actions/runs/48423396914)
- [Latest full screenshots and logs](https://github.com/sguzman/compute-economy/actions/runs/48423396914/artifacts/16343757369)
- [Permanent previous visual archive](evidence/c06/README.md)

Native tests completed all three scenarios (days 7, 30, 89), save/load, deadline, controls, small-window navigation, PCM delivery to a mock subprocess and mute cessation. Real speaker/headphone output, perceived art quality and human gameplay acceptance are not established by those tests. C07 begins only after the owner accepts C06 or resolves feedback.


## C06 owner review — visual acceptance / audio rejection / onboarding defect
Owner explicitly accepted visual presentation 2026-12-09; audio revision required (loop sounds like static, feedback sound audible), reported button highlighted when pointer far to its right, gameplay unreviewed because systems and decisions are not understood. Preserve approved style; do not infer gameplay or audio acceptance. Removed rejected filtered-noise loop and ambience control; retained audible short feedback and interruptible playback. Added actual painted-rect hover check and distinct small keyboard-focus marker, retaining existing native input semantics; suspected hover/focus conflation, exact owner-reported root cause not yet proven. Added permanent Guide page with first three decisions and explanations of all seven existing views, objective and costs, direct navigation; no economy changes. Native tests adapted to cue-only delivery, pointer hover enter/exit, guide navigation. Pending CI and focused owner review of remaining audio, interaction and onboarding; do not ask for broad visual approval again. Better ambient soundtrack remains an open audio-quality decision; do not ship replacement noise.


## C06 corrective verification and optional first-day lesson
Prior corrective runtime 84dc07a passed core 48427207576 and UI 48427207678. Native log 148743904916 confirms cue PCM delivery and mute, pointer enter/exit, Guide navigation, all three wins (7/30/89) and small-window regression. Exact owner-host highlight cause still unconfirmed. Added opt-in Guide → Learn by doing: one day, uses current company without spending or reset, tracks actual allocation change/preset, real settlement and review of revenue/bills/depreciation. Exits/reset/load clear lesson; normal interface unchanged when inactive. Replaced short cue timbres with original damped note phrases, no background sound, added enabled-idle silence assertion. Pending compile/native lesson and audio tests; real perceived quality not verified. No economy changes, do not reopen accepted visuals. Next inspect lesson screenshot and CI then focused human audio/hover/onboarding review. No broad gameplay rating until understandable.
