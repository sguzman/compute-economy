# Working rules

- Read PROJECT_STATE.md and docs/ROADMAP.md before changes. Continue the next unfinished item in the current campaign; do not invent scope. Record actual evidence, blockers, and next steps; never claim unrun tests passed.
- Rust first; deterministic headless economic core, rendering separate. Prefer integer money and explicit units, seeded randomness, stable iteration order. No real financial integrations. No npm.
- Forge is the preferred experimental build frontend; retain Cargo compatibility and compare outputs. Reuse caches; no unnecessary clean builds. GitHub Actions is CI. Record Forge version, fallback warnings, failures and reproducible commands. Do not silently replace Forge.
- Minimalist contemporary startup-grade UI, no fantasy/cyberpunk. Art, typography and sound are first-class. Original art candidates go through owner review before becoming canonical; track provenance and rights of every shipped asset.
- Batch consequential owner decisions; present a chat form with selection controls, free-text commentary and submit action when available. Avoid asking for reversible implementation decisions. Do not block unrelated work on pending aesthetic choices.
- Keep changes finite and commit evidence. Update PROJECT_STATE.md each meaningful milestone. Stop when release gate is met; no publishing or spending without owner authorization. Do not change repository visibility without approval.
