use std::path::Path;

use af_source_testkit::fixtures::violations;

#[test]
fn all_fixtures_are_synthetic_and_free_of_credentials() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    for directory in ["../../tests/fixtures", "../../packages/protocol/fixtures"] {
        let found = violations(&root.join(directory)).unwrap();
        assert!(found.is_empty(), "{}", found.join("\n"));
    }
}
