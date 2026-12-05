// Embeds the Iocaste standard library (../src/**/*.ioc, except `builtin`) into the `ioc` binary,
// so a single executable carries everything it needs. Uses only the standard library.
use std::fs;
use std::path::{Path, PathBuf};

fn walk(dir: &Path, root: &Path, out: &mut Vec<(String, PathBuf)>) {
    let Ok(rd) = fs::read_dir(dir) else { return };
    let mut entries: Vec<PathBuf> = rd.filter_map(|e| e.ok().map(|e| e.path())).collect();
    entries.sort();
    for p in entries {
        if p.is_dir() {
            if p.file_name().map_or(false, |n| n == "builtin" || n == "runtime" || n == "cmd") {
                continue;
            }
            walk(&p, root, out);
        } else if p.extension().map_or(false, |e| e == "ioc") {
            let rel = p.strip_prefix(root).unwrap().to_string_lossy().replace('\\', "/");
            out.push((rel, p));
        }
    }
}

fn main() {
    let manifest = PathBuf::from(std::env::var("CARGO_MANIFEST_DIR").unwrap());
    let src = manifest.join("..").join("src");
    println!("cargo:rerun-if-changed={}", src.display());
    let mut files = Vec::new();
    walk(&src, &src, &mut files);
    let mut code = String::from("pub static STD: &[(&str, &str)] = &[\n");
    for (rel, path) in &files {
        let abs = path.canonicalize().unwrap();
        code.push_str(&format!("    ({:?}, include_str!({:?})),\n", rel, abs.to_string_lossy()));
    }
    code.push_str("];\n");
    let out = PathBuf::from(std::env::var("OUT_DIR").unwrap()).join("std_embed.rs");
    fs::write(out, code).unwrap();
}
