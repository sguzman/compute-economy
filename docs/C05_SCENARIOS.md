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
