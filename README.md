# Geber

Geber is a programming language for chemistry and scientific computing.

The language specification is in [LANGUAGE_SPEC.md](LANGUAGE_SPEC.md). Source
files use the `.gbr` extension. The compiler bootstrap project is in `compiler/`.
The Russian beginner's guide is [LEARN_GEBER.md](LEARN_GEBER.md).

**Status:** compiler bootstrap source is in progress. The initial implementation
accepts `program`, `start`, `show "text"`, and `finish`, emits LLVM IR, and uses
`clang` to link a native executable. Rust and LLVM toolchains are required; this
environment currently has neither a working Rust compiler nor `clang`, so the
bootstrap has not yet been built or verified here.

The compiler crate also contains standalone science modules: all 118 element
symbols, formula parsing and molar-mass calculations, reaction balancing,
typed concentration and dilution, replicate statistics, configurable water
screening, and a first-order kinetics model. They are not yet callable from
`.gbr` programs.
