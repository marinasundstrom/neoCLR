//! Exact erased identities are compilation-local; payload storage remains private.
use neoclr::metadata::{Instruction as Op, Type};
use serde_json::{Value, json};
type Error = Box<dyn std::error::Error>;

pub(crate) fn payload_types(input: &neoclr::Module) -> Vec<Type> {
    let mut types = vec![
        Type::Void,
        Type::Int32,
        Type::Byte,
        Type::Boolean,
        Type::String,
        Type::Int64,
        Type::UInt64,
        Type::SByte,
        Type::Int16,
        Type::UInt16,
        Type::UInt32,
        Type::Single,
        Type::Double,
    ];
    for f in &input.functions {
        for op in &f.body {
            if let Op::PackValue(t) | Op::IsValue(t) | Op::UnpackValue(t) = op {
                if !types.contains(t) {
                    types.push(t.clone());
                }
            }
        }
    }
    types
}

pub(crate) fn bind(input: &mut neoclr::Module, report: &mut Value) -> Result<(), Error> {
    let types = payload_types(input);
    for (index, f) in input.functions.iter_mut().enumerate() {
        if f.name != "neoCLR.Runtime.ValueTypeHandle" {
            continue;
        }
        if f.owner.is_some()
            || f.instance
            || f.parameters != [Type::Value]
            || f.returns != Type::RuntimeTypeHandle
            || f.no_result
            || f.impl_flags != 0x1000
            || f.pinvoke.is_some()
            || !f.body.is_empty()
            || !f.locals.is_empty()
            || f.receiver_byref
            || f.receiver_readonly
            || f.is_virtual
            || f.is_override
            || f.is_abstract
            || !f.generic_parameters.is_empty()
            || !f.generic_arguments.is_empty()
            || !f.generic_constraints.is_empty()
            || !f.interface_implementations.is_empty()
            || !f.out_parameters.is_empty()
            || !f.out_when_true.is_empty()
            || !f.readonly_parameters.is_empty()
        {
            return Err("ValueTypeHandle requires the exact reserved InternalCall contract".into());
        }
        f.impl_flags = 0;
        for t in &types {
            let next = f.body.len() + 5;
            f.body.extend([
                Op::Arg(0),
                Op::IsValue(t.clone()),
                Op::BranchFalse(next),
                Op::LoadTypeToken(t.clone()),
                Op::Return,
            ]);
        }
        f.body
            .push(Op::Fault("unknown erased type identity".into()));
        report["nativeBindings"].as_array_mut().unwrap().push(json!({"compiledIndex":index,
            "kind":"erased-type", "policy":"exact represented type, never active alternative or concrete object type"}));
    }
    Ok(())
}
