//! Checked enum conversion plans, using ordinary exact boxing and numeric IL.
use crate::{
    Fault, Module, Value,
    metadata::{Function, Instruction as Op, Type},
};

fn validate(module: &Module, service: &Function, ty: &Type, create: bool) -> Result<(), Fault> {
    if !matches!(crate::native::bind_in(module, service)?, crate::native::Binding::ReflectionEnum(mode) if mode == create)
        || service.impl_flags != 0x1000
        || !service.body.is_empty()
        || !service.locals.is_empty()
        || service.pinvoke.is_some()
        || service.is_virtual
        || service.is_abstract
        || service.is_override
        || service.receiver_byref
        || service.receiver_readonly
        || !service.generic_parameters.is_empty()
        || !service.generic_arguments.is_empty()
        || !service.generic_constraints.is_empty()
        || !service.interface_implementations.is_empty()
        || !service.out_parameters.is_empty()
        || !service.out_when_true.is_empty()
        || !service.readonly_parameters.is_empty()
    {
        return Err(Fault::new("invalid enum conversion service contract"));
    }
    if module
        .type_definition(ty)
        .and_then(|t| t.enum_info.as_ref())
        .is_none_or(|e| e.underlying != Type::Int32)
    {
        return Err(Fault::new("enum conversion requires an Int32-backed enum"));
    }
    Ok(())
}

pub(crate) fn plan(
    module: &Module,
    service: &Function,
    ty: &Type,
    create: bool,
) -> Result<Function, Fault> {
    validate(module, service, ty, create)?;
    let mut adapter = service.clone();
    adapter.impl_flags = 0;
    adapter.body = if create {
        vec![
            Op::Arg(1),
            Op::New(ty.clone()),
            Op::BoxValue(ty.clone()),
            Op::Return,
        ]
    } else {
        vec![
            Op::Arg(0),
            Op::UnboxAny(ty.clone()),
            Op::ConvertInt32,
            Op::Return,
        ]
    };
    Ok(adapter)
}

fn target(module: &Module, args: &[Value], create: bool) -> Result<Type, Fault> {
    let Some(Value::ObjectReference(object)) = args.first() else {
        return Err(Fault::new("enum conversion requires a non-null object"));
    };
    let ty = if create {
        if crate::reflection_source::name(module, &object.concrete_type())
            != Some("System.Introspection.RuntimeNominalTypeInfo")
        {
            return Err(Fault::new("enum construction requires runtime TypeInfo"));
        }
        let Value::Object { fields, .. } = object.reference.read()? else {
            return Err(Fault::new("invalid runtime TypeInfo"));
        };
        let handle = fields
            .first()
            .ok_or_else(|| Fault::new("missing runtime type handle"))?;
        crate::reflection_execution::bound_type(module, handle)
            .map_err(|_| Fault::new("enum construction requires a bound type"))?
    } else {
        object.concrete_type()
    };
    Ok(ty)
}

pub(crate) fn adapter(
    module: &Module,
    service: &Function,
    args: &[Value],
    create: bool,
) -> Result<Function, Fault> {
    plan(module, service, &target(module, args, create)?, create)
}

// Enum numeric reconstruction does not invoke a user constructor. Reuse the
// existing EnumBox operation so an internal enum is not subjected to a foreign
// helper's lexical type access, while ordinary construction keeps its checks.
pub(crate) fn create_value(
    module: &Module,
    service: &Function,
    args: &[Value],
    limits: &crate::Limits,
) -> Result<Value, Fault> {
    let [_, Value::Int32(bits)] = args else {
        return Err(Fault::new("enum creation requires TypeInfo and Int32"));
    };
    let ty = target(module, args, true)?;
    validate(module, service, &ty, true)?;
    crate::reflection::Query::EnumBox.invoke(
        module,
        &[
            Value::RuntimeTypeHandle(Box::new(crate::type_identity::describe_loaded(
                module, &ty,
            )?)),
            Value::Int32(*bits),
        ],
        limits,
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    fn module() -> Module {
        crate::assemble(".module EnumAdapter\n.type class System.Object\n.end\n.type State\n.enum Int32\n.literal Ready 1\n.field private Bits Int32\n.end\n.function neoCLR.Runtime.ReflectionEnumValue(System.Object) -> Int32\n.methodimpl InternalCall\n.end\n.function neoCLR.Runtime.ReflectionEnumCreate(System.Introspection.TypeInfo, Int32) -> System.Object\n.methodimpl InternalCall\n.end\n").unwrap()
    }

    #[test]
    fn enum_plans_preserve_exact_box_identity_and_use_numeric_conversion() {
        let m = module();
        let ty = Type::Named("State".into());
        let read = plan(&m, &m.functions[0], &ty, false).unwrap();
        assert!(
            matches!(read.body.as_slice(), [Op::Arg(0), Op::UnboxAny(t), Op::ConvertInt32, Op::Return] if t == &ty)
        );
        let create = plan(&m, &m.functions[1], &ty, true).unwrap();
        assert!(
            matches!(create.body.as_slice(), [Op::Arg(1), Op::New(t), Op::BoxValue(b), Op::Return] if t == &ty && b == &ty)
        );
    }

    #[test]
    fn enum_plans_reject_non_enums_and_modified_services() {
        let m = module();
        assert!(plan(&m, &m.functions[0], &Type::Int32, false).is_err());
        for mutation in 0..4 {
            let mut service = m.functions[0].clone();
            match mutation {
                0 => service.body.push(Op::Return),
                1 => service.parameters = vec![Type::Int32],
                2 => service.generic_parameters.push(Some("T".into())),
                _ => service.impl_flags = 0,
            }
            assert!(plan(&m, &service, &Type::Named("State".into()), false).is_err());
        }
    }

    #[test]
    fn interpreter_enum_value_preserves_bounds_and_rejects_integer_boxes() {
        for value in [i32::MIN, 0, 42, i32::MAX] {
            let source = format!(
                ".module EnumRead\n.entry Main\n.type class System.Object\n.end\n.type State\n.enum Int32\n.literal Ready 1\n.field private Bits Int32\n.end\n.function neoCLR.Runtime.ReflectionEnumValue(System.Object) -> Int32\n.methodimpl InternalCall\n.end\n.function Main() -> Int32\nldc.i4 {value}\nnewobj State\nbox State\ncall neoCLR.Runtime.ReflectionEnumValue(System.Object)\nret\n.end\n"
            );
            let m = crate::assemble(&source).unwrap();
            let program = crate::LoadedProgram::new(&m).unwrap();
            assert_eq!(
                program.run(crate::Limits::default()).unwrap().value,
                Value::Int32(value)
            );
            let bad =
                crate::assemble(&source.replace("newobj State\nbox State", "box Int32")).unwrap();
            assert!(
                crate::LoadedProgram::new(&bad)
                    .unwrap()
                    .run(crate::Limits::default())
                    .is_err()
            );
        }
    }
}
