# C05 B02 depth training results

Source: 9cdd757, [core run 48382675425](https://github.com/sguzman/compute-economy/actions/runs/48382675425), [UI run 48382675656](https://github.com/sguzman/compute-economy/actions/runs/48382675656). Forge emitted 684 unique cells; Cargo stopped at rustfmt (one exact correction applied). UI passed. Independent core confirmation pending. [Raw matrix](C05_DEPTH_TRAIN.csv). Total 5472 trials, 983954 settled days. No live rule changes.

Profile = inference price % / inference demand % / coin cap. Entry price 60% except baseline. LowCost efficient forecast mean USD profit at capacities below, training seeds only.

| Profile | Profitable all | 60 | 120 | 240 | 420 |
|---|---:|---:|---:|---:|---:|
| 100/100/100 | 24/288 | 153.55 | -9.85 | -903.99 | -2637.06 |
| 135/150/100 | 34/288 | 141.77 | 133.38 | -174.09 | -1754.61 |
| 135/150/200 | 104/288 | 397.86 | 618.67 | 494.73 | -184.74 |
| 135/150/400 | 176/288 | 548.99 | 1039.60 | 1676.61 | 1293.89 |
| 135/300/100 | 101/288 | 306.90 | 337.04 | 260.41 | -327.82 |
| 135/300/200 | 163/288 | 508.74 | 814.87 | 850.29 | 401.15 |
| 135/300/400 | 225/288 | 643.65 | 1192.15 | 1890.06 | 1845.07 |
| 135/600/100 | 184/288 | 668.02 | 1152.04 | 1607.07 | 1265.47 |
| 135/600/200 | 227/288 | 764.31 | 1350.81 | 2026.92 | 1896.50 |
| 135/600/400 | 270/288 | 883.94 | 1657.64 | 2700.42 | 3274.44 |
| 160/150/100 | 43/288 | 198.00 | 116.08 | -2.37 | -1342.21 |
| 160/150/200 | 120/288 | 443.30 | 723.11 | 645.94 | 241.67 |
| 160/150/400 | 180/288 | 572.56 | 1082.85 | 1818.96 | 1599.46 |
| 160/300/100 | 131/288 | 443.17 | 575.92 | 369.46 | -69.44 |
| 160/300/200 | 186/288 | 615.27 | 1026.31 | 1191.98 | 603.10 |
| 160/300/400 | 242/288 | 723.82 | 1331.79 | 2165.72 | 2224.07 |
| 160/600/100 | 194/288 | 918.96 | 1609.45 | 2374.02 | 2376.99 |
| 160/600/200 | 232/288 | 1001.58 | 1788.33 | 2750.13 | 2920.26 |
| 160/600/400 | 275/288 | 1083.21 | 2020.51 | 3340.51 | 4176.39 |

## Frozen holdout shortlist
Control 100/100/100 (Entry 100%); 135/300/200 moderate (both mining and AI specialists profitable at some LowCost capacities and forecast peak at 240); 160/300/200 higher AI price; 135/300/400 deeper mining; 135/600/200 deeper AI. These are different tradeoffs, not the five highest-profit profiles. No candidate selected. Holdout seeds 32–47, 365 days, 144 original operating configurations at 60 compute + 27 scale cells per profile (120/240/420 Efficient, all regions, three allocations, spot/zero agents). 855 cells, 13680 trials, up to 4993200 days; no reused training seeds. Assess viable mining and inference specialization, regional tradeoffs, incremental scale gains, downside/overexpansion and Entry viability. Prefer smallest sufficient change rather than maximizing returns. Later constrained-capital and acquisition validation remains required. Do not use holdout to repeatedly tune parameters; further tuning requires new seeds.
