# Repository layout

Iocaste follows the shape of the Go source tree. The idea is the same: the language's own standard library is
ordinary source code in `src/`, one folder per package, so the language can eventually be built from its own sources.

```
bootstrap/    stage 0: the compiler and `ioc` tool in Rust. It exists to get the first working ioc.
src/          the standard library and runtime, in Iocaste (and C for the runtime)
test/         run-tests (program + expected output) for the language and the library
examples/     programs for people to read
doc/          specification, grammar, CLI reference, this file, the self-hosting plan
lib/          data and generators used by the build (e.g. the font generator)
misc/         editor integrations
api/          (planned) the public API of the standard library, one file per release; a change that breaks it fails the build
```

## `src/`: packages

A package is a folder. Its `.ioc` files share a namespace. The folder name is the lower-case form of the namespace
after `Ioc.`:

| You write | The compiler loads |
|---|---|
| `import Ioc.Container;` | `src/container/*.ioc` |
| `import Ioc.Net.Http;` | `src/net/http/*.ioc` |

Only packages you import (and the packages *they* import) are compiled, so programs stay small and builds stay fast.
The sources are embedded in the `ioc` binary when it is built, so one file is all a user needs. While working on the
library itself, `IOC_STD=<repo>/src ioc build ...` reads them from disk instead, with no rebuild.

Three folders are special and are not packages: `builtin/` (names the compiler knows natively: `string`, `List`,
`Console`, ...), `runtime/` (the C runtime and the Desktop renderer, linked into every program) and `cmd/` (future
home of the self-hosted compiler; see `SELF_HOSTING.md`).

## Planned packages

This is the target tree. A package appears in `src/` only when it has real code and tests.

| Package | Purpose | Status |
|---|---|---|
| `builtin` | native names | in (prelude) |
| `runtime` | C runtime, renderer | in |
| `container` | `Stack<T>`, `Queue<T>` | **written in Iocaste** |
| `strings`, `bytes`, `unicode` | text handling | next (needs string slicing, byte arrays) |
| `fmt`, `io`, `bufio`, `os` | formatting, streams, files, processes | next (needed for self-hosting) |
| `container/list`, `container/heap`, `Dictionary<K,V>` | more collections | next |
| `cmp`, `sort`, `math`, `random` | ordering and numbers | next |
| `time`, `context`, `sync` | clocks, cancellation, locks | after tasks mature |
| `encoding/json`, `encoding/base64`, `hash`, `crypto` | data formats and security | later |
| `compress`, `archive` | zip, gzip | later |
| `net`, `net/http`, `net/websocket` | sockets, HTTP server and client, WebSocket | later (API / WebSocket clusters) |
| `database/sql` | SQL access | later |
| `desktop`, `game`, `web` | windows and controls, 2D/3D game loop, WASM and DOM | later |
