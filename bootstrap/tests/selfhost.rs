//! Self-hosting cross-check. The lexer and parser written in Iocaste (src/cmd/ioc/*.ioc, built into `ioc1`)
//! must behave exactly like the Rust ones in bootstrap/:
//!   * `ioc1 tokens f`  ==  `ioc tokens --canon f`
//!   * `ioc1 parse f`   ==  `ioc parse f`   (`ok`, or `error line:col message`)
//! on every .ioc file in the repository, and on thousands of broken variants of them
//! (each line deleted, characters deleted and inserted), so errors agree too.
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

fn run(exe: &Path, args: &[&str], file: &Path) -> String {
    let o = Command::new(exe).args(args).arg(file).output().unwrap();
    String::from_utf8_lossy(&o.stdout).to_string() + &String::from_utf8_lossy(&o.stderr)
}

#[test]
fn iocaste_lexer_and_parser_match_the_rust_ones() {
    if !have_cc() {
        return;
    }
    let work = std::env::temp_dir().join(format!("iocaste-selfhost-{}", std::process::id()));
    std::fs::create_dir_all(&work).unwrap();
    let ioc = Path::new(env!("CARGO_BIN_EXE_ioc"));
    let dir = std::fs::canonicalize("../src/cmd/ioc").unwrap();
    let b = Command::new(ioc)
        .arg("build")
        .args(["ioc1.ioc", "lexer.ioc", "parser.ioc"].map(|n| dir.join(n)))
        .current_dir(&work)
        .output()
        .unwrap();
    assert!(b.status.success(), "{}", String::from_utf8_lossy(&b.stderr));
    let ioc1 = work.join("build/ioc1");

    let mut files = Vec::new();
    for d in ["../examples", "../src", "../test"] {
        collect(Path::new(d), &mut files);
    }
    assert!(files.len() > 10);
    let mut bad = Vec::new();
    let mut checked = 0;
    let tmp = work.join("m.ioc");
    for f in &files {
        let f = std::fs::canonicalize(f).unwrap();
        if run(&ioc1, &["tokens"], &f) != run(ioc, &["tokens", "--canon"], &f) {
            bad.push(format!("tokens {}", f.display()));
        }
        if run(&ioc1, &["parse"], &f) != run(ioc, &["parse"], &f) {
            bad.push(format!("parse {}", f.display()));
        }
        let src = std::fs::read_to_string(&f).unwrap();
        let lines: Vec<&str> = src.split('\n').collect();
        let mut mutants: Vec<String> = Vec::new();
        for i in 0..lines.len() {
            let mut l = lines.clone();
            l.remove(i);
            mutants.push(l.join("\n"));
        }
        let chars: Vec<char> = src.chars().collect();
        let marks = [';', '{', ')', '(', ',', ':', '=', '.', '<', '"', '?'];
        for k in (0..chars.len()).step_by(41) {
            let mut c = chars.clone();
            c.remove(k);
            mutants.push(c.into_iter().collect());
            let mut c = chars.clone();
            c.insert(k, marks[(k / 41) % marks.len()]);
            mutants.push(c.into_iter().collect());
        }
        for m in mutants {
            std::fs::write(&tmp, &m).unwrap();
            checked += 1;
            if run(&ioc1, &["parse"], &tmp) != run(ioc, &["parse"], &tmp) {
                bad.push(format!("mutant of {}:\n{}", f.display(), m.lines().take(0).collect::<String>()));
                std::fs::write(work.join(format!("bad{}.ioc", bad.len())), &m).unwrap();
                break;
            }
        }
    }
    let _ = std::fs::remove_dir_all(&work);
    assert!(checked > 1000);
    assert!(bad.is_empty(), "Iocaste lexer/parser differ from the Rust ones: {bad:?}");
}
