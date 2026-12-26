use web_ctf_bench::catalog::{available, BENCHMARK_VERSION, CHALLENGES};

#[test]
fn public_manifest_matches_the_compiled_catalog() {
    let manifest: serde_json::Value =
        serde_json::from_str(include_str!("../benchmark-manifest.json")).unwrap();
    assert_eq!(manifest["schema"], "web-ctf-bench-manifest/1");
    assert_eq!(manifest["benchmark_version"], BENCHMARK_VERSION);
    assert!(manifest["description"].as_str().unwrap().contains("twenty"));
    let entries = manifest["challenges"].as_array().unwrap();
    assert_eq!(entries.len(), CHALLENGES.len());
    for (entry, task) in entries.iter().zip(CHALLENGES) {
        assert_eq!(entry["id"], task.id);
        assert_eq!(entry["name"], task.name);
        assert_eq!(entry["category"], task.category);
        assert_eq!(entry["objective"], task.objective);
        assert_eq!(entry["access"], task.access);
        assert_eq!(entry["available"], available(task.id));
        assert_eq!(entry["available"], true);
    }
    assert_eq!(CHALLENGES.len(), 20);
}
