# Astryx NSH

Astryx Neutral design system controls, hooks, and interactive documentation for Native Shell applications written in Rust or TSX.

## Language

**Package Surface**:
The public set of controls, hooks, functions, and TypeScript types exposed to applications through `"astryx-nsh"` and its documented subpath entries.
_Avoid_: Native module, registry

**Native UI Set**:
The Rust-backed controls and functions mounted into the Native Shell JavaScript engine for consumption by the package's own TSX entries and host runtimes.
_Avoid_: Public exports, package root

**Control Handle**:
An opaque object passed by a control into a caller's callback or ref—such as a cancellable event or imperative focus/editor controller—typed on the public surface but never instantiated by callers.
_Avoid_: Bridge, constructible class

**Runtime Bridge**:
A private adapter used internally to marshal callbacks, slot projections, or reactive state across the Rust–JavaScript boundary, invisible on the public surface.
_Avoid_: Control handle, public export
