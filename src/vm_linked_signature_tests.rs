use super::validate_linked;
use crate::metadata::{Instruction, Type};

#[test]
fn projections_and_shape_mismatches_preserve_first_error() {
    let mut module = crate::assemble(
        ".module Example\n.function Read(Int32 value) -> Int32\nldarg 0\nret\n.end",
    )
    .unwrap();
    module.format = 6;
    let mut shape = crate::assembler::parse_type("fn<Int32,Int64>").unwrap();
    module.functions[0].function_type = Some(shape.clone());
    assert_eq!(
        validate_linked(&module).unwrap_err().message,
        "invalid method function type or missing function constraint",
    );

    let invalid_projection = Type::Array(Box::new(Type::FunctionReturn(Box::new(Type::Int32))));
    module.functions[0]
        .body
        .insert(0, Instruction::LoadTypeToken(invalid_projection.clone()));
    let projection_error = "return-type projection requires a function-constrained operand";
    assert_eq!(
        validate_linked(&module).unwrap_err().message,
        projection_error
    );

    let Type::Function(signature) = &mut shape else {
        unreachable!()
    };
    signature.no_result = true;
    module.functions[0].function_type = Some(shape);
    assert_eq!(
        validate_linked(&module).unwrap_err().message,
        "no-result Function must return Void"
    );

    // Surface validation checks the dependent shape before linked signature validation.
    module.functions[0].locals.push(invalid_projection);
    assert_eq!(
        validate_linked(&module).unwrap_err().message,
        "no-result Function must return Void"
    );
}
