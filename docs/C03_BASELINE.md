# C03 integrated economic baseline

Verified on commit 2127292c894cf336e759ee5e9753abb38b6499f4, core run [48210889880](https://github.com/sguzman/compute-economy/actions/runs/48210889880), graphical run [48210889875](https://github.com/sguzman/compute-economy/actions/runs/48210889875). Both Cargo and Forge passed 35 tests and emitted identical report lines. All 320 trials completed all 365 days (116,800 days, plus cloned replay). Assertions for balance, conservation, inventory, limits and replay passed.

64 seeds per strategy; starting equity $20,000. All reported monetary aggregates below in integer cents. Mean values truncate toward zero.

| Strategy | Survivors | Profitable | Days | Mean ending net assets | Mean parent cash | News events | Rival expansions | Total dividends |
|---|---:|---:|---:|---:|---:|---:|---:|---:|
| Mining | 64 | 0 | 23360 | 1969552 | 1826642 | 71744 | 40 | 0 |
| Inference | 64 | 0 | 23360 | 1932025 | 1789115 | 59603 | 92 | 0 |
| Adaptive | 64 | 0 | 23360 | 1945271 | 1802361 | 55852 | 11 | 0 |
| Leveraged | 64 | 0 | 23360 | 1412731 | 839020 | 55266 | 2 | 0 |
| Consolidation | 64 | 0 | 23360 | 1840369 | 774591 | 55852 | 11 | 1949926 |

## Interpretation
No tested policy produced positive ending group book-equity change in any seed. Mining lost least (1.52% of opening equity on average); leveraged lost most (29.36%). These are bundled policies, not controlled causal attribution or proof that no profitable strategy exists. Book depreciation, financing, acquisition premium and constrained market capacity can contribute; isolate effects before changing parameters. Survival alone is weak given starting reserves. C03 technical gate satisfied; baseline balance is weak, not final gameplay balance. C05 owns tuning and scenario balance; carry explicit profitability/viability checks into that campaign. News volume may require UI filtering. No claim of real-world calibration.
