# C02 production renderer decision — 2026-12-08

Select eframe 0.31.1 with Glow for the initial release, subject to actual visual and interaction acceptance. This is a delegated reversible engineering decision, not owner approval of final appearance.

Evidence: eframe has interactive controls, pinned dependencies, 12 successful screenshot configurations and verified Forge compilation and launch (run 48105585314). Bevy 0.16.1 read-only baseline compiled and captured both themes (run 48116019541, artifact 16196557176); build took 2m22s and reported a future-incompatibility float inference warning. Eframe historical Cargo build was 27.3s and Forge build 34.69s; these are not controlled comparisons and workloads differ. Bevy screenshots have not been visually inspected; Forge compatibility for Bevy not tested. No claim of superior frame performance or visual quality.

For a dashboard-centric 2D business game, the verified interaction stack and smaller implementation burden outweigh Bevy's game-engine capabilities. Retain Bevy source as historical experiment; stop routine Bevy CI (manual dispatch remains). Do not deepen both stacks. Next: improve eframe composition, charts, theme tokens, typography and keyboard interactions, archive representative screenshots, and batch owner QA. C02 remains open. Final art/fonts, Wayland hardware testing and packaging remain outstanding.
