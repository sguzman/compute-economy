# C02 renderer spike plan

First isolate renderer-independent presentation in src/presentation.rs. It projects actual engine accounts and market quotes, preserves integer monetary precision, and provides common dark/light palette and three density presets. Settings do not mutate the economy.

Compare Bevy UI and a lighter native Rust renderer (egui/eframe with custom styling as a technical baseline, not final aesthetic). Assess dependency lockfile, Forge build/test and fallback logs, text rendering, focus and input, chart drawing, screenshots at 1280x720 and 1920x1080, resize behavior, build cost and portability. Use the same overview specification for both. Select only after evidence; do not ship both renderer stacks. Keep default headless CI intact while evaluating graphical dependencies. No npm, webview, or remote API.

Next: isolated native renderer candidate with locked dependencies and reproducible screenshot capture. Current change is presentation groundwork, not a graphical executable. 

## Outcome
See [production renderer decision](RENDERER_DECISION.md). Eframe selected; Bevy retained as a historical experiment, manual CI only.
