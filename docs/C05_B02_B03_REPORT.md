# C05 B02/B03 measured results

Both branches passed Cargo and Forge, 42 tests each, exact matching outputs: [calibration](https://github.com/sguzman/compute-economy/actions/runs/48373133613), [capital](https://github.com/sguzman/compute-economy/actions/runs/48378692700). Calibration UI also passed [48373133670](https://github.com/sguzman/compute-economy/actions/runs/48373133670). Main UI rerun 48371615518 passed. Raw [training matrix](C05_B02_TRAIN.csv), [capital baseline](C05_B03_BASE.csv).

## B02 training (not holdout)
Profiles are percent of baseline inference price/demand/Entry purchase price. Mean net profit in USD over 180 days, 288 trials/profile; 96 trials per listed subgroup (subgroups overlap).

| Profile | Mean profit | Profitable all | AI only | Entry | Mining only |
|---|---:|---:|---:|---:|---:|
| 100/100/100 | -338.77 | 44 | 0 | 0 | 7 |
| 100/100/60 | -259.77 | 44 | 0 | 0 | 7 |
| 100/150/100 | -315.84 | 46 | 5 | 0 | 3 |
| 100/150/60 | -236.59 | 46 | 5 | 0 | 3 |
| 135/100/100 | -287.15 | 48 | 0 | 0 | 7 |
| 135/100/60 | -209.87 | 47 | 0 | 0 | 7 |
| 135/150/100 | -281.71 | 60 | 13 | 0 | 3 |
| 135/150/60 | -203.58 | 60 | 12 | 1 | 3 |
| 160/100/100 | -274.05 | 54 | 2 | 0 | 4 |
| 160/100/60 | -196.87 | 55 | 2 | 1 | 4 |
| 160/150/100 | -244.89 | 74 | 16 | 0 | 4 |
| 160/150/60 | -167.56 | 76 | 15 | 3 | 4 |

Strongest screened profile 160/150/60 has 76/288 profitable vs 44/288 control, but AI-only 15/96, Entry 3/96, mining 4/96. Increasing demand/prices alone redistributes competitor workload and can hurt miners. Do not select final rules yet. 

## B03 capital baseline
Annual average profit and observed drawdown by region and policy, all USD, 16 seeds each.

| Region | Policy | Mean net | Coin-adjusted net | Profitable | Mean max drawdown | Mean peak debt | Expansions | Acquisitions |
|---|---|---:|---:|---:|---:|---:|---:|---:|
| LowCost | Static1 | 282.56 | 282.56 | 15/16 | 19.99 | 0.00 | 0 | 0 |
| LowCost | Static2 | -82.72 | -82.72 | 5/16 | 140.52 | 0.00 | 0 | 0 |
| LowCost | Static4 | -1874.07 | -1874.07 | 0/16 | 1876.43 | 0.00 | 0 | 0 |
| LowCost | Static7 | -5384.51 | -5384.51 | 0/16 | 5384.59 | 0.00 | 0 | 0 |
| LowCost | DebtStatic4 | -2786.57 | -2786.57 | 0/16 | 2786.99 | 5000.00 | 0 | 0 |
| LowCost | ExpandCash | -78.76 | -78.76 | 8/16 | 171.99 | 0.00 | 16 | 0 |
| LowCost | ExpandCredit | -78.76 | -78.76 | 8/16 | 171.99 | 0.00 | 16 | 0 |
| LowCost | HoldCoins | 57.14 | 55.59 | 10/16 | 206.45 | 0.00 | 0 | 0 |
| LowCost | Acquire | -794.72 | -794.72 | 0/16 | 860.72 | 0.00 | 0 | 16 |
| Standard | Static1 | 73.99 | 73.99 | 9/16 | 62.74 | 0.00 | 0 | 0 |
| Standard | Static2 | -413.80 | -413.80 | 0/16 | 424.54 | 0.00 | 0 | 0 |
| Standard | Static4 | -2443.04 | -2443.04 | 0/16 | 2443.84 | 0.00 | 0 | 0 |
| Standard | Static7 | -6190.87 | -6190.87 | 0/16 | 6190.87 | 0.00 | 0 | 0 |
| Standard | DebtStatic4 | -3355.54 | -3355.54 | 0/16 | 3355.56 | 5000.00 | 0 | 0 |
| Standard | ExpandCash | -186.44 | -186.44 | 3/16 | 247.89 | 0.00 | 12 | 0 |
| Standard | ExpandCredit | -186.44 | -186.44 | 3/16 | 247.89 | 0.00 | 12 | 0 |
| Standard | HoldCoins | -166.41 | -167.34 | 3/16 | 294.57 | 0.00 | 0 | 0 |
| Standard | Acquire | -1024.25 | -1024.25 | 0/16 | 1039.06 | 0.00 | 0 | 16 |
| HighCapacity | Static1 | -217.40 | -217.40 | 0/16 | 233.01 | 0.00 | 0 | 0 |
| HighCapacity | Static2 | -886.89 | -886.89 | 0/16 | 889.17 | 0.00 | 0 | 0 |
| HighCapacity | Static4 | -3249.61 | -3249.61 | 0/16 | 3249.61 | 0.00 | 0 | 0 |
| HighCapacity | Static7 | -7271.28 | -7271.28 | 0/16 | 7271.28 | 0.00 | 0 | 0 |
| HighCapacity | DebtStatic4 | -4162.11 | -4162.11 | 0/16 | 4162.11 | 5000.00 | 0 | 0 |
| HighCapacity | ExpandCash | -299.75 | -299.75 | 0/16 | 310.78 | 0.00 | 3 | 0 |
| HighCapacity | ExpandCredit | -299.75 | -299.75 | 0/16 | 310.78 | 0.00 | 3 | 0 |
| HighCapacity | HoldCoins | -466.77 | -468.57 | 1/16 | 513.38 | 0.00 | 0 | 0 |
| HighCapacity | Acquire | -1343.35 | -1343.35 | 0/16 | 1348.70 | 0.00 | 0 | 16 |

At LowCost, static 60/120/240/420 compute averages +$282.56/-$82.72/-$1874.07/-$5384.51. Growth saturation is structural, not merely hardware pricing. Debt-only matched control adds $912.50 annual interest at $5000 debt. Cash and credit expansion coincide in every region: no actual borrowing occurred, so incremental credit effectiveness remains untested. Retention reduces mean profit and increases drawdown; acquisition reduces group book equity despite dividends. Need market depth calibration and constrained-capital experiment. Baseline verified, final B03 not closed. No real-world calibration claimed.

## Next
Screen deeper but finite shared market demand and coin issuance, at multiple fixed capacities. Retain original and best B02 candidates as controls. Select based on viable specialization and expansion rather than maximum mean profit; separate training seeds 0–7 from future confirmation seeds 32–47. Avoid assuming all policies should profit. Do not merge experimental rules until holdout and scenario/save compatibility verified.
