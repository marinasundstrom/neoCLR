//! Experimental admission for bounded, load-verified, static forwarding templates.
//! A closed ABI slot belongs to a template and argument, never to a traversal path.
use neoclr::Module;
use neoclr::metadata::{Function, FunctionRef, Instruction as Op, MemberId, Type};
use std::collections::HashMap;
type Error = Box<dyn std::error::Error>;

struct Template {
    id: MemberId,
    signature: Function,
    instructions: Vec<Op>,
    // Original-scope binding facts. No closed targets are discovered here.
    calls: Vec<(usize, usize)>,
}

pub(crate) struct Blueprint {
    templates: Vec<Template>,
}

impl Blueprint {
    pub fn from_verified_source(source: &Module) -> Result<Self, Error> {
        let mut templates = vec![];
        for (index, function) in source.functions.iter().enumerate() {
            if function.owner.is_some() || function.generic_parameters.len() != 1 {
                continue;
            }
            let mut signature = function.clone();
            let Some(instructions) = signature.detach_jit_recipe() else {
                continue;
            };
            let id = MemberId {
                module: source.name.clone(),
                revision: source.revision.clone(),
                index: index as u32,
            };
            templates.push(Template {
                id,
                signature,
                instructions,
                calls: vec![],
            });
        }
        if templates.is_empty() || templates.len() > 16 {
            return Err("unsupported JIT template catalogue size".into());
        }
        let identities = templates
            .iter()
            .enumerate()
            .map(|(i, t)| (t.id.index, i))
            .collect::<HashMap<_, _>>();
        for template in &mut templates {
            for (pc, op) in template.instructions.iter().enumerate() {
                if let Op::Call(call) = op {
                    let bound = neoclr::native_metadata::function_target(source, call)
                        .map_err(|e| e.to_string())?;
                    let id = bound.definition.ok_or("missing source identity")?;
                    if id.module != source.name || id.revision != source.revision {
                        return Err("unsupported external forwarding dependency".into());
                    }
                    let callee = *identities
                        .get(&id.index)
                        .ok_or("forwarding target outside admitted profile")?;
                    template.calls.push((pc, callee));
                }
            }
        }
        Ok(Self { templates })
    }

    pub fn contains(&self, id: &MemberId) -> bool {
        self.templates.iter().any(|t| t.id == *id)
    }

    pub fn install(self, image: &mut Module, report: &serde_json::Value) -> Result<Plan, Error> {
        let mut plan = Plan {
            templates: self.templates,
            slots: HashMap::new(),
            keys: HashMap::new(),
        };
        let mut contexts = Vec::new();
        for row in report["functions"]
            .as_array()
            .ok_or("missing selected methods")?
        {
            let i = row["compiledIndex"]
                .as_u64()
                .ok_or("missing selected index")? as usize;
            if !image
                .functions
                .get(i)
                .ok_or("selected index out of bounds")?
                .is_jit_declaration()
            {
                continue;
            }
            let id: MemberId = serde_json::from_value(row["definition"].clone())?;
            let template = plan
                .templates
                .iter()
                .position(|t| t.id == id)
                .ok_or("unknown JIT source")?;
            let args: Vec<Type> = serde_json::from_value(row["methodArguments"].clone())?;
            let [arg @ (Type::Int32 | Type::String)] = args.as_slice() else {
                return Err("publication profile supports Int32 and String instantiations".into());
            };
            let key = (template, arg.clone());
            if plan.slots.insert(key.clone(), i).is_some() {
                return Err("duplicate JIT declaration".into());
            }
            plan.keys.insert(i, key);
            if !contexts.contains(arg) {
                contexts.push(arg.clone());
            }
        }
        // Bounded reservation per observed ABI context. No walk of closed callees,
        // instruction substitution, stack analysis, frame, or private body here.
        for arg in contexts {
            for (t, template) in plan.templates.iter().enumerate() {
                let key = (t, arg.clone());
                let close = |ty: &Type| {
                    ty.substitute_method_parameters(std::slice::from_ref(&arg))
                        .map_err(|e| e.to_string())
                };
                let parameters = template
                    .signature
                    .parameters
                    .iter()
                    .map(close)
                    .collect::<Result<Vec<_>, _>>()?;
                let returns = close(&template.signature.returns)?;
                if let Some(&i) = plan.slots.get(&key) {
                    let f = &image.functions[i];
                    if f.parameters != parameters || f.returns != returns || !f.body.is_empty() {
                        return Err(
                            "directly selected JIT ABI disagrees with source signature".into()
                        );
                    }
                    continue;
                }
                let i = image.functions.len();
                if i >= crate::limits::FUNCTIONS {
                    return Err("JIT slot budget exhausted".into());
                }
                let mut f = template.signature.clone();
                f.name = format!("$jit_admitted_{i}");
                if image.functions.iter().any(|m| m.name == f.name) {
                    return Err("reserved JIT symbol conflict".into());
                }
                f.parameters = parameters;
                f.returns = returns;
                f.origin = None;
                f.custom_attributes.clear();
                f.sequence_points.clear();
                f.generic_parameters.clear();
                f.definition = Some(MemberId {
                    module: image.name.clone(),
                    revision: image.revision.clone(),
                    index: i as u32,
                });
                image.functions.push(f);
                plan.keys.insert(i, key.clone());
                plan.slots.insert(key, i);
            }
        }
        for i in 0..image.functions.len() {
            if image.functions[i].is_jit_declaration() != plan.contains(i) {
                return Err("incomplete descriptor table".into());
            }
            plan.trace("admit", i);
        }
        Ok(plan)
    }
}

pub(crate) struct Plan {
    templates: Vec<Template>,
    slots: HashMap<(usize, Type), usize>,
    keys: HashMap<usize, (usize, Type)>,
}

impl Plan {
    pub fn contains(&self, index: usize) -> bool {
        self.keys.contains_key(&index)
    }
    pub fn trace(&self, event: &str, index: usize) {
        if let Some((t, arg)) = self.keys.get(&index) {
            let f = &self.templates[*t].signature;
            let name = f
                .origin
                .as_ref()
                .map_or(f.name.as_str(), |o| o.name.as_str());
            eprintln!("JIT_ADMISSION {event} {index} {name} {arg:?}");
        }
    }
    // Type checking alone cannot distinguish two callees of the same signature.
    // Reconcile each relocated edge with the definition bound in the verified open recipe.
    fn verify_call_bindings(&self, image: &Module, index: usize, body: &[Op]) -> Result<(), Error> {
        let (template, arg) = self
            .keys
            .get(&index)
            .ok_or("unknown publication identity")?;
        let mut expected = self.templates[*template].calls.iter();
        for (pc, op) in body.iter().enumerate() {
            if let Op::Call(reference) = op {
                let &(source_pc, callee) = expected.next().ok_or("unexpected relocated call")?;
                let row = self
                    .slots
                    .get(&(callee, arg.clone()))
                    .ok_or("unadmitted target")?;
                let declaration = &image.functions[*row];
                if source_pc != pc
                    || reference.definition.is_none()
                    || reference.definition != declaration.definition
                    || reference.name != declaration.name
                    || reference.parameters != declaration.parameters
                    || reference.instance
                    || reference.owner.is_some()
                    || !reference.generic_arguments.is_empty()
                    || reference.import.is_some()
                {
                    return Err("relocated call differs from admitted source binding".into());
                }
            }
        }
        if expected.next().is_some() {
            return Err("missing relocated call".into());
        }
        Ok(())
    }

    pub fn materialize(&self, image: &Module, index: usize) -> Result<Function, Error> {
        let (t, arg) = self.keys.get(&index).ok_or("unknown JIT publication")?;
        let template = &self.templates[*t];
        let mut body = template.instructions.clone();
        for &(pc, callee) in &template.calls {
            let target = *self
                .slots
                .get(&(callee, arg.clone()))
                .ok_or("missing JIT ABI slot")?;
            let f = &image.functions[target];
            body[pc] = Op::Call(FunctionRef {
                name: f.name.clone(),
                definition: f.definition.clone(),
                owner: None,
                instance: false,
                parameters: f.parameters.clone(),
                generic_arguments: vec![],
                import: None,
            });
            self.trace("edge", index);
        }
        self.verify_call_bindings(image, index, &body)?;
        self.trace("materialize", index);
        Ok(image.functions[index].with_jit_body(body))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn only_a_load_local_descriptor_can_supply_a_deferred_body() {
        let source =
            neoclr::assemble(".module Test\n.function Pick<T>(T a) -> T\nldarg a\nret\n.end")
                .unwrap();
        let original = &source.functions[0];
        let mut rejected = original.clone();
        rejected.body[0] = Op::Arg(9);
        assert!(rejected.detach_jit_recipe().is_none());
        assert!(!rejected.is_jit_declaration());
        let mut shell = original.clone();
        let recipe = shell.detach_jit_recipe().unwrap();
        assert_eq!(shell.body.capacity(), 0);
        let mut encoded = serde_json::to_value(&shell).unwrap();
        assert!(
            !serde_json::from_value::<Function>(encoded.clone())
                .unwrap()
                .is_jit_declaration()
        );
        encoded["jit_declaration"] = serde_json::json!(true);
        assert!(serde_json::from_value::<Function>(encoded).is_err());
        let body = shell.with_jit_body(recipe);
        assert!(!body.is_jit_declaration());
        assert!(matches!(body.body.as_slice(), [Op::Arg(0), Op::Return]));
        assert!(shell.body.is_empty());
    }

    #[test]
    fn typed_flow_and_relocation_prove_different_facts() {
        let mut image = neoclr::assemble(
            ".module Bind
.entry Caller
.function Left(Int32 a) -> Int32
ldarg a
ret
.end
.function Right(Int32 a) -> Int32
ldc.i4 0
ret
.end
.function Caller() -> Int32
ldc.i4 3
call Left(Int32)
ret
.end",
        )
        .unwrap();
        neoclr::verify(&image).unwrap();
        for (i, f) in image.functions.iter_mut().enumerate() {
            f.definition = Some(MemberId {
                module: image.name.clone(),
                revision: image.revision.clone(),
                index: i as u32,
            });
        }
        let mut caller = image.functions[2].clone();
        let plan = Plan {
            templates: vec![Template {
                id: caller.definition.clone().unwrap(),
                signature: caller.clone(),
                instructions: caller.body.clone(),
                calls: vec![(1, 1)],
            }],
            slots: HashMap::from([((1, Type::Int32), 0)]),
            keys: HashMap::from([(2, (0, Type::Int32))]),
        };
        let Op::Call(target) = &mut caller.body[1] else {
            panic!("call")
        };
        target.definition = image.functions[0].definition.clone();
        plan.verify_call_bindings(&image, 2, &caller.body).unwrap();
        let Op::Call(target) = &mut caller.body[1] else {
            unreachable!()
        };
        target.name.clone_from(&image.functions[1].name);
        target.definition.clone_from(&image.functions[1].definition);
        neoclr::native_metadata::verify_jit_body(&image, &caller).unwrap();
        assert!(
            plan.verify_call_bindings(&image, 2, &caller.body)
                .unwrap_err()
                .to_string()
                .contains("source binding")
        );
        caller.body[0] = Op::String("wrong stack type".into());
        assert!(neoclr::native_metadata::verify_jit_body(&image, &caller).is_err());
    }
}
