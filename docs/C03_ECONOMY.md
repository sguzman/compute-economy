# C03 economy implementation sequence

C03 may overlap the C02 owner visual acceptance gate. Work within the seven approved systems. Preserve the C01 default spot-market behavior until the player chooses a new contract or the multi-firm economy explicitly supplies market conditions.

1. Energy: fixed versus spot tariff, explicit consumption and settlement, then shared regional price dynamics.
2. Compute: wear, inventory and resale with balanced accounting.
3. Shared markets: deterministic rivals (at least three), demand allocation, mining difficulty, AI competition and pricing.
4. AI agents, financing, valuations and acquisitions; causal news from actual state changes.
5. Multi-seed stress, deterministic replay and baseline strategy report.

## First increment: power contract

The existing daily spot tariff remains available by default. A firm can elect a 30-settlement contract at 24 cents/kWh, no upfront fee, no early termination or stacking. It pays actual consumption at the fixed rate until expiry; empty days count. Spot prices continue to evolve using the same RNG sequence. This is a provisional game-balance assumption, not a real tariff or a calibrated equilibrium. It makes energy risk management a meaningful player choice without introducing contract pricing complexity. The effective tariff is included in the daily report. Region, capacity limits and native controls are not yet implemented. Native integration belongs to C04.
