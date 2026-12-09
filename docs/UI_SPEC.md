# C02 interface prototype specification

Approved Technical Modernism, dual themes, adjustable density. First prototype: overview with hardware purchase and compute allocation. Show known quote before advancing day; display actual settled mining/inference income, electricity cost, unpaid liabilities and cash after settlement. Use the same layout in both themes. No dummy actionable navigation in native spike: unimplemented destinations clearly marked. Eframe/Glow selected. Add a prominent facility illustration with a truthful capacity/ownership caption; retain functional financial controls and use a responsive layout. 
Acceptance: compare both themes and three density presets, readable at 720p and 1080p, visible focus, no clipped critical values, theme/density settings separated from simulation. Native screenshot and input testing still outstanding. 

## C04 integration boundary
The native prototype now targets the shared World rather than isolated Business. Initial migration preserves C02 interaction fixtures while exposing real group equity, parent net profit, shared market quantities and a live company summary. This is a transitional functional layout, explicitly rejected for final visual quality by D05. Subsequent C04 screens must expose real hardware, energy, crypto, AI, finance, corporate and news commands; no placeholders represented as complete. C06 production redesign is mandatory.

## C04 functional screens
Overview retains initial purchase/advance controls and actual world settlements. Operations exposes installed capacity, regional tariff contract, agent subscription and hardware resale. Markets exposes holdings, book/market values, exchange inventory, ten-coin purchases, full sale and reward retention toggle commands. Finance exposes principal, credit, asset categories, $500 borrowing/repayment; Companies exposes rival status and acquisitions; News renders typed actual events. Initial bounded controls are for functional integration, not final UX. Region choice, variable trade sizes and explicit state of reward retention still need integration; C06 visual quality gate remains mandatory.

## C04 save architecture
The Session core owns a World and ordered successful commands, plus seed, founding capital and region. CE-JOURNAL-1 is a dependency-free text replay format with FNV-1a accidental corruption checksum, 4 MB and 100,000 command limits. Replay restores the full world, latest settlement and future deterministic trajectory; failed commands are not persisted. Version is ruleset-specific, not a cross-version guarantee. Native disk persistence and UI history restoration remain next work.

Native save/load uses one manual slot in XDG_DATA_HOME/compute-economy/session.ce (HOME fallback), or COMPUTE_ECONOMY_SAVE override for QA. Save replaces destination via synced temporary file and rename on Linux; load parses into temporary Session before changing live state. All gameplay commands journaled, including allocation slider changes; latest day, settlement, allocation and 31 cash samples restore. No automatic save or confirmation yet; single slot intentionally provisional.

## C04 Bootstrap mission
Mission page exposes Sandbox and Bootstrap, with explicit reset confirmation. Bootstrap starts empty with $10,000, low-cost region, seed 42; success requires 60 installed compute and positive trailing seven settled days of operating earnings inclusive of depreciation/energy/agent/interest costs by day 30. Trades and dividends do not count. Insolvency or unmet deadline fails; outcomes freeze simulation commands and survive replay. CE-JOURNAL-2 stores mode; v1 sandbox decode supported. Scenario goals provisional pending balance tuning and actual verification. No production visual approval implied.

Native scripted QA now tests a successful save, debt mutation, load restoration, then a confirmed new Bootstrap mission and full 30-day deadline-failure path with terminal save restoration. Core tests separately verify winning reachability. Graphical CI evidence pending.

## D06 HQ-first remediation
See [C04_EXPERIENCE.md](C04_EXPERIENCE.md). R1 replaces overview with active headquarters and clock, state-driven facility progression, contextual allocation and equipment installs; supporting pages remain transitional. Time controls only affect when deterministic day commands execute. No offline progress. R2 and R3 remain outstanding. Production visual gate unchanged.
