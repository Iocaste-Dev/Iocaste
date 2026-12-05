//! End-to-end: Iocaste source -> C -> native program -> output.
use iocaste::{cgen, parser, sema};
use std::process::Command;

fn have_cc() -> bool {
    Command::new("cc").arg("--version").output().map(|o| o.status.success()).unwrap_or(false)
}

fn compile(src: &str) -> Result<String, String> {
    let ast = parser::parse(src).map_err(|d| d.message)?;
    let (errs, types) = sema::analyze_full(&[&ast]);
    if let Some(e) = errs.first() {
        return Err(format!("check: {}", e.diag.message));
    }
    cgen::generate(&[&ast], &types).map_err(|e| format!("cgen: {}", e[0].diag.message))
}

static COUNTER: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);

/// Returns (exit code, stdout, stderr).
fn run(src: &str) -> (i32, String, String) {
    run_with(src, false)
}

/// Same, but built with AddressSanitizer: any double free / use after free fails the run.
fn run_asan(src: &str) -> (i32, String, String) {
    run_with(src, true)
}

/// Built with ThreadSanitizer: a data race fails the run. Returns None when this machine cannot build with it.
fn run_tsan(src: &str) -> Option<(i32, String, String)> {
    let c = compile(src).expect("must compile");
    let n = COUNTER.fetch_add(1, std::sync::atomic::Ordering::SeqCst);
    let dir = std::env::temp_dir().join(format!("iocaste-tsan-{}-{}", std::process::id(), n));
    std::fs::create_dir_all(&dir).unwrap();
    let (cp, ep) = (dir.join("p.c"), dir.join("p"));
    std::fs::write(&cp, c).unwrap();
    let o = Command::new("cc").args(["-fsanitize=thread", "-O1", "-fwrapv", "-w", "-o"]).arg(&ep).arg(&cp).arg("-lm").arg("-pthread").output().unwrap();
    if !o.status.success() {
        let _ = std::fs::remove_dir_all(&dir);
        return None;
    }
    let r = Command::new(&ep).output().unwrap();
    let _ = std::fs::remove_dir_all(&dir);
    // some kernels refuse TSan's memory layout; that is not a race
    if String::from_utf8_lossy(&r.stderr).contains("unexpected memory mapping") {
        return None;
    }
    Some((r.status.code().unwrap_or(-1), String::from_utf8_lossy(&r.stdout).to_string(), String::from_utf8_lossy(&r.stderr).to_string()))
}

fn run_with(src: &str, asan: bool) -> (i32, String, String) {
    let c = compile(src).expect("must compile");
    let n = COUNTER.fetch_add(1, std::sync::atomic::Ordering::SeqCst);
    let dir = std::env::temp_dir().join(format!("iocaste-test-{}-{}", std::process::id(), n));
    std::fs::create_dir_all(&dir).unwrap();
    let cp = dir.join("p.c");
    let ep = dir.join("p");
    std::fs::write(&cp, c).unwrap();
    let sanitize: &[&str] = if asan { &["-fsanitize=address,undefined", "-g"] } else { &[] };
    let o = Command::new("cc").args(sanitize).args(["-O1", "-fwrapv", "-Wall", "-Werror", "-Wno-unused-function", "-Wno-unused-variable", "-Wno-unused-but-set-variable", "-Wno-return-type", "-Wno-unused-label", "-o"]).arg(&ep).arg(&cp).arg("-lm").arg("-pthread").output().unwrap();
    assert!(o.status.success(), "C compile failed:\n{}", String::from_utf8_lossy(&o.stderr));
    let r = Command::new(&ep).env("ASAN_OPTIONS", "detect_leaks=0").output().unwrap();
    let _ = std::fs::remove_dir_all(&dir);
    (
        r.status.code().unwrap_or(-1),
        String::from_utf8_lossy(&r.stdout).to_string(),
        String::from_utf8_lossy(&r.stderr).to_string(),
    )
}

fn program(body: &str, extra: &str) -> String {
    format!(
        "namespace T;\nimport Ioc.Console;\nimport Ioc.Math;\nimport Ioc.Desktop;\nimport Ioc.Collections;\npublic class P {{\n{}\n public static main(args: string[]): int {{ {} return 0; }}\n}}",
        extra, body
    )
}

#[test]
fn hello_world() {
    if !have_cc() { return; }
    let (code, out, _) = run(&program("Console.println(\"Hello, Iocaste!\");", ""));
    assert_eq!(code, 0);
    assert_eq!(out, "Hello, Iocaste!\n");
}

#[test]
fn exit_code_comes_from_main() {
    if !have_cc() { return; }
    let src = "namespace T;\npublic class P { public static main(): int { return 7; } }";
    assert_eq!(run(src).0, 7);
}

#[test]
fn arithmetic_and_strings() {
    if !have_cc() { return; }
    let (_, out, _) = run(&program(
        "Console.println($\"{1 + 2 * 3} {10 / 4} {10.0 / 4} {7 % 3} {-5 / 2} {\"a\" + 1 + true}\");",
        "",
    ));
    assert_eq!(out, "7 2 2.5 1 -2 a1true\n");
}

#[test]
fn loops_and_calls() {
    if !have_cc() { return; }
    let (_, out, _) = run(&program(
        "var t = 0; for (var i = 1; i <= 100; i++) { t += i; } Console.println($\"{t} {fact(10)}\");",
        "static fact(n: int): long { if (n <= 1) { return 1; } return n * fact(n - 1); }",
    ));
    assert_eq!(out, "5050 3628800\n");
}

#[test]
fn overloads_pick_the_right_method() {
    if !have_cc() { return; }
    let (_, out, _) = run(&program(
        "Console.println($\"{f(2)} {f(2.5)} {f(\"x\")}\");",
        "static f(a: int): string => \"int\"; static f(a: double): string => \"double\"; static f(a: string): string => \"string\";",
    ));
    assert_eq!(out, "int double string\n");
}

#[test]
fn string_methods() {
    if !have_cc() { return; }
    let (_, out, _) = run(&program(
        "let s = \"  Hi There \"; Console.println($\"[{s.trim()}] {s.trim().toUpper()} {s.contains(\"Th\")} {s.trim().length}\");",
        "",
    ));
    assert_eq!(out, "[Hi There] HI THERE true 8\n");
}

#[test]
fn integer_overflow_wraps() {
    if !have_cc() { return; }
    let (_, out, _) = run(&program("var x: int = 2147483647; x += 1; Console.println(x.toString());", ""));
    assert_eq!(out, "-2147483648\n");
}

#[test]
fn division_by_zero_is_a_panic_not_a_crash() {
    if !have_cc() { return; }
    let (code, _, err) = run(&program("var z = 0; Console.println((5 / z).toString());", ""));
    assert_eq!(code, 101);
    assert!(err.contains("division by zero"), "{}", err);
}

#[test]
fn args_are_available() {
    if !have_cc() { return; }
    let (_, out, _) = run(&program("Console.println($\"{args.length}\");", ""));
    assert_eq!(out, "0\n");
}

#[test]
fn unsupported_features_get_a_clear_error() {
    let e = compile("namespace T;\npublic class P { public static main(): int { var a = [1, 2]; return 0; } }").unwrap_err();
    assert!(e.contains("not supported by the C backend"), "{}", e);
}

#[test]
fn missing_main_is_reported() {
    let e = compile("namespace T;\npublic class P { static f(): int { return 0; } }").unwrap_err();
    assert!(e.contains("no entry point"), "{}", e);
}

// ------------------------------------------------------------------ objects (v0.0.7)

const RES: &str = "public class Res {
    public id: int;
    public constructor(id: int) { this.id = id; Console.println($\"make {id}\"); }
    destructor() { Console.println($\"free {id}\"); }
}
";

fn objects(body: &str, extra: &str) -> String {
    format!(
        "namespace T;\nimport Ioc.Console;\n{}\npublic class P {{\n{}\n public static main(args: string[]): int {{ {} return 0; }}\n}}",
        RES, extra, body
    )
}

#[test]
fn objects_example_runs_and_frees_everything_once() {
    if !have_cc() { return; }
    let src = std::fs::read_to_string("../examples/objects.ioc").unwrap();
    let (code, out, err) = run_asan(&src);
    assert_eq!(code, 0, "{}", err);
    assert_eq!(
        out,
        "Ana: 130 points, level 2\n  (freeing Ben)\nReds captain: Cy\nAna retires\n  (freeing Ana)\nend of main\n  (freeing Cy)\n"
    );
}

#[test]
fn locals_are_freed_in_reverse_order_at_scope_end() {
    if !have_cc() { return; }
    let (_, out, _) = run_asan(&objects("let a = new Res(1); let b = new Res(2); { let c = new Res(3); } Console.println(\"end\");", ""));
    assert_eq!(out, "make 1\nmake 2\nmake 3\nfree 3\nend\nfree 2\nfree 1\n");
}

#[test]
fn moved_values_are_freed_exactly_once_by_the_new_owner() {
    if !have_cc() { return; }
    let (_, out, _) = run_asan(&objects(
        "let a = new Res(1); take(a); Console.println(\"after\");",
        "static take(r: Res): void { Console.println(\"took\"); }",
    ));
    assert_eq!(out, "make 1\ntook\nfree 1\nafter\n");
}

#[test]
fn early_return_and_break_free_what_is_in_scope() {
    if !have_cc() { return; }
    let (_, out, _) = run_asan(&objects(
        "let a = new Res(1); Console.println($\"{f(true)}\"); var i = 0; while (i < 3) { let r = new Res(10 + i); i++; if (i == 2) { break; } }",
        "static f(early: bool): int { let x = new Res(5); if (early) { return 7; } return 8; }",
    ));
    assert_eq!(
        out,
        "make 1\nmake 5\nfree 5\n7\nmake 10\nfree 10\nmake 11\nfree 11\nfree 1\n"
    );
}

#[test]
fn returning_an_object_hands_it_to_the_caller() {
    if !have_cc() { return; }
    let (_, out, _) = run_asan(&objects(
        "let r = make(4); Console.println(\"got\");",
        "static make(id: int): Res { let x = new Res(id); return x; }",
    ));
    assert_eq!(out, "make 4\ngot\nfree 4\n");
}

#[test]
fn replacing_a_value_frees_the_old_one() {
    if !have_cc() { return; }
    let (_, out, _) = run_asan(&objects("var r = new Res(1); r = new Res(2); Console.println(\"end\");", ""));
    assert_eq!(out, "make 1\nmake 2\nfree 1\nend\nfree 2\n");
}

#[test]
fn a_discarded_result_is_freed() {
    if !have_cc() { return; }
    let (_, out, _) = run_asan(&objects("make(1); Console.println(\"end\");", "static make(id: int): Res { return new Res(id); }"));
    assert_eq!(out, "make 1\nfree 1\nend\n");
}

#[test]
fn fields_methods_properties_and_overloads() {
    if !have_cc() { return; }
    let src = "namespace T;
import Ioc.Console;
public class Acc {
    public total: int = 10;
    public Name: string { get; set; }
    public Double: int { get => total * 2; }
    public constructor() { Name = \"zero\"; }
    public constructor(start: int) { total = start; Name = \"s\"; }
    public add(n: int): ref Acc { total += n; return ref this; }
    public add(s: string): int => total + s.length;
}
public class P { public static main(): int {
    var a = new Acc(5); let b = new Acc();
    a.add(3).add(1); a.Name = \"x\" + a.Name;
    Console.println($\"{a.total} {a.Double} {a.Name} {b.total} {b.Name} {a.add(\"abc\")}\");
    return 0; } }";
    let (code, out, _) = run_asan(src);
    assert_eq!(code, 0);
    assert_eq!(out, "9 18 xs 10 zero 12\n");
}

#[test]
fn borrowed_objects_are_not_freed_by_the_borrower() {
    if !have_cc() { return; }
    let (_, out, _) = run_asan(&objects(
        "let a = new Res(1); look(ref a); look(ref a); Console.println(\"end\");",
        "static look(r: ref Res): void { Console.println($\"look {r.id}\"); }",
    ));
    assert_eq!(out, "make 1\nlook 1\nlook 1\nend\nfree 1\n");
}

#[test]
fn moving_out_of_a_field_is_refused_not_miscompiled() {
    let src = objects("let h = new Holder(new Res(1)); let r = h.item;", "").replace(
        "public class P {",
        "public class Holder { public item: Res; public constructor(i: Res) { item = i; } }\npublic class P {",
    );
    let e = compile(&src).unwrap_err();
    assert!(e.contains("moving an object out of a field"), "{}", e);
}

#[test]
fn returning_this_by_value_is_a_check_error() {
    let src = "namespace T;\npublic class A { public f(): A { return this; } }\npublic class P { public static main(): int { return 0; } }";
    let ast = parser::parse(src).unwrap();
    let errs = sema::analyze(&[&ast]);
    assert!(errs.iter().any(|e| e.diag.message.contains("cannot move `this`")), "{:?}", errs.iter().map(|e| &e.diag.message).collect::<Vec<_>>());
}

// ------------------------------------------------------------------ enums, match, Result / Option (v0.0.8)

#[test]
fn results_example() {
    if !have_cc() { return; }
    let src = std::fs::read_to_string("../examples/results.ioc").unwrap();
    let (code, out, err) = run_asan(&src);
    assert_eq!(code, 0, "{}", err);
    assert_eq!(
        out,
        "42: adult\nnothing was typed\n'abc' is not a number\n200 is not a believable age\nnext year: 42\n'x1' is not a number\n12.56636 12 0\nfirst even: 2, none: -1\n"
    );
}

fn plain(body: &str, extra: &str) -> String {
    program(body, extra)
}

#[test]
fn enum_variants_and_match_with_literals_and_guards() {
    if !have_cc() { return; }
    let (_, out, _) = run_asan(&plain(
        "Console.println($\"{name(Color.Red)} {name(Color.Rgb(1, 2, 3))} {kind(0)} {kind(7)} {kind(-4)} {word(\"hi\")} {word(\"yo\")}\");",
        "static name(c: Color): string { return match (c) { Red => \"red\", Rgb(r, g, b) => $\"rgb {r + g + b}\" }; }
         static kind(n: int): string { return match (n) { 0 => \"zero\", x if x > 0 => \"pos\", _ => \"neg\" }; }
         static word(s: string): string { return match (s) { \"hi\" => \"hello\", _ => \"?\" }; }",
    ).replace("public class P {", "public enum Color { Red, Rgb(r: int, g: int, b: int) }\npublic class P {"));
    assert_eq!(out, "red rgb 6 zero pos neg hello ?\n");
}

#[test]
fn option_wraps_plain_values_and_coalesce_unwraps() {
    if !have_cc() { return; }
    let (_, out, _) = run_asan(&plain(
        "let a = find(3); let b = find(-1); Console.println($\"{a ?? 0} {b ?? 99} {count(a)} {count(b)}\");",
        "static find(n: int): int? { if (n > 0) { return n * 2; } return None; }
         static count(o: int?): int { return match (o) { Some(v) => v, None => -1 }; }",
    ));
    assert_eq!(out, "6 99 6 -1\n");
}

#[test]
fn question_mark_returns_the_error_early() {
    if !have_cc() { return; }
    let (_, out, _) = run_asan(&plain(
        "Console.println(show(add(\"1\", \"2\"))); Console.println(show(add(\"1\", \"x\"))); Console.println(show(add(\"y\", \"2\")));",
        "static num(s: string): Result<int, string> { let n = int.tryParse(s) ?? return Err($\"bad {s}\"); return Ok(n); }
         static add(a: string, b: string): Result<int, string> { let x = num(a)?; let y = num(b)?; return Ok(x + y); }
         static show(r: Result<int, string>): string { return match (r) { Ok(v) => $\"ok {v}\", Err(e) => $\"err {e}\" }; }",
    ));
    assert_eq!(out, "ok 3\nerr bad x\nerr bad y\n");
}

#[test]
fn try_parse_checks_the_whole_text_and_the_range() {
    if !have_cc() { return; }
    let (_, out, _) = run_asan(&plain(
        "Console.println($\"{int.tryParse(\"12\") ?? -1} {int.tryParse(\"12x\") ?? -1} {int.tryParse(\"\") ?? -1} {int.tryParse(\"99999999999\") ?? -1} {long.tryParse(\"-5\") ?? 7} {double.tryParse(\"2.5\") ?? 0.0}\");",
        "",
    ));
    assert_eq!(out, "12 -1 -1 -1 -5 2.5\n");
}

#[test]
fn enums_inside_enums_and_nested_patterns() {
    if !have_cc() { return; }
    let (_, out, _) = run_asan(&plain(
        "Console.println($\"{f(Some(5))} {f(None)} {g(Ok(Some(2)))} {g(Ok(None))} {g(Err(\"e\"))}\");",
        "static f(o: int?): int { return match (o) { Some(5) => 50, Some(_) => 1, None => 0 }; }
         static g(r: Result<int?, string>): string { return match (r) { Ok(Some(v)) => $\"v{v}\", Ok(None) => \"none\", Err(e) => e }; }",
    ));
    assert_eq!(out, "50 0 v2 none e\n");
}

#[test]
fn match_as_a_statement_with_blocks() {
    if !have_cc() { return; }
    let (_, out, _) = run_asan(&plain(
        "var total = 0; for (var i = 0; i < 4; i++) { match (i % 3) { 0 => { total += 100; } 1 => total += 10, _ => { total += 1; } } } Console.println(total.toString());",
        "",
    ));
    assert_eq!(out, "211\n");
}

#[test]
fn objects_inside_enums_are_refused_for_now() {
    let src = "namespace T;\npublic class A { }\npublic enum E { X(a: A) }\npublic class P { public static main(): int { return 0; } }";
    let e = compile(src).unwrap_err();
    assert!(e.contains("not supported by the C backend"), "{}", e);
}

// ---------------------------------------------------------------- v0.0.9: inheritance

#[test]
fn shapes_example_dispatches_virtually() {
    if !have_cc() { return; }
    let src = std::fs::read_to_string("../examples/shapes.ioc").unwrap();
    let (code, out, err) = run_asan(&src);
    assert_eq!(code, 0, "{}", err);
    assert_eq!(out, "rect area=6\nsquare! rect area=16\ncircle area=12\ntotal 18\n  circle freed\n");
}

fn top(types: &str, body: &str) -> String {
    format!(
        "namespace T;\nimport Ioc.Console;\n{}\n{}\npublic class P {{\n public static main(args: string[]): int {{ {} return 0; }}\n}}",
        RES, types, body
    )
}

const ANIMALS: &str = "public class Animal {
    public id: int;
    public constructor(id: int) { this.id = id; Console.println($\"animal {id}\"); }
    public virtual speak(): string => \"...\";
    destructor() { Console.println($\"free animal {id}\"); }
}
public class Dog : Animal {
    public tag: Res;
    public constructor(id: int) { base(id); this.tag = new Res(id + 100); Console.println(\"dog\"); }
    public override speak(): string => \"woof\";
    destructor() { Console.println($\"free dog {id}\"); }
}
public class Cat : Animal {
    public constructor(id: int) { base(id); }
}
public class Holder {
    public pet: Animal;
    public constructor(pet: Animal) { this.pet = pet; }
}
";

#[test]
fn constructors_chain_base_first_and_destructors_run_derived_first() {
    if !have_cc() { return; }
    let (code, out, err) = run_asan(&top(ANIMALS, "var d = new Dog(1); Console.println(d.speak());"));
    assert_eq!(code, 0, "{}", err);
    assert_eq!(out, "animal 1\nmake 101\ndog\nwoof\nfree dog 1\nfree 101\nfree animal 1\n");
}

#[test]
fn an_object_stored_as_its_base_class_is_freed_as_the_real_class() {
    if !have_cc() { return; }
    let body = "var h = new Holder(new Dog(2)); var c = new Cat(3); var h2 = new Holder(c); Console.println(h.pet.speak()); Console.println(h2.pet.speak());";
    let (code, out, err) = run_asan(&top(ANIMALS, body));
    assert_eq!(code, 0, "{}", err);
    assert!(out.contains("woof\n...\n"), "{}", out);
    assert_eq!(out.matches("free animal 2").count(), 1, "{}", out);
    assert_eq!(out.matches("free dog 2").count(), 1, "{}", out);
    assert_eq!(out.matches("free 102").count(), 1, "{}", out);
    assert_eq!(out.matches("free animal 3").count(), 1, "{}", out);
}

#[test]
fn interface_typed_borrows_call_the_real_implementation() {
    if !have_cc() { return; }
    let extra = "public interface Talk { say(): string; }
public class A : Talk { public say(): string => \"a\"; }
public class B : Talk { public say(): string => \"b\"; }
public class Q { public static go(t: ref Talk): string => t.say(); }";
    let (code, out, err) = run_asan(&top(extra, "var a = new A(); var b = new B(); Console.println(Q.go(ref a) + Q.go(ref b));"));
    assert_eq!(code, 0, "{}", err);
    assert_eq!(out, "ab\n");
}

#[test]
fn inherited_fields_and_methods_are_reachable() {
    if !have_cc() { return; }
    let (code, out, _) = run(&top(ANIMALS, "var c = new Cat(7); Console.println($\"{c.id}\"); Console.println(c.speak());"));
    assert_eq!(code, 0);
    assert!(out.ends_with("7\n...\nfree animal 7\n"), "{}", out);
}

#[test]
fn abstract_classes_and_interfaces_cannot_be_created() {
    let e = compile("namespace T;\npublic abstract class A { }\npublic class P { public static main(): int { var a = new A(); return 0; } }").unwrap_err();
    assert!(e.to_lowercase().contains("abstract"), "{}", e);
}

// ---------------------------------------------------------------- v0.0.10: List<T>

#[test]
fn lists_own_and_free_their_elements() {
    if !have_cc() { return; }
    let src = std::fs::read_to_string("../examples/lists.ioc").unwrap();
    let (code, out, err) = run_asan(&src);
    assert_eq!(code, 0, "{}", err);
    assert_eq!(
        out,
        "count 10 sum 285 third 9 idx 16\nhas 49: true has 50: false\nfirst 100 count 9\na\nbb\nfree 2\nsee 1\nsee 3\nfree 1\nend\nfree 9\nfree 3\n"
    );
}

#[test]
fn typed_example_builds_and_runs() {
    if !have_cc() { return; }
    let src = std::fs::read_to_string("../examples/typed.ioc").unwrap();
    let (code, out, err) = run_asan(&src);
    assert_eq!(code, 0, "{}", err);
    assert_eq!(out, "circle: 12.56636\nshape: 12\ntotal 24.56636\nmove 1,2\nhalf = 5\n");
}

#[test]
fn list_of_base_class_frees_derived_objects_correctly() {
    if !have_cc() { return; }
    let body = "let l = new List<Animal>(); l.add(new Dog(1)); l.add(new Cat(2)); for (let a in l) { Console.println(a.speak()); }";
    let src = top(ANIMALS, body).replace("import Ioc.Console;", "import Ioc.Console;\nimport Ioc.Collections;");
    let (code, out, err) = run_asan(&src);
    assert_eq!(code, 0, "{}", err);
    assert_eq!(out.matches("free dog 1").count(), 1, "{}", out);
    assert_eq!(out.matches("free animal 1").count(), 1, "{}", out);
    assert_eq!(out.matches("free animal 2").count(), 1, "{}", out);
}

#[test]
fn list_index_out_of_range_stops_the_program() {
    if !have_cc() { return; }
    let src = program("let l = new List<int>(); l.add(1); Console.println($\"{l[5]}\");", "").replace("import Ioc.Math;", "import Ioc.Math;\nimport Ioc.Collections;");
    let (code, _, err) = run(&src);
    assert_ne!(code, 0);
    assert!(err.contains("index out of range"), "{}", err);
}

#[test]
fn for_in_over_the_program_arguments() {
    if !have_cc() { return; }
    let (code, out, _) = run(&program("var n = 0; for (let a in args) { n += 1; } Console.println($\"{n}\");", ""));
    assert_eq!(code, 0);
    assert_eq!(out, "0\n");
}

// ---------------------------------------------------------------- v0.0.11: generics

#[test]
fn generics_example_runs_and_frees_everything_once() {
    if !have_cc() { return; }
    let src = std::fs::read_to_string("../examples/generics.ioc").unwrap();
    let (code, out, err) = run_asan(&src);
    assert_eq!(code, 0, "{}", err);
    assert_eq!(out, "42 hi\n(a, 2)\nsize 2 top 2\nboxed 7\n42 9 x\nfree 7\nfree 1\nfree 2\n");
}

#[test]
fn each_type_argument_gets_its_own_copy() {
    if !have_cc() { return; }
    let types = "public class Cell<T> { public v: T; public constructor(v: T) { this.v = v; } public get(): ref T => ref v; }";
    let body = "let a = new Cell<int>(1); let b = new Cell<double>(2.5); let c = new Cell<bool>(true); Console.println($\"{a.get()} {b.get()} {c.get()}\");";
    let (code, out, err) = run_asan(&top(types, body));
    assert_eq!(code, 0, "{}", err);
    assert_eq!(out, "1 2.5 true\n");
}

#[test]
fn generic_class_can_hold_a_derived_object_through_its_base() {
    if !have_cc() { return; }
    let types = format!("{}\npublic class Slot<T> {{ public item: T; public constructor(item: T) {{ this.item = item; }} }}", ANIMALS);
    let body = "let s = new Slot<Animal>(new Dog(4)); Console.println(s.item.speak());";
    let (code, out, err) = run_asan(&top(&types, body));
    assert_eq!(code, 0, "{}", err);
    assert_eq!(out.matches("free dog 4").count(), 1, "{}", out);
    assert_eq!(out.matches("free animal 4").count(), 1, "{}", out);
}

#[test]
fn generic_method_infers_its_type_from_the_arguments() {
    if !have_cc() { return; }
    let types = "public class U { public static pick<T>(a: T, b: T, first: bool): T { if (first) { return a; } return b; } }";
    let body = "let s = U.pick(\"p\", \"q\", true); Console.println($\"{U.pick(1, 2, false)} {s} {U.pick(1.5, 2.5, true)}\");";
    let (code, out, err) = run_asan(&top(types, body));
    assert_eq!(code, 0, "{}", err);
    assert_eq!(out, "2 p 1.5\n");
}

// ---------------------------------------------------------------- v0.0.12: shared<T>

#[test]
fn shared_object_is_freed_once_after_the_last_handle() {
    if !have_cc() { return; }
    let src = std::fs::read_to_string("../examples/shared.ioc").unwrap();
    let (code, out, err) = run_asan(&src);
    assert_eq!(code, 0, "{}", err);
    assert_eq!(out, "Ben 5 hi Ben\nteam Ben\nBen\nBen\nend\nfree Ben\n");
}

#[test]
fn shared_object_survives_while_one_handle_is_left() {
    if !have_cc() { return; }
    let types = "public class Keep { public a: shared<Res>; public constructor(a: shared<Res>) { this.a = a; } }";
    let body = "let first = new shared<Res>(5); let k = new Keep(first.clone()); Console.println(\"made\"); { let x = k.a.clone(); Console.println($\"{x.id}\"); } Console.println(\"after\");";
    let (code, out, err) = run_asan(&top(types, body));
    assert_eq!(code, 0, "{}", err);
    assert_eq!(out, "make 5\nmade\n5\nafter\nfree 5\n");
}

#[test]
fn moving_a_shared_handle_into_a_function_does_not_free_the_object_early() {
    if !have_cc() { return; }
    let types = "public class Use { public static eat(h: shared<Res>): int { return h.id; } }";
    let body = "let a = new shared<Res>(8); let n = Use.eat(a.clone()); Console.println($\"{n}\"); Console.println(\"still\"); Console.println($\"{a.id}\");";
    let (code, out, err) = run_asan(&top(types, body));
    assert_eq!(code, 0, "{}", err);
    assert_eq!(out, "make 8\n8\nstill\n8\nfree 8\n");
}

#[test]
fn method_call_on_a_temporary_object_is_refused_not_leaked() {
    let e = compile(&top("", "Console.println(new Res(1).id.toString());")).unwrap_err();
    assert!(e.contains("temporary"), "{}", e);
}

// ---------------------------------------------------------------- v0.0.13: spawn and Channel<T>

#[test]
fn tasks_example_runs_clean() {
    if !have_cc() { return; }
    let src = std::fs::read_to_string("../examples/tasks.ioc").unwrap();
    let (code, out, err) = run_asan(&src);
    assert_eq!(code, 0, "{}", err);
    assert_eq!(out, "received 4000 numbers, sum 7998000\none\ntwo\nthree\nhits 100\n");
}

#[test]
fn tasks_example_has_no_data_races() {
    if !have_cc() { return; }
    let src = std::fs::read_to_string("../examples/tasks.ioc").unwrap();
    if let Some((code, out, err)) = run_tsan(&src) {
        assert_eq!(code, 0, "{}", err);
        assert!(!err.contains("data race"), "{}", err);
        assert!(out.starts_with("received 4000 numbers"), "{}", out);
    }
}

#[test]
fn hello_example_builds_and_runs() {
    if !have_cc() { return; }
    let src = std::fs::read_to_string("../examples/hello.ioc").unwrap();
    let (code, out, err) = run_asan(&src);
    assert_eq!(code, 0, "{}", err);
    assert_eq!(out, "Hello, World! Welcome to Iocaste.\nAna: 10\ngot 0\ngot 1\ngot 2\nAge: 42\nAna retired.\n");
}

#[test]
fn a_spawned_task_is_joined_before_the_scope_ends() {
    if !have_cc() { return; }
    // never joined by hand: leaving the scope must wait for the task, so the counter is complete and still alive
    let types = "public class Cnt { public n: int; public constructor() { this.n = 0; } destructor() { Console.println($\"cnt {n}\"); } }";
    let body = "{ var c = new Cnt(); spawn { for (var i = 0; i < 50000; i++) { c.n += 1; } }; } Console.println(\"after\");";
    let (code, out, err) = run_asan(&top(types, body));
    assert_eq!(code, 0, "{}", err);
    assert_eq!(out, "cnt 50000\nafter\n");
}

#[test]
fn redeclaring_a_borrowed_name_inside_a_spawn_block_is_refused() {
    let e = compile(&top("", "var n = 1; spawn { var n = 2; n += 1; }; Console.println($\"{n}\");")).unwrap_err();
    assert!(e.contains("another name"), "{}", e);
}

#[test]
fn channel_of_text_works_across_a_task() {
    if !have_cc() { return; }
    let body = "let c = new Channel<string>(); spawn { c.send(\"a\"); c.send(\"b\"); c.close(); }; var s = \"\"; for (let x in c) { s = s + x; } Console.println(s);";
    let (code, out, err) = run_asan(&top("", body));
    assert_eq!(code, 0, "{}", err);
    assert_eq!(out, "ab\n");
}

#[test]
fn recv_returns_none_after_close() {
    if !have_cc() { return; }
    let body = "let c = new Channel<int>(); c.send(4); c.close(); match (c.recv()) { Some(v) => Console.println($\"{v}\"), None => Console.println(\"none\"), } match (c.recv()) { Some(v) => Console.println($\"{v}\"), None => Console.println(\"none\"), }";
    let (code, out, err) = run_asan(&top("", body));
    assert_eq!(code, 0, "{}", err);
    assert_eq!(out, "4\nnone\n");
}

// ---------------------------------------------------------------- v0.2.0: Desktop renderer

fn desk(body: &str) -> String {
    top("", body).replace("import Ioc.Console;", "import Ioc.Console;\nimport Ioc.Desktop;")
}

#[test]
fn canvas_draws_exact_pixels() {
    if !have_cc() { return; }
    let body = "let c = new Canvas(20, 10); c.clear(0x102030); c.fillRect(2, 2, 4, 3, 0xFF0000); c.setPixel(19, 9, 0x00FF00); \
        Console.println($\"{c.getPixel(0, 0)} {c.getPixel(2, 2)} {c.getPixel(5, 4)} {c.getPixel(6, 4)} {c.getPixel(19, 9)} {c.getPixel(-1, 0)} {c.width}x{c.height}\");";
    let (code, out, err) = run_asan(&desk(body));
    assert_eq!(code, 0, "{}", err);
    // 0x102030 = 1056816, 0xFF0000 = 16711680, 0x00FF00 = 65280
    assert_eq!(out, "1056816 16711680 16711680 1056816 65280 0 20x10\n");
}

#[test]
fn drawing_outside_the_canvas_is_clipped_not_a_crash() {
    if !have_cc() { return; }
    let body = "let c = new Canvas(16, 16); c.fillRect(-50, -50, 500, 500, 0xAAAAAA); c.drawLine(-100, -100, 200, 200, 0x111111); c.fillCircle(8, 8, 400, 0x222222); c.drawCircle(-5, -5, 30, 0x333333); c.drawText(-30, 4, \"clipped text\", 0xFFFFFF, 3); c.drawText(10, 10, \"edge\", 0xFFFFFF, 2); c.drawRect(3, 3, -4, 5, 0x1); Console.println(\"ok\");";
    let (code, out, err) = run_asan(&desk(body));
    assert_eq!(code, 0, "{}", err);
    assert_eq!(out, "ok\n");
}

#[test]
fn text_is_drawn_and_measured() {
    if !have_cc() { return; }
    let body = "let c = new Canvas(80, 20); c.drawText(0, 0, \"MM\", 0xFFFFFF, 1); var lit = 0; for (var y = 0; y < 20; y++) { for (var x = 0; x < 80; x++) { if (c.getPixel(x, y) != 0) { lit += 1; } } } Console.println($\"{c.textWidth(\\\"abc\\\", 2)} {lit > 20} {c.getPixel(70, 10)}\");";
    let (code, out, err) = run_asan(&desk(&body.replace("\\\"abc\\\"", "\"abc\"")));
    assert_eq!(code, 0, "{}", err);
    assert_eq!(out, "48 true 0\n");
}

#[test]
fn saved_png_has_a_valid_header_and_size() {
    if !have_cc() { return; }
    let path = std::env::temp_dir().join(format!("iocaste-canvas-{}.png", std::process::id()));
    let body = format!("let c = new Canvas(37, 11); c.clear(Canvas.rgb(1, 2, 3)); Console.println($\"{{c.saveImage(\\\"{}\\\")}}\");", path.display()).replace("\\\"", "\"");
    let (code, out, err) = run_asan(&desk(&body));
    assert_eq!(code, 0, "{}", err);
    assert_eq!(out, "true\n");
    let b = std::fs::read(&path).unwrap();
    let _ = std::fs::remove_file(&path);
    assert_eq!(&b[..8], &[137, 80, 78, 71, 13, 10, 26, 10]);
    assert_eq!(&b[12..16], b"IHDR");
    assert_eq!(u32::from_be_bytes([b[16], b[17], b[18], b[19]]), 37);
    assert_eq!(u32::from_be_bytes([b[20], b[21], b[22], b[23]]), 11);
    assert_eq!(&b[b.len() - 8..b.len() - 4], b"IEND");
}

#[test]
fn saving_to_a_bad_path_returns_false() {
    if !have_cc() { return; }
    let (code, out, _) = run(&desk("let c = new Canvas(4, 4); Console.println($\"{c.saveImage(\"/no/such/dir/x.png\")}\");"));
    assert_eq!(code, 0);
    assert_eq!(out, "false\n");
}

#[test]
fn programs_without_a_canvas_do_not_carry_the_renderer() {
    let c = compile(&program("Console.println(\"x\");", "")).unwrap();
    assert!(!c.contains("ioc_cv_init"));
    assert!(c.len() < 40_000);
}
