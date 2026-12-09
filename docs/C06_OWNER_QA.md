# C06 owner review — production candidate

Tested source: daf6ec511bdc208f460724195331c0441af943b1; all automated gates passed on 2026-12-09. The later commits are documentation/evidence only except for a playtest save-slot selection. No release approval is implied.

## Launch once

From your existing checkout:

```sh
git pull --ff-only && CE_PLAYTEST_SLOT=c06 bash scripts/playtest.sh --large
```

The existing launcher uses the nix-pilot pinned revision (8ffbc60b79e394393670d18a3c9a6b3d72aac6eb), confirmed in its current flake.nix/flake.lock. Uses software Mesa and the Cargo reference build by default, no system changes. The C06 slot is separate from the previous C04 review and ordinary saves. Optional sound output uses paplay on the host PATH; if unavailable, the tooltip reports it. Do not install anything merely to approve the visuals. The modified launcher is not independently run on the owner's host.

## Single review, not a test suite

- Look at HQ, switch light/dark and try your ordinary tiled window. Assess typography, facility/equipment artwork, controls and whether the presentation feels like a game.
- Turn Sound on, install equipment or step a day; enable Ambience briefly and mute. Judge the actual sound; if there is no sound, report it separately.
- Play any guided scenario if convenient, or continue a short sandbox session. Judge clarity and enjoyment; no requirement to repeat the CI playthroughs.
- Record explicit visual acceptance or request revisions; separately report audio and any gameplay defects. No publishing decision needed.

## Automated evidence

- [Core](https://github.com/sguzman/compute-economy/actions/runs/48423396814)
- [Graphical](https://github.com/sguzman/compute-economy/actions/runs/48423396914)
- [Latest full screenshots and logs](https://github.com/sguzman/compute-economy/actions/runs/48423396914/artifacts/16343757369)
- [Permanent previous visual archive](evidence/c06/README.md)

Native tests completed all three scenarios (days 7, 30, 89), save/load, deadline, controls, small-window navigation, PCM delivery to a mock subprocess and mute cessation. Real speaker/headphone output, perceived art quality and human gameplay acceptance are not established by those tests. C07 begins only after the owner accepts C06 or resolves feedback.
