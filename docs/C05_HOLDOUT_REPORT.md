# C05 annual holdout and provisional selection

[Core 48387498584](https://github.com/sguzman/compute-economy/actions/runs/48387498584), [UI 48387498495](https://github.com/sguzman/compute-economy/actions/runs/48387498495), 6989e73. Both core backends passed 42 tests, exact matching 144 baseline, 432 initial training, 684 depth training, 855 holdout rows. Holdout totals: 13680 trials, 4987665 settled days. Raw [CSV](C05_HOLDOUT.csv).

| Profile | Mean profit USD | Profitable /2736 | AI only /720 | Mining only /720 | Entry /768 |
|---|---:|---:|---:|---:|---:|
| 100/100/100 | -1398.50 | 189 | 0 | 33 | 0 |
| 135/300/200 | -386.55 | 1127 | 229 | 190 | 32 |
| 160/300/200 | -174.31 | 1496 | 380 | 226 | 104 |
| 135/300/400 | 79.82 | 1556 | 241 | 406 | 78 |
| 135/600/200 | 119.69 | 1723 | 585 | 187 | 178 |

Provisional candidate 160/300/200, Entry 60%. Not maximum profit: both 60 and 120 LowCost specialists 16/16 profitable, inference at 240 14/16, forecast peaks at 240 LowCost and 120 Standard; 420 HighCapacity forecast 0/16. Higher coin cap favors mining disproportionately; deeper AI market favors inference. Entry remains weak (104/768 profitable) but lower entry granularity matters. Preserve downside rather than guarantee every policy wins. Selected candidate requires capital and scenario verification before production rules change. Holdout is now consumed; further tuning requires new seeds.

Next B03: compare control and candidate across all nine existing capital policies and three regions at $20k/$5k reserve, plus four feasible policies at $4k/$1k reserve. Seeds 48–63, 365 days, 78 cells, 1248 trials, up to 455520 days. Credit expansion may still fail to borrow due to expected-profit checks; report actual usage and distinguish from debt-only control. No live rules change.
