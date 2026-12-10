# Astryx NSH

- **Domain terms**: read [CONTEXT.md](CONTEXT.md) before naming public exports, handles, runtime bridges, or action lifecycles.
- **Verification**: run `./scripts/check` before finishing (`--staged` runs in `.githooks/pre-commit`; `--full` adds the full Rust test suite). Activate hooks once with `git config core.hooksPath .githooks`.
- **Cross-boundary invariants**: read [docs/architecture-invariants.md](docs/architecture-invariants.md) before modifying:
  - `NodeContent` slot forwarding, host projection, or dynamic list slot keys
  - transparent slot wrappers or layout height propagation
  - dark-mode foreground inheritance, `Theme` contexts, or built-in `Icon` names
  - TSX wrappers over Rust controls, `nsh-platform-web` prop forwarding, or `api.d.ts` declarations
- **Build cache**: `cargo` and `nsh` share build outputs under `~/.cargo/targets/astryx-nsh-*`. Keep `CARGO_BUILD_JOBS=2` and cap concurrent worktree builds to two when `/` free space is low.
