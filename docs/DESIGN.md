# Game design — v0.1 working baseline

## Promise
A single-player offline 2D business strategy game set in a fictional but plausible contemporary technology economy. The player is a founder/capital allocator, not an avatar walking through an office. Read signals, allocate computing hardware, sell services, manage cash, exploit market dislocations and acquire companies. Ruthlessness is a viable strategy, not mandatory; consequences follow contracts, economics, competitors and regulation, not a morality meter.

## Visual progression (approved 2026-12-08)
2D management gameplay with rich pre-rendered 3D-style illustrations of equipment, facilities and corporate assets. As actual investments increase operational scale, the visual representation evolves. No real-time 3D world, construction grid or spatial gameplay. Art selection is driven by simulation snapshots, not a separate upgrade economy.

## Loop
Observe dashboard/news → choose prices, purchases, compute allocation and financing → advance simulated time → settle cash flows and market activity → compare performance and adapt. Time is pausable with discrete deterministic days; fast forward is a presentation feature. Clear causal explanations matter more than busywork.

## Seven systems
1. Compute: hardware classes, capacity, efficiency, utilization, wear and resale.
2. Energy: regional tariff curves, fixed contracts, capacity and consumption.
3. Crypto: stylized proof-of-work mining, difficulty, rewards, simulated coins and prices.
4. AI: inference/service demand and competing offerings; simulated agents with bounded capabilities, costs and reliability. No external model dependencies.
5. Companies: rival firms with budgets and policies, startup valuations, acquisition and insolvency.
6. Finance: double-entry ledger, cash, debt, operating profit, asset valuation, investments.
7. News: causal events and reports derived from market changes; fictional firms and headlines. No real market feeds required.

## Modes (working recommendation)
- Sandbox: seeded open-ended economy, starting capital and difficulty presets. Bankruptcy is a meaningful failure state; continue/restart after results.
- Guided campaign: use the same engine and UI with three objective-driven scenarios: Bootstrap (profitable compute operation); Market Shock (survive energy/crypto volatility and reallocate); Consolidation (acquire a rival and hit sustainable profitability). Optional contextual briefings and milestones; no bespoke story engine. A longer narrative is deferred.
- Scenario schema: seed, initial balances/assets, competitor policies, exogenous event schedule, objective predicates, failure rules and briefing text. Sandbox omits mandatory objectives. Provisional numbers are tuning data, not commitments.

## First release boundaries
One simulated economy, three hardware tiers or more if needed for meaningful tradeoffs, mining and inference as initial revenue channels, at least three autonomous rivals, basic startup purchases, simulated asset/energy prices, basic agents and accounting, causal news, sandbox plus three guided scenarios. All seven systems must matter; depth is measured by decisions and tradeoffs, not feature count.

Out: multiplayer, real money, live APIs, real-world stock/crypto execution, 3D exploration, physical construction micromanagement, full semiconductor fabrication, power-plant engineering, bespoke cutscenes, voice acting, broad political simulator. More systems require explicit scope approval.

## Technical principles
Headless deterministic Rust library, integer cents and explicit units, seeded PRNG, stable ordering, validated commands, versioned scenario/save data, snapshots and event log. UI consumes snapshots and submits commands rather than mutating internals. Start with a dependency-free kernel; Eframe/Glow selected after native renderer spikes; see RENDERER_DECISION.md. Linux first for development; commercial packaging targets are confirmed before release. No hidden difficulty manipulation.
