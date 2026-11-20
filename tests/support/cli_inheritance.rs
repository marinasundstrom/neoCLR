pub const CONTRACTS: &[u8] = include_bytes!("../fixtures/cli-inheritance/Contracts.dll");
pub fn images() -> [(&'static [u8], &'static str); 2] {
    [
        (CONTRACTS, "Example"),
        (
            include_bytes!("../fixtures/cli-inheritance/RavenInheritance.dll"),
            "Example.InheritedSelfContracts",
        ),
    ]
}
pub fn with_implementation(image: &[u8], namespace: &str) -> neoclr::Module {
    let mut module = super::self_fixture::with_direct_implementation(image, namespace);
    let derived = format!("{namespace}.Derived");
    let inherited = module.types.iter().find(|t| t.name == derived).unwrap();
    assert_eq!(inherited.implements.len(), 2);
    // Implement only the diamond leaf. Factory's Self methods must be required
    // transitively, without duplicating their declaration on the derived interface.
    module
        .types
        .iter_mut()
        .find(|t| t.name == "Count")
        .unwrap()
        .implements = vec![neoclr::metadata::Type::Named(derived)];
    module
}
