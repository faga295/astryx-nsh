# Coding Standards

Review every changed boundary against all rules below. Check [docs/architecture-invariants.md](docs/architecture-invariants.md) for cross-runtime Rust/TSX invariants and [CONTEXT.md](CONTEXT.md) for public domain terms.

- **Single owner**: Keep layout, state machines, directionality (RTL), and overlay anchoring under one authoritative side of a boundary. Thin wrappers adapt ergonomics and forward inputs rather than duplicating state or rendering trees across layers.
- **Single-purpose context**: Give each cross-cutting signal its own context when its audience differs from an existing context, keeping sibling consumers isolated from unrelated changes.
- **Structural fix**: Resolve sizing, clipping, and propagation bugs at the responsible wrapper or constraint primitive, keeping outer containers free of child-type heuristics and magic offsets.
- **Injective identity**: Key dynamic, grouped, or cross-host slots by stable semantic identity with unambiguous encoding so identity stays collision-free across reorders, groups, and duplicate IDs.
- **Clean boundary surface**: Keep internal bridges and helpers off the public API surface, and keep every new public symbol, prop shape, and enum variant synchronized across runtime, TypeScript declarations, and subpath exports.
- **Behavioral proof**: Verify observable contracts (geometry, rendered color, focus, events, and cross-runtime prop forwarding) across real boundary edges rather than asserting internal implementation details.
