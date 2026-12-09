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

## B01 acceptance
Core [48371615798](https://github.com/sguzman/compute-economy/actions/runs/48371615798): Cargo and Forge each passed 41 tests; both 144-row outputs were exactly identical to each other and the archived CSV. B01 complete. B02 training on [c05-calibration](https://github.com/sguzman/compute-economy/tree/c05-calibration) (af2322e), B03 independent baseline on [c05-capital](https://github.com/sguzman/compute-economy/tree/c05-capital) (35678ce). Both experimental branches are isolated from live rules; B02 training CI queued and B03 not yet verified.

## B02/B03 measured baseline
See [combined report](C05_B02_B03_REPORT.md), [training CSV](C05_B02_TRAIN.csv), [capital CSV](C05_B03_BASE.csv). Both experimental core runs passed and matched exactly; all prior queued UI passed. Expansion saturation requires depth screen before final rules selection. B03 baseline complete, final balance not yet accepted.

## B02/B03 acceptance and production integration
[Depth](C05_DEPTH_REPORT.md), [annual holdout](C05_HOLDOUT_REPORT.md), [capital validation](C05_CAP_VALID_REPORT.md) copied from calibration branch. Holdout 48387498584 exact, capital 48392056621 exact 78 rows and 43 tests each; UI passed. Selected profile 160% AI quote, 300% demand, 200 coin cap, Entry $300. New Session games use selected rules; World::new retains original baseline for historical research. Save CE-JOURNAL-3 stores explicit legacy/calibrated rules token; versions 1 and 2 replay legacy, never silently reprice or change existing outcome. Re-encoding upgrades header but not economy. UI uses active purchase price and coin cap and labels rules in Mission. Native regression and legacy compatibility tests pending. B04 still requires Market Shock and Consolidation plus adverse testing.

## B04 scenario implementation
Main integration baaca5c verified (core 48394665138, UI 48394665250). Added Market Shock and Consolidation using explicit seeds and initial hardware, global scheduled quote shock (settlements 8–21), transition news and objective predicates. See docs/C05_SCENARIOS.md. Both new modes use calibrated v3 save token and deterministic initial setup. Initial core/native validation pending.
