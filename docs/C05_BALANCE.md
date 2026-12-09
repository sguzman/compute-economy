# C05 economic balancing methodology

## Purpose
C03's five bundled strategies all lost book equity over 365 days, but their inputs differed. The native Bootstrap victory on day 7 shows short-run viability, not long-run commercial viability. Avoid tuning by intuition or survival alone.

## B01 — Controlled operating baseline
Full factorial design, 144 configurations, 16 shared market seeds (0–15), 180 settled days or insolvency. All start with $20,000 and 60 installed compute: six Entry, two Balanced, or one Efficient. These have different cost and power requirements by design. Factors: three founding regions; three hardware tiers; four allocations (100% mining, 100% inference, 50/50, best of three visible expected operating earnings); zero or ten agent slots; spot or continuous 30-day fixed contract. No parent debt, acquisitions, trades, or further purchases. Autonomous rivals remain unchanged and respond endogenously, so matched effects include competitive responses. All values use integer cents and exact sum aggregates; report survival, positive net-equity change, positive settlement days, min/max profits, component revenues/costs, fulfilled vs requested AI work and coin issuance vs mining work. Every settled day reconciles profit with parent and group equity and checks all firm ledgers.

This is 2,304 trials, up to 414,720 days, not a measured result until CI runs. Use matched comparisons with all other factor settings and seeds held constant. A positive result may be driven by a specific combination; do not generalize a mean across all strategies to a recommendation. No tuning in B01.

## Remaining experiments
B02: isolate dominant losses and candidate tuning (unit revenue, demand/issuance, power, depreciation) using controlled changes, not blanket profitability grants. Compare current rules versus candidates on training seeds, then separate holdout seeds and 365-day horizon. Preserve capacity constraints, opportunity costs, and meaningful bad choices. Seek multiple viable policies with competitive tradeoffs; quantify downside and avoid universal profit. Define numeric targets after observing B01.

B03: scale, borrowing, holding coins, acquiring subsidiaries, and risk/price exposure; compare marginal expansion versus cash reserves. Verify that the economy remains finite and ledger/coin conservation holds. Re-run C03 baseline for regression and version/migrate save rules when required.

B04: implement and verify Market Shock and Consolidation scenarios with explicit exogenous events and objective/failure conditions; tune all three guided scenarios and sandbox. Onboarding and settings must be consistent with the final rules, including current forecasts. Verify saves across scenarios, native victory/failure and repeatable multi-seed evidence.

C05 does not replace C06 production visual acceptance. Owner accepted C04 gameplay foundation, not generic styling.

## B01 analytical cost check (before measured results)
For 60 compute, six Entry units cost $3,000 and draw 1,500 W; two Balanced units cost $2,400 and draw 900 W; one Efficient costs $2,400 and draws 650 W. At full utilization, a standard 24-cent/kWh fixed tariff and before depreciation floor, daily electricity/depreciation/total in cents are respectively Entry 864/330/1194, Balanced 519/266/785, Efficient 375/266/641. Efficient reduces full-load daily cost by 46.3% relative to Entry. Entry is also strictly worse on capital cost per compute at equal capacity, but permits smaller initial investment increments. At the arithmetic midpoint of the coin quote range (13.5 cents; not a measured mean), an undiluted 60-coin reward earns 810 cents, below Entry full-load cost; actual finite issuance and rival competition may reduce reward further. These are analytical comparisons, not simulation outcomes, and do not imply inference economics or profitability under other prices. B01 CI 48369253580 was queued when checked; UI 48369253249 in progress. No rule change or B02 calibration decision yet.

## B01 results (Forge)
See [C05_B01_REPORT.md](C05_B01_REPORT.md) and [raw matrix](C05_B01.csv). 144 unique cells, 2304 trials, 414720 days, 203 profitable; twelve positive mean cells. Pure inference and Entry had zero profitable trials. Efficient LowCost forecast profitable on all 16 seeds. Forge verified; Cargo stopped at three formatting differences, corrected in this increment. Await independent Cargo matrix comparison before accepting B01. No rule changes.

## B02 training screen (experimental branch)
12 rule profiles: inference quote 100/135/160%, demand 100/150%, Entry acquisition cost 100/60% ($500/$300). Price/demand multipliers applied globally to the same seeded raw quotes, integer truncation, including rival decisions. Entry discount applies to every firm and depreciation follows actual purchase basis. Baseline constructor unchanged. 36 operating policies per profile (LowCost/Standard, 3 tiers, mining/inference/forecast, 0/10 agents, spot), 8 training seeds, 180 days: 432 cells, 3456 trials, up to 622080 days. Baseline control included; no HighCapacity or fixed contract in screen; finalists must be validated against untouched seeds and 365-day horizon. No live ruleset change or save migration yet. All original factorial rows also emitted for control comparison.

## B02 depth screen
B02/B03 verified results archived on main 5a15260. Finite market saturation makes larger facilities unprofitable under baseline. Add experimental global coin issuance cap 100/200/400 (rival adaptive policy and distribution use same cap), inference price 135/160%, demand 150/300/600%, Entry price 60%, plus exact original profile. 19 profiles, 3 regions, 4 fixed Efficient capacities (60/120/240/420), 3 workloads (mining/inference/forecast), 8 training seeds, 180 days: 684 cells, 5472 trials, up to 984960 days. Agents disabled and spot power held constant to isolate depth. Per-day shared issuance and inference quota conservation assertions for all experiments. No live rules changed. Evaluate: viable specialists, positive incremental profit across at least one expansion step, avoid guaranteed profitable max capacity, regional tradeoffs and negative outcomes; choose shortlist before holdout seeds 32–47. Entry economics not isolated in depth screen; retest separately. No guarantee these profiles solve balance.

## B02 depth training and frozen holdout
Forge completed 684 depth cells on 9cdd757; UI passed, Cargo stopped on one formatting difference (fixed). Raw depth matrix and report archived on calibration branch. Frozen five profiles (control plus 135/300/200,160/300/200,135/300/400,135/600/200; price%/demand%/coin cap). Holdout seeds 32–47, 365 days, 855 cells, 13680 trials, up to 4993200 days. Covers full 60-compute factorial and larger Efficient scales. No profile chosen, no live rules changed. Await CI; compare all exact matrices and original archive before acceptance.

## Annual holdout acceptance and capital validation
See C05_HOLDOUT_REPORT.md. Both backends verified exact matrices. Provisional 160/300/200 with Entry 60% selected for capital validation, not merged into live economy. 78 capital cells on new seeds 48–63, including constrained capital to exercise debt. CI pending.

## B03 candidate validation
Forge completed 78 capital cells; [report](C05_CAP_VALID_REPORT.md) and [CSV](C05_CAP_VALID.csv) archived. Real credit use at $4k capital, profitable acquisition contrasts and overexpansion losses establish meaningful tradeoffs. Cargo formatting correction pending verification. No production rules change yet.
