# B03 capital baseline verification

B01 reference confirmation: core run 48371615798, exact agreement of both backends and archived 144 cells. Start independent B03 core CI now that B01 finished. This branch retains the original economy; B02 calibration is evaluated separately.

Interpret the capital report as matched policy contrasts within each region:
- Static2/4/7 minus Static1: marginal value of additional capacity, including its effect on rival competition.
- DebtStatic4 minus Static4: cost of borrowing without increasing capacity; borrowing is deliberately held outstanding, a financing control rather than optimal leverage.
- ExpandCredit minus ExpandCash: conditional growth under the same reserve and preview policy. If neither uses credit, report that the contrast is uninformative rather than asserting financing effectiveness.
- HoldCoins minus Static1: exposure from delayed liquidation; compare book and parent coin-adjusted equity separately.
- Acquire minus Static1: incremental consolidated equity and dividends, not dividend revenue alone.

Record profitability, average and worst observed risk where supported, minimum cash and drawdown. Do not infer individual-seed distributions from aggregate means. Reevaluate these policies after the final calibration and add higher-risk capital constraints if the initial reserve prevents meaningful borrowing.

No live economy changes. This commit triggers core validation of the previously prepared experiment.
