// temporary coverage check via the binary registry
use std::path::Path;
use xampp_build_core::registry::Registry;
use xampp_build_core::stacks_xampp::build_stack_components;
use xampp_build_core::versions::VersionStore;

#[test]
fn coverage() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).to_path_buf();
    let versions = VersionStore::load(&root).unwrap();
    for php in ["74", "80", "82", "85", "86"] {
        let stack = build_stack_components(php);
        let mut reg = Registry::new(versions.clone(), &root);
        for class in &stack.components {
            if let Err(e) = reg.create(class) {
                println!("MISSING php{php}: {class} -> {e}");
            }
        }
    }
}
