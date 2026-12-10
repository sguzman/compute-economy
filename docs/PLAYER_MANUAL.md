# Compute Economy — Player Manual

**Edition:** C06, calibrated economy, 2026-12-09. This is a manual for the implemented game, not a proposal for future mechanics. The economy described here is from source revision [84dc07a](https://github.com/sguzman/compute-economy/commit/84dc07aadfd629492a5ed8679e1eb26423f2a97a). Presentation fixes and the in-game Guide at that revision were submitted for CI; the underlying economy was previously verified. All companies, money, coins and prices are fictional.

## Contents

1. [What is the game?](#1-what-is-the-game)
2. [Your first ten minutes](#2-your-first-ten-minutes)
3. [Understanding the screen](#3-understanding-the-screen)
4. [Hardware and productive capacity](#4-hardware-and-productive-capacity)
5. [Mining, AI and competition](#5-mining-ai-and-competition)
6. [Electricity, wear and operating expenses](#6-electricity-wear-and-operating-expenses)
7. [Worked example: your opening day](#7-worked-example-your-opening-day)
8. [Agents and service upgrades](#8-agents-and-service-upgrades)
9. [Cash, profit, debt and equity](#9-cash-profit-debt-and-equity)
10. [Coin trading](#10-coin-trading)
11. [Rivals and acquisitions](#11-rivals-and-acquisitions)
12. [Reading news and market information](#12-reading-news-and-market-information)
13. [Game modes and objectives](#13-game-modes-and-objectives)
14. [Strategies and common mistakes](#14-strategies-and-common-mistakes)
15. [Controls, saves and limitations](#15-controls-saves-and-limitations)
16. [Technical reference](#16-technical-reference)

## 1. What is the game?

You are the founder and capital allocator of a technology company. Your company owns computing equipment that earns money from cryptocurrency mining and AI inference. You decide what to buy, how to use it, how much risk to take and when to expand.

The basic challenge is to turn capital into **sustainable earnings**, not simply to own more computers. A large facility can lose money because electricity is expensive, customers are scarce, other miners share rewards, or debt costs exceed the return on investment.

The game runs in discrete simulated days. You can make multiple decisions while paused, then settle a day. The other three companies also operate and may expand. The market publishes a new set of quotes, and you decide what to do next.

1. **Observe:** read the market and your cash position.
2. **Decide:** choose equipment, workload allocation and optional contracts.
3. **Operate:** settle one simulated day.
4. **Review:** receive revenue, pay operating costs and examine earnings.
5. **Adapt:** observe competition, cash and news, then return to step 1.

There is no character to walk around with, construction grid, manual programming, real cryptocurrency or real AI model to run. The facility illustration reflects your installed capacity; it does not create additional production. You win guided missions by satisfying specific financial and operational objectives. In Sandbox, you set your own goal and avoid running out of cash.

## 2. Your first ten minutes

### Option A — learn without pressure (recommended for a first look)

From the title menu choose **New game → Sandbox**. This begins paused at day 0, with $10,000 opening equity, two Balanced units, 60 compute, $7,600 cash, 900 W installed and a 50/50 workload split. You already have a functioning business. Do not buy anything yet.

1. In **HQ**, look at the three workload preset buttons: AI, Split and Mine. Their dollar amounts are estimated earnings for the next settlement.
2. Select whichever shows the largest estimate. Notice how the projected revenue, costs, coin rewards and AI jobs change.
3. Press **Step day**. This executes the plan exactly once and leaves the clock paused.
4. Read the settlement notice and the cash/earnings figures. The market has now changed. Compare the three presets again.
5. Repeat for seven to ten days. Try deliberately choosing a less profitable allocation once to understand the consequences, or save before experimenting and load afterward.
6. Open **Operations**. Compare spot electricity with the 30-day fixed tariff; investigate the installed equipment and agent slots. You do not need to sign a contract or subscribe to agents immediately.
7. Only when you understand the daily earnings, try purchasing an additional unit. Compare the cost, increase in compute and power, and new projected earnings. Is the incremental investment worthwhile?

You can ignore coin trading, borrowing and acquisitions until comfortable with this loop. In the C06 lesson build, Guide → **Learn by doing: one day** provides optional in-game prompts for choosing an allocation, settling a day and interpreting the actual result. It uses your current company rather than starting a separate game.

### Option B — play the first mission

From the title menu choose **New game → Bootstrap**, or from an existing game open **Mission**, enable **Replace session**, and select **Start Bootstrap**. This discards the current unsaved session and starts an empty LowCost-region company with $10,000 cash.

- Buy enough capacity to reach 60 compute. One Efficient unit costs $2,400, supplies 60 compute and draws 650 W; it is a straightforward starting configuration.
- Return to HQ, compare the workload estimates, select one and advance a day.
- Keep a cash reserve, and adapt your allocation as the quotes change.
- Optionally experiment with agent subscriptions and a fixed power contract. Neither is a mandatory objective.
- Aim for positive total operating earnings across the latest seven completed days. The mission can end successfully on day 7 or later, and must be completed by day 30.

An automated reference playthrough with one Efficient unit, ten agent slots and allocation chosen from the visible estimates won on day 7. This is evidence of a reachable route, not a requirement to follow a script or a guarantee that every strategy wins. Try your own approach first.

## 3. Understanding the screen

| Page | Purpose | Main decisions |
|---|---|---|
| HQ | Primary operating screen | Install hardware, allocate mining vs AI, inspect next close |
| Mission | Objectives and scenario launcher | Choose a mode, monitor victory conditions, restart |
| Operations | Physical and operating economics | Electricity contract, AI agent slots, equipment resale |
| Markets | Commodity prices and coin exchange | Retain or sell mining rewards, buy/sell coins |
| Finance | Balance sheet and credit | Borrow, repay, monitor cash and equity |
| Companies | Three competing firms | Review acquisition prices, acquire a rival |
| News | Causal simulated events | Identify changing prices, scarcity and rival expansion |
| Guide | In-game reference | Review explanations and navigate to the relevant page |

The Guide is new in the C06 corrective build. Older builds may not have it.

### HQ indicators

- **Liquid cash:** money immediately available to spend or pay bills.
- **Group equity:** consolidated book value of the business and owned subsidiaries after liabilities, not the market price of the company.
- **Parent earnings:** cumulative recognized revenue minus expenses for your own company; includes recognized non-operating gains/losses and received dividends.
- **Compute:** installed daily productive capacity; not guaranteed sales.
- **Watts / grid limit:** maximum installed electrical load and the region's allowed ceiling. This is not the current electricity bill.
- **Mining / AI percentages:** complementary shares of capacity. The fader sets the mining share; the rest is allocated to AI.
- **Next close / estimate:** projected one-day operating earnings at current published conditions, before future quote changes. Agent premiums are estimated at expected reliability rather than revealed hidden outcomes.
- **Cash history:** settled cash balances, up to 31 samples including the initial sample when retained. It is a local-scale chart; it is not a net-worth chart.

The estimate is not the same as cash flow: it includes depreciation and the book value of mining rewards even if retained rather than sold. It does not include dividends or speculative trade gains. Rival allocations and any scheduled rival growth are included by the simulation's read-only preview. The game does not advance when you inspect a preview.

## 4. Hardware and productive capacity

These are the purchase prices for a **new calibrated game**.

| Tier / UI name | Price | Compute | Rated draw | Price per compute | Watts per compute |
|---|---:|---:|---:|---:|---:|
| Entry / E-10 Node | $300 | 10 | 250 W | $30 | 25 |
| Balanced / B-30 Rack | $1,200 | 30 | 450 W | $40 | 15 |
| Efficient / X-60 Cluster | $2,400 | 60 | 650 W | $40 | 10.83 |

Entry is the smallest and cheapest investment, but has the highest electricity use per compute. Balanced has intermediate granularity and efficiency. Efficient provides the same purchase price per compute as Balanced with substantially less rated power, at the cost of a larger upfront purchase.

For 60 compute, six Entry units cost $1,800 and draw 1,500 W; two Balanced units cost $2,400 and draw 900 W; one Efficient unit costs $2,400 and draws 650 W. Buying the cheapest capacity upfront is not necessarily the best long-term choice.

You can install any tier if you have enough cash and grid headroom. There is no construction wait. In Operations, **Sell oldest** removes one unit of that tier, starting with the oldest, for 85% of its current carrying value (rounded down to cents). The difference is recognized as a loss. There is no used-equipment purchase market.

The artwork changes with installed capacity:

| Compute | Facility appearance |
|---:|---|
| 0 | Empty workspace |
| 1–29 | Compact operation |
| 30–119 | Rack installation |
| 120+ | Expanded facility |

Artwork is illustrative rather than an additional asset or upgrade. Going above 120 does not unlock a new economic rule.

## 5. Mining, AI and competition

### Capacity allocation

One unit of compute can be assigned to one unit of potential daily mining work or one requested inference job. It cannot be used for both simultaneously.

With 60 compute and 50% mining, you request 30 mining work units and 30 AI jobs. Mining work is rounded down to a whole unit; the remainder is requested as AI capacity. Actual rewards and AI jobs served depend on competition.

### Mining

Mining performs work and receives fictional coins. The calibrated economy issues at most **200 coins per day across all four companies**, not 200 per company.

If total mining work is below the issuance cap, each unit of mining work earns one coin. If total work exceeds the cap, the reward is shared proportionally, subject to integer rounding and rotating priority for leftover units.

For example, if your company performs 60 work units and competitors perform 240, the total is 300. With a cap of 200, your approximate share is 40 coins, not 60. At $0.15 per coin, that is about $6 in revenue. You still pay the power cost of your full 60 mining work units.

By default the earned coins are sold automatically at that day's published price. You may retain them instead in Markets.

### AI inference

AI income comes from actually fulfilled simulated jobs. It does not involve running real models or choosing real-world model names. The world publishes a price per fulfilled job and a total pool of customer demand. If the total requests exceed that pool, jobs are allocated proportionally among the companies with whole-unit rounding.

Suppose you request 60 jobs, competitors request 120, and shared demand is 90. You receive approximately 30 fulfilled jobs. At $0.25 per job, your base inference revenue is $7.50.

Unused inference capacity does not earn revenue. It also uses less energy than productive work, but idle equipment is not free.

### Choosing a workload

The best choice is not determined by the price alone. A high AI price is of little use if most of your requests cannot be served; a high coin price can be offset by mining dilution and power costs. The HQ estimates already combine these factors for the current day. Compare them, and use the fader to explore intermediate allocations rather than assuming an extreme is always best.

The game does not currently let you set the market price for your services or negotiate individual customer contracts.

## 6. Electricity, wear and operating expenses

### Power tariffs

Power is priced in dollars per kilowatt-hour (kWh). The grid ceiling is based on installed rated watts, while the bill depends on how much productive work you actually perform.

| Region | Spot adjustment to benchmark | Fixed tariff | Grid limit |
|---|---:|---:|---:|
| LowCost | −$0.04/kWh (minimum spot $0.01) | $0.20/kWh | 5,000 W |
| Standard | None | $0.24/kWh | 20,000 W |
| HighCapacity | +$0.06/kWh | $0.30/kWh | 100,000 W |

The currently exposed game modes choose your initial region. There is no relocation or grid-upgrade command in the graphical game.

A **30-day fixed tariff** locks your unit price, not the electricity consumed. It has no upfront fee and cannot be cancelled early or stacked. It expires after 30 settlements. If spot rises above fixed, the contract saves money; if spot falls below fixed, it costs extra. It is particularly valuable protection against the specified Market Shock crisis, but does not protect revenue.

### Energy use

Equipment consumes 20% of installed rated power at idle. It scales toward 100% with useful work. Mining counts as useful work even when reward dilution occurs; AI counts only for jobs actually served.

Approximate formula (the engine uses integer rounding):

```text
utilization = (mining work + fulfilled AI jobs) / installed compute
effective watts = rated watts × (0.20 + 0.80 × utilization)
daily kWh = effective watts × 24 / 1000
electricity bill = daily kWh × effective tariff
```

Bills round up to a whole cent. Zero installed compute means zero equipment power draw.

At full load, one Efficient unit draws 0.65 kW × 24 = 15.6 kWh/day. At $0.24/kWh, its bill is $3.75 after cent rounding.

### Depreciation and resale

Each installed unit loses book value every settled day, even if idle. The daily depreciation is its original purchase price divided by 900, rounded down to cents, until its book value reaches 20% of purchase price. This is not a separate cash bill. There is no loss of compute capacity from wear in the current model, and no repair mechanic.

A new calibrated Entry unit depreciates $0.33/day; Balanced $1.33/day; Efficient $2.66/day. Resale yields 85% of remaining book value. Buying and immediately reselling therefore loses money even before the first day.

Other cash operating costs are AI agent subscriptions and interest on outstanding debt.

## 7. Worked example: your opening day

This is the opening Sandbox state captured by the successful C06 graphical CI. It uses the default seed, two Balanced units and no agents, debt or contract. The prices are an example from that state, not permanent quotes.

| Item | Value |
|---|---:|
| Starting liquid cash | $7,600.00 |
| Equipment book value | $2,400.00 |
| Group equity | $10,000.00 |
| Installed compute / watts | 60 / 900 W |
| Coin price | $0.08 |
| AI job price | $0.28 |
| Spot electricity | $0.06/kWh |
| Shared AI demand | 78 jobs |

At that opening state the preset estimates were **AI $4.69**, **Split $3.69**, **Mine $0.84**. The following is the 50/50 split estimate.

| Revenue or expense | Calculation | Amount |
|---|---|---:|
| Mining | 30 awarded coins × $0.08 | $2.40 |
| AI | 18 fulfilled jobs × $0.28 | $5.04 |
| Total revenue | | $7.44 |
| Electricity | 48/60 useful capacity; 756 W; 18.144 kWh × $0.06, rounded up | −$1.09 |
| Depreciation | 2 Balanced units × $1.33 | −$2.66 |
| Agent subscription and interest | None | $0.00 |
| **Estimated operating earnings** | $7.44 − $3.75 | **$3.69** |

Why only 18 AI jobs when you allocated 30? You compete for 78 jobs with the other companies. Why do you receive more cash than your profit? Depreciation is noncash.

If you settle this exact plan with no intervening changes, sell mined rewards automatically and have no dividend or other transaction, the cash increase is $7.44 − $1.09 = **$6.35**, so cash becomes $7,606.35. Equipment book value falls to $2,397.34. Equity rises by $3.69 to $10,003.69. The next market quotes will then be different.

Notice that the highest estimated preset for this example is AI, not Split. The example illustrates the arithmetic rather than prescribing the split.

The underlying opening capture is in [C06 visual evidence](evidence/c06/1280x720-dark-standard.jpg).

## 8. Agents and service upgrades

In Operations, subscribe to between 0 and 20 AI agent slots.

- Each slot costs **$0.05 per settled day**, whether used or idle.
- Each fulfilled inference job can receive at most one enhancement attempt; total attempts are limited by the number of subscribed slots.
- Each attempt has an 80% success probability in the simulated model.
- A successful enhancement earns an extra **$0.12**. Failure still earns the underlying inference job price, just not the premium.

Ten slots cost $0.50/day. If you have at least ten fulfilled jobs, the expected eight successes produce $0.96 in premium income, or an expected $0.46 incremental earnings after subscription costs. If you fulfill only two jobs, expected premium income is about $0.19, less than the $0.50 subscription fee.

Slots are not extra compute and do not create more customers. Their value depends on your inference workload actually being fulfilled. You can change subscriptions while paused without a separate commitment period. Actual success varies; the projected earnings use expected reliability (rounded to cents), not future revealed results.

## 9. Cash, profit, debt and equity

These four concepts are central to the game.

| Action | Cash | Accounting earnings / equity |
|---|---|---|
| Buy equipment | Decreases immediately | Equipment asset increases; no immediate loss from purchase itself |
| Earn and auto-sell mining rewards | Increases | Revenue increases |
| Retain mining rewards | No cash receipt for those rewards | Revenue and coin book asset increase |
| Pay electricity, agents, interest | Decreases | Expense reduces earnings |
| Depreciate equipment | No immediate cash change | Equipment book value and earnings decrease |
| Borrow money | Increases | Debt increases equally; not profit |
| Repay principal | Decreases | Debt decreases equally; not an expense |
| Sell hardware | Increases by proceeds | Loss for discount to carrying value |
| Sell coins above/below basis | Increases by proceeds | Realized gain or loss |
| Acquire a company | Decreases by acquisition price | Parent investment increases; group equity can immediately differ due to acquisition premium |
| Receive subsidiary dividend | Increases | Parent earnings increase; transfer within group does not itself create group equity |

Operating earnings for mission objectives are specifically mining + inference + agent revenue minus electricity, agent subscriptions, interest and depreciation. They exclude trading gains/losses, asset disposal gains/losses and dividends. The latest seven daily operating results are summed; a single negative day is not necessarily a failure.

### Borrowing

Credit limit = the smaller of 50% of the company's initial equity and $25,000. Examples: $10,000 starting equity gives a $5,000 limit; Market Shock $3,000 gives $1,500; Consolidation $18,000 gives $9,000. Existing debt reduces available credit.

Daily interest is 0.05% of outstanding principal, rounded up to cents. A $5,000 loan costs $2.50 every settled day until repaid. There is no fixed maturity, amortization schedule or automatic repayment. Use Finance to repay principal with available cash.

Borrowing only makes sense when the investment's incremental earnings justify its cost and risk. If you borrow $5,000 for hardware that increases estimated profit by $1/day, the extra interest alone exceeds that return.

### Insolvency

At settlement, cash plus cash operating receipts must cover the electricity, agent and interest bills. If cash is insufficient, the unpaid portion becomes a liability and the company is insolvent. Having valuable equipment or retained coins does not automatically pay bills. There is no automatic liquidation, overdraft or rescue system; operations stop. A guided mission is lost, and Sandbox can no longer operate.

## 10. Coin trading

Markets shows coin inventory, current market value, historical cost basis and unrealized gain or loss. You may:

- Leave retention off, automatically selling mining rewards.
- Turn retention on to hold new mining rewards in inventory at their issue-day quote.
- Buy coins from the finite simulated exchange or sell coins you own at the current displayed quote.

The exchange begins with 10,000 coins and receives sold mining rewards and player sales. There are no order books, slippage, trading fees, short sales or player-induced price impact in this implementation. Prices change with simulated daily market quotes, not your trades.

For example, buy 100 coins at $0.10 for $10. If the quote later reaches $0.16, the market value is $16, an unrealized $6 gain. Selling all realizes $6 profit and returns $16 cash. If price falls to $0.04, selling instead realizes a $6 loss.

Inventory uses weighted-average cost basis, rounded in cents for partial sales. A market-price increase does not immediately increase the book equity used by mission objectives. Trading is optional; selling mining rewards for cash is usually easier to manage when learning.

## 11. Rivals and acquisitions

The game includes three autonomous firms that start with $10,000 equity each and different equipment and regional profiles.

| Company | Strategy | Starting compute | Region |
|---|---|---:|---|
| Basalt Compute | Mining specialist | 40 (4 Entry) | LowCost |
| Lattice Systems | AI inference specialist | 60 (2 Balanced) | Standard |
| Meridian Grid | Adaptive workload allocation | 60 (1 Efficient) | HighCapacity |

Rivals compete for the same jobs and coin issuance. Once a week they consider expansion if profitable, subject to cash, grid and bounded-capacity policies. They also review agent subscriptions. Insolvent rivals cease operating. Their actions can make your prior strategy less profitable even when your own hardware remains unchanged.

### Buying a rival

On Companies, review the current indicative acquisition price, then confirm the acquisition if you have sufficient cash and the target is solvent and not already owned. The price is calculated as 110% of nonnegative cash + hardware resale value + coins at market value − liabilities, with a $100 minimum. Rounded to cents.

The purchase pays external shareholders. The subsidiary retains its own cash, equipment, debts, region and autonomous allocation policy. You do not gain direct control of its individual hardware or day-to-day operations.

A subsidiary may distribute up to half its positive daily cash surplus, retaining at least $1,000 in cash. Dividends are not guaranteed. Parent insolvency still halts the game; subsidiary cash is not freely interchangeable with parent cash.

**Example:** pay $11,000 for a target with $10,000 book equity. Assuming no other changes, your parent exchanges $11,000 cash for an investment. Consolidated equity eliminates that investment and includes the acquired $10,000 book equity, so group equity falls by $1,000 immediately. Future profits must recover that premium. This is why owning more companies can leave you with less equity.

Acquisitions are optional in Sandbox and the first two scenarios, mandatory in Consolidation. There is currently no partial ownership, divestiture, merger negotiation or share market.

## 12. Reading news and market information

Markets charts display observed quotes over time. They do not predict future prices. All prices and demand are simulated from a deterministic seeded process; all companies see the same benchmark, with regional energy adjustments.

New calibrated games normally use these ranges before a scenario-specific shock:

| Benchmark | Range |
|---|---|
| Power | $0.05–$0.40/kWh |
| Coin | $0.03–$0.24/coin |
| AI inference | $0.12–$0.32/job (integer-scaled quote) |
| Shared AI demand | 30–300 jobs/day (increments of three) |
| Mining issuance cap | 200 coins/day |

Use the News feed to find meaningful changes: large power or coin-price moves, competition for inference demand, mining dilution, company expansion, insolvency, acquisitions and crisis transitions. Not every small price change produces a news item. Read the actual current market quote for today's decisions.

The important question after news is: **What changed in my expected earnings or ability to pay bills?** The feed is explanatory, not a source of independent bonuses.

## 13. Game modes and objectives

All modes share the same simulated economy and controls. Starting capital below is opening equity; where equipment is preinstalled, its purchase cost has already been deducted from liquid cash.

| Mode | Opening equity | Starting cash | Compute | Region | Deadline |
|---|---:|---:|---:|---|---:|
| Sandbox | $10,000 | $7,600 | 60 | Standard | None |
| Bootstrap | $10,000 | $10,000 | 0 | LowCost | 30 days |
| Market Shock | $3,000 | $600 | 60 | Standard | 40 days |
| Consolidation | $18,000 | $15,600 | 60 | LowCost | 180 days |

### Sandbox

No mandatory victory threshold or deadline. Suggested self-directed objectives: achieve positive 30-day earnings, preserve a cash reserve while expanding, or grow consolidated equity. These are suggestions, not programmed victory conditions.

### Bootstrap

Win by having at least 60 compute and positive total operating earnings over the last seven completed days. Earliest victory day 7, deadline day 30. Insolvency or an unmet objective at the deadline loses the run.

### Market Shock

Survive a scheduled crisis on settlements 8 through 21:

- Benchmark spot power increases by $0.60/kWh.
- Coin price and shared AI demand are halved, rounded down with a minimum of one.
- The AI job price itself is not halved.
- A transition notice after day 7 announces the shock before the eighth settlement; normal conditions resume for settlement 22.

Win on day 30 or later (by day 40) with at least 60 compute, at least $500 cash and positive trailing seven-day operating earnings. A fixed tariff protects electricity pricing but not lost customers or mining income. The small $600 opening cash reserve makes unnecessary hardware purchases, speculative trades and unproductive subscriptions particularly risky.

### Consolidation

Win on day 30 or later (by day 180) with at least one acquired rival, at least $18,000 consolidated book equity, at least $1,000 parent cash and positive trailing seven-day parent operating earnings. This is a capital-allocation challenge, not merely a purchase objective. Dividends cannot substitute for positive parent operating earnings.

For all guided scenarios, insolvency takes priority over a win; otherwise meeting the objective on the deadline counts as victory. The simulation pauses at a terminal mission outcome; save the result or start another session.

## 14. Strategies and common mistakes

| Symptom | Likely explanation | What to investigate |
|---|---|---|
| Revenue rose but profit fell | Extra expenses or depreciation | Power, agent slots, interest and hardware efficiency |
| Earnings are positive but cash is shrinking | Retention, purchases, acquisition or principal repayment | Finance, Markets and cash transactions |
| Added compute barely increased income | Limited AI demand or coin dilution | Compare allocation previews and shared competition |
| Idle equipment still costs money | Baseline power draw and depreciation | Resale tradeoff and utilization |
| Agent upgrade loses money | Too few fulfilled inference jobs | Reduce slots or change allocation |
| Fixed tariff seems expensive | Spot power is currently below your locked price | Wait for expiration; contract cannot be cancelled early |
| Acquisition lowered group equity | Paid more than the target's book equity | Recovery of premium, subsidiary earnings and cash reserve |
| Cannot buy more equipment | Insufficient cash or grid capacity | HQ purchase status and Operations |
| Cannot finish a mission despite money in the bank | Objective requires operating profit, capacity, ownership or time | Mission objective panel |

A useful routine is to pause, compare the three estimates, pick a reasonable allocation, settle, observe, and reassess. Once you have a profitable base, compare the incremental expected earnings from a purchase to its price and cash impact. A one-day estimate is not enough to establish a long-term return.

### Optional advanced strategy evidence

The game's balance experiments compared a wide range of policies and seeds. One 365-day calibrated experiment with $20,000 starting capital and LowCost region found average profits of $1,153.99, $1,846.62, $2,023.52 and $995.50 at fixed capacities of 60, 120, 240 and 420 compute respectively, under the tested policy. In Standard, the same policy at 420 compute averaged only $25; HighCapacity at 420 lost $1,407.99 on average. This demonstrates diminishing returns and the importance of cost, not a universally optimal build. See [capital validation report](C05_CAP_VALID_REPORT.md) for exact assumptions, seeds and comparison policies.

## 15. Controls, saves and limitations

- **Title menu:** choose a new game, load an existing save, resume an in-memory game, access settings or read introductory help. Menu or Escape opens a dedicated pause screen and stops the current session clock. Save, Load, Settings and How to play are available there; Resume returns to the operating interface. Replacing a live session requires confirmation.
- **Step day:** settle one day and pause.
- **Pause / 1× / 2× / 4×:** stop time or automatically settle every four, two or one real-world seconds respectively. The clock does not replay a backlog of days.
- **Save / Load (pause or title menu):** save the full versioned command journal and reconstruct the same session, including deterministic market history, equipment, trades and scenario outcome. Loading pauses time. There is one active save slot per configured path; Save replaces it. Do not rely on an autosave.
- **Dark / Light (Settings):** visual preference only. Theme, density and sound effects are stored in a separate local settings file (XDG_CONFIG_HOME or ~/.config/compute-economy/settings.ce).
- **Compact / Standard / Comfortable (Settings):** compact, standard and comfortable display density; no effect on economics.
- **Sound effects (Settings):** optional interaction cues with independent level. The rejected static ambience was removed.
- **Music (Settings):** opt-in provisional original soundtrack, with independent volume. Title music is Latent Capital; gameplay music is Quiet Infrastructure. Music continues through ordinary page navigation and pause/settings, and crossfades on title/game transitions. Music and effects settings persist locally.
- **Replace session:** intentionally allows restarting. Unsaved progress can be lost.
- Keyboard operation supports focus navigation, button activation, and arrow adjustment of custom faders. Mouse control is the main interface.

The repository's local playtest launcher selects a separate C04 or C06 save file; your ordinary game save is not used by that launcher. See [owner QA instructions](C06_OWNER_QA.md) for launch details. The normal default is the compute-economy/session.ce file under XDG_DATA_HOME or ~/.local/share.

Older save journals preserve legacy balance settings (including $500 Entry hardware and a 100-coin cap), so their figures can differ from this manual. New games use the calibrated rules.

**Current boundaries:** no real money, online trading, multiplayer, player price-setting, selectable AI model catalog, construction placement, regional relocation, grid upgrades, maintenance/repair, long-form story, divestiture or active subsidiary management. Do not expect these from the present build.

## 16. Technical reference

The formulas above are a player-facing explanation of the current implementation. Exact amounts are integer cents; integer rounding matters for small transactions.

| Source | What it establishes |
|---|---|
| [economy.rs](../src/economy.rs) | Hardware, energy, asset wear, accounts, agents, debt and coin cost basis |
| [economy/shared.rs](../src/economy/shared.rs) | Calibration, competitive allocation, rivals, acquisition, dividends and market transitions |
| [session.rs](../src/session.rs) | Game modes, command validation, seven-day objective predicate and saves |
| [presentation.rs](../src/presentation.rs) | Facility thresholds and projected earnings |
| [Native renderer](../spikes/eframe/src/main.rs) | Page controls, initial Sandbox setup and time speeds |
| [C05 scenario notes](C05_SCENARIOS.md) | Scenario implementation and native verification |
| [C05 capital validation](C05_CAP_VALID_REPORT.md) | Controlled strategy evidence, not promised player results |

This manual deliberately separates an implemented rule from suggested strategy. If the interface and manual disagree in a later version, check the current build's displayed ruleset and source. Player feedback on confusing terminology, missing explanations or weak decisions is useful even when no bug is present.
