# Visual and audio direction

## Approved 2026-12-07
- D01: Technical Modernism (first generated moodboard in the C02 review).
- D02: Both dark and light themes, selectable in settings.
- D03: Adjustable information density.
- Owner commentary: likes the first board; wants light and dark versions and adjustable density.

Contemporary premium startup product, no fantasy or exaggerated cyberpunk. Cool metal, realistic infrastructure, precise charts, restrained electric blue. The moodboard is a concept reference, not approved individual production assets. Original moodboard binaries have not been persisted in the repository.

## Design system
Shared layout and semantic tokens, not independent screen implementations. Dark: canvas #0C1017, panel #151E2B, border #344459, text #E6EDF5, secondary #A7B6C9, accent #78A6FF. Light: canvas #F4F7FB, panel #FFFFFF, border #CBD5E1, text #142237, secondary #52647B, accent #2458C6. Positive/negative signals include signed values and labels, not color alone. Palette values provisional pending contrast and graphical QA.
Density presets: comfortable, standard, compact; adjust spacing and table row heights, preserve controls, critical labels and keyboard focus. No essential information hidden by theme or density.
Candidate fonts: Inter for UI, IBM Plex Mono for financial figures, Space Grotesk for headings; verify exact license and font files before bundling. Restrained ambient sound and functional feedback; mute settings. Record asset provenance.

## First screen
Persistent navigation: Overview, Hardware, Markets, Companies, Research. Top bar: date, pause, advance day, theme and density controls. Overview: cash, net assets, operating profit, utilization, daily energy quote, allocation control, hardware purchase table and settlement history. Use actual engine data for native implementation; illustrative prototype values must be labeled. Screen layouts target 1280x720 and 1920x1080. Avoid decorative art obscuring functional content. 

## D04 — Approved 2026-12-08: rendered 3D artwork in a 2D management game
Owner selected option B: rich pre-rendered 3D-style artwork, evolving and scaling as the business grows, in the spirit of Business Heroes. No navigable 3D world or physical placement mechanics. Eframe remains the selected UI renderer. Art is a separate presentation layer; it must not imply ownership or capacity the simulation does not support. Use consistent camera, geometry, material language and lighting across progression variants. Theme changes affect UI chrome; artwork must work in either theme.

## D05 — Technical prototype accepted; current visual quality rejected
Owner approved proceeding to C04 on 2026-12-08 local, but explicitly rejected the current generic dashboard as final-build material. The C02 screenshot is technical evidence only, not a production design target. Preserve D01–D04, but substantially redesign the player-facing product: distinctive game-specific visual hierarchy and typography, intentional composition at both target resolutions, bespoke controls and market/company views, visually prominent evolving rendered facility artwork integrated into the management experience. Avoid default utility-tool appearance and generic cards/buttons as the overall visual identity. C04 should establish real screen architecture; C06 requires actual production screenshot review and explicit owner acceptance before C07 release approval. No renderer change or expanded gameplay scope implied.

## D06 — Owner feedback on integrated prototype (2026-12-09)
Successful local launch does not imply gameplay acceptance. Owner rejects the tabbed dashboard as not feeling like a game. This is an experience-level objection, not merely a demand for prettier UI. Rework primary play around an evolving facility, decisions and visible consequences; supporting financial/market/company views serve that experience rather than define it. Preserve premium technical modernism, dual themes and rendered 3D-style art in 2D; no physical placement or navigable world implied. Candidate time controls, progression, contextual actions and company identity require implementation and review. Do not present generic administrative widgets as final gameplay. Validate at actual smaller tiled desktop size as well as prior 720p/1080p target windows.

D06 implementation direction is tracked in [C04_EXPERIENCE.md](C04_EXPERIENCE.md). R1 uses existing rendered facility art as an interactive focal point and product schematics as transitional UI elements; neither is new final production art. Corporate names are provisional fictional presentation labels.

## D06 follow-up — stock widget styling remains unacceptable
Owner praised the redesigned HQ/Operations layout and organization on 2026-12-09, but explicitly criticized generic egui forms and interactive widgets. Production design must establish bespoke component treatments: command buttons, navigation, segmented selectors, sliders, toggles, progress meters, numeric inputs, tables and dialogs with coherent typography, focus/hover/disabled states and deliberate spacing in both themes. Do not treat a palette change or a better organized stock-widget layout as meeting the C06 visual gate. This does not require replacing eframe. Obtain actual production screenshots and owner approval.
