# Self-hosting plan

Goal: the Iocaste compiler is written in Iocaste and builds itself. This is how Go, Rust and most serious languages
got there: a first compiler in another language (stage 0), then a compiler in the language itself (stage 1), then
that compiler compiling itself (stage 2) and checking that the output is identical.

| Stage | Written in | Role |
|---|---|---|
| 0 | Rust (`bootstrap/`) | builds the first `ioc`; stays in the repository forever as the way in |
| 1 | Iocaste (`src/cmd/ioc/`) | the real compiler; built by stage 0 |
| 2 | Iocaste | stage 1 compiling its own sources; must reproduce itself byte for byte |

## Why not self-host yet

A compiler needs things the standard library does not have yet. Today's compiler already supports classes,
inheritance, interfaces, generics, enums with `match`, `Result`/`Option`, `List<T>`, tasks and channels. Missing,
in the order they are needed:

| Need | Why a compiler needs it | Package | Status |
|---|---|---|---|
| Text slicing, searching, char access, `StringBuilder` | lexer, code emission | `strings` | not started |
| `Dictionary<K,V>` (and sets) | symbol tables, type tables | `container` | not started |
| Enums whose variants hold objects; `List` of enums/`Option` | AST nodes, tokens | language | not started |
| Reading and writing files | source in, C or machine code out | `os`, `io` | not started |
| Running a process | calling the C compiler | `os` | not started |
| Fixed-size arrays / byte buffers | fast lexing, binary output | language + `bytes` | not started |
| Formatting numbers and text | diagnostics | `fmt` | partly (string interpolation) |

Each row is a small, testable step. The compiler is ported front to back, one stage at a time, in the order the
bootstrap compiler uses: lexer, parser, AST, checker, then the code generator. Every ported part is checked against the
Rust one by running both on the whole `test/` and `examples/` folders and comparing results.

## Speed

Iocaste compiles to C and optimizes with the C compiler (`-O2`). Measured on this project's own benchmarks, same
machine, against Go 1.24:

| Program | Iocaste | Go | Note |
|---|---|---|---|
| Collatz, 5M starts (tight integer loop) | 1.13 s | 1.31 s | no garbage collector, no runtime checks beyond division by zero |
| 30M small objects created and freed | 0.34 s | 0.06 s | Go keeps non-escaping objects on the stack; Iocaste currently calls `malloc`/`free` for each |

So "faster than Go" is true for compute-bound code, and false today for allocation-heavy code. The fix is known and fits
the ownership model: an object that is only ever borrowed (never moved out of its scope) can live on the stack, and the
rest can come from a fast per-thread allocator instead of `malloc`. That work is scheduled before the language is
declared fast; benchmark programs will live in `test/bench/` so the claim stays checked.

Compile speed: building a small program (generate C, run the C compiler) takes about 60 ms.

## The native backend

Generating C means the toolchain depends on a C compiler (which `ioc` downloads for you if there is none). A native
backend (direct machine code, no C) removes that dependency and speeds compilation further. It comes after self-hosting,
because writing it in Iocaste is cheaper than writing it twice.

## Status

- Lexer: ported (`src/cmd/ioc/lexer.ioc`).
- Parser: ported as a recognizer (`src/cmd/ioc/parser.ioc`), identical results and error messages to the Rust parser on the repo and on ~4,700 mutants (`bootstrap/tests/selfhost.rs`).
- Next: build a real AST (class hierarchy), then symbols/checker, then the C generator. Needs `Dictionary<K,V>`, `StringBuilder`.
