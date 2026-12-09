# C04 experience redesign — HQ-first

D06 rejects the tabbed administrative tool even though core and native regression tests passed. Preserve the simulation, make headquarters the primary place the player spends time, and give economic decisions visible spatial and temporal consequences. No navigable 3D world, physical placement, new renderer, or scope expansion.

## R1: Playable operational center
- Start paused. Manual day step remains available. 1x, 2x, 4x settle every 4/2/1 wall-clock seconds respectively. No elapsed-time backlog or offline earnings. Pause on load, restart, terminal outcome, or errors. Journal records days, not timing.
- HQ leads with the state-driven rendered facility (click to inspect infrastructure), capacity/grid, next facility stage, available cash and active allocation, real quotes and last close. Keep common decisions visible without navigating to separate forms.
- Equipment installs are compact product-like tiles with visual schematics, roles, capacity, power and price; disabled on grid/cash/terminal constraints, purchase confirms actual capacity change. Facility illustration remains representative, not literal count or placement.
- Named fictional competitors differentiate the policies; names provisional, not cleared for commercial trademark use.
- Secondary management views remain functional but require a coherent redesign in R2. Prior target resolution matrix plus owner-sized ~940x510 tiled window should be considered; no claim of fit yet.

## R2: Decision and consequence loop
Replace plain operations/markets/finance/company forms with deliberately designed screens (market history, actual economic feedback, explicit selections and quantities, clear acquisition tradeoffs and meaningful news). Make mission progress and new-game flow intelligible; provide contextual guidance for first actions, and make outcome satisfying. Maintain exact accounting and deterministic persistence. Improve constrained-window layouts and avoid auto-scroll jumps.

## R3: Batch gameplay acceptance
Archive new native screenshots and verify time controls, pause, purchase, mission, save/load, viewport and all secondary views. Owner review once substantive gameplay experience is present, not after every cosmetic iteration. Then C05 balance; C06 final production art/audio/identity remains mandatory. This first increment is not release-grade graphics.

## R2 increment 1
Operations now compares actual spot/fixed prices and grid limits, exposes agent cost/outcomes and equipment resale feedback. Market desk shows 31 observed benchmark quotes (local chart scale; no predictions), portfolio market vs book value, variable trade quantities and visible reward retention. Treasury shows categorized balances, cash chart, adjustable credit amounts and interest. Companies show distinctive policy/status and acquisition review with projected parent cash; review pauses time and confirmation revalidates live price. Mission start sends player to HQ. Still needs screenshot verification, richer onboarding/outcome/news presentation and expanded interaction QA. No new economic rules; provisional art remains.

## R2 increment 2
Mission briefing now gives actionable steps, objective progress, deadline and terminal result; reset confirmation pauses the clock. Market wire categorizes actual news into companies, prices and competition, with implications for decisions, filter and empty state. Page-specific scrolling avoids inheriting a long feed offset on HQ. Treasury borrow checker correction applied after graphical CI failure; current build awaits CI. Small-window layout, all-screen screenshot evidence and expanded tests remain open.

## R3 verification increment 1
Both CI suites passed for R2. Inspected real screenshots: HQ had unused horizontal space and purchase buttons fell below the initial 720p viewport. New three-column HQ places installs alongside the main facility and operating plan at >=870 logical pixels; short windows omit decorative card schematic. Added 960x540 compact fixture, purchase/day/coin roundtrip smoke and all-page screenshot capture. New CI pending. Still no production or owner experience approval.

## R3 verification increment 2
Both CI lanes passed and actual 960x540 captures verified accessible equipment install, day step, coin round trip and all page navigation. Reviewed nine images; weak small typography, missing arrow glyph and unused planning space were observed. Added read-only one-day operating preview: current market and known rival policies, expected agent reliability, includes depreciation/interest; no future prices or hidden stochastic result shown. Presets display estimated earnings, chosen allocation shows projected costs and output. Larger small text, visible slider track and text glyph corrections. CI pending; production aesthetic remains unresolved.

## R3 visible-forecast playthrough
Actual new 960x540 capture confirms projections and equipment buttons visible. Graphical regression passed; Cargo formatting correction applied. Native test now exercises a complete Bootstrap policy choosing among player-visible HQ forecasts and agent shortcuts, recording its actual terminal outcome. No guarantee of win or claim of final aesthetics. Await verification.

## R3 automated evidence complete / owner review pending
Core 48348711444 and graphical 48348711226 passed on 5f59904. Native visible-forecast strategy won Bootstrap on day 7, verified from workflow log. Other native checks (failure at deadline, terminal and ordinary save restoration, clock/pause, small-window purchase/trade/navigation) passed. Evidence artifact 16309244189. Updated playtest instructions. Owner gameplay acceptance remains outstanding; earlier D06 rejection is not overridden by CI. Production visuals remain rejected, with separate C06 gate. No further automated verification increments are required before owner review.

## Second owner review
The HQ-first redesign was positively received as a real improvement over the earlier dashboard. The owner specifically identifies stock-looking egui forms and interactive controls as the remaining visual weakness. This validates the direction, not a finished aesthetic. Actual local screenshots show HQ and day-4 Operations. The next balancing campaign is recommended once gameplay foundation acceptance is confirmed; production widget redesign remains mandatory.
