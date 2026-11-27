# Geber Language Specification

**Status:** 0.1 draft, first implementation target
**Source extension:** `.gbr`
**Target:** Windows x86-64

Geber is a readable general-purpose language with first-class scientific and
chemistry libraries. The syntax uses explicit program and block boundaries;
expressions use conventional mathematical operators. This document defines the
initial language contract, not features already implemented by a compiler.

## 1. Design decisions

- Programs are UTF-8 text and have one `program` declaration, followed by
  `start` and a matching outer `finish`.
- Keywords are lowercase English words. Identifiers are case-sensitive;
  keywords are reserved.
- Newlines separate statements. No semicolon is required. A statement may not
  be split across lines in version 0.1.
- Indentation is for readability only; it does not define scope.
- `finish` closes the innermost open block. This resolves the examples with
  nested `check`, `otherwise`, loops, and functions.
- `define` declares a mutable binding. `constant` declares an immutable one.
  `calculate name = expression` declares a binding if `name` is new and
  reassigns it if it already exists. Reassignment must retain its declared type.
- Numeric values do not silently mix with text or booleans. Integer-to-number
  widening is allowed; narrowing and text conversion require explicit library
  functions in a later version.
- `Number` is the general real numeric type. Integer literals infer `Integer`,
  decimal or exponent literals infer `Float`; both are numeric. `Number` is the
  common type of mixed integer/float arithmetic.
- Conditions require `Boolean`; no truthiness conversion is performed.
- Strings use double quotes and support `\\`, `\"`, `\n`, and `\t` escapes.
  Comments begin with `#` outside a string and continue to end of line.

## 2. Program structure and statements

```text
program "Program title"

start
    show "Hello from Geber!"
finish
```

The declaration title is required and is descriptive metadata. Exactly one
top-level `start` block is required. Statements execute in source order.

### Declarations and output

```text
define age: Integer = 25
constant name: Text = "Geber"
define temperature = 25.5
calculate temperature = temperature + 1.0
show "Temperature:"
show temperature
```

An annotation is written `name: Type`. Initializers are required in 0.1.
`show` accepts one expression and prints its display representation followed
by a newline. Multiple `show` statements produce multiple lines.

### Input

```text
ask name = "Your name:"
```

`ask` writes its prompt and reads one line as `Text`. Numeric parsing must be
requested explicitly; input is never implicitly treated as a number.

### Conditions and loops

```text
check temperature > 20
    show "Warm"
otherwise
    show "Cold"
finish

repeat 5 times
    show "Hello Geber"
finish
```

`otherwise` is optional and belongs to the nearest unmatched `check`.
`repeat` takes a non-negative integer expression evaluated once before the
loop. A count of zero executes no iterations. `each item in values` iterates
arrays in order; mutation of the iterated array during iteration is not
specified in 0.1 and should be rejected by implementations that support it.

### Functions

```text
function add(a: Number, b: Number): Number
    give a + b
finish

calculate total = add(10, 20)
```

Parameters and return type are explicitly annotated. `give` exits the current
function; every reachable path in a non-void function must return a value.
Functions are visible throughout their enclosing program block, including
calls before their textual declaration. Nested functions are not supported in
0.1. A function without a return annotation returns `Nothing` and cannot be
used as an expression.

## 3. Expressions

```text
calculate result = (first + second) * 2
check result >= 10 and active
```

Precedence, from tightest to loosest:

1. Parentheses and function calls
2. Unary `-`, `not`
3. `*`, `/`, `%`
4. `+`, `-`
5. `<`, `<=`, `>`, `>=`
6. `==`, `!=`
7. `and`
8. `or`

Binary operators associate left to right. `and` and `or` short-circuit.
Comparisons may not be chained; write `a < b and b < c`. Equality requires
compatible operand types. Arithmetic requires numeric operands; `/` returns
`Float`. Division by zero is a runtime error with a source location.

## 4. Lexical grammar (EBNF)

The grammar below omits whitespace and comments between tokens. `NL` is a
physical line ending; the final statement may end at end-of-file.

```ebnf
file          = program_decl, NL, "start", NL, { statement }, "finish", [ NL ] ;
program_decl  = "program", string ;
statement     = declaration | assignment | output | input | condition
              | repeat | each | function | return | use_stmt ;
declaration   = ("define" | "constant"), identifier, [ ":", type_name ], "=", expression, NL ;
assignment    = "calculate", identifier, "=", expression, NL ;
output        = "show", expression, NL ;
input         = "ask", identifier, "=", expression, NL ;
condition     = "check", expression, NL, { statement },
                [ "otherwise", NL, { statement } ], "finish", [ NL ] ;
repeat        = "repeat", expression, "times", NL, { statement }, "finish", [ NL ] ;
each          = "each", identifier, "in", expression, NL, { statement }, "finish", [ NL ] ;
function      = "function", identifier, "(", [ parameters ], ")", [ ":", type_name ],
                NL, { statement }, "finish", [ NL ] ;
parameters    = parameter, { ",", parameter } ;
parameter     = identifier, ":", type_name ;
return        = "give", expression, NL ;
use_stmt      = "use", identifier, NL ;
expression    = logical_or ; (* precedence table above *)
type_name     = "Number" | "Integer" | "Float" | "Text" | "Boolean"
              | "Array" | "Object" | "Substance" | "Nothing" ;
```

The grammar is newline-sensitive only at statement boundaries. A parser must
report unmatched or unexpected `finish`, missing `start`/outer `finish`, and
missing expressions as source-positioned errors.

## 5. Types

| Type | Values and rules |
|---|---|
| `Integer` | Signed 64-bit whole numbers; overflow is a runtime error. |
| `Float` | IEEE-754 64-bit floating point. |
| `Number` | Numeric supertype; values may be integer or float. |
| `Text` | UTF-8 string. |
| `Boolean` | `true` or `false`. |
| `Array` | Ordered homogeneous sequence; element type is inferred. |
| `Object` | Named fields; structural rules are deferred beyond 0.1. |
| `Substance` | Validated chemical formula plus parsed atom counts. |
| `Nothing` | Function result type for procedures. |

Type annotations are checked at compile time. `Array`, `Object`, and
`Substance` are part of the language type vocabulary, but their complete
construction and operations are reserved for the corresponding implementation
milestones. Implementations must reject unsupported operations rather than
pretend to handle them.

## 6. Chemistry notation and library

Chemical formulas are text arguments to the `chemistry` standard module, not
identifiers or general numeric literals. The element registry recognizes all
118 official symbols and atomic numbers:

```text
use chemistry

start
    define water = substance("H2O")
    calculate mass = molar_mass(water)
    show mass
finish
```

Formula parsing supports element symbols, integer subscripts, and nested
parenthesized groups, for example `H2O`, `Ca(OH)2`, and `Al2(SO4)3`. The
standalone registry contains CIAAW 2024 abridged standard atomic weights and
their stated uncertainties for every element for which the Commission
publishes one. Radioactive elements without a standard atomic weight remain
valid formula symbols; molar mass then requires an explicitly selected isotope
mass. This avoids treating a mass number as a measured atomic weight.
[CIAAW abridged standard atomic weights](https://www.ciaaw.org/abridged-atomic-weights.htm).

The Rust chemistry core is not yet connected to the `.gbr` parser or compiler.
Invalid symbols, malformed groups, and non-positive subscripts are errors.
Amount concentration is amount of constituent divided by mixture volume;
Geber should name this quantity explicitly and distinguish it from mass and
number concentration. [IUPAC Gold Book: amount concentration](https://goldbook.iupac.org/terms/view/A00295).

### Proposed chemistry additions

The next chemistry milestones should add domain types and operations with
explicit dimensions:

1. **Formula and substance values:** canonical formula, atom counts, and
   optional charge as separate fields. Formula text alone does not imply a
   sample or physical phase.
2. **Quantity types:** `Amount` (mol), `Mass` (g), `Volume` (L),
   `MolarMass` (g/mol), and `Concentration` (mol/L). Arithmetic checks units;
   conversions require explicit conversion operations.
3. **Reaction expressions:** a `reaction` declaration with reactants, products,
   and coefficients. `balance(reaction)` returns a balanced equation or a
   diagnostic; limiting reagent and yield calculations build on measured
   amounts.
4. **Solution calculations:** dilution helpers require compatible units and
   state assumptions such as volume additivity.
5. **Data provenance:** atomic-weight data version and precision are
   inspectable so calculations can report the constants they used.

Implemented as standalone Rust library modules, but not yet exposed in `.gbr`:
amount/mass/concentration/dilution calculations; replicate mean, sample
standard deviation and standard error; water parameter screening against
caller-supplied limits; elemental equation balancing; and a first-order batch
decay model with Arrhenius temperature dependence. These utilities deliberately
require units and model assumptions to be supplied. Water screening is not a
regulatory certification; kinetic output is only valid for the selected
first-order model. The balancer currently handles neutral formulas and a
unique positive coefficient ratio, not ionic redox equations.

These are design proposals, not compiler features currently available.

## 7. Initial implementation boundary

The first compiler milestone is the exact hello-world source shown above,
compiled to a standalone Windows x86-64 executable using LLVM. A command named
`geber build file.gbr` must either produce that executable or report a clear
diagnostic; emitting source for another language is not native compilation.
`--emit-llvm` writes LLVM IR for inspection. Further syntax is added only when
lexer, parser, type checking, diagnostics, and code generation support it.

The initial milestone does not imply support for all listed types, chemistry,
IDE, debugger, or cross-platform targets. These features require separate
specification and implementation stages.
