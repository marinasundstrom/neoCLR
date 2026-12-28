//! Checked adapters for retained methods and argument-based constructor search.
use super::{Error, reject, require};
use neoclr::Module;
use neoclr::metadata::{
    Function, FunctionRef, Instruction as Op, MemberId, Representation, Type, TypeDefId,
};
use serde_json::Value;

fn argument(body: &mut Vec<Op>, index: usize, element: Type) {
    body.extend([Op::Arg(3), Op::Int(index as i32), Op::ArrayElement(element)]);
}

// All mismatches branch to the next constructor or to an invalid-arguments return.
fn match_arguments(
    body: &mut Vec<Op>,
    source: &Module,
    f: &Function,
    boxed_arguments: bool,
) -> Vec<usize> {
    let parameters = &f.parameters;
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
        if !boxed_arguments {
            argument(body, index, Type::Value);
            body.push(Op::IsValue(ty.clone()));
            misses.push(body.len());
            body.push(Op::BranchFalse(0));
        } else {
            let skip = if source.is_object_reference_type(ty) {
                argument(body, index, Type::from_name("System.Object"));
                body.push(Op::ReferenceIsNull);
                let skip = body.len();
                body.push(Op::BranchTrue(0));
                Some(skip)
            } else {
                None
            };
            argument(body, index, Type::from_name("System.Object"));
            body.extend([Op::IsInstance(ty.clone()), Op::ReferenceIsNull]);
            misses.push(body.len());
            body.push(Op::BranchTrue(0));
            if let Some(skip) = skip {
                body[skip] = Op::BranchTrue(body.len());
            }
        }
        if let Some((min, max)) = neoclr::native_metadata::parameter_int32_range(source, f, index) {
            for (bound, outside) in [(min, Op::Less), (max, Op::Greater)] {
                if boxed_arguments {
                    argument(body, index, Type::from_name("System.Object"));
                    body.push(Op::UnboxAny(Type::Int32));
                } else {
                    argument(body, index, Type::Value);
                    body.push(Op::UnpackValue(Type::Int32));
                }
                body.extend([Op::Int(bound), outside]);
                misses.push(body.len());
                body.push(Op::BranchTrue(0));
            }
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

fn call(
    body: &mut Vec<Op>,
    source: &Module,
    f: &Function,
    constructor: bool,
    boxed_arguments: bool,
) {
    let owner = f.owner.clone().unwrap();
    let object = Type::from_name("System.Object");
    if !constructor && f.instance {
        body.extend([Op::Arg(2), Op::CastClass(owner.clone())]);
    }
    for (index, ty) in f.parameters.iter().enumerate() {
        argument(
            body,
            index,
            if boxed_arguments {
                object.clone()
            } else {
                Type::Value
            },
        );
        body.push(if !boxed_arguments {
            Op::UnpackValue(ty.clone())
        } else if source.is_object_reference_type(ty) {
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
    if constructor {
        body.push(Op::CastClass(object));
    } else if boxed_arguments {
        if f.returns == Type::Void {
            if !f.no_result {
                body.push(Op::Pop);
            }
            body.extend([
                Op::LocalAddress(0),
                Op::InitializeObject(object),
                Op::Load(0),
            ]);
        } else if source.is_object_reference_type(&f.returns) {
            body.push(Op::CastClass(object));
        } else {
            body.push(Op::BoxValue(f.returns.clone()));
        }
    } else {
        if f.no_result {
            body.push(Op::Void);
        }
        body.push(Op::PackValue(f.returns.clone()));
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
    let boxed_method = input.functions[index].name.contains("InvokeBoxed");
    let check = input.functions[index].name.ends_with("Check");
    let mut body = Vec::new();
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
                let status = if status == 0
                    && boxed_method
                    && !neoclr::native_metadata::supports_boxed_method(source, f)
                {
                    2
                } else {
                    status
                };
                if search {
                    if !neoclr::native_metadata::constructor_search_candidate(source, &owner, f) {
                        continue;
                    }
                    let misses = match_arguments(&mut body, source, f, true);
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
                        let misses = match_arguments(&mut body, source, f, boxed_method);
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
                            call(&mut body, source, &input.functions[fi], false, boxed_method);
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
                            call(&mut body, source, &input.functions[fi], true, true);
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
    service.locals = if search {
        vec![Type::Int32]
    } else if boxed_method && !check {
        vec![Type::from_name("System.Object")]
    } else {
        vec![]
    };
    service.body = body;
    service.impl_flags = 0;
    Ok(roots)
}
