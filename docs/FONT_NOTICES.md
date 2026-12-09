# Font notices — C02 prototype

The locked renderer depends on epaint_default_fonts 0.31.1. The upstream source at [egui tag 0.31.1](https://github.com/emilk/egui/tree/0.31.1/crates/epaint_default_fonts) embeds four TTFs, identified in src/lib.rs. Preserve the corresponding upstream notices verbatim:

| Embedded font | Notice |
|---|---|
| Hack Regular | Hack-Regular.txt |
| Noto Emoji Regular | OFL.txt |
| Ubuntu Light | UFL.txt |
| emoji-icon-font | emoji-icon-font-mit-license.txt |

These notices apply to the fonts independently of our game's PCL. This audit covers the prototype's default fonts, not every transitive dependency or eventual release packaging. Inter, IBM Plex Mono and Space Grotesk remain unbundled candidates; do not claim their final selection. Include applicable notices in release distributions and audit the final dependency graph in C07.

Source: upstream fonts directory at exact tag above; notice text copied without edits. No new font binaries or dependencies introduced.

## C06 candidate production fonts (2026-12-09)
The following unmodified TrueType binaries and corresponding SIL Open Font License 1.1 notices are stored in assets/fonts. Exact Git blob identifiers of source and copied assets match. Original copyright and notices retained. Font files remain under their own OFL terms rather than PCL. Source: https://github.com/google/fonts/tree/main/ofl (exact content identified below). Inter and Space Grotesk are variable font files, used at their renderer defaults. IBM Plex Mono is static Regular. No font substitution or subset modification.

| File | Source path | Source font blob | Source OFL blob |
|---|---|---|---|
| Inter.ttf | google/fonts/ofl/inter/Inter[opsz,wght].ttf | `047c92f6e2212473dc436020afed689527076d44` | `21f6aff961064c2e429f570995e446bcdd555422` |
| IBMPlexMono-Regular.ttf | google/fonts/ofl/ibmplexmono/IBMPlexMono-Regular.ttf | `0c9770d5183ba60dc4350d3e011b782a320761ae` | `c35c4c618fab33da8695177b3a6cefe0810b7b28` |
| SpaceGrotesk.ttf | google/fonts/ofl/spacegrotesk/SpaceGrotesk[wght].ttf | `a1b2e6c26093066510a31147e7aec9abdc8d6c5e` | `cb512b9af44ff61e75e1aad387b7424cdfab36a3` |

Default egui fonts remain as fallback, so C02 notices still apply. Release packaging must include all notices. Candidate visual approval pending.
