# Geber compiler bootstrap

This compiler milestone intentionally supports a small subset:

```text
program "Title"
start
    show "text literal"
finish
```

`show` accepts a quoted string literal only. The compiler has a lexer and
parser, emits textual LLVM IR, and calls `clang` to produce a Windows `.exe`.
It does not yet implement variables, expressions, chemistry integration, or
the full language specification.

## Standalone science modules

The Rust crate also contains library code that is not yet reachable from Geber
source files:

- `chemistry`: formula parsing, all 118 element symbols, CIAAW 2024
  standard-weight data, and explicit isotope-mass overrides;
- `quantities`: mass-to-amount, concentration, dilution, and aliquot sizing;
- `reaction`: balancing neutral formula equations with a unique positive ratio;
- `lab`: replicate count, mean, sample standard deviation, and standard error;
- `water`: screening against limits explicitly supplied by the caller;
- `kinetics`: first-order batch decay and Arrhenius rate constants.

This is a first science-library milestone, not an all-purpose simulator.
Ionic/redox balancing, regulatory water certification, arbitrary reaction
mechanisms, and uncertainty propagation remain outside this version.

## Build and try

Prerequisites: Rust stable, LLVM/Clang, and a Windows linker/runtime compatible
with the installed Clang target.

From the repository root:

```powershell
cargo test --manifest-path compiler/Cargo.toml
cargo run --manifest-path compiler/Cargo.toml -- check examples/hello.gbr
cargo run --manifest-path compiler/Cargo.toml -- run examples/hello.gbr
cargo run --manifest-path compiler/Cargo.toml -- build examples/hello.gbr --emit-llvm
./examples/hello.exe
```

`run` executes the currently supported `show` statements directly. The build
command writes `examples/hello.exe`; `--emit-llvm` also leaves
`examples/hello.ll` for inspection. These commands have not yet been verified
in the current environment because its Rust toolchain is incomplete and Clang
is unavailable.
