# Changelog

## v0.4.0-alpha (Step 17): a parser written in Iocaste, and an `ioc1` that checks itself

- **`src/cmd/ioc/parser.ioc`**: a complete recursive-descent parser for Iocaste, written in Iocaste (~700 lines): declarations, members, properties, generics and `where`, enums, statements, every expression level, `match` and patterns, and the `{...}` holes of interpolated strings (re-lexed and parsed recursively). It is a recognizer for now (no tree yet) but reports the first syntax error with the **same line, column and message** as the Rust parser.
- **`src/cmd/ioc/ioc1.ioc`**: the first program of the self-hosted compiler. `ioc1 tokens f` and `ioc1 parse f`. Build: `ioc build src/cmd/ioc/ioc1.ioc src/cmd/ioc/lexer.ioc src/cmd/ioc/parser.ioc`.
- **Differential test** (`bootstrap/tests/selfhost.rs`): `ioc1` is compared with the Rust lexer/parser on every `.ioc` file in the repo and on ~4,700 broken variants of them (each line deleted, characters deleted/inserted). 0 differences. (This found 3 lexer message/position differences, now fixed.)
- Lexer: tokens carry their end position; interpolation holes are collected.
- `ioc parse <file>` prints `ok` or `error line:col message` (the comparison format).
- Build fix: `[profile.release]` moved to the workspace root (removes the Cargo warning); README: use `cargo install --path bootstrap` (the root is a virtual workspace, `--path .` fails).

## v0.3.1-alpha (Step 16): the first piece of the compiler written in Iocaste

- **`src/cmd/ioc/lexer.ioc`**: the full Iocaste lexer, written in Iocaste (~400 lines): identifiers, numbers (hex/binary/exponent/suffix rules), strings, interpolated strings with nested holes, chars, comments, all operators, and the same error messages and positions as the Rust lexer. Build it with `ioc build src/cmd/ioc/lexer.ioc`, run `build/lexer file.ioc`.
- **Cross-check test** (`bootstrap/tests/selfhost.rs`): compiles that lexer with `ioc` and requires byte-identical output to `ioc tokens --canon` on every `.ioc` file in the repo (about 3300 tokens in the current tree).
- New language/library pieces needed for it: `string.at(i)`, `Ioc.IO.File` (`readText`, `writeText`, `exists`).
- `ioc tokens --canon <file>` prints the canonical token stream used for the comparison.
- Found on the way: `if` is a statement, not an expression (the parser rejects `let x = if ...`).

## v0.3.0-alpha (Step 15): Go-style layout, and a standard library written in Iocaste

The repository now follows the shape of Go's source tree (see `doc/LAYOUT.md`):
- `bootstrap/` the Rust compiler and `ioc` tool (stage 0), `src/` the standard library and runtime, `test/` run-tests, `doc/`, `lib/`, `misc/`, `examples/`. `cargo build` / `cargo test` work from the repository root.
- `src/builtin/` the names the compiler knows natively (was `prelude.ioc`); `src/runtime/` the C runtime and the Desktop renderer (were next to the Rust code).

**Standard-library packages are Iocaste source.**
- `import Ioc.Container;` loads `src/container/*.ioc` (the folder is the lower-case namespace after `Ioc.`; `Ioc.Net.Http` would be `src/net/http`). Imported packages load transitively; only what you import is compiled.
- The sources are embedded in the `ioc` binary at build time (`bootstrap/build.rs`, no dependencies). `IOC_STD=<repo>/src` reads them from disk instead, for working on the library without rebuilding.
- First packages: **`Ioc.Container.Stack<T>`** and **`Ioc.Container.Queue<T>`**, real code compiled by the Iocaste compiler, owning their elements (tested with objects whose destructors print).
- `ioc std` lists what is available. `ioc check` no longer lists library files as if they were yours.

Also: `test/run/*.ioc` + `.out` golden tests, run by `cargo test`; `misc/vscode/` syntax highlighting for `.ioc`; `lib/fonts/gen_desktop_font.py` regenerates the renderer's font; `doc/SELF_HOSTING.md` (stages, what the compiler still needs, measured speed against Go) and `doc/LAYOUT.md` (the package plan).

Measured, same machine, vs Go 1.24: tight integer loop 1.13 s vs 1.31 s (Iocaste faster); 30M small allocations 0.34 s vs 0.06 s (Go faster: it stack-allocates; Iocaste calls malloc). The allocation gap is the next speed project.

The window layer planned for this step moves to v0.4.0.

## v0.2.0-alpha (Step 14): Desktop, part 1: the renderer

Decision (yours): Iocaste draws its own UI (a GPU-ready renderer under our own controls, same look on every OS), instead of wrapping each OS's native controls or a web view. This step is the foundation: the drawing engine.

- **`Canvas`** (`import Ioc.Desktop;`): an off-screen surface. `new Canvas(width, height)`, `width`, `height`, `clear`, `setPixel`, `getPixel`, `fillRect`, `drawRect`, `drawLine`, `fillCircle`, `drawCircle`, `drawText(x, y, text, color, scale)`, `textWidth`, `saveImage("file.png")`, and `Canvas.rgb(r, g, b)`. Colors are `0xRRGGBB`.
- **Text**: antialiased 8x16 monospace glyphs (from DejaVu Sans Mono, a font whose licence allows embedding), integer scaling. ASCII only for now; other characters show as `?`.
- **PNG output** with no libraries (a small built-in encoder; files are uncompressed, so large but always valid).
- Everything is clipped to the canvas: drawing outside it is safe. Checked under AddressSanitizer.
- The renderer is added to the generated program **only when it uses `Canvas`**, so other programs stay small.
- New example: `examples/canvas.ioc` writes a PNG.

Next (v0.2.x): real windows on Windows, macOS and Linux that show a `Canvas`, then mouse/keyboard events and controls (button, label, text box, layout). The window layer needs each OS to test; this sandbox has no display, so it comes with a test plan you can run.

## v0.1.0-alpha (Step 13): tasks and channels. Every example builds and runs

- **`spawn { ... }`** starts a task on a real operating-system thread. It returns a task handle; `t.join()` waits for it. A task that is not joined by hand is **joined automatically when its scope ends**, before the variables it borrows are freed, so a task can never outlive what it uses.
- A spawn block **borrows** the variables it mentions (objects by pointer, numbers and text by address): changes it makes are visible outside. Moving a borrowed object out inside the block is refused, and so is declaring a local in the block with the name of a variable it borrows.
- **`Channel<T>`**: a thread-safe queue. `send(x)`, `recv()` (returns `Option`; `None` once the channel is closed and empty), `close()`, and `for (let x in ch)` which receives until it is closed. For now `T` is a number, `bool`, `char`, `string` or enum (objects through a channel come with `Option` of objects).
- `ioc` links with `-pthread` automatically. Verified with AddressSanitizer and **ThreadSanitizer** (no data races in `examples/tasks.ioc`: four tasks sending 4000 numbers into one channel).
- **`examples/hello.ioc` now builds and runs** (ownership, `match`, `shared<T>`, tasks and channels together), as does every other example.

What is *not* enforced yet: nothing stops two tasks from touching the same plain object at the same time (a data race). Use channels or `shared<T>` for that for now; compile-time checking of this is planned.

Also not yet: `Task<T>` results (`spawn` returns no value), `Channel` of objects, `Dictionary<K,V>`, generic enums and interfaces.

## v0.0.12-alpha (Step 12): shared<T>

- **`shared<T>`**: opt-in shared ownership. `new shared<Player>("Ben")` builds the object and a handle to it; `h.clone()` makes another handle (cheap, bumps a count). Members are reached straight through the handle (`h.name`, `h.hello()`), read-only as the checker requires.
- The object is freed once, when the **last** handle goes away; each handle is an ordinary owned value (moves, scope end, fields, `List<shared<T>>` all work). The count is atomic, ready for tasks.
- Checked under AddressSanitizer: single free, survives while one handle is left, handle passed into a function.
- **New refusal**: calling a method on, or reading a member of, a *temporary* object (`new Res(1).id`) is a clear error ("store it in a variable first"). Before, such temporaries would have leaked.
- New example: `examples/shared.ioc`. The generated runtime header no longer carries a stale version number.

Next (v0.1.0): `spawn` and `Channel<T>`, which is what `hello.ioc` still needs to build.

## v0.0.11-alpha (Step 11): generic classes and methods

- **Generic classes**: `class Box<T>`, `class Pair<A, B>`, `class Stack<T>` holding a `List<T>`. Each set of type arguments gets its own compiled copy (no runtime cost, no boxing), made the first time it is used.
- **Generic methods**: `static pick<T>(a: T, b: T, first: bool): T`. The type argument is inferred from the call's arguments.
- Works with objects: `Box<Res>` owns its `Res` and frees it; `Slot<Animal>` holding a `Dog` frees it through the real class. Checked under AddressSanitizer.
- A read-only `ref` of a number, `bool`, `char`, `string` or enum is now allowed and is just a copy (this is what makes `get(): ref T` work for every `T`).
- Rules from the checker apply as before: a `T` cannot be compared with `>` unless constrained, and returning an object-valued `T` out of a field needs `ref`.
- New example: `examples/generics.ioc`.

Not yet: generic enums and interfaces, explicit type arguments on a call (`f<int>(x)`), `Dictionary<K,V>`. Still for v0.1.0: `shared<T>`, `Channel<T>`, `spawn`.

## v0.0.10-alpha (Step 10): List<T> and `for ... in`

- **`List<T>`** works in the backend for numbers, `bool`, `char`, `string`, class objects and interface objects: `new List<Shape>()`, `add`, `get`, `set`, `removeAt`, `clear`, `contains` (not for objects), `count`, and `list[i]`. Out-of-range indexes stop the program with a message.
- **Ownership**: a list owns its objects. `add(new X())` moves the object in; `get` / `[i]` / loop variables only borrow it (`ref`). Replacing, removing, clearing or dropping the list frees the objects (through the real class's destructor), once. Checked under AddressSanitizer.
- **`for (let x in list)`** and **`for (let a in args)`**. The loop variable borrows; loop over a variable or field.
- `examples/typed.ioc` (lists of interface objects) now builds and runs. New example: `examples/lists.ioc`.

Not yet: `Dictionary<K,V>`, lists of lists / enums / `Option`, user-written generic classes and methods, `shared<T>`, `Channel<T>`, `spawn` (so `hello.ioc` still only checks). Those are v0.1.0.

## v0.0.9-alpha (Step 9): inheritance, interfaces, and a self-contained toolchain

**No C compiler needed any more.** The first `ioc build` / `ioc run` on a machine without a compiler downloads one (Zig 0.13.0, pinned) into `~/.ioc/toolchain` and uses it from then on. No admin rights, nothing to install by hand. `ioc install --toolchain` does the same step on demand.
- Order of choice: `IOC_CC`, config `cc`, the managed compiler, then a system `cc`/`gcc`/`clang`.
- `IOC_TOOLCHAIN_URL` points the download at a mirror or an offline archive; `IOC_NO_DOWNLOAD` forbids downloading.
- The download is checked only by HTTPS to ziglang.org (no checksum pin yet; that is on the list).

Object-oriented backend:
- **Inheritance** (`class Dog : Animal`): fields and methods are inherited; a derived object is usable wherever its base is expected (`ref Animal`, a field of type `Animal`).
- **Virtual calls**: `virtual` / `override` / `abstract` dispatch on the object's real class.
- **Interfaces** (`interface Named { name(): string; }`): a `ref Named` calls the implementing class's method.
- **`base(args)`** must be the first statement of a constructor (new rule, checked by `ioc check`); a base without a no-argument constructor requires it. **`base.method(args)`** calls the base implementation.
- **Destruction**: destructors run derived class first, then base; owned fields are freed; an object held as its base type is freed as its real class, exactly once (checked under AddressSanitizer).
- Abstract classes and interfaces cannot be created with `new`.
- New example: `examples/shapes.ioc`.

Still for v0.1.0: generics (`hello.ioc` / `typed.ioc` need them to build), `shared<T>`, tasks and channels, objects inside collections and enums.

## v0.0.8-alpha (Step 8): enums, match, Result / Option

Error handling without exceptions or `null` now compiles and runs.
- **Enums with data**: `enum Shape { Circle(radius: double), Rect(w: double, h: double), Dot }`, built with `Shape.Circle(2.0)`.
- **`Result<T, E>` and `Option<T>` (`T?`)**: `Ok(..)`, `Err(..)`, `Some(..)`, `None`; a plain value returned where `T?` is expected becomes `Some`.
- **`match`** as a statement or as a value: variant patterns with bindings (`Ok(v)`), nested patterns (`Ok(Some(v))`),
  number / string / bool / char patterns, `_`, guards (`Ok(age) if age >= 18`), block arms, `return` in arms.
- **`?`** returns the error early from a method that returns a matching `Result` / `Option`.
- **`??`** gives a default for an `Option`; `x ?? return Err(..)` returns early when it is empty.
- **`int.tryParse`, `long.tryParse`, `double.tryParse`...** check the whole text and the range. `Console.readLine()` returns `string?`.
- **Checker fix**: exhaustiveness now understands nested patterns (`Ok(Some(v))` + `Ok(None)` + `Err(e)` is complete).
  The checker also passes the resolved types of `Ok(..)` / `None` to the code generator.
- `examples/results.ioc`; 8 new end-to-end tests (run under AddressSanitizer) and 1 new checker test.

Known limits: values stored inside enums, `Result` or `Option` must be plain (numbers, strings, other such enums);
objects inside them (`Option<Player>`) come with the standard library. `match` and `?` cannot appear in a loop condition
or on the right of `&&` / `||` (the backend says so). Generic user enums and enum variants with explicit values are not built yet.

Roadmap: v0.0.9 inheritance and interfaces; v0.1.0 generics, tasks and channels, objects inside enums / collections.

## v0.0.7-alpha (Step 7): objects

`ioc build` / `ioc run` now compile programs with classes.
- **Classes**: fields (with initializers), auto-properties (`{ get; set; }`), getter properties (`{ get => ... }`),
  constructors (several, chosen by argument types), `destructor() { }`, static and instance methods with overloads,
  `new`, `this`, unqualified use of fields and methods inside a class.
- **Automatic memory management**: every object has one owner and is freed when that owner goes out of scope, in reverse
  order of declaration, including on `return`, `break` and `continue`. Passing an object by value moves it (the receiver
  frees it); replacing a field or variable frees the old object; a discarded result is freed. `ref` / `mut ref` to objects
  are plain borrows and never free anything. Destructors run exactly when the object is freed.
- Verified with AddressSanitizer (no double free, no use after free) in the test-suite; every object in the example is freed.
- New check rule: `this` cannot be moved out (`return this;` is an error; use `ref this` and a `ref Class` return type).
- The backend refuses, with a clear message, what it cannot do safely yet: moving an object out of a field, `ref` to numbers,
  inheritance/interfaces, `virtual`/`override`, static fields, enums, `match`, `Result`/`Option`, generics.
- `examples/objects.ioc`; 12 new end-to-end tests.

Known limits: strings built at run time (interpolation, `+`) are still only freed at program exit, so a long loop that builds
many strings grows memory; owned strings arrive with the standard library.

Roadmap: v0.0.8 enums, `match`, `Result`/`Option`; v0.0.9 inheritance, interfaces; v0.1.0 generics, tasks and channels.

## v0.0.6-alpha (Step 6): toolchain commands

New commands (see `docs/CLI.md`, or `ioc help <command>`):
- **`ioc install`**: checks that a C compiler exists and installs the clusters listed in `ioc.toml` `[clusters]`, writing `ioc.lock`.
  If the compiler is missing it prints the exact command for your system (apt, dnf, pacman, apk, zypper, Xcode, winget);
  `ioc install --toolchain --yes` runs that command for you. Nothing is installed silently.
- **`ioc add` / `ioc remove` / `ioc list`**: manage clusters. `ioc add mathx --path ../mathx` works today; registry clusters
  (`ioc add ioc.api ^0.1`) give a clear "registry not online yet" message (planned v0.6.0).
- **Clusters are real**: their `src/*.ioc` files are compiled together with your project, so `import MathX;` just works.
  Transitive clusters, name/version checks and cycle detection included. `ioc.lock` stores a content hash; if a cluster
  changes, `ioc build` tells you to run `ioc install`.
- **`ioc doctor`**: what is installed and what is missing (C compiler, ioc home, update channel, manifest, clusters).
- **`ioc version --verbose`**, **`ioc update`** (reads the latest version from `update_url`, an https URL or a local file;
  exit code 10 means "update available"), **`ioc clean`**, **`ioc init`**, **`ioc env`**, **`ioc config get/set/unset`**
  (settings: `cc`, `update_url`), **`ioc help <command>`**.
- Versions understand `0.0.5-alpha`, `^0.1`, `~1.2`, `>=1.0`. `ioc.toml` is read by a small strict TOML reader with line-numbered errors.
- 16 new tests (version rules, manifest editing, lock file, and the whole CLI end to end).

Roadmap change: objects in the backend move to v0.0.7.

## v0.0.5-alpha (Step 5): programs run

- **`ioc build`** compiles Iocaste to C and then to a native executable in `./build` (needs `cc`/gcc/clang; set `IOC_CC` to choose).
  `--emit-c` writes only the C file, `--debug` builds without optimisation.
- **`ioc run [files] [-- args]`** builds and runs; the program's exit code is `main`'s return value.
- Backend subset: classes made of `static` methods (with overloads), `int`/`long`/`short`/`byte`/unsigned/`float`/`double`/
  `bool`/`char`/`string`, `string[]` (command-line `args`), `let`/`var`, `if`/`while`/`for`, `break`/`continue`,
  arithmetic, string interpolation and `+`, `Console.println/print/error`, `Math.*`, and `toString`, `length`, `isEmpty`,
  `contains`, `startsWith`, `endsWith`, `toUpper`, `toLower`, `trim`, `substring` on strings.
- Safe by default: division by zero and bad indexes stop the program with `panic:` (exit code 101); integer overflow wraps.
- Anything else (objects, enums, `match`, `Result`/`Option`, generics, `ref`, `spawn`...) is still checked by `ioc check`
  but stops `ioc build` with "not supported by the C backend yet", pointing at the exact line.
- `examples/fizzbuzz.ioc`; 11 end-to-end tests (source -> C -> native -> output).
- Speed: `fib(35)` plus compiling takes about 0.14 s.

Known limits: strings created at run time are freed when the program exits, not earlier (automatic freeing arrives with objects in v0.0.6);
`Console.readLine` needs `Option` support; the C file is the only backend so far.

## v0.0.4-alpha (Step 4): ownership

- **Moves**: passing, assigning, returning or storing a non-copy value gives it away; using it afterwards is
  `use of moved value`. Re-assigning a `var` makes it usable again.
- **Control flow aware**: moves inside `if`/`else`/`match` arms are merged (a branch that returns/breaks does not count);
  moving something declared outside a loop from inside the loop is an error (unless the body always exits).
- **Borrows**: `let r = ref x;` / `let r = mut ref x;` keep `x` borrowed for as long as `r` is still used later.
  While borrowed: no assignment / field write / move of `x`; a `mut ref` also blocks every other use.
  One `mut ref` OR any number of `ref`. Same rule for the arguments of one call (`f(mut ref a, ref a)`).
- `return ref local` is rejected (the local is freed when the method ends).
- Copy types (never moved): numbers, `bool`, `char`, `string`, `ref T`, structs, enums whose payloads are copy
  (`Option<int>` yes, `Option<Player>` no). Classes, arrays, collections, `shared<T>` and generics move.
- `examples/ownership_errors.ioc` shows three typical mistakes with their messages. 22 new tests.

Known limits (planned): only whole local variables are tracked (moving a field out is not checked yet);
`for x in list` and `spawn { }` do not move what they use; "is the borrow still alive" is decided by whether the holder
is named later in the method (loops can hide an error); no lifetimes on returned references yet.

## v0.0.3-alpha (Step 3): names and types

- **Name resolution**: namespaces, `import` of namespaces or types, nested types, generics, visibility (`private`/`public`).
- **Type checker**: inference for `let`/`var`, numeric widening, `T` to `T?`, generics (`List<string>.add(1)` is an error),
  overloads, operators, string interpolation, `for..in` over `IEnumerable<T>`, `new shared<T>(..)`, `spawn`, `async`/`await`.
- **Result / Option rules**: `?` only inside functions returning `Result`; `??`; `match` with patterns and
  **exhaustiveness checking** for enums.
- **Declaration checks**: unknown types, inheritance, `abstract`/`virtual`/`override`, unimplemented interface members,
  `this` in static code, missing `return`, duplicate members.
- **Mutability**: assigning to a `let`, or `mut ref` of a `let`, is an error.
- **Prelude written in Iocaste** (`src/prelude.ioc`): Option, Result, Task, Channel, Console, Math, List, Dictionary, primitives.
- Enums can now be generic (`enum Option<T>`).
- `ioc check` now runs syntax then types; `--syntax-only` keeps the old behaviour.
- `examples/typed.ioc` (valid program). 45 automated tests.

Known limits: no move/borrow checking yet (v0.0.4); `features.ioc` is syntax-only (it uses undefined names on purpose);
the checker reports every error it finds, but the parser still stops at the first syntax error.

## v0.0.2-alpha (Step 2): the front-end

- Rust project `iocaste` (library + `ioc` binary), zero external dependencies, builds offline.
- **Lexer**: identifiers, reserved words, numbers (decimal, hex, binary, floats, suffixes, `_` separators),
  strings with escapes, `$"..{expr}.."` interpolation, chars, all operators, `//` and `/* */` comments, UTF-8 BOM.
- **Parser** (hand-written recursive descent): namespaces (file-scoped and block), imports, attributes,
  classes, structs, records, interfaces, enums with data, generics + `where`, fields, properties
  (`get`/`set`, expression-bodied, with initializers), methods, constructors, destructors, nested types,
  `let`/`var`, `if`/`else`, `while`, `for`, `for..in`, `return`, `break`, `continue`, `unsafe`,
  `match` with patterns and guards, `spawn`, `await`, `new`, `ref` / `mut ref`, `?`, `??`, arrays, indexing.
- **AST** with source positions on every node.
- **Diagnostics**: `error:` + file:line:col + source line + caret + `help:` hints.
  Examples: C#-style `int x;` hints at `x: int`; `null`, `try/throw` explain the Iocaste alternative;
  a missing `;` is reported at the end of the line that lacks it.
- **CLI** `ioc`: `check`, `ast`, `tokens`, `new`, `version`, `help`.
- 27 automated tests; `examples/hello.ioc` and `examples/features.ioc` parse cleanly.
- Spec updated: decisions locked (C#-family, no exceptions/null, ownership default, Rust bootstrap).

Known limits: stops at the first syntax error; no lambdas, ranges, ternary, shifts, named arguments yet.

## v0.0.1-alpha (Step 1): design

- Language specification, syntax preview (`hello.ioc`) and project manifest format (`ioc.toml`).
