# C05 B03 capital validation

Forge [48388945356](https://github.com/sguzman/compute-economy/actions/runs/48388945356) emitted 78 unique cells, 1248 trials, 455520 settled days on 6607401. Cargo stopped at rustfmt; exact correction applied, independent confirmation pending. [Graphical CI](https://github.com/sguzman/compute-economy/actions/runs/48388944692) passed. [Raw CSV](C05_CAP_VALID.csv). Candidate 160/300/200 Entry 60%; control original. Seeds 48–63, 365 days.

| Rules | Capital USD | Region | Policy | Mean profit USD | Profitable /16 | Survival /16 | Mean capacity | Mean peak debt USD | Mean drawdown USD |
|---|---:|---|---|---:|---:|---:|---:|---:|---:|
| Control | 20000 | LowCost | Static1 | 339.74 | 15 | 16 | 60 | 0.00 | 16.08 |
| Control | 20000 | LowCost | Static2 | -31.10 | 4 | 16 | 120 | 0.00 | 102.98 |
| Control | 20000 | LowCost | Static4 | -1838.06 | 0 | 16 | 240 | 0.00 | 1840.49 |
| Control | 20000 | LowCost | Static7 | -5320.36 | 0 | 16 | 420 | 0.00 | 5320.62 |
| Control | 20000 | LowCost | DebtStatic4 | -2750.56 | 0 | 16 | 240 | 5000.00 | 2751.37 |
| Control | 20000 | LowCost | ExpandCash | -45.45 | 8 | 16 | 120 | 0.00 | 160.90 |
| Control | 20000 | LowCost | ExpandCredit | -45.45 | 8 | 16 | 120 | 0.00 | 160.90 |
| Control | 20000 | LowCost | HoldCoins | 199.61 | 13 | 16 | 60 | 0.00 | 171.17 |
| Control | 20000 | LowCost | Acquire | -698.93 | 0 | 16 | 60 | 0.00 | 788.11 |
| Control | 20000 | Standard | Static1 | 146.90 | 12 | 16 | 60 | 0.00 | 40.20 |
| Control | 20000 | Standard | Static2 | -388.65 | 0 | 16 | 120 | 0.00 | 397.65 |
| Control | 20000 | Standard | Static4 | -2399.78 | 0 | 16 | 240 | 0.00 | 2400.79 |
| Control | 20000 | Standard | Static7 | -6131.67 | 0 | 16 | 420 | 0.00 | 6131.67 |
| Control | 20000 | Standard | DebtStatic4 | -3312.28 | 0 | 16 | 240 | 5000.00 | 3312.53 |
| Control | 20000 | Standard | ExpandCash | -185.97 | 4 | 16 | 105 | 0.00 | 251.36 |
| Control | 20000 | Standard | ExpandCredit | -185.97 | 4 | 16 | 105 | 0.00 | 251.36 |
| Control | 20000 | Standard | HoldCoins | -10.68 | 5 | 16 | 60 | 0.00 | 218.29 |
| Control | 20000 | Standard | Acquire | -904.04 | 0 | 16 | 60 | 0.00 | 933.73 |
| Control | 20000 | HighCapacity | Static1 | -130.58 | 1 | 16 | 60 | 0.00 | 157.88 |
| Control | 20000 | HighCapacity | Static2 | -867.02 | 0 | 16 | 120 | 0.00 | 869.60 |
| Control | 20000 | HighCapacity | Static4 | -3192.85 | 0 | 16 | 240 | 0.00 | 3193.04 |
| Control | 20000 | HighCapacity | Static7 | -7231.36 | 0 | 16 | 420 | 0.00 | 7231.36 |
| Control | 20000 | HighCapacity | DebtStatic4 | -4105.35 | 0 | 16 | 240 | 5000.00 | 4105.35 |
| Control | 20000 | HighCapacity | ExpandCash | -193.41 | 0 | 16 | 78.75 | 0.00 | 211.69 |
| Control | 20000 | HighCapacity | ExpandCredit | -193.41 | 0 | 16 | 78.75 | 0.00 | 211.69 |
| Control | 20000 | HighCapacity | HoldCoins | -329.80 | 0 | 16 | 60 | 0.00 | 387.97 |
| Control | 20000 | HighCapacity | Acquire | -1197.03 | 0 | 16 | 60 | 0.00 | 1203.10 |
| Control | 4000 | LowCost | Static1 | 339.74 | 15 | 16 | 60 | 0.00 | 16.08 |
| Control | 4000 | LowCost | ExpandCash | 339.74 | 15 | 16 | 60 | 0.00 | 16.08 |
| Control | 4000 | LowCost | ExpandCredit | 51.36 | 11 | 16 | 108.75 | 967.23 | 150.98 |
| Control | 4000 | LowCost | HoldCoins | 199.61 | 13 | 16 | 60 | 0.00 | 171.17 |
| Control | 4000 | Standard | Static1 | 146.90 | 12 | 16 | 60 | 0.00 | 40.20 |
| Control | 4000 | Standard | ExpandCash | 146.90 | 12 | 16 | 60 | 0.00 | 40.20 |
| Control | 4000 | Standard | ExpandCredit | -45.68 | 7 | 16 | 97.5 | 676.93 | 163.67 |
| Control | 4000 | Standard | HoldCoins | -10.68 | 5 | 16 | 60 | 0.00 | 218.29 |
| Control | 4000 | HighCapacity | Static1 | -130.58 | 1 | 16 | 60 | 0.00 | 157.88 |
| Control | 4000 | HighCapacity | ExpandCash | -130.58 | 1 | 16 | 60 | 0.00 | 157.88 |
| Control | 4000 | HighCapacity | ExpandCredit | -143.92 | 1 | 16 | 63.75 | 68.19 | 170.41 |
| Control | 4000 | HighCapacity | HoldCoins | -329.80 | 0 | 16 | 60 | 0.00 | 387.97 |
| Candidate | 20000 | LowCost | Static1 | 1153.99 | 16 | 16 | 60 | 0.00 | 4.37 |
| Candidate | 20000 | LowCost | Static2 | 1846.62 | 16 | 16 | 120 | 0.00 | 10.93 |
| Candidate | 20000 | LowCost | Static4 | 2023.52 | 16 | 16 | 240 | 0.00 | 30.24 |
| Candidate | 20000 | LowCost | Static7 | 995.50 | 16 | 16 | 420 | 0.00 | 125.45 |
| Candidate | 20000 | LowCost | DebtStatic4 | 1111.02 | 16 | 16 | 240 | 5000.00 | 59.43 |
| Candidate | 20000 | LowCost | ExpandCash | 1465.23 | 16 | 16 | 348.75 | 0.00 | 66.18 |
| Candidate | 20000 | LowCost | ExpandCredit | 1465.23 | 16 | 16 | 348.75 | 0.00 | 66.18 |
| Candidate | 20000 | LowCost | HoldCoins | 878.87 | 16 | 16 | 60 | 0.00 | 130.13 |
| Candidate | 20000 | LowCost | Acquire | 1370.83 | 16 | 16 | 60 | 0.00 | 594.14 |
| Candidate | 20000 | Standard | Static1 | 966.61 | 16 | 16 | 60 | 0.00 | 5.84 |
| Candidate | 20000 | Standard | Static2 | 1482.39 | 16 | 16 | 120 | 0.00 | 14.81 |
| Candidate | 20000 | Standard | Static4 | 1412.62 | 16 | 16 | 240 | 0.00 | 42.01 |
| Candidate | 20000 | Standard | Static7 | 25.00 | 8 | 16 | 420 | 0.00 | 359.93 |
| Candidate | 20000 | Standard | DebtStatic4 | 500.12 | 16 | 16 | 240 | 5000.00 | 119.82 |
| Candidate | 20000 | Standard | ExpandCash | 959.90 | 16 | 16 | 315 | 0.00 | 90.80 |
| Candidate | 20000 | Standard | ExpandCredit | 959.90 | 16 | 16 | 315 | 0.00 | 90.80 |
| Candidate | 20000 | Standard | HoldCoins | 676.15 | 16 | 16 | 60 | 0.00 | 134.18 |
| Candidate | 20000 | Standard | Acquire | 1166.95 | 16 | 16 | 60 | 0.00 | 594.81 |
| Candidate | 20000 | HighCapacity | Static1 | 691.91 | 16 | 16 | 60 | 0.00 | 8.90 |
| Candidate | 20000 | HighCapacity | Static2 | 949.35 | 16 | 16 | 120 | 0.00 | 23.15 |
| Candidate | 20000 | HighCapacity | Static4 | 505.42 | 16 | 16 | 240 | 0.00 | 112.87 |
| Candidate | 20000 | HighCapacity | Static7 | -1407.99 | 0 | 16 | 420 | 0.00 | 1495.40 |
| Candidate | 20000 | HighCapacity | DebtStatic4 | -407.08 | 0 | 16 | 240 | 5000.00 | 537.38 |
| Candidate | 20000 | HighCapacity | ExpandCash | 308.03 | 15 | 16 | 262.5 | 0.00 | 182.47 |
| Candidate | 20000 | HighCapacity | ExpandCredit | 308.03 | 15 | 16 | 262.5 | 0.00 | 182.47 |
| Candidate | 20000 | HighCapacity | HoldCoins | 377.33 | 15 | 16 | 60 | 0.00 | 148.26 |
| Candidate | 20000 | HighCapacity | Acquire | 865.89 | 16 | 16 | 60 | 0.00 | 595.92 |
| Candidate | 4000 | LowCost | Static1 | 1153.99 | 16 | 16 | 60 | 0.00 | 4.37 |
| Candidate | 4000 | LowCost | ExpandCash | 1203.81 | 16 | 16 | 120 | 0.00 | 6.57 |
| Candidate | 4000 | LowCost | ExpandCredit | 1596.35 | 16 | 16 | 180 | 1815.81 | 19.57 |
| Candidate | 4000 | LowCost | HoldCoins | 878.87 | 16 | 16 | 60 | 0.00 | 130.13 |
| Candidate | 4000 | Standard | Static1 | 966.61 | 16 | 16 | 60 | 0.00 | 5.84 |
| Candidate | 4000 | Standard | ExpandCash | 981.05 | 16 | 16 | 108.75 | 0.00 | 7.08 |
| Candidate | 4000 | Standard | ExpandCredit | 1219.06 | 16 | 16 | 176.25 | 1793.41 | 26.45 |
| Candidate | 4000 | Standard | HoldCoins | 676.15 | 16 | 16 | 60 | 0.00 | 134.18 |
| Candidate | 4000 | HighCapacity | Static1 | 691.91 | 16 | 16 | 60 | 0.00 | 8.90 |
| Candidate | 4000 | HighCapacity | ExpandCash | 691.91 | 16 | 16 | 60 | 0.00 | 8.90 |
| Candidate | 4000 | HighCapacity | ExpandCredit | 735.35 | 16 | 16 | 165 | 1723.12 | 33.04 |
| Candidate | 4000 | HighCapacity | HoldCoins | 377.33 | 15 | 16 | 60 | 0.00 | 148.26 |

Candidate permits actual credit-funded expansion at $4k starting capital, all regions. LowCost credit vs cash: +$1596.35 vs +$1203.81 annual profit, 180 vs 120 compute, peak debt $1815.81 vs zero; mean drawdown $19.57 vs $6.57. Acquisition improves mean profit over Static1 in all three regions, but increases drawdown. Static7 HighCapacity loses $1407.99 on average; no profitable seed. Retaining coins reduces mean profit and increases risk in this tested policy. $20k credit/cash policies still coincide; constrained capital establishes borrowing contrast. All candidate cells survived; this is not evidence of insolvency risk under other strategies. Candidate supports measured growth, leverage and acquisition tradeoffs without universal profitability. No production rules changed yet. Pending independent Cargo confirmation, save compatibility and scenario implementation.

## Reference confirmation
Core 48392056621 passed Cargo and Forge with 43 tests each; all 78 exact rows match each other and the archived CSV. UI 48392056652 passed. Candidate accepted for new-game integration.
