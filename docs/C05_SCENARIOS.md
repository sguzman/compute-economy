# C05 B04 guided scenarios

| Mode | Initial company | Victory | Deadline |
|---|---|---|---|
| Bootstrap | $10k empty, LowCost, seed 42 | 60 compute and positive trailing 7-day earnings | 30 |
| Market Shock | $3k opening equity, Efficient preinstalled ($600 cash), Standard, seed 73 | Day >=30, 60 compute, cash >=$500, positive trailing 7-day operating earnings | 40 |
| Consolidation | $18k opening equity, Efficient preinstalled, LowCost, seed 91 | Day >=30, own >=1 rival, consolidated book equity >=$18k, parent cash >=$1k, positive trailing 7-day parent operating earnings | 180 |

Any guided mode fails on parent insolvency or deadline without objective. A win on the deadline takes priority over deadline loss, but not insolvency. Mode setup is deterministic, not journal commands; all player actions remain journaled. Legacy v1/v2 and v3 Bootstrap/Sandbox unchanged. No difficulty scaling or hidden subsidy.

Market Shock affects the shared benchmark for settlements 8 through 21: +60 cents/kWh spot power, half coin price and half AI demand (floors at one). Normal seed stream advances unchanged. Transition news published after day7/day21, before the corresponding next settlement. Fixed contracts protect actual tariffs but not mining/inference revenue. Rival decisions, forecasts and trades consume the same affected benchmark. Consolidation uses existing acquisition and dividend accounting; recovery of acquisition premium measured in group equity rather than parent revenue. Targets provisional pending actual test evidence.

Next verify all guided win/failure paths, adverse insolvency, save replay during shock and acquisition, native interactions and owner review. No production art acceptance implied.

## Initial verification
Forge core 48396570749 passed all new scenario tests, including both wins, deadline losses, insolvent terminal state and journal replay. Cargo stopped at formatting; exact diffs corrected. Extended shock test to verify half-demand schedule. Native QA now exercises actual scenario selection, contract, visible workload controls, shock transition, in-progress save/load, acquisition confirmation and both victory conditions; captures four new screenshots. Native evidence pending.

Core 48397488141 passed Cargo and Forge. Both graphical builds 48397488245 failed E0282 at scenario selector's inferred constructor return type; replaced with explicit Mode dispatch. Native scenario testing remains pending.

Native 48399322920: Bootstrap won day7 and Market Shock won day30 with contract and mid-shock save/reload; Forge graphical passed. Stray trailing quotes on screenshot paths caused malformed multiline filename. All such paths corrected; Consolidation not yet reached. Retest required.

## C05 functional acceptance / C06 presentation gate
Core 48401065504 and graphical 48401064943 passed on 2b98fbf. Real native mouse controls: Bootstrap won day7, Market Shock day30, Consolidation day89; contract/shock transitions, mid-scenario save/load and ownership assertions passed. Deadline failure, terminal save and clock pause passed; 960x540 suite passed. Screenshots captured and victory images inspected: Shock cash $750.40, equity $3070.60, trailing margin $17.04; Consolidation cash $6036.40, equity $18034.51, margin $30.95, one owned rival. Artifact 16334995358. C05 functional gates met, owner hands-on acceptance outstanding; batch owner QA after C06 redesign rather than require review of intentionally provisional UI. Remaining appearance explicitly not accepted: inspected outcome screens are still stock-like, stretched full-width progress bars, tiny typography at large canvas, sparse hierarchy and excessive dead space. No claim of production visual quality. Next C06 custom widgets and responsive mission layout, preserve all controls and semantic state, owner visual acceptance before release.
