# C03 economy implementation sequence

C03 may overlap the C02 owner visual acceptance gate. Work within the seven approved systems. Preserve the C01 default spot-market behavior until the player chooses a new contract or the multi-firm economy explicitly supplies market conditions.

1. Energy: fixed versus spot tariff, explicit consumption and settlement, then shared regional price dynamics.
2. Compute: wear, inventory and resale with balanced accounting.
3. Shared markets: deterministic rivals (at least three), demand allocation, mining difficulty, AI competition and pricing.
4. AI agents, financing, valuations and acquisitions; causal news from actual state changes.
5. Multi-seed stress, deterministic replay and baseline strategy report.

## First increment: power contract

The existing daily spot tariff remains available by default. A firm can elect a 30-settlement contract at 24 cents/kWh, no upfront fee, no early termination or stacking. It pays actual consumption at the fixed rate until expiry; empty days count. Spot prices continue to evolve using the same RNG sequence. This is a provisional game-balance assumption, not a real tariff or a calibrated equilibrium. It makes energy risk management a meaningful player choice without introducing contract pricing complexity. The effective tariff is included in the daily report. Region, capacity limits and native controls are not yet implemented. Native integration belongs to C04.

## Second increment: regional power tradeoffs

| Region | Spot adjustment | Fixed tariff | Installed grid limit |
|---|---:|---:|---:|
| LowCost | -4 cents/kWh | 20 cents/kWh | 5 kW |
| Standard (default) | 0 | 24 cents/kWh | 20 kW |
| HighCapacity | +6 cents/kWh | 30 cents/kWh | 100 kW |

Founding-region choice is immutable for this increment. Capacity limits apply to rated installed hardware watts, not merely the day's usage; a rejected purchase leaves the business unchanged. The default benchmark and other quotes retain the same seeded RNG sequence. Firms with the same seed have the same benchmark but regional adjustments; a single authoritative multi-firm market and endogenous supply/demand are still upcoming. Daily reports now expose actual integer watt-hours consumed, and billed cents are rounded up as before. This changes the default maximum hardware scale; legacy small operations are unaffected. All constants are provisional. No UI region chooser yet.

## Third increment: asset lifecycle

Track each asset independently, bounded by regional installed wattage (at most 400 entry units). Each settled day ages installed equipment, including idle units. Carrying value falls by floor(original cost / 900) cents per day, stopping at 20% of purchase cost. Depreciation is a noncash expense, not an energy bill. Resale pays floor(85% of current carrying value) per unit and removes the oldest matching assets first; the discount is recognized as a loss. Sale frees installed watts and compute capacity. Insolvent firms remain frozen, pending the financing/insolvency design. This increment models economic wear, not performance degradation, failure or repair; all rates provisional. Existing profit now includes depreciation and disposal losses, so old operating-profit labels must be reviewed during C04. No new native controls yet.

## Fourth increment: shared economy and rivals

World owns a single seeded daily benchmark and four firms (player, mining specialist, inference specialist, adaptive rival). Rivals begin with finite capital and distinct hardware portfolios/regions. Their allocation policies are intentionally bounded and deterministic; they do not yet expand or finance purchases. Each active firm requests inference capacity; distribute the common finite demand proportionally using integer floors and rotating residual priority. Aggregate served work equals min(total requests, total demand). Each firm's energy rate is regional and contracts still apply. World advancement is atomic, and insolvent rivals freeze rather than consume demand. The player can buy, sell, allocate and sign contracts through World commands; firms are read-only externally. Standalone Business remains supported for C01/UI. WorldReport distinguishes the economy-wide benchmark from per-firm awarded inference quota. Mining is still paid at the same exogenous benchmark unit rate; difficulty/coins/prices are next. Tests cover contested demand, tie rotation, replay, conservation, freeze and failure. No GUI integration yet.

## Fifth increment: capped cryptocurrency issuance

In World, mining work competes for at most 100 fictional integer coin units per day, allocated proportionally with rotating remainder priority. Below the cap, each work unit earns one coin; above the cap, realized coins per unit decline as aggregate mining work rises (simplified instantaneous difficulty, not a real blockchain). All rewards are sold immediately at the seeded benchmark price in cents per coin; no coin inventory, trading, or holding yet. Standalone Business retains its earlier uncapped reward behavior for C01/UI. The adaptive rival estimates reward dilution from the prior day's total mining work. WorldReport exposes mining work, coin issuance and per-firm rewards. Energy continues to charge for actual compute work even when rewards are diluted. Price and issuance parameters are provisional. Tests cover capped issuance, revenue reconciliation and replay conservation.

## Sixth increment: coin holdings and exchange

Player can retain newly mined coins, buy from a finite exchange inventory (10,000 initial units), or sell holdings at the seeded quote. Default remains auto-sale; rivals auto-sell. The external exchange absorbs sales and has abstract unlimited fiat liquidity, not an order book. Mining revenue is recognized at reward-day quote, held units recorded at historical cost; cash settlement excludes retained reward value. Weighted-average basis on sale recognizes realized gain/loss; no mark-to-market or fees. The exchange inventory plus firm holdings increases only by actual issuance. Holdings cannot pay electricity automatically, so hoarding risks insolvency. Rates and initial inventory provisional; native UI remains pending.

## Seventh increment: AI agent service add-on

A firm can subscribe to 0–20 agent slots, each costing 5 cents per settled day. Each slot enhances at most one awarded inference job; 80% seeded reliability gives a 12-cent premium for a successful enhancement. Failed enhancements retain base inference revenue but earn no premium. Idle slots still cost money. Agent trials use a domain-separated deterministic RNG derived from the firm's existing daily state without changing the quote sequence. Capacity and shared customer demand are not multiplied. Agent upkeep and electricity are settled together, and any unpaid amount is a payable. This is a bounded abstract service model, not live AI execution; no external inference or API dependencies. Rival adoption and pricing/quality differentiation remain pending. Constants provisional. Three tests cover reliability, replay, idle costs, insolvency, demand conservation and ledger balance.

## Eighth increment: debt financing

Revolving simulated credit limit is 50% of opening equity, capped at $25,000. Borrowing increases cash and principal equally, repayment decreases both, neither changes earnings. Outstanding principal incurs five basis points per settled day (rounded up to cents), charged with operating bills. Unpaid interest contributes to terminal payable; principal remains separately tracked. No maturity, collateral seizure, external credit provider or refinancing yet. Limits/rates provisional; World exposes player borrowing and repayment, overview liabilities/net assets account for principal. Two tests exercise normal repayment and default. Existing no-debt behavior unchanged.

## Ninth increment: corporate acquisitions

A player may buy an existing solvent rival from external shareholders at 110% of net realizable asset value, with $100 minimum. The acquired firm remains an autonomous subsidiary in its original region with separate accounts, demand allocation and operating policies. The parent pays cash and records investment at cost; the subsidiary receives no purchase proceeds. Half of positive daily subsidiary cash surplus is distributed to the parent subject to a $1,000 reserve, only when both remain solvent. Distributions reduce subsidiary equity rather than expenses, and parent books dividend income. Group net assets eliminate investment cost and include subsidiary book equity; this simplified consolidation excludes goodwill and is not GAAP financial reporting. The settlement array records pre-dividend cash; WorldReport dividends separately reconcile actual closing cash. Provisional valuation/dividend policy; no subsidiary control interface, divestiture or goodwill impairment yet. Tests cover ownership, atomic rejection, accounting and dividends.

## Tenth increment: bounded rival growth

Every seventh day solvent rivals review expansion and agent slots. Positive cumulative profit, a $2,000 post-purchase cash reserve, installed grid ceiling and capacity below 240 are required to buy one policy-specific hardware unit. No rival borrowing. Agent slots use one quarter of available inference capacity or benchmark demand, whichever is smaller, capped at 10 with a $2,000 cash threshold. Mining specialists use zero slots. Owned subsidiaries follow the same policy; dividends use net daily cash change after expansion, preventing distributions funded by equipment purchases. Rules are provisional and intentionally finite, not optimized forecasts. WorldReport exposes actual expansion actions. Added deterministic weekly-policy test; no pricing competition beyond allocation yet.

## Eleventh increment: causal news

Typed deterministic events record actual acquisitions, expansions, insolvencies, unmet inference demand, mining reward dilution and benchmark moves (power >=10 cents/kWh, coin >=5 cents). Daily news uses the settled day; price changes compare the settled benchmark with the next published quote. Acquisitions are recorded immediately at the current day. A 64-entry recent-news buffer is retained, with all daily events also returned in WorldReport. News is descriptive, not an extra random market shock. Thresholds provisional; scenario-authored exogenous events and native headlines are deferred to scenario/UI integration. Tests reconcile event payloads against actual simulation outcomes, replay and bounded history.

## Twelfth increment: integrated strategy baseline

The existing headless executable now runs a reproducible comparison before its legacy demonstration. Five fixed strategies, 64 seeds each, 365-day horizon or terminal insolvency, starting equity $20,000, two balanced hardware units. Policies differ in region, allocation, agents, leverage/coin retention or acquisition. Each trial repeats the exact actions in a cloned world and checks equality after every settlement. Assert per-firm accounting, nonnegative cash/inventory/liabilities, equipment book reconciliation, regional grid ceilings, finite inference demand and coin issuance, global coin conservation and bounded news. Report survival, positive group net assets relative to opening capital, settled days, mean ending group net assets and parent cash, event/expansion counts and dividends. Comparisons are illustrative, not optimal strategies or final balance. Measured results will be captured from CI after execution.

## Baseline outcome
See [C03_BASELINE.md](C03_BASELINE.md). Identical verified Cargo/Forge results, 320 completed trials, zero profitable trials. C03 technical exit satisfied; tuning deferred to C05 with explicit viability concern.
