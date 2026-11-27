# Geber

Geber is a programming language for chemistry and scientific computing.

The language specification is in [LANGUAGE_SPEC.md](LANGUAGE_SPEC.md). Source
files use the `.gbr` extension. The compiler bootstrap project is in `compiler/`.
The Russian beginner's guide is [LEARN_GEBER.md](LEARN_GEBER.md).
The desktop IDE and Windows installer build instructions are in [ide/](ide/README.md).

**Status:** compiler bootstrap source is in progress. The initial implementation
accepts `program`, `start`, `show "text"`, and `finish`. The IDE can check this
syntax and run these string-output programs through the Geber compiler. Building
a native executable emits LLVM IR and uses `clang`. Running the IDE from source
requires Rust stable; the installed Windows bundle includes the Geber compiler.
`clang` is needed only for native executable builds.

The compiler crate also contains standalone science modules: all 118 element
symbols, formula parsing and molar-mass calculations, reaction balancing,
typed concentration and dilution, replicate statistics, configurable water
screening, and a first-order kinetics model. They are not yet callable from
`.gbr` programs.
