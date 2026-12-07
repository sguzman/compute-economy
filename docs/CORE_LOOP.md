# C01 economic loop

The headless model uses integer cents and daily normalized compute capacity units. Three equipment tiers differ in purchase cost, throughput and power draw. Allocation assigns capacity to mining and inference; inference demand caps sales. Unsold capacity incurs 20% idle power. Daily energy bill rounds up to cents. Quotes are visible before allocation; the next day uses a seeded SplitMix64 stream. Daily quotes are independent illustrative draws, not calibrated real prices or a mature market model.

Purchases transfer cash to equipment at historical cost. Daily sales increase cash and revenue; energy increases expenses and either reduces cash or increases payable. Unpaid energy causes terminal operating insolvency for C01. This is a simplified cash settlement model with balanced account aggregates, not yet a full journal, depreciation, debt, or liquidation model. The original bootstrap ledger remains for compatibility until a dedicated accounting refactor.

The CLI runs a 30-day adaptive allocation demonstration. C01 tests cover equipment capitalization, demand limits, allocation effects, insolvency, atomic rejection and deterministic seeded replay. C03 expands realistic market dynamics, competitors, asset aging, contracts and full financial accounting. All provisional rates are tuning parameters, not claims about actual mining or inference economics.
