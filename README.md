<img src="docs/assets/icon.svg" width="64" height="64" alt="Astryx NSH">

# Astryx NSH

**Astryx design, native UI.**

A UI component library for [Native Shell](https://github.com/longbridge/nsh), based on [Meta's Astryx](https://github.com/meta/astryx) design system. Build interfaces in Rust or TSX with the same Rust implementation, and explore them in a bilingual documentation site with a live playground.

[简体中文](README.zh-CN.md) · [Getting started](#getting-started) · [Roadmap](https://github.com/faga295/astryx-nsh/issues/1) · [Contributing](#contributing)

## Getting started

To build the documentation on macOS, install Git, rustup, Xcode Command Line Tools, Homebrew LLVM (`brew install llvm`), Bun and Python 3, then run:

```sh
git clone https://github.com/faga295/astryx-nsh.git
cd astryx-nsh
./scripts/setup
./scripts/site
python3 -m http.server 4173 --bind 127.0.0.1 --directory dist
```

Open the [documentation](http://127.0.0.1:4173/) or [Playground](http://127.0.0.1:4173/playground/) to browse examples, edit TSX and run it in the browser. Both support English and Simplified Chinese.

Setup installs the Rust toolchain and targets from `rust-toolchain.toml`, then installs the version of `nsh-cli` matching the locked `nsh-core` from crates.io. Rebuild with `./scripts/site` after changing Rust or examples. To host the documentation, publish the generated `dist/` directory to a static host that serves `index.html` for directory URLs.

## Use in your project

Install `astryx-nsh` from crates.io in your TSX application's directory:

```sh
nsh add astryx-nsh
```

Or install directly from GitHub, or from a local checkout during development:

```sh
nsh add github:faga295/astryx-nsh
# local checkout
nsh add --path /path/to/astryx-nsh
```

Import from `"astryx-nsh"` in your TSX files. For a Rust application using the same NSH version, add this dependency to `Cargo.toml`:

```toml
[dependencies]
astryx-nsh = "0.1"
```

When embedding a compiled TSX app in Rust, `astryx_nsh::package_ui_sets()` supplies the base controls and the installed package’s native UI set (`astryx-nsh/native`). Import Table hooks from `"astryx-nsh"` or `"astryx-nsh/Table"` in TSX.

For a Web app that uses this entry, the pinned NSH packager loads the entire native module. Its generated site requires `blob:` and `'unsafe-inline'` in the script policy. Hosts that disallow inline scripts are an open compatibility issue.

See [the component examples](docs/examples). Each component has a directly runnable TSX application. Its Rust example lives in the same directory and has its own NSH app entry.

After setup, run either Resize Handle example from the repository root. NSH selects the native host for your OS. Pass `--target web` to try the TSX app in a browser.

```sh
nsh run docs/examples/resize-handle
nsh run docs/examples/resize-handle/rust
```

## Roadmap

Follow the [Roadmap issue](https://github.com/faga295/astryx-nsh/issues/1) for planned work, priorities and implementation progress.

## Contributing

Bug reports, documentation improvements and pull requests are welcome. Check the [existing issues](https://github.com/faga295/astryx-nsh/issues) and roadmap before starting work.

Keep Rust and TSX behavior consistent, update both documentation languages, and verify keyboard, focus and accessibility behavior when changing UI interactions. After setup, run the relevant checks:

```sh
cargo check --locked --workspace --all-targets
cargo test --locked -p astryx-nsh
nsh check docs/examples
nsh check tests/e2e
nsh test tests/e2e/checkbox-bridge.test.ts
./scripts/test-native tests/e2e/native/resize-handle/App.test.ts --target macos
./scripts/test-native tests/e2e/native/resize-handle/rust/example.test.ts --target macos
./scripts/test-native --target macos
```

| Directory | Contents |
| --- | --- |
| [src/](src) | Rust NSH components, theme and unit tests |
| [docs/](docs) | The [Astro site](docs/site), [WASM playground runtime](docs/runtime) and [runnable Rust and TSX examples](docs/examples) |
| [tests/](tests) | Cargo integration tests for the Rust API and headless component interactions |
| [tests/e2e/](tests/e2e) | TSX bridge tests, [native window tests](tests/e2e/native) and [Chromium tests](tests/e2e/browser) |

To run the browser suite for the playground, serve the built docs on port 4173 and run `python3 tests/e2e/browser/playground.py` with Python Playwright and Chromium installed.

When adding a component, put its TSX entry in `App.tsx` and its Rust `scene()` in `rust/example.rs`. For a directory named `resize-handle`, the Rust app's `nsh.json` names the generated root `ResizeHandleExample`. Point the component's [documentation entry](docs/site/src/catalog) to these two files using paths relative to `docs/`.

## Acknowledgements

Built on [Native Shell](https://github.com/longbridge/nsh), with [Astryx Neutral 0.7.18](https://github.com/meta/astryx/tree/d63c24970f9ab1dc5e3024a7123ec7edee2a0f11) as the visual reference.
