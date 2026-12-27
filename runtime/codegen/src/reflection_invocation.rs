//! Checked adapters for retained methods and argument-based constructor search.
use super::{Error, reject, require};
use neoclr::Module;
use neoclr::metadata::{
    Function, FunctionRef, Instruction as Op, MemberId, Representation, Type, TypeDefId,
};
use serde_json::Value;

fn argument(body: &mut Vec<Op>, index: usize) {
    body.extend([
        Op::Arg(3),
        Op::Int(index as i32),
        Op::ArrayElement(Type::from_name("System.Object")),
    ]);
}

// All mismatches branch to the next constructor or to an invalid-arguments return.
fn match_arguments(body: &mut Vec<Op>, source: &Module, parameters: &[Type]) -> Vec<usize> {
    body.extend([
        Op::Arg(3),
        Op::ArrayLength,
        Op::ConvertInt32,
        Op::Int(parameters.len() as i32),
        Op::Equal,
    ]);
    let mut misses = vec![body.len()];
    body.push(Op::BranchFalse(0));
    for (index, ty) in parameters.iter().enumerate() {
        let skip = if source.is_object_reference_type(ty) {
            argument(body, index);
            body.push(Op::ReferenceIsNull);
            let skip = body.len();
            body.push(Op::BranchTrue(0));
            Some(skip)
        } else {
            None
        };
        argument(body, index);
        body.extend([Op::IsInstance(ty.clone()), Op::ReferenceIsNull]);
        misses.push(body.len());
        body.push(Op::BranchTrue(0));
        if let Some(skip) = skip {
            body[skip] = Op::BranchTrue(body.len());
        }
    }
    misses
}

fn finish_misses(body: &mut [Op], misses: Vec<usize>) {
    for index in misses {
        body[index] = match body[index] {
            Op::BranchTrue(_) => Op::BranchTrue(body.len()),
            Op::BranchFalse(_) => Op::BranchFalse(body.len()),
            _ => unreachable!(),
        };
    }
}

fn call(body: &mut Vec<Op>, source: &Module, f: &Function, constructor: bool) {
    let owner = f.owner.clone().unwrap();
    let object = Type::from_name("System.Object");
    if !constructor && f.instance {
        body.extend([Op::Arg(2), Op::CastClass(owner.clone())]);
    }
    for (index, ty) in f.parameters.iter().enumerate() {
        argument(body, index);
        body.push(if source.is_object_reference_type(ty) {
            Op::CastClass(ty.clone())
        } else {
            Op::UnboxAny(ty.clone())
        });
    }
    let target = FunctionRef {
        import: None,
        definition: f.definition.clone(),
        name: f.name.clone(),
        owner: Some(owner),
        instance: f.instance,
        parameters: f.parameters.clone(),
        generic_arguments: vec![],
    };
    body.push(if constructor {
        Op::Construct(target)
    } else if f.instance {
        Op::CallVirtual(target)
    } else {
        Op::Call(target)
    });
    if constructor || source.is_object_reference_type(&f.returns) && !f.no_result {
        body.push(Op::CastClass(object));
    } else if f.no_result || f.returns == Type::Void {
        if !f.no_result {
            body.push(Op::Pop);
        }
        body.push(Op::Load(1)); // Initialized null Object for a void result.
    } else {
        body.push(Op::BoxValue(f.returns.clone()));
    }
}

pub(super) fn bind_service(
    input: &mut Module,
    index: usize,
    source: &Module,
    definitions: &[TypeDefId],
    methods: &[MemberId],
    retention: &Value,
) -> Result<Vec<usize>, Error> {
    let search = input.functions[index].name.contains("ConstructArgs");
    let check = input.functions[index].name.ends_with("Check");
    let object = Type::from_name("System.Object");
    let mut body = vec![Op::LocalAddress(1), Op::InitializeObject(object.clone())];
    let mut roots = vec![];
    let owners: Vec<(&Value, bool)> = if search {
        retention["types"]
            .as_array()
            .into_iter()
            .flatten()
            .filter(|r| r["constructors"] == true)
            .map(|r| (&r["definition"], r["construct"] == true))
            .collect()
    } else {
        retention["invokeMethodTypes"]
            .as_array()
            .into_iter()
            .flatten()
            .map(|id| (id, true))
            .collect()
    };
    for (id, executable) in owners {
        let id: TypeDefId = serde_json::from_value(id.clone())?;
        let ti = definitions
            .iter()
            .position(|d| *d == id)
            .ok_or("missing reflected owner")?;
        let d = &source.types[ti];
        let owner = Type::from_name(&d.name);
        body.extend([Op::Arg(0), Op::LoadTypeToken(owner.clone()), Op::Equal]);
        let next_owner = body.len();
        body.push(Op::BranchFalse(0));
        if !d.is_reference_type
            || d.representation != Representation::Record
            || !d.generic_parameters.is_empty()
            || search && d.is_abstract
        {
            reject(&mut body, check, 2);
        } else if d
            .origin
            .as_ref()
            .is_some_and(|o| o.publicly_visible != Some(true))
            || !executable
        {
            reject(&mut body, check, 3);
        } else {
            body.extend([Op::Arg(3), Op::ReferenceIsNull, Op::Bool(false), Op::Equal]);
            require(&mut body, check, 8);
            let mut candidates = vec![];
            if search {
                body.extend([Op::Int(-1), Op::Store(0)]);
            }
            for (fi, f) in source.functions.iter().enumerate().filter(|(_, f)| {
                f.owner.as_ref() == Some(&owner)
                    && !f.name.ends_with("..cctor")
                    && (f.name.ends_with("..ctor") == search)
            }) {
                let status = neoclr::native_metadata::invocation_status(source, &owner, f, search);
                if search {
                    if !neoclr::native_metadata::constructor_search_candidate(source, &owner, f) {
                        continue;
                    }
                    let misses = match_arguments(&mut body, source, &f.parameters);
                    body.extend([Op::Load(0), Op::Int(-1), Op::Equal]);
                    require(&mut body, check, 9);
                    body.extend([Op::Int(fi as i32), Op::Store(0)]);
                    finish_misses(&mut body, misses);
                    candidates.push((fi, status));
                } else {
                    body.extend([
                        Op::Arg(1),
                        Op::Int(i32::try_from(methods[fi].index)?),
                        Op::Equal,
                    ]);
                    let next = body.len();
                    body.push(Op::BranchFalse(0));
                    if status != 0 {
                        reject(&mut body, check, status);
                    } else {
                        let misses = match_arguments(&mut body, source, &f.parameters);
                        body.push(Op::Arg(2));
                        if f.instance {
                            body.extend([
                                Op::IsInstance(owner.clone()),
                                Op::ReferenceIsNull,
                                Op::Bool(false),
                                Op::Equal,
                            ]);
                        } else {
                            body.push(Op::ReferenceIsNull);
                        }
                        require(&mut body, check, 6);
                        if check {
                            body.push(Op::Int(0));
                        } else {
                            call(&mut body, source, &input.functions[fi], false);
                            roots.push(fi);
                        }
                        body.push(Op::Return);
                        finish_misses(&mut body, misses);
                        reject(&mut body, check, 8);
                    }
                    body[next] = Op::BranchFalse(body.len());
                }
            }
            if search {
                for (fi, status) in candidates {
                    body.extend([Op::Load(0), Op::Int(fi as i32), Op::Equal]);
                    let next = body.len();
                    body.push(Op::BranchFalse(0));
                    if status != 0 {
                        reject(&mut body, check, status);
                    } else {
                        body.extend([Op::Arg(2), Op::ReferenceIsNull]);
                        require(&mut body, check, 6);
                        if check {
                            body.push(Op::Int(0));
                        } else {
                            call(&mut body, source, &input.functions[fi], true);
                            roots.push(fi);
                        }
                        body.push(Op::Return);
                    }
                    body[next] = Op::BranchFalse(body.len());
                }
            }
            reject(&mut body, check, 4);
        }
        body[next_owner] = Op::BranchFalse(body.len());
    }
    reject(&mut body, check, 1);
    let service = &mut input.functions[index];
    service.locals = vec![Type::Int32, object.clone()];
    service.body = body;
    service.impl_flags = 0;
    Ok(roots)
}
