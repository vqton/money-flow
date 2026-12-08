use std::collections::{HashMap, HashSet, VecDeque};
use std::process::Command;

use serde_json::Value;

#[test]
fn domain_and_app_do_not_depend_on_forbidden_io_crates() {
    let manifest_dir = env!("CARGO_MANIFEST_DIR");
    let root_manifest = std::path::Path::new(manifest_dir)
        .join("..")
        .join("..")
        .join("Cargo.toml");
    let output = Command::new(env!("CARGO"))
        .arg("metadata")
        .arg("--format-version")
        .arg("1")
        .arg("--offline")
        .arg("--locked")
        .arg("--filter-platform")
        .arg("x86_64-pc-windows-msvc")
        .arg("--manifest-path")
        .arg(&root_manifest)
        .output()
        .expect("run cargo metadata");
    assert!(
        output.status.success(),
        "cargo metadata failed: {}",
        String::from_utf8_lossy(&output.stderr)
    );

    let meta: Value = serde_json::from_slice(&output.stdout).expect("parse metadata json");
    let packages = meta["packages"].as_array().expect("packages array");
    let mut id_to_name: HashMap<String, String> = HashMap::new();
    for pkg in packages {
        if let (Some(id), Some(name)) = (pkg["id"].as_str(), pkg["name"].as_str()) {
            id_to_name.insert(id.to_owned(), name.to_owned());
        }
    }

    let nodes = meta["resolve"]["nodes"].as_array().expect("resolve nodes");
    let mut adj: HashMap<String, Vec<String>> = HashMap::new();
    for node in nodes {
        if let Some(id) = node["id"].as_str() {
            let deps = node["deps"]
                .as_array()
                .map(|arr| {
                    arr.iter()
                        .filter_map(|d| d["pkg"].as_str().map(str::to_owned))
                        .collect::<Vec<_>>()
                })
                .unwrap_or_default();
            adj.insert(id.to_owned(), deps);
        }
    }

    let forbidden = ["axum", "rusqlite", "tokio", "sqlx"];
    for target in ["domain", "app"] {
        let root_id = id_to_name
            .iter()
            .find(|(_, name)| name.as_str() == target)
            .map(|(id, _)| id.clone())
            .expect("workspace crate present");

        let mut visited: HashSet<String> = HashSet::new();
        let mut queue: VecDeque<String> = VecDeque::from([root_id]);
        while let Some(curr) = queue.pop_front() {
            if !visited.insert(curr.clone()) {
                continue;
            }
            if let Some(name) = id_to_name.get(&curr) {
                assert!(
                    !forbidden.contains(&name.as_str()),
                    "layering violation: '{target}' depends on forbidden crate '{name}'"
                );
            }
            if let Some(nexts) = adj.get(&curr) {
                for n in nexts {
                    queue.push_back(n.clone());
                }
            }
        }
    }
}
