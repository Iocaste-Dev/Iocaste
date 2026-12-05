//! Runs every program in ../test/run and compares its output with the `.out` file next to it.
use std::path::Path;
use std::process::Command;

fn have_cc() -> bool {
    ["cc", "gcc", "clang"].iter().any(|c| Command::new(c).arg("--version").output().map(|o| o.status.success()).unwrap_or(false))
}

#[test]
fn every_program_in_test_run_prints_its_golden_output() {
    if !have_cc() {
        return;
    }
    let dir = Path::new("../test/run");
    let mut names: Vec<_> = std::fs::read_dir(dir)
        .unwrap()
        .filter_map(|e| e.ok().map(|e| e.path()))
        .filter(|p| p.extension().map_or(false, |e| e == "ioc"))
        .collect();
    names.sort();
    assert!(!names.is_empty());
    let mut failures = Vec::new();
    for p in names {
        let want = std::fs::read_to_string(p.with_extension("out")).unwrap_or_else(|_| panic!("missing .out for {}", p.display()));
        let work = std::env::temp_dir().join(format!("iocaste-golden-{}-{}", std::process::id(), p.file_stem().unwrap().to_string_lossy()));
        std::fs::create_dir_all(&work).unwrap();
        let abs = std::fs::canonicalize(&p).unwrap();
        let o = Command::new(env!("CARGO_BIN_EXE_ioc")).arg("run").arg(&abs).current_dir(&work).output().unwrap();
        let _ = std::fs::remove_dir_all(&work);
        let out = String::from_utf8_lossy(&o.stdout).to_string();
        // `ioc run` prints a "built ..." line first
        let got: String = out.lines().filter(|l| !l.starts_with("built ")).map(|l| format!("{}\n", l)).collect();
        if !o.status.success() || got != want {
            failures.push(format!("{}:\n--- want\n{}--- got (exit {:?})\n{}{}", p.display(), want, o.status.code(), got, String::from_utf8_lossy(&o.stderr)));
        }
    }
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}
