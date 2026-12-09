# C06 production presentation direction

Status: next campaign, not implemented or approved. C04 owner accepted functional layout improvement but explicitly rejected generic stock egui controls as final appearance. C05 native results are verified; owner hands-on review batched with C06.

## Design requirements
Keep Technical Modernism: industrial control-room aesthetic, legible information hierarchy, purposeful use of empty space, restrained technical accents, original facility illustrations. Preserve light/dark and all density preferences. Keep Rust/egui renderer, but implement bespoke interactive components rather than merely changing color or rounding. No externally sourced art without provenance. 

## Work packages
1. Shared interactive design system: custom painted buttons (primary, secondary, danger, disabled, focused, pressed), tabs, segmented controls, selection tiles, numeric adjustment, slider track/thumb, toggle, status indicators, progress meters. Preserve keyboard operation, accessible names where possible, hover/focus, disabled semantics and QA trace rectangles. Use actual interaction responses, not decorative fake controls.
2. Mission redesign: focused objective cards, scenario selection with clearly separated starting conditions, distinct crisis timeline and group recovery progress, prominent terminal result; responsive max content width and no full-width thin text bands. Preserve restart confirmation and save/load.
3. HQ/Operations/Markets/Finance/Companies/News consistency: hierarchy, charts, controls and information grouping; visually differentiate interactive and read-only elements; clear compact layouts at 960x540. Preserve gameplay, no new economy scope.
4. Final art/audio pass as appropriate to approved design; verify both themes and three densities, screenshots at small/default/large size, native wins and existing interaction scripts. Owner visual QA required; no release claim before approval.

## Evidence and constraints
C05 UI artifact: https://github.com/sguzman/compute-economy/actions/runs/48401064943/artifacts/16334995358
Inspected shock/consolidation outcome captures show functional objective data but excessive dead space and stock widget styling. Avoid interpreting passed screenshot capture as design approval. Changes must be checked against actual screenshots, not just source. Batch owner hands-on QA after coherent redesign; keep legacy save compatibility and gameplay invariants intact.

## V01 implementation submitted
Native custom Control component, painted segmented meters, all main action/selection routing, responsive mission status/launcher and scenario-specific guide. Existing sliders/checkbox/density popup remain pending. Preserve actual native QA interactions and inspect rendered screenshots before accepting. No economy change.

## V01 verification / V02
V01 core 48404933552/UI 48404933682 passed, native wins day7/30/89. Screens inspected: small Mission clipped horizontally; toolbar density clipped; large outcome remains sparse. V02 responsive width cap/stacking, compact toolbar, custom faders, toggles, numeric step controls and direct density segments submitted. Exact numeric input stays native for reliable text editing. Keyboard/mouse behavior and captures not yet verified. No production visual acceptance.

## V02 accepted functionally / V03 submitted
V02 core 48406226827/UI 48406226995 passed; native wins 7/30/89. Inspected all seven small screenshots: clipping corrected, controls visible; still requires visual differentiation. V03 adds primary/danger actions, structured metric hierarchy, HQ summary, compact mission cards, quote panels, rival metrics and news typography. No gameplay changes. Verification and owner approval pending. Explicit fader/stepper keyboard and pointer testing still outstanding.

## V03 verification and final input pass
Core 48409446438/UI 48409446463 passed on 24e185d; all wins and small-window smoke. Screens confirm compact scenario grid and financial hierarchy; large-window use remains weak. Added responsive zoom for large logical widths, wider mission composition, prominent earnings signal, explicit input acceptance tests for faders/keyboard, toggles/steppers/theme/density. Pending CI. No owner acceptance or audio/art implementation yet.

## C06 V04 — native controls verified / equipment and audio candidates
Core 48412211375 and graphical 48412211513 succeeded on ceca2f3. Native log explicitly confirms custom faders, keyboard adjustment, toggles, steppers, theme and density. Inspected archived 1920x1080 light HQ, 1280x720 dark HQ and small Operations JPEGs from job 148690589066; scale and hierarchy improved, equipment bars still generic and empty space remains. Replaced bars with original vector isometric equipment profiles; added optional muted-by-default original synthesized short feedback for installation, manual settlement and terminal outcomes, using bounded nonblocking queue and optional Linux paplay backend. No new crate or economics changes. UI Cargo tests added for deterministic bounded quiet PCM and muted worker behavior. This is candidate art/audio, not approved production assets; no audio device or listening verification yet. CI pending. Next verify source/tests/rendered output, refine visual identity and typography, address ambient audio and batch owner art/audio/visual QA. No human action yet.

## C06 V04 typography candidate
Previous 604dcac UI run 48415073061 reference build, presentation/audio unit tests, 12 captures, all facility textures and Forge graphical runtime completed successfully at check; native input suite still running. Vendored unmodified OFL fonts Inter (body), IBM Plex Mono (financial/instrument text) and Space Grotesk (headings/brand) from Google Fonts. Exact source Git blob IDs matched copied binaries and notices. Embedded through egui with default fallbacks retained; no runtime downloads or new crates. Added financial metric monospaced numerals. Font parsing, layout, interaction regression and actual screenshot inspection await new CI. These are candidate fonts, owner acceptance pending. No economic changes. Next verify both V04 passes, inspect representative captures and address ambient sound, reliability and remaining visual polish. No owner action.

## C06 V04 typography verified / ambient audio and cancellation
Both equipment/audio 604dcac (core 48415073165/UI 48415073061) and typography c8adacf (core 48415625249/UI 48415625269) completed successfully. UI log confirms two audio unit tests and custom native controls. Inspected five archived captures (light large HQ, dark standard HQ, small HQ and Mission, Consolidation result): fonts and vector equipment are visible, readable and fit the target views; vertical scrolling and large empty areas remain; owner acceptance not inferred. Added opt-in filtered ventilation ambience, separate toggle, bounded worker with cue priority over ambience, nonblocking UI, playback timeout/cancellation and retry backoff. Added deterministic low-amplitude ambient tests and native mock paplay PCM byte count plus mute cessation check; actual listening remains unverified. No crate or gameplay changes. Next verify latest CI, inspect screenshots and prepare final batched owner acceptance including audio. No human action yet.
