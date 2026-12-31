#![allow(dead_code)] // Each integration-test crate uses a subset of this shared fixture.
use neoclr::{Module, metadata_container};
pub const CONTRACTS: &[u8] = include_bytes!("../fixtures/cli-self/Contracts.dll");
pub fn with_implementation(image: &[u8], namespace: &str) -> Module {
    let factory = format!("{namespace}.Factory");
    let source = format!(
        r#"
.module Host
.entry Main
.interface {factory}
.method static Create() -> Self
.end
.method instance Copy(Self value) -> Self
.end
.method instance Many(arrayref<Self> values) -> arrayref<Self>
.end
.end
.type Count
.implements {factory}
.field Value Int32
.method static Create() -> Count
ldc.i4 42
newobj Count
ret
.end
.method instance Copy(Count value) -> Count
ldarg value
ret
.end
.method instance Many(arrayref<Count> values) -> arrayref<Count>
ldarg values
ret
.end
.end
.function {namespace}.Answer() -> Int32
ldc.i4 42
ret
.end
.function Make<T>() -> T
.constraint T {factory}
callself T = {factory}::Create()
ret
.end
.function Main() -> Int32
call {namespace}.Answer()
ldc.i4 42
ceq
brfalse bad
call Make<Count>()
ldfld Count::Value
ret
bad:
ldc.i4 0
ret
.end
"#
    );
    let host = neoclr::assemble(&source).unwrap();
    let mut module = metadata_container::decode(image).unwrap();
    module
        .types
        .extend(host.types.into_iter().filter(|t| t.name == "Count"));
    module
        .functions
        .extend(host.functions.into_iter().filter(|f| {
            !f.name.starts_with(&format!("{factory}.")) && f.name != format!("{namespace}.Answer")
        }));
    for ty in &mut module.types {
        ty.definition = None;
    }
    for function in &mut module.functions {
        function.definition = None;
    }
    module.entry = "Main".into();
    module
}

// Remove the generic helper completely so native selection cannot accidentally
// succeed merely because an unrelated generic declaration triggers expansion.
pub fn with_direct_implementation(image: &[u8], namespace: &str) -> Module {
    use neoclr::metadata::{Instruction, Type};
    let mut module = with_implementation(image, namespace);
    module.functions.retain(|f| f.name != "Make");
    for function in &mut module.functions {
        for op in &mut function.body {
            if matches!(op, Instruction::Call(target) if target.name == "Make") {
                *op = Instruction::CallSelf {
                    borrowed: false,
                    self_type: Type::Named("Count".into()),
                    target: neoclr::assembler::parse_function_ref(&format!(
                        "{namespace}.Factory::Create()"
                    ))
                    .unwrap(),
                };
            }
        }
    }
    assert!(
        module
            .functions
            .iter()
            .all(|f| f.generic_parameters.is_empty())
    );
    assert!(module.types.iter().all(|t| t.generic_parameters.is_empty()));
    module
}
