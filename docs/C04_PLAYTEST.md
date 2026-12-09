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
