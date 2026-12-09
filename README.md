# Compute Economy

Working title for a grounded, premium 2D strategy game about the contemporary computational economy. Build a company through compute, energy, AI services, cryptocurrency, investment and acquisitions. Read the market, allocate capital and live with the consequences.

**Status:** C06 production presentation candidate; automated gameplay, balance and graphical checks passed. Owner visual/audio review pending. See [C06 owner review](docs/C06_OWNER_QA.md).

- **[Player manual — learn how to play](docs/PLAYER_MANUAL.md)**
- [Game design](docs/DESIGN.md)
- [Campaigns and release gates](docs/ROADMAP.md)
- [Front-end and audio production campaigns](docs/C06_FRONTEND_AUDIO.md)
- [Art direction](docs/ART.md)
- [Project handoff](PROJECT_STATE.md)
- [Agent workflow](AGENTS.md)

## Development

Rust 1.100.1; standard Cargo manifests, with Forge (0xtlt/forge) as the preferred experimental development backend. Install Forge v0.1.6 from its upstream release; see [toolchain policy](docs/TOOLCHAIN.md).

```sh
forge build --locked
forge test --locked
forge run --locked
```

Cargo remains the reference implementation: `cargo test --locked`. GitHub Actions runs independent Cargo and Forge lanes. No real financial trades, wallet connections, live AI APIs or network access are needed to play.

## License

Original project materials are offered under the Permissive Commercial License (PCL) 1.0, Draft 2; see [LICENSE](LICENSE). Third-party materials retain their own terms. The commercial game title is undecided.
