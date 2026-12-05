# Iocaste (`.ioc`): v0.3.0-alpha

A high-level, OOP-first language that compiles to native code with Rust-style ownership instead of a
garbage collector. C#-family syntax with TypeScript-style types (`name: Type`).

**Status:** `ioc check` validates syntax, names, types and ownership. `ioc run` already builds and runs programs
made of classes (fields, constructors, methods, automatic freeing of objects), numbers, strings, loops and calls. Enums with data, `match`, `Result`/`Option` and `?` work too. Inheritance, interfaces and generics come next.
Try it: `ioc run examples/results.ioc` or `ioc run examples/objects.ioc`. New here? `ioc install` then `ioc doctor`; all commands are in `doc/CLI.md`. See `doc/` for the spec and roadmap.

## What you need

- [Rust](https://rustup.rs) (stable, 2021 edition or newer). Nothing else: no crates to download.

## Build

```bash
cargo build --release          # produces target/release/ioc   (ioc.exe on Windows)
cargo test                     # runs the 27 tests
```

Optional: put `target/release` on your PATH, or `cargo install --path bootstrap` to get `ioc` everywhere (the repository root is a workspace, so `--path .` does not work).

## Use

```bash
ioc new my-app                 # creates my-app/ioc.toml and my-app/src/Program.ioc
cd my-app
ioc check                      # syntax-checks every .ioc under ./src

ioc check examples/hello.ioc   # check one file
ioc ast examples/hello.ioc     # print the syntax tree (add --ascii on terminals without box characters)
ioc tokens examples/hello.ioc  # print the token stream
```

Errors look like this:

```
error: expected `(` or `:` after the member name, found identifier `x`
 --> Program.ioc:1:15
  |
1 | class A { int x; }
  |               ^
  = help: in Iocaste the type comes after the name, e.g. `count: int` or `run(): void`
```

## Your first program

`src/Program.ioc`:

```ioc
namespace MyApp;

import Ioc.Console;

public class Program {
    public static main(args: string[]): int {
        Console.println("Hello from Iocaste!");
        return 0;
    }
}
```

Everything lives in a class. The entry point is `static main`. Errors are values (`Result<T, E>`), and
there is no `null` (`Option<T>`, written `T?`). See `examples/hello.ioc` for ownership, `match`, `spawn`
and channels, and `examples/features.ioc` for every construct the parser knows.

## Project layout

The repository is laid out like Go's: the standard library is ordinary source code in `src/`, one folder per package, written in Iocaste itself. See `doc/LAYOUT.md` for the full story.

```
iocaste/
  bootstrap/      the stage-0 compiler and the `ioc` tool, written in Rust (builds the first ioc)
  src/            the Iocaste standard library and runtime
    builtin/        names the compiler knows natively (the prelude)
    runtime/        the C runtime and the Desktop renderer
    container/      Ioc.Container: Stack<T>, Queue<T>   (written in Iocaste)
  test/           run-tests: a program plus its expected output
  examples/       hello.ioc, tasks.ioc, shapes.ioc, ...
  doc/            language specification, grammar, CLI reference, layout, self-hosting plan
  lib/            data and generators the build needs (the font generator)
  misc/           editor support (VS Code syntax highlighting)
  api/            (coming) the public API listing, checked on every change like Go's api/ folder
```

Build the compiler with `cargo build --release` in the repository root. The `ioc` binary carries the standard library inside it.

## Where this is going

| Version | Goal |
|---|---|
| v0.0.2 | Lexer, parser, AST, `ioc check/ast/tokens/new` |
| v0.0.3 | Name resolution + type checker (`ioc check` finds undefined names, type errors, non-exhaustive `match`) |
| v0.0.4 | Ownership: moves, `ref` / `mut ref` borrow rules |
| v0.0.5 | C backend: `ioc build` / `ioc run` for the static-method subset |
| v0.0.6 | Toolchain commands: `install`, `add`, `doctor`, `update`, clusters from folders |
| v0.0.7 | Objects in the backend: classes, `new`, automatic freeing of objects |
| v0.0.8 | Enums, `match`, `Result` / `Option`, `?`, `??` in the backend |
| v0.0.9 | Inheritance, abstract classes, interfaces, virtual calls; `ioc` fetches its own compiler |
| v0.0.10 | `List<T>` that owns its elements, `for ... in` over lists and arguments |
| v0.0.11 | Generic classes and methods |
| v0.0.12 | `shared<T>` (reference-counted shared ownership) |
| v0.1.0 | Tasks (`spawn`) and `Channel<T>` on real threads. Every example now builds and runs |
| v0.2.0 | Desktop, part 1: the software renderer (`Canvas`: shapes, text, PNG output) |
| **v0.3.0 (now)** | Go-style repository layout; standard library as packages written in Iocaste (`Ioc.Container`), embedded in `ioc` |
| v0.3.x | Standard library growth toward self-hosting (`strings`, `os`, `io`, `fmt`, `Dictionary`), allocator and stack-allocation speed work |
| v0.4.0 | Desktop, part 2: real windows, events, controls |
| later | Self-hosted compiler (`src/cmd/ioc`), Web (WASM), Android, native backend, API / WebSocket / game packages, language server |
