# C05 B01 measured baseline — Forge

Source: commit 370db91232355cb68fa77f6160dfcdb4fe98a4ea, [core workflow 48369253580](https://github.com/sguzman/compute-economy/actions/runs/48369253580). Forge passed and emitted 144 unique cells; Cargo stopped at rustfmt, so cross-backend confirmation is outstanding. [UI workflow](https://github.com/sguzman/compute-economy/actions/runs/48369253249) passed. Raw integer aggregates: [C05_B01.csv](C05_B01.csv). Every row reconciles exact component totals; all 2304 trials survived 180 days, 414720 settled days. 203 profitable trials, 12 positive-mean cells.

## Matched factor averages

Mean USD profit across all other factor levels and shared seeds, not marginal causal effects independent of interactions.

| Factor | Level | Mean profit USD | Profitable trials |
|---|---|---:|---:|
| region | LowCost | -287.68 | 147 / 768 |
| region | Standard | -417.84 | 55 / 768 |
| region | HighCapacity | -608.67 | 1 / 768 |
| tier | Entry | -879.38 | 0 / 768 |
| tier | Balanced | -313.91 | 20 / 768 |
| tier | Efficient | -120.90 | 183 / 768 |
| allocation | Mining | -558.13 | 36 / 576 |
| allocation | Inference | -485.32 | 0 / 576 |
| allocation | Split | -421.46 | 43 / 576 |
| allocation | Forecast | -287.34 | 124 / 576 |
| agents | 0 | -443.94 | 102 / 1152 |
| agents | 10 | -432.19 | 101 / 1152 |
| fixed | false | -414.20 | 121 / 1152 |
| fixed | true | -461.92 | 82 / 1152 |

## Highest mean profit cells

| Region | Tier | Allocation | Agents | Fixed | Mean USD | Profitable /16 | Min USD | Max USD |
|---|---|---|---:|---|---:|---:|---:|---:|
| LowCost | Efficient | Forecast | 0 | false | 147.80 | 16 | 49.35 | 244.88 |
| LowCost | Efficient | Forecast | 10 | false | 139.37 | 16 | 16.97 | 254.88 |
| LowCost | Efficient | Forecast | 0 | true | 106.38 | 14 | -13.74 | 213.29 |
| LowCost | Efficient | Forecast | 10 | true | 102.76 | 15 | -12.27 | 216.46 |
| LowCost | Efficient | Mining | 0 | false | 54.95 | 11 | -77.30 | 164.73 |
| Standard | Efficient | Forecast | 0 | false | 53.93 | 12 | -39.32 | 148.98 |

## Implications

Efficient LowCost forecast with zero agents and spot tariff is positive for every training seed; no need for blanket revenue subsidy. Entry loses in every cell; at equal capacity its capital and energy economics are dominated, although $500 entry granularity remains an advantage at constrained capital. Balanced is marginal, Efficient strongly favored. Pure inference has no profitable trial; its best cell is LowCost/Efficient, agents=10, fixed=false, mean USD -166.87. Its total inference and agent revenue 1033151 cents versus cost 1300149 cents; keeping all activity constant, inference quote multiplier 1.342 would reach arithmetic break-even (not a dynamic equilibrium forecast). AI pricing and fulfillment are candidate tuning levers. Fixed tariffs reduce exposure but cost more on average; agents have modest mean benefit and slightly fewer positive trials. Do not erase these tradeoffs. B02 should compare targeted inference quote/demand changes and entry capital cost alternatives, including no-change control, before choosing final rules. Keep separate held-out seeds and 365-day evaluation. No tuning committed yet.

## Independent reference confirmation
Core [48371615798](https://github.com/sguzman/compute-economy/actions/runs/48371615798) on f3aaa40 passed both backends, 41 tests each. Compared all 144 exact C05_FACTOR strings across Cargo and Forge and normalized values to archived CSV: identical. Reference confirmation complete.
