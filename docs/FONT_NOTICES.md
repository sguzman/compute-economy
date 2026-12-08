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
