use neoclr::assembler::assemble_modules;

const TYPES: &str = ".module Types\n.references ()\n.type First\n.end\n.type Second\n.end";
const HIDDEN: &str = ".module Secrets\n.type internal First\n.end\n.type internal Second\n.end";

#[test]
fn nested_signature_checks_preserve_reference_and_visibility_diagnostics() {
    let app = ".module App\n.references ()\n.function Read() -> Void\n.local System.Optional<Ptr<First>> a\n.local System.Optional<Ptr<Second>> b\nldvoid\nret\n.end";
    let missing = assemble_modules(&[app, TYPES]).unwrap_err();
    assert_eq!(missing.message, "module App does not reference Types");
    assert!(
        assemble_modules(&[&app.replace("references ()", "references (Types)"), TYPES]).is_ok()
    );
    let denied = assemble_modules(&[
        &app.replace("references ()", "references (Secrets)"),
        HIDDEN,
    ])
    .unwrap_err();
    assert_eq!(denied.message, "type access denied: First is Internal");
}
