# Build policy

Forge upstream: https://github.com/0xtlt/forge ; pinned experimental release v0.1.6. Rust toolchain pinned to 1.100.1 (upstream documents stable support). Retain Cargo.lock and standard Cargo manifests.

Forge-first local development: `forge doctor`, `forge build --locked`, `forge test --locked`. Cargo/LLVM reference: `cargo build --locked`, `cargo test --locked`. Forge LLVM mode is an optional diagnostic, not equivalent to proving the native backend worked. Capture fallback warnings; distinguish real Forge codegen from LLVM fallback.

GitHub Actions uses separate Linux jobs. Cache Cargo registry and target for reference; Forge shared store separately. Install Forge from the pinned upstream installer and release, not a floating branch. A Forge failure is visible and blocks its experimental gate, not the reference result. No claim of measured performance until comparable controlled runs. Do not clean caches by default. Nix development shell deferred until the UI dependency spike; no unnecessary system dependencies now.
