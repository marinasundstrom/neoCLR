//! Bind private enum conversion services to ordinary checked IL before selection.
use neoclr::metadata::{FunctionRef, Instruction as Op, Type};
type Error = Box<dyn std::error::Error>;

pub fn bind(input: &mut neoclr::Module) -> Result<(), Error> {
    let services: Vec<_> = input
        .functions
        .iter()
        .enumerate()
        .filter_map(|(i, f)| match f.name.as_str() {
            "neoCLR.Runtime.ReflectionEnumValue" => Some((i, false)),
            "neoCLR.Runtime.ReflectionEnumCreate" => Some((i, true)),
            _ => None,
        })
        .collect();
    if services.is_empty() {
        return Ok(());
    }
    let enums: Vec<_> = input
        .types
        .iter()
        .filter(|t| t.enum_info.is_some())
        .map(|t| Type::Named(t.name.clone()))
        .collect();
    if enums.is_empty() {
        return Err("enum conversion requires enum metadata".into());
    }
    for (index, create) in services {
        let service = input.functions[index].clone();
        // Validate the service before inspecting its parameter/provider contract.
        let plans = enums
            .iter()
            .map(|ty| {
                neoclr::native_metadata::enum_conversion_plan(input, &service, ty, create)
                    .map_err(|e| e.message)
            })
            .collect::<Result<Vec<_>, _>>()?;
        let mut body = vec![];
        if create {
            let getter = &input.functions[super::reflection_arrays::type_info_handle_getter(
                input,
                "System.Introspection.RuntimeNominalTypeInfo",
            )?];
            let provider = getter
                .owner
                .clone()
                .ok_or("missing RuntimeTypeInfo owner")?;
            if !neoclr::native_metadata::assignable(input, &provider, &service.parameters[0])
                .map_err(|e| e.message)?
            {
                return Err("enum construction requires exact TypeInfo interface".into());
            }
            body.extend([
                Op::Arg(0),
                Op::IsInstance(provider.clone()),
                Op::ReferenceIsNull,
                Op::BranchFalse(5),
                Op::Fault("enum construction requires runtime TypeInfo".into()),
                Op::Arg(0),
                Op::CastClass(provider),
                Op::Call(FunctionRef {
                    import: None,
                    definition: getter.definition.clone(),
                    name: getter.name.clone(),
                    owner: getter.owner.clone(),
                    instance: true,
                    generic_arguments: vec![],
                    parameters: vec![],
                }),
                Op::Store(0),
            ]);
        }
        for (ty, plan) in enums.iter().zip(plans) {
            let branch = body.len() + 3;
            if create {
                body.extend([
                    Op::Load(0),
                    Op::LoadTypeToken(ty.clone()),
                    Op::Equal,
                    Op::BranchFalse(0),
                ]);
            } else {
                body.extend([
                    Op::Arg(0),
                    Op::IsInstance(ty.clone()),
                    Op::ReferenceIsNull,
                    Op::BranchTrue(0),
                ]);
            }
            body.extend(plan.body);
            body[branch] = if create {
                Op::BranchFalse(body.len())
            } else {
                Op::BranchTrue(body.len())
            };
        }
        body.push(Op::Fault(
            "enum conversion requires a supported enum".into(),
        ));
        let f = &mut input.functions[index];
        f.impl_flags = 0;
        f.body = body;
        if create {
            f.locals = vec![Type::RuntimeTypeHandle];
            f.local_names = vec![None];
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn malformed_service_is_rejected_before_provider_lookup() {
        let mut module = neoclr::assemble(".module BadEnum\n.type class System.Object\n.end\n.type E\n.enum Int32\n.field private Bits Int32\n.end\n.function neoCLR.Runtime.ReflectionEnumCreate(System.Introspection.TypeInfo, Int32) -> System.Object\n.methodimpl InternalCall\n.end\n").unwrap();
        module.functions[0].parameters.clear();
        assert!(
            bind(&mut module)
                .unwrap_err()
                .to_string()
                .contains("signature mismatch")
        );
    }
}
