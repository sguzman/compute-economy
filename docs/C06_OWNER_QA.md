# C06 owner review — remaining front-end, audio and onboarding

Previous owner acceptance: existing management visuals accepted. Do not repeat that review. Previous audio rejected (static loop removed), misplaced hover reported, gameplay unreviewed. New menus and music are additional owner-requested work. No release approval is implied.

## Launch

From your existing checkout:

```sh
git pull --ff-only && CE_PLAYTEST_SLOT=c06 bash scripts/playtest.sh --large
```

The launcher uses pinned nix-pilot tooling, a separate C06 game save, and locally renders/caches the two provisional soundtracks from the recorded CC0 source bank. Optional audio render failure does not prevent launch. No system installation is intended. Real host execution still requires owner review.

## One focused review

- Start at the title menu. Open Settings, select Enable music (30%). Listen for the intended foreboding, restrained lo-fi piano character of Latent Capital. Adjust volume as desired.
- Open New game → Sandbox, or load your C06 save. Listen to Quiet Infrastructure during ordinary operations and through Menu/Escape → pause → Resume. Judge mood, fatigue, repetition, transitions and any intrusive noise. Music is provisional; report which track you like/dislike independently. Effects volume and enable are separate.
- Assess organization of the title, scenario selection, pause menu and settings; no need to rate already accepted in-game visuals. Check whether any control still appears hovered while the pointer is elsewhere.
- For gameplay understanding, use Guide → Learn by doing: one day. The full [player manual](PLAYER_MANUAL.md) explains the economic factors. Report whether basic play makes sense; no demand to rate gameplay quality before understanding the system.
- Save if you want to keep this session. Use Menu/Escape → Quit and explicit confirmation. No publishing decision requested.

## Evidence and limitations

- [Verified centered-menu graphical run](https://github.com/sguzman/compute-economy/actions/runs/48444156451).
- [Audio audition renders](https://github.com/sguzman/compute-economy/actions/runs/48440995913/artifacts/16352133060).
- [Sound direction and campaigns](C06_FRONTEND_AUDIO.md).
- Previous C05 native scenario wins at days 7, 30, 89; owner subjective gameplay remains unreviewed. Actual listening and original host hover remain unverified. The strengthened native audio/close regression passed (run 48445346619). Do not treat technical audio results as musical acceptance.


## C06 consolidated owner review gate — automated acceptance complete
Tested runtime 818d9ee: core [48445346556](https://github.com/sguzman/compute-economy/actions/runs/48445346556) and graphical [48445346619](https://github.com/sguzman/compute-economy/actions/runs/48445346619) passed, both Cargo and Forge. Native job 148807391665: six UI unit tests, title-to-game stereo PID continuity through pause/settings and mute cleanup, SFX PCM delivery and idle silence, hover, save/load, clocks, deadline, Bootstrap day 7, Market Shock day 30, Consolidation day 89, interactive tutorial, restart preference persistence, native X11 close cancellation and confirmed quit. Inspected six actual captures (title, small title, new game, pause, audio settings, lesson review), preserved under docs/evidence/c06-front-audio. Compact title fits 960x540; pause summary visible; settings controls and tutorial visible. Large-window menus remain intentionally sparse; actual musical quality and physical-device playback, owner host pointer behavior, new menu organization and gameplay comprehension remain unverified. F01–F04 technical acceptance complete; A01–A03 provisional technical acceptance complete; A04 subjective listening pending. Owner's prior in-game visual acceptance stands. Stop automated continuation at QA_REQUIRED: use docs/C06_OWNER_QA.md for one batched review. No release/publishing authorization and do not demand gameplay rating before comprehension. Nix launcher has not been run on owner host. No new gameplay changes or asset approvals.
