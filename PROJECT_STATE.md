# Project state

As of 2026-12-07 — C00 and C01 core implementation complete; C02 next. Working title compute-economy; repository public as created by owner. PCL 1.0 Draft 2 copied verbatim from sguzman/open-city-project/LICENSE (matching blob fffd7318fe7c08b79db141b14917153a13eef634). Owner requests Forge dogfood, GitHub Actions, premium minimalist contemporary UI and art review with selectable options and free-text comment. Architecture and modes in docs/DESIGN.md are working recommendations, not yet playtested.

## C00 completed
Bootstrap commit 2073b2cc4993667c31847ee56bb45ddcd29c826e verified on main, including license, docs, project policy, roadmap, toolchain policy, art/provenance template, initial dependency-free Rust accounting kernel and two CI lanes.

[CI run 47854689756](https://github.com/sguzman/compute-economy/actions/runs/47854689756): both jobs completed successfully. Cargo format, Clippy, tests and smoke run passed. Forge v0.1.6 installation, doctor, build, tests (3 passed), run passed; inspected Forge logs show matching plugin and two compiled units, no reported LLVM fallback in reviewed lines. Smoke: cash=107500 cents, profit=7500 cents, balanced=true. No performance claim or UI/dependency compatibility claim. This evidence applies to bootstrap code; state-only update skips redundant CI.

## C01 verified core
Daily market quotes, three hardware tiers, allocation, mining and inference settlement, energy, balanced accounts, insolvency and deterministic tests implemented; Both Cargo and Forge CI passed after rustfmt-only correction, commit 9bb86e3dfb199cd1220758483f425267bb2620b3; run https://github.com/sguzman/compute-economy/actions/runs/47857226510. Forge initial run: 8 tests passed, 30-day adaptive demo starting $10,000, equipment $2,400, ending cash $7,763.57, profit $163.57, balanced=true. Aggregate accounting and independent daily quotes remain provisional. See docs/CORE_LOOP.md. No graphical interface yet.

## Next
C02 active: owner approved D01 Technical Modernism, D02 both themes, D03 adjustable density on 2026-12-07. Three original concept moodboards generated in chat; binaries not persisted. Approved direction and first-screen specification recorded in docs/ART.md and docs/UI_SPEC.md. Next: actual dashboard prototype and native rendering spike. C01 automated demonstration meets headless loop gate; interactive UI remains C04 scope. No further art direction selection needed; batch visual QA when actual screens exist. No human input required for next reversible technical work. No playable GUI, final art or economic balance yet. Renderer selection remains open until UI spike. Longer story deferred; sandbox and guided scenarios proposed. No publishing or new scope without approval.

## C02 presentation groundwork
Added renderer-independent palette, density, preferences, exact monetary formatting and live overview projection with tests. Native renderer comparison criteria in docs/RENDERER_SPIKE.md. CI pending; no graphical executable or screenshots yet. Next verify this change then implement isolated native renderer candidate.

## C02 native candidate 1
Presentation CI: Forge passed; Cargo import-order formatting failed and corrected. Added isolated eframe 0.31.1 spike (OpenGL/X11), with real business data, purchase/allocate/advance commands, theme/density controls. Separate CI resolves candidate lock and attempts native screenshot under Xvfb. Lock not yet committed; retrieve and pin after successful resolution. Forge GUI compatibility and Bevy comparison not yet tested. Next inspect both workflows, correct actual failures and preserve lock/screenshots. No production renderer choice yet.

## C02 graphical evidence and refinement
Run 47867832986 passed native Cargo build and Xvfb launch/capture; core run 47867833196 passed. Artifact 16083217918 contains initial screenshot and resolved lock. Screenshot inspected: functional but default utility-like typography, narrow table, excessive empty space, weak visual hierarchy. Refined type scale, margins, widget palette, table spacing and added startup theme/density/resolution flags. New CI captures 12 combinations and emits base64 lock data for exact pinning through connector; pending. Original screenshot and lock not yet committed; artifact available at https://github.com/sguzman/compute-economy/actions/runs/47867832986. Next verify matrix, pin lock, assess graphical Forge and Bevy. No renderer selected.

## C02 2026-12-08 verification
Core run 47875968998 and UI run 47875968838 passed for 95e3513; all 12 screenshot captures completed, artifact 16089520502 (expires 2027-03-07). Actual images not yet individually inspected or archived. Resolved lock recovered from successful job log (887 base64 chunks) and pinned in repository. UI workflow no longer regenerates lock; separate Forge graphical build added, pending. Next inspect visual matrix, archive representative screenshots, verify graphical Forge and compare Bevy. No production renderer decision or visual QA claim.

## C02 locked graphical build evidence
Run 48096410757 passed both eframe and forge-eframe jobs on f4482ac; core run 48096410847 passed. Forge plugin matched rustc; build 34.69s, 175 Rust units, 28 C/C++ objects, zero cached units; no reported LLVM fallback in inspected logs. This is not a controlled benchmark. Added Forge-built executable launch and screenshot smoke test; pending. Latest Cargo visual matrix artifact 16184715207; individual inspection and durable screenshot archival remain outstanding. Bevy comparison pending. No human action required yet.

## C02 runtime verification completed
2026-12-08: UI run 48105585314 passed both jobs, including explicit Forge executable launch and screenshot capture; core run 48105585286 passed. Artifacts: Forge runtime 16188995267, Cargo matrix 16188926115. Next inspect and archive screenshot evidence, compare Bevy, then select renderer. No visual inspection or input QA claimed for this run.

## C02 visual review and Bevy baseline
Retrieved artifact 16188926115, verified all 12 PNG dimensions and inspected contact sheet. See docs/C02_VISUAL_REVIEW.md for findings: sparse 1080p, comfortable 720p scroll, utility-like styling. Added isolated Bevy 0.16.1 read-only baseline and CI to compare native rendering/build feasibility. Candidate not yet compiled; dependency lock not pinned. No renderer decision. Screenshot binaries not yet permanently archived. Next verify Bevy baseline, preserve visual evidence and make evidence-based renderer choice; then polish/interaction QA.

## C02 renderer selection
Bevy baseline run 48116019541 and core run 48116019696 passed. Bevy build 2m22s, float inference warning, both captures succeeded; screenshots not inspected. Selected eframe/Glow for initial release based on verified interactive functionality, locked dependency tree and Forge runtime, not a controlled performance comparison. See docs/RENDERER_DECISION.md. Bevy CI manual only. Next polish eframe dashboard and archive representative evidence, then visual/input QA. C02 not complete.

## D04 owner approval — 2026-12-08
Owner explicitly chose option B: 2D management with gorgeous rendered 3D artwork, evolving as the company grows and invests, similar in spirit to Business Heroes. No new physical construction system. Confirmed ready for Medium iteration. Updated design, art and interface specs; proposed first bounded asset families and progression rules in docs/ASSET_PLAN.md. Next implement asset-state mapping and polished overview, then generate original comparable facility art for owner review. No art binaries generated or archived by this change. C02 remains active.

## C02 facility presentation mapping
Added FacilityStage and stable asset keys with capacity boundary and purchase-driven progression tests, plus live facility panel in eframe with explicit artwork-pending fallback. No assets generated or imported yet. CI pending. Next verify both backends and generate comparable original facility art; dashboard composition and QA remain open.

## C02 facility concept asset preparation
Generated four-stage architectural concept sheet, cropped four PNGs, packaged original and crops into facility-assets.zip (conversation artifact). SHA-256 and provenance in docs/FACILITY_ART_PROVENANCE.md. Binary transfer into repository not available through current container/connector route; do not claim archival. Next implement texture loading with fallback and batch asset import/visual QA. No additional game mechanics.

## C02 texture integration
Added cached native PNG loading by stable facility key, aspect-preserving rendering and explicit missing-art fallback. Uses existing locked image 0.25.10 dependency, enabled directly for PNG; lock root dependency list updated. Optional COMPUTE_ECONOMY_ASSETS points at assets root. CI pending; actual art rendering unverified until binary import. Next verify build, batch binary import and visual QA. No changes to economy.

## C02 dashboard composition pass
Moved financial metrics above facility artwork, added themed metric cards and two-column facility panel with actual equipment investment/liabilities; hardware grid expands with viewport. No new economics or artwork binaries. CI and visual inspection pending; narrow-window overflow not yet tested. Next verify texture and composition workflows, import art and batch QA.

## C02 dashboard CI verified
Core run 48138243183 and UI run 48138242706 passed on c1fb97d, covering texture integration and composition. Missing-art startup smoke passed; no actual production PNGs in Git, no textured screenshot or interaction acceptance yet. Next batch asset import and visual QA; avoid additional speculative layout changes until actual artwork is visible.

## C02 asset import handoff
Owner authorized a one-command local Nix-assisted import. scripts/import-facility-art.sh verifies the exact supplied ZIP SHA-256, extracts into a temporary directory, refuses differing existing artwork or unrelated staged changes, commits only five named files and pushes main to the expected origin. The UI workflow now triggers on facility asset changes. Import and textured CI still pending; do not claim final QA. Owner command: nix shell github:NixOS/nixpkgs/8ffbc60b79e394393670d18a3c9a6b3d72aac6eb#bash github:NixOS/nixpkgs/8ffbc60b79e394393670d18a3c9a6b3d72aac6eb#coreutils github:NixOS/nixpkgs/8ffbc60b79e394393670d18a3c9a6b3d72aac6eb#diffutils github:NixOS/nixpkgs/8ffbc60b79e394393670d18a3c9a6b3d72aac6eb#unzip github:NixOS/nixpkgs/8ffbc60b79e394393670d18a3c9a6b3d72aac6eb#git -c bash -c 'git pull --ff-only && bash scripts/import-facility-art.sh'.

## Nix policy
Use sguzman/nix-pilot as the authoritative tooling baseline; inspected main flake.nix and flake.lock 2026-12-08: release-26.11 locked revision 8ffbc60b79e394393670d18a3c9a6b3d72aac6eb. Reuse its exact pin for local QA/import packages; no registry-default unstable or arbitrary alternative stable release. Prefer cached/existing tools. No unstable dependency without owner approval.
Corrected import command: nix shell github:NixOS/nixpkgs/8ffbc60b79e394393670d18a3c9a6b3d72aac6eb#bash github:NixOS/nixpkgs/8ffbc60b79e394393670d18a3c9a6b3d72aac6eb#coreutils github:NixOS/nixpkgs/8ffbc60b79e394393670d18a3c9a6b3d72aac6eb#diffutils github:NixOS/nixpkgs/8ffbc60b79e394393670d18a3c9a6b3d72aac6eb#unzip github:NixOS/nixpkgs/8ffbc60b79e394393670d18a3c9a6b3d72aac6eb#git -c bash -c 'git pull --ff-only && bash scripts/import-facility-art.sh'

## C02 facility binary import completed
Owner ran the pinned nix-pilot import command successfully; ZIP checksum passed, five PNGs committed and pushed in bc5dc38d49a7e1997a2e31d18e1506ac8305b383. All five paths independently verified on GitHub via contents API. Original artwork archival complete (facility family only); graphical CI with actual artwork and visual/input acceptance remain pending. No additional owner action until batched QA.

## C02 textured review and targeted QA
Run 48155256751 and core 48155256739 passed with imported artwork. Retrieved artifact 16212661585, decoded all 12 screenshots at expected dimensions, inspected contact sheet and full-size 1280x720 dark-standard: rack artwork visibly renders in both themes and all densities; large empty facility panel, tiny captions and 720p scrolling hide purchases/settlement. Moved Advance day into persistent toolbar and reduced artwork bounds by density, added real-purchase QA startup fixtures for each facility stage and CI log assertion of decoded texture plus screenshot. These changes await CI; no claim of interaction acceptance. Screenshot archive remains expiring CI artifact. Next inspect stage matrix, assess revised layout and batch keyboard/mouse QA.

## C02 four-stage verification and capture defect
Run 48160674313 and core 48160674214 succeeded. Cargo logs explicitly confirm decoding all four texture keys. Retrieved artifact 16217440154: 16 nonuniform screenshots, correct dimensions, four-stage montage inspected (0/10/60/120 capacity and matching imagery). Persistent advance-day control visible. However Forge artifact 16215029215 is a completely black 1280x720 capture, despite successful launch/log and job. Root cause not established; startup timing is plausible. Do not count this as successful Forge visual rendering. Added shared nonblank capture retry (minimum 100 unique colors, up to 20 attempts), Forge texture-log assertion, capture log artifact, and explicit f32 viewport size. CI pending. No owner action until verified screenshots. Permanent screenshot archival and interaction QA still outstanding.

## C02 capture recovery and native input test
Run 48166728489 and core 48166728419 passed; logs confirm 16 nonblank Cargo captures, four texture keys and Forge nonblank capture (26,810 colors) with rack texture loaded. Artifacts 16218989954 and 16220745297; this run's screenshots not visually inspected yet. Previous blank capture no longer reproduces, cause not proven. Two warnings persisted in Stroke::new literals (not viewport); corrected explicit f32 widths. Added Xvfb/xdotool mouse purchase of Efficient equipment, actual capacity 120 and expanded texture assertion, click Advance day, keyboard Space on focused advance button, day 2 assertion, before/after screenshots. QA trace only under --qa-trace; test not yet run. Next verify new workflow, assess screenshots and owner visual QA; permanent screenshot archival outstanding.

## C02 interaction gate verified; chart and durable evidence pass
Run 48168243248 and core 48168243170 passed. Native input smoke explicitly confirms purchase to 120 capacity, expanded texture, mouse day 1 and keyboard day 2; nonblank before/after and Forge capture passed. Artifacts 16221241818 and 16220661687. No float inference warnings found in reviewed logs. Added cash-history chart (opening sample and last 30 settled closes, exact cents labels, local scale explicitly marked); test asserts three samples after two actual days. Added compact JPEG archive emission in CI logs for connector-mediated permanent evidence without another owner import. New CI pending. C02 gate still needs font license evidence and visual acceptance; C03 may overlap but no new scope.

## C02 chart and screenshot archival
Run 48179277031 and core 48179277027 passed on fe4cb8a. Native input test now asserts three cash samples after two settlements. Recovered three compact JPEG captures from CI logs and committed as binary Git blobs under docs/evidence/c02; source run linked in evidence README. Latest screenshots not individually inspected yet. Font licensing and owner visual acceptance remain; C03 can overlap. No human import required.

## C02 prototype font notice audit
Inspected exact upstream egui 0.31.1 epaint_default_fonts source, confirmed all four embedded font identities and copied corresponding upstream notices verbatim into docs/licenses/epaint-default-fonts-0.31.1. Prototype font notice evidence complete; final typography/packaged dependency audit belongs to C06/C07. Latest screenshot visual owner review pending. C03 may overlap per roadmap.

## C02 final prototype inspection / C03 entry
Visually decoded all three archived JPEGs from the successful source CI log; day-2 screenshot shows capacity 120, expanded artwork, $5,217.84 cash, $17.84 profit and a three-point chart. 720p requires scrolling for marketplace; 1080p uses space poorly, secondary labels small. Functional prototype criteria satisfied except owner visual acceptance (can batch later). No claim of premium final UI. C03 starts in parallel, explicitly permitted by ROADMAP. First incremental implementation: optional 30-day fixed energy tariff at 24 cents/kWh, non-stackable, automatically expires, spot sequence unchanged, actual consumption billed and effective tariff in report. Added deterministic hedge/expiry and high/low tariff tests. Constants provisional, no native controls yet. CI pending. See docs/C03_ECONOMY.md. Owner visual acceptance remains pending; no immediate human action required.

## C03 fixed contract verified / regional electricity increment
Core run 48186049831 and UI run 48186049702 succeeded on c6bf323, including contract tests. Added fictional founding regions (LowCost, Standard default, HighCapacity), deterministic spot offsets and fixed-rate adjustments, rated grid ceilings (5/20/100 kW), atomic purchase rejection beyond ceiling, explicit integer Wh in reports, two regional tests. Default spot quote sequence unchanged; new default 20 kW grid cap is a deliberate provisional constraint. Equal-seed businesses share benchmark trajectories; authoritative shared multi-firm markets remain unimplemented. CI pending. Next verify this increment then implement hardware wear/resale and preserve accounting. No human action needed; C02 owner visual review can be batched.

## C03 regional verification / asset lifecycle
Regional core 48191085060 and UI 48191084929 both passed on 5d927b3. Implemented bounded per-asset age and book value, noncash daily depreciation to 20% floor, FIFO resale at 85% carrying value, atomic rejection for insufficient inventory, and sale proceeds/loss reports. Added 3 lifecycle/accounting tests including 1000 days of wear. Provisional rates; no physical degradation, repair, insolvency liquidation or native controls yet. Profit now includes depreciation and disposal losses. CI pending. Next verify then implement shared multi-firm market. C02 owner review remains pending but does not block C03.

## C03 hardware lifecycle verified / shared market increment
Core 48191905326 and UI 48191905356 passed on f48d32a. Added economy::shared::World with one authoritative seeded benchmark, player plus three finite-budget rivals and bounded allocation policies, common inference pool with proportional integer allocation and rotating residual priority, atomic daily settlement and frozen insolvent rivals. Four tests including 40 seeds x up to 365 days. No mining difficulty or coin inventory yet, no rival expansion/acquisition yet, no GUI integration. Rival budgets, portfolios and policies are provisional. New CI pending; next verify and add endogenous crypto mechanics. C02 owner review remains deferred.

## C03 shared-market CI and compact handoff
At 0cae094, graphical run 48193272189 and Forge core lane passed; Cargo core lane in 48193272281 stopped at rustfmt (two formatting differences). Applied reported formatting corrections; rerun pending. Do not claim complete Cargo gate until successful. Owner warns current chat approaching limit: minimize tool outputs (targeted excerpts only) and reports; durable state in this file and docs/C03_ECONOMY.md. Resume from latest main, inspect CI, then implement endogenous mining difficulty/coin economics; subsequent AI agents, finance/acquisitions, causal news and stress report as already planned. C02 owner visual acceptance remains pending; batch at C04 boundary. No human action currently required. Do not repeat completed work.

## C03 shared market verified / cryptocurrency increment
Core 48195519615 and UI 48195519593 passed on cdec6e8. Added shared daily coin issuance cap (100), proportional competition/difficulty, immediate reward sale at benchmark coin price, prior-work dilution estimate for adaptive rival, per-firm rewards and conservation tests. Standalone Business unchanged. No coin holding/trading, explicit blockchain or native integration. Rates provisional. CI pending. Next verify and then implement remaining crypto inventory/price behavior as needed within scope, followed by AI agents, finance/acquisitions, news and stress evidence. Keep context output compact; C02 owner review remains pending.

## C03 mining CI correction
Run 48196387716 on 9c490ac: Forge passed; Cargo stopped at a single rustfmt line wrap. Corrected precisely as CI reported. UI run 48196387665 still running at check. Rerun pending; next verify before extending cryptocurrency mechanics. No human action. Keep responses and tool output compact.

## C03 cryptocurrency verification / holdings and exchange
Core 48196593617 and graphical 48196594031 passed on 89962dd. Implemented optional player reward retention, historical-cost coin asset accounting, finite external exchange inventory, buy/sell with weighted-average basis and realized gain/loss; auto-sale default unchanged. Net assets include coin book value. Added conservation/accounting/atomic rejection test. Exchange fiat liquidity abstract; no endogenous quote impact or GUI yet. CI pending. Next verify and proceed to AI services/agents. Keep tool output compact.

## C03 coin holdings verification correction
At bfbb9f6, Forge core and graphical CI passed (48199322245, 48199322217). Cargo stopped at one rustfmt wrap in presentation net assets expression; corrected. Await corrected core gate, then AI agents. No new feature changes. No human action.

## C03 coin holdings verified / AI agent increment
Core 48200110051 and UI 48200109270 passed on fecab31. Added optional bounded agent slots (0–20), daily subscription cost, successful service premium, deterministic reliability and shared-demand-bound jobs. Agent cost included in operating bill, no real AI dependencies. Default zero slots preserves old behavior. Three tests; CI pending. Rival agent adoption/pricing still pending. Next verify then implement financing and acquisitions, news and stress evidence. Keep compact reports and tool excerpts; no human action.

## C03 agent CI correction
Forge core and UI passed on 38ee5ef (48201050810 and 48201050789); Cargo stopped at one rustfmt line wrap. Corrected exactly. Owner switched to Medium. Await corrected CI then implement debt financing. No human action.

## C03 agents verified / debt financing
Core 48205229558 and UI 48205229574 passed on e1e684e. Added bounded credit, principal accounting, repayment, daily interest and default treatment, World commands and debt-aware overview. Two tests; CI pending. Provisional credit limit and rate; no maturity or rescue/loan restructuring. Next verify then company valuation/acquisitions and rival adoption, causal news, stress report. C02 owner QA remains pending. No human action.

## C03 financing verified / acquisitions
Core 48208245906 and UI 48208246148 passed on bd7320a. Added company valuation, purchase from external shareholders, parent investment accounting, independent subsidiary operations and dividends, group net assets, ownership guards and acquisition tests. Provisional valuation and dividend rules; no divestiture, impairment or subsidiary controls. CI pending. Next verify, implement rival adoption/expansion, causal news and stress/balance report. No human action. C02 owner review remains pending.

## C03 acquisitions verified / rival growth
Core 48208620140 and UI 48208620112 passed on 6dcddd0. Added weekly autonomous rival expansion and agent adoption with profit, cash reserve, grid and capacity guards; actual purchases exposed in WorldReport. Provisional bounded policy, no rival borrowing. Added replay/policy test. CI pending. Next causal news and stress evidence, address any actual CI failures. No human action. Keep compact outputs.

## C03 rival growth verified / causal news
Core 48209011835 and UI 48209011890 passed on 0a417fd. Added typed causal events (acquisitions, expansion, insolvency, unmet inference, mining dilution, benchmark price changes), deterministic daily report and bounded 64-event history, reconciliation/replay test. Thresholds provisional; no native news feed or scenario shocks yet. CI pending. Next verify, build baseline stress/strategy report and assess C03 gate. C02 owner visual acceptance still pending; batch review before C04. No human action.

## C03 news CI correction
Forge core and graphical CI passed on 6829498 (48209526157 and 48209526129). Cargo format passed; strict Clippy rejected nested insolvency-news conditional. Replaced with equivalent let-chain without changing behavior. Corrected CI pending. Next baseline integrated stress/strategy report and C03 gate assessment. No human action.

## C03 news verified / integrated strategy stress harness
Core 48209954848 and UI 48209954857 passed on fedf407. Added src/stress.rs and wired report into existing headless demo, with five fixed policies (mining, inference, adaptive, leveraged, consolidation), 64 seeds x up to 365 days each, exact replay, ledger and inventory reconciliation, coin/demand conservation, regional limits and bounded news checks. Report emits C03_BASELINE and C03_RESULT lines in existing Cargo/Forge run logs; no separate binary or dependency. CI pending; no measured outcomes yet. Next retrieve results, compare both backends, archive baseline report, assess C03 gate and batch C02 visual review before C04. Provisional fixed strategies are not optimization claims. No human action currently.

## C03 technical gate verified / C04 boundary
Core 48210889880 and UI 48210889875 passed on 2127292; Cargo and Forge each passed 35 tests and emitted identical five-strategy baseline results. All 320 trials survived 365 days, 116800 settled days plus replay, zero profitable trials by ending group book equity. Baseline report archived at docs/C03_BASELINE.md. C03 seven systems, finite policies, causal news, conservation/balance/replay/stress/report gate satisfied. Gameplay balance is weak; C05 must address viable profitability with controlled comparisons, not assume technical correctness implies fun. C02 remaining owner visual review should be batched before C04 (roadmap requires both gates); do not treat aesthetic acceptance as already received. Next present existing screenshot evidence and request owner decision, then integrate World into native UI after gate. No more C03 implementation needed absent identified defect.

## D05 — C02 owner acceptance and release visual rejection (2026-12-08 local)
Owner explicitly approved technical foundation and proceeding to C04, conditional on substantial later visual improvement. Owner considers the present dashboard generic and unacceptable anywhere near final build. C02 technical gate now closed; C03 technical gate already closed. Do not confuse this decision with production visual approval. C04 starts with integration of World into native UI, actual gameplay commands, snapshots, save/load and complete scenario; introduce deliberate screen architecture rather than treating spike styling as production. C06 must substantially redesign UI with bespoke visual identity, production typography, deliberate composition, component treatments and rich state-driven art; obtain actual screenshot approval before release. C05 remains responsible for fixing baseline profitability. Do not seek another C02 approval. No human action currently required.

## C04 first integration increment
D05 approved C02 technical gate and rejected prototype visual quality for release. Native eframe dashboard now owns World instead of standalone Business, advances all active firms and shared finite markets, shows group equity, parent profit, actual settlement fields and live company status table. Existing purchase/allocation, facility art, theme/density and QA fixtures retained; QA trace reports number of world settlements. No claim of visual redesign. CI pending. Next verify native interaction and expose remaining World commands via deliberate screen architecture, then versioned saves/scenario outcome. C05 profitability concern and C06 mandatory production redesign remain. No human action.

## C04 shared engine verified / functional navigation and commands
Core 48212595717 and UI 48212595789 passed on 3327383. Added functional Overview/Operations/Markets/Finance/Companies/News navigation, real hardware resale, fixed tariff, agent slots, coin buying/selling and reward retention, debt and repayment, acquisition and typed causal headlines. Retained overview purchase/advance and existing artwork. Corrected malformed quoted waits in prior native QA shell script; extended checks to four world settlements, actual contract and borrow/repay via mouse. CI pending. This is functional screen separation, not production redesign. Region choice, save/load and scenario still pending. No human action.
