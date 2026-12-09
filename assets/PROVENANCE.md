# Asset provenance

Production asset approval remains pending; facility images are already present.

For every shipped asset record path, author/source, license or permission, modifications, generation details if applicable, owner approval and any required credits. Reference images are inspiration only and are not distributable assets by default.

## C06 V04 candidate assets
- Four existing facility PNGs: imported in bc5dc38; see [facility provenance](../docs/FACILITY_ART_PROVENANCE.md). Individual production approval remains pending.
- `spikes/eframe/src/hardware_art.rs`: original project-authored vector equipment studies, three tier profiles, no imported images; repository license applies. Candidate, not approved final art.
- `spikes/eframe/src/audio.rs`: original procedural sine-tone cues, no sampled recordings or third-party compositions; repository license applies. Optional Linux paplay output, no bundled player or external music. Candidate, muted at startup; listening and owner approval pending.

- C06 typography candidates: Inter, IBM Plex Mono and Space Grotesk, unmodified OFL 1.1 fonts and notices; exact sources and blob identifiers in [font notices](../docs/FONT_NOTICES.md). No final approval claimed.

- Original ambient ventilation texture: deterministic filtered noise synthesized in audio.rs; no third-party audio; candidate, optional and independently muted; actual audible quality awaits owner review.

- Owner review rejected the filtered-noise ambience; removed from runtime. Retained short original feedback cues; final audio quality review pending.

- C06 revised event cues: original damped harmonic note phrases generated in audio.rs, no noise loop, samples or third-party music. Audible quality pending review.
