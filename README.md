<img src="assets/icon.svg" width="64" height="64" alt="Astryx NSH">

# Astryx NSH

**Astryx design, native UI.**

A UI component library for [Native Shell](https://github.com/longbridge/nsh), based on [Meta's Astryx](https://github.com/meta/astryx) design system. Build interfaces in Rust or TSX with the same Rust implementation, and explore them in a bilingual documentation site with a live playground.

[简体中文](README.zh-CN.md) · [Getting started](#getting-started) · [Roadmap](https://github.com/faga295/astryx-nsh/issues/1) · [Contributing](#contributing)

## Getting started

The local development workflow targets macOS. Install Git, rustup, Xcode Command Line Tools, Homebrew LLVM (`brew install llvm`), Bun and Python 3, then run:

```sh
git clone https://github.com/faga295/astryx-nsh.git
cd astryx-nsh
./scripts/setup
./scripts/site
python3 -m http.server 4173 --bind 127.0.0.1 --directory dist
```

Open the [documentation](http://127.0.0.1:4173/) or [Playground](http://127.0.0.1:4173/playground/) to browse examples, edit TSX and run it in the browser. Both support English and Simplified Chinese.

Setup installs the pinned NSH checkout and Rust toolchain. Rebuild with `./scripts/site` after changing Rust or examples. To host the documentation, publish the generated `dist/` directory to a static host that serves `index.html` for directory URLs.

## Use in your project

The library is currently used as a local dependency. After setup, run the following from your TSX application's directory:

```sh
/path/to/astryx-nsh/scripts/nsh add --path /path/to/astryx-nsh
```

Import from `"astryx-nsh"` in your TSX files. For a Rust application using the same NSH checkout, add this dependency to `Cargo.toml`:

```toml
[dependencies]
astryx-nsh = { path = "/path/to/astryx-nsh" }
```

See the [TSX examples](playground) and [Rust example application](examples/settings) for complete working projects.

Run `./scripts/nsh run playground/ResizeHandle.tsx --target macos` to resize a sidebar and console with the pointer or keyboard. The local [Resize Handle guide](http://127.0.0.1:4173/en/resize-handle/) shows the Rust and TSX APIs.

## Roadmap

Follow the [Roadmap issue](https://github.com/faga295/astryx-nsh/issues/1) for planned work, priorities and implementation progress.

## Contributing

Bug reports, documentation improvements and pull requests are welcome. Check the [existing issues](https://github.com/faga295/astryx-nsh/issues) and roadmap before starting work.

Keep Rust and TSX behavior consistent, update both documentation languages, and verify keyboard, focus and accessibility behavior when changing UI interactions. After setup, run the relevant checks:

```sh
cargo check --locked --workspace --all-targets
./scripts/nsh check playground
./scripts/nsh test playground/controls.test.ts --target macos
./scripts/nsh test examples/settings/settings.test.ts --target macos
```

Browser verification lives in [tests/playground.py](tests/playground.py) and uses Python Playwright with Chromium against the running documentation site.

## Acknowledgements

Built on [Native Shell](https://github.com/longbridge/nsh), with [Astryx Neutral 0.7.18](https://github.com/meta/astryx/tree/d63c24970f9ab1dc5e3024a7123ec7edee2a0f11) as the visual reference.
