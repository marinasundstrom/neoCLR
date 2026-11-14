//! Structural union Object views carry the active value, not a nominal carrier.
//! The declared union remains the call-site signature used for reconstruction.
use neoclr::metadata::{Function, FunctionRef, Instruction as Op, MemberId, Type};
use serde_json::{Value, json};
type Error = Box<dyn std::error::Error>;

pub fn project(input: &mut neoclr::Module, report: &mut Value) -> Result<(), Error> {
    let module: &neoclr::Module = input;
    let sites: Vec<_> = input
        .functions
        .iter()
        .enumerate()
        .flat_map(|(i, f)| {
            f.body
                .iter()
                .enumerate()
                .filter_map(move |(pc, op)| match op {
                    Op::BoxValue(t @ Type::Union(_)) => Some((i, pc, t.clone(), true)),
                    Op::UnboxAny(t @ Type::Union(_))
                        if !crate::scalar_unions::query(module, f, pc) =>
                    {
                        Some((i, pc, t.clone(), false))
                    }
                    _ => None,
                })
        })
        .collect();
    if sites.is_empty() {
        return Ok(());
    }
    let root = report["objectBaseProjection"]["compiledIndex"]
        .as_u64()
        .ok_or("structural union Object views require the verified Object root")?
        as usize;
    let object = Type::Named(input.types[root].name.clone());
    let mut rows = Vec::new();
    for (caller, pc, union, erase) in sites {
        let Type::Union(parts) = &union else {
            unreachable!()
        };
        // Reference-only unions already share Object's representation.
        if !crate::scalar_unions::inline(input, &union) {
            if !parts
                .iter()
                .all(|part| input.is_object_reference_type(part))
            {
                return Err("union Object view has an unsupported native alternative".into());
            }
            input.functions[caller].body[pc] =
                Op::CastClass(if erase { object.clone() } else { union });
            continue;
        }
        if input.functions.len() >= crate::limits::FUNCTIONS {
            return Err("union Object helpers exceed the selected function limit".into());
        }
        let index = input.functions.len();
        let mut name = format!("$aot_union_object_{index}");
        while input.functions.iter().any(|f| f.name == name) {
            name.push('_');
        }
        let parameter = if erase { union.clone() } else { object.clone() };
        let result = if erase { object.clone() } else { union.clone() };
        let mut body = Vec::new();
        for part in parts {
            let next = body.len() + 3;
            body.extend([
                Op::Arg(0),
                Op::IsInstance(part.clone()),
                Op::ReferenceIsNull,
                Op::BranchTrue(0),
            ]);
            body.push(Op::Arg(0));
            body.push(if input.is_object_reference_type(part) {
                Op::CastClass(part.clone())
            } else {
                Op::UnboxAny(part.clone())
            });
            if erase {
                body.push(Op::BoxValue(part.clone()));
            } else {
                if !input.is_object_reference_type(part) {
                    body.push(Op::BoxValue(part.clone()));
                }
                body.push(Op::CastClass(union.clone()));
            }
            body.push(Op::Return);
            body[next] = Op::BranchTrue(body.len());
        }
        // Default/no-active-value unions share null Object semantics. A non-null
        // Object outside the declared alternatives must never become a default.
        if !erase {
            let failed = body.len() + 2;
            body.extend([Op::Arg(0), Op::ReferenceIsNull, Op::BranchFalse(0)]);
            body.extend([
                Op::LocalAddress(0),
                Op::InitializeObject(result.clone()),
                Op::Load(0),
                Op::Return,
            ]);
            body[failed] = Op::BranchFalse(body.len());
            // Every alternative test failed and null was handled above. Reuse an
            // ordinary checked cast so the fault category remains InvalidCast.
            let first = &parts[0];
            body.push(Op::Arg(0));
            if input.is_object_reference_type(first) {
                body.push(Op::CastClass(first.clone()));
            } else {
                body.push(Op::UnboxAny(first.clone()));
                body.push(Op::BoxValue(first.clone()));
            }
            body.extend([Op::CastClass(union.clone()), Op::Return]);
        } else {
            body.extend([
                Op::LocalAddress(0),
                Op::InitializeObject(result.clone()),
                Op::Load(0),
                Op::Return,
            ]);
        }
        let definition = MemberId {
            module: input.name.clone(),
            revision: input.revision.clone(),
            index: index as u32,
        };
        let helper: Function = serde_json::from_value(json!({"name":name,"definition":definition,
            "parameters":[parameter],"returns":result,"locals":[result],"body":body}))?;
        input.functions[caller].body[pc] = Op::Call(FunctionRef {
            import: None,
            name: name.clone(),
            owner: None,
            instance: false,
            definition: Some(definition),
            generic_arguments: vec![],
            parameters: vec![parameter],
        });
        input.functions.push(helper);
        rows.push(json!({"functionCompiledIndex":caller,"instruction":pc,"helperCompiledIndex":index,"erase":erase}));
    }
    report["structuralUnionObjectViews"] = json!(rows);
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn projection_keeps_checked_alternatives_and_rejects_unrelated_objects() {
        let mut input = neoclr::assemble(".module UnionObjects\n.type class System.Object\n.end\n.function Erase(union<Int32,Boolean> value) -> System.Object\nldarg value\nbox union<Int32,Boolean>\nret\n.end\n.function Restore(System.Object value) -> union<Int32,Boolean>\nldarg value\nunbox.any union<Int32,Boolean>\nret\n.end").unwrap();
        let mut report = json!({"objectBaseProjection":{"compiledIndex":0}});
        project(&mut input, &mut report).unwrap();
        assert_eq!(
            report["structuralUnionObjectViews"]
                .as_array()
                .unwrap()
                .len(),
            2
        );
        let erase = &input.functions[2];
        let restore = &input.functions[3];
        assert!(
            erase
                .body
                .iter()
                .any(|op| matches!(op, Op::BoxValue(Type::Int32)))
        );
        assert!(
            restore
                .body
                .iter()
                .any(|op| matches!(op, Op::UnboxAny(Type::Int32)))
        );
        assert!(matches!(restore.body.last(), Some(Op::Return)));
        assert!(!restore.body.iter().any(|op| matches!(op, Op::Fault(_))));
        assert!(
            restore
                .body
                .iter()
                .any(|op| matches!(op, Op::ReferenceIsNull))
        );
    }
}
