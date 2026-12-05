//! Self-hosting cross-check: the lexer written in Iocaste (src/cmd/ioc/lexer.ioc) must print
//! exactly what the Rust lexer prints, for every .ioc file in the repository.
use std::path::{Path, PathBuf};
use std::process::Command;

fn have_cc() -> bool {
    ["cc", "gcc", "clang"].iter().any(|c| Command::new(c).arg("--version").output().map(|o| o.status.success()).unwrap_or(false))
}

fn collect(dir: &Path, out: &mut Vec<PathBuf>) {
    for e in std::fs::read_dir(dir).unwrap().flatten() {
        let p = e.path();
        if p.is_dir() {
            collect(&p, out);
        } else if p.extension().map_or(false, |x| x == "ioc") {
            out.push(p);
        }
    }
}

#[test]
fn iocaste_lexer_matches_rust_lexer_on_every_repo_file() {
    if !have_cc() {
        return;
    }
    let work = std::env::temp_dir().join(format!("iocaste-selfhost-{}", std::process::id()));
    std::fs::create_dir_all(&work).unwrap();
    let src = std::fs::canonicalize("../src/cmd/ioc/lexer.ioc").unwrap();
    let b = Command::new(env!("CARGO_BIN_EXE_ioc")).arg("build").arg(&src).current_dir(&work).output().unwrap();
    assert!(b.status.success(), "{}", String::from_utf8_lossy(&b.stderr));
    let exe = work.join("build/lexer");
    let mut files = Vec::new();
    for d in ["../examples", "../src", "../test"] {
        collect(Path::new(d), &mut files);
    }
    assert!(files.len() > 10);
    let mut bad = Vec::new();
    for f in files {
        let f = std::fs::canonicalize(f).unwrap();
        let mine = Command::new(&exe).arg(&f).output().unwrap();
        let rust = Command::new(env!("CARGO_BIN_EXE_ioc")).args(["tokens", "--canon"]).arg(&f).output().unwrap();
        if mine.stdout != rust.stdout {
            bad.push(f.display().to_string());
        }
    }
    let _ = std::fs::remove_dir_all(&work);
    assert!(bad.is_empty(), "differs from the Rust lexer on: {bad:?}");
}
