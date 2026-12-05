//! The standard library: Iocaste source files under `src/`, one folder per package (like Go).
//!
//! `import Ioc.Container;` loads `src/container/*.ioc`; `import Ioc.Net.Http;` loads `src/net/http/*.ioc`.
//! The files are embedded in the `ioc` binary. Set `IOC_STD=<path to a checkout's src folder>` to read them
//! from disk instead (for working on the library itself without rebuilding `ioc`).

include!(concat!(env!("OUT_DIR"), "/std_embed.rs"));

use std::path::Path;

/// The package folder an import refers to, e.g. `Ioc.Net.Http` -> `net/http`. `None` for non-std imports.
pub fn dir_for_import(path: &[String]) -> Option<String> {
    if path.len() < 2 || path[0] != "Ioc" {
        return None;
    }
    Some(path[1..].iter().map(|s| s.to_lowercase()).collect::<Vec<_>>().join("/"))
}

/// All `.ioc` files of a package folder as (virtual path, source). Empty if there is no such package.
pub fn package_files(dir: &str) -> Vec<(String, String)> {
    if let Ok(root) = std::env::var("IOC_STD") {
        if !root.is_empty() {
            let d = Path::new(&root).join(dir);
            let mut v: Vec<(String, String)> = Vec::new();
            if let Ok(rd) = std::fs::read_dir(&d) {
                let mut paths: Vec<_> = rd.filter_map(|e| e.ok().map(|e| e.path())).collect();
                paths.sort();
                for p in paths {
                    if p.extension().map_or(false, |e| e == "ioc") {
                        if let Ok(s) = std::fs::read_to_string(&p) {
                            v.push((format!("<std>/{}/{}", dir, p.file_name().unwrap().to_string_lossy()), s));
                        }
                    }
                }
            }
            return v;
        }
    }
    let prefix = format!("{}/", dir);
    STD.iter()
        .filter(|(p, _)| p.starts_with(&prefix) && !p[prefix.len()..].contains('/'))
        .map(|(p, s)| (format!("<std>/{}", p), s.to_string()))
        .collect()
}

pub fn is_std_path(p: &str) -> bool {
    p.starts_with("<std>/")
}

/// Every package folder that has files (for `ioc std`).
pub fn all_packages() -> Vec<String> {
    let mut v: Vec<String> = STD
        .iter()
        .filter_map(|(p, _)| p.rfind('/').map(|i| p[..i].to_string()))
        .collect();
    v.sort();
    v.dedup();
    v
}
