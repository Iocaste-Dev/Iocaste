# test/

Run-tests for the language and the standard library, in the style of Go's `test/` folder.

- `run/NAME.ioc` is a program; `run/NAME.out` is exactly what it must print (exit code 0).
- Run them all: `cargo test` (from the repository root), or one by hand: `ioc run test/run/NAME.ioc`.
- Standard-library packages (`src/<package>`) get their tests here too.
