# C04 owner playtest

Automated baseline: [core](https://github.com/sguzman/compute-economy/actions/runs/48330851492), [native](https://github.com/sguzman/compute-economy/actions/runs/48330851456), commit 4ed9b05. Native save/load and 30-day failure path passed; winning reachability verified in core via offline allocation search. Local Linux/Wayland launcher unverified until owner runs it.

From an existing checkout run `git pull --ff-only`, then `bash scripts/playtest.sh --large`. Uses exact nixpkgs revision from nix-pilot lockfile; Cargo reference default, optional CE_BACKEND=forge if existing Forge available. No system upgrades. Separate playtest save slot. First build may fetch dependencies. Software rendering deliberately used for portability, not performance evaluation. If launch fails report full terminal output; no host changes required.

## One batched playtest

1. In Mission, confirm replacement and start Bootstrap. Read objective and try achieving 60 compute units and positive seven-day operating earnings by day 30. Efficient hardware, low-cost power and changing allocations are plausible approaches, not guaranteed winning instructions.
2. Try the Operations, Markets, Finance, Companies and News screens. Check whether decisions and consequences are understandable. Acquisition may require additional capital.
3. Save during play, change a decision or advance, then Load; verify day, holdings and debt revert. Finish mission and inspect result.
4. Report outcome, whether mechanics were understandable, any bugs or confusing controls, and whether choices felt meaningful. Visual criticism is welcome but production styling remains explicitly rejected; this is gameplay acceptance only.

Do not treat inability to win on first try as a defect; distinguish challenge, opaque feedback and actual bugs. C05 tuning follows acceptance. C06 redesign remains mandatory.

## Owner evidence — 2026-12-09
Local launcher succeeded on Hyprland with pinned Rust 1.99.1; build 31.60 seconds, rack texture loaded. Screenshots demonstrate navigation, themes and compact mode. No completed mission or manual save/load test reported. Owner rejects current experience as a tabbed dashboard rather than a game. Launch gate passed; gameplay acceptance not passed. Do not request repeat launch QA until a substantive experience redesign is ready. Deprecated xorg aliases are nonfatal launcher warnings.

## Redesigned acceptance candidate — 2026-12-09
Tested code: 5f5990471cacf856222045e98a532cbda7c90480. [Core CI](https://github.com/sguzman/compute-economy/actions/runs/48348711444) and [graphical CI](https://github.com/sguzman/compute-economy/actions/runs/48348711226) passed. [Native evidence artifact](https://github.com/sguzman/compute-economy/actions/runs/48348711226/artifacts/16309244189) contains screenshot matrix, small-window pages and both mission outcomes. A native mouse-driven playthrough using visible allocation forecasts, one efficient unit and 10 agent slots won Bootstrap on day 7; deadline failure, save/load, automatic clock/pause, coin roundtrip and 960x540 purchase/navigation also passed. No claim of final balance or visual acceptance.

Update existing checkout with `git pull --ff-only` and run `bash scripts/playtest.sh --small --compact` (or `--large` for full window). The launcher succeeded locally during the previous review, but this new candidate has not yet been run on the owner's machine.

For this second review, focus on whether HQ-centered play is engaging: start Bootstrap, install capacity, use the earnings estimates to choose workloads, try time speeds/pause, observe the facility upgrade and market consequences. Check whether the experience now feels like a management game or still like an administrative tool. Try saving/loading if convenient. Report gameplay acceptance or rejection independently of production visuals; if rejected, identify what remains missing. No need to retest every automated interaction. C04 stays open until owner acceptance; C05 balance and C06 production art/UX gates remain open.

## Second owner evidence — 2026-12-09
Owner's local screenshots show redesigned HQ on day 0 and Operations on day 4 in Sandbox, with one additional Entry unit. Owner describes the change as a substantial real improvement, much better organized, but still sees generic egui forms and interactive widgets. Local redesigned candidate observed working; full owner mission/save-load path not reported. Positive feedback is recorded; explicit gameplay foundation acceptance not yet stated. Production visual acceptance remains outstanding.

Owner subsequently authorized Continue after the stated proposal to proceed to C05. C04 gameplay foundation accepted on 2026-12-09. This is not production visual approval; generic widgets remain explicitly rejected.
