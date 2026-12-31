//! Experimental JIT execution of admitted, ownerless leaf templates.
//! Selection, projection verification and stack/GC planning remain authoritative.
type Error = Box<dyn std::error::Error>;
use neoclr::metadata::{Function, FunctionRef, Instruction as Op, MemberId, Type};
use std::collections::{HashMap, HashSet};

pub(crate) struct Plan {
    templates: neoclr::Module,
    calls: HashMap<usize, FunctionRef>,
}

impl Plan {
    pub fn from_selection(
        source: &neoclr::Module,
        selected: &neoclr::Module,
        report: &serde_json::Value,
        names: &str,
    ) -> Result<Self, Error> {
        let names: HashSet<_> = names.split(',').collect();
        let mut templates =
            neoclr::assemble(".module Templates\n.references ()\n").map_err(|e| e.to_string())?;
        templates.name.clone_from(&source.name);
        templates.revision.clone_from(&source.revision);
        let mut calls = HashMap::new();
        let mut included = HashSet::new();
        let mut matched = HashSet::new();
        for row in report["functions"]
            .as_array()
            .ok_or("missing selected methods")?
        {
            let Some(id) = row.get("definition") else {
                continue;
            };
            let id: MemberId = serde_json::from_value(id.clone())?;
            if id.module != source.name || id.revision != source.revision {
                continue;
            }
            let template = source
                .functions
                .get(id.index as usize)
                .ok_or("invalid source method row")?;
            let Some(origin) = template.origin.as_ref() else {
                continue;
            };
            if !names.contains(origin.name.as_str()) {
                continue;
            }
            // Limit the vertical slice to straight-line leaves. No relocation,
            // type initialization, frame-layout or callee discovery on first use.
            if template.owner.is_some()
                || template.instance
                || template.function_type.is_some()
                || !template.locals.is_empty()
                || !template.generic_constraints.is_empty()
                || !matches!(
                    template.inspected_instructions(),
                    [Op::Arg(0), Op::Return] | [Op::String(_), Op::Return]
                )
            {
                return Err("unsupported first-call leaf template".into());
            }
            let index = row["compiledIndex"]
                .as_u64()
                .ok_or("missing selected row")? as usize;
            let f = selected
                .functions
                .get(index)
                .ok_or("invalid selected row")?;
            let args: Vec<Type> = row
                .get("methodArguments")
                .map(|v| serde_json::from_value(v.clone()))
                .transpose()?
                .unwrap_or_default();
            if args
                .iter()
                .chain(&f.parameters)
                .chain([&f.returns])
                .any(|t| !matches!(t, Type::Int32 | Type::String))
                || args.len() != template.generic_parameters.len()
                || f.no_result
                || !f.locals.is_empty()
                || serde_json::to_value(template.inspected_instructions())? != serde_json::to_value(f.inspected_instructions())?
                || template.is_identity_descriptor() != f.is_identity_descriptor()
            {
                return Err("unsupported first-call projection".into());
            }
            let call = FunctionRef {
                name: template.name.clone(),
                definition: Some(id.clone()),
                import: None,
                instance: false,
                owner: None,
                parameters: f.parameters.clone(),
                generic_arguments: args,
            };
            if included.insert(id.index) {
                let mut definition = template.clone();
                definition.definition = Some(id);
                templates.functions.push(definition);
            }
            matched.insert(origin.name.as_str());
            eprintln!(
                "FIRST_CALL descriptor {} {:?}",
                origin.name, call.generic_arguments
            );
            calls.insert(index, call);
        }
        if matched != names {
            return Err("missing requested first-call method".into());
        }
        Ok(Self { templates, calls })
    }
    pub fn contains(&self, index: usize) -> bool {
        self.calls.contains_key(&index)
    }

    pub fn materialize(
        &self,
        index: usize,
        admitted: &Function,
    ) -> Result<Option<Function>, Error> {
        let Some(call) = self.calls.get(&index) else {
            return Ok(None);
        };
        let mut body = neoclr::native_metadata::function_target(&self.templates, call)
            .map_err(|e| e.to_string())?;
        if body.returns != admitted.returns
            || body.parameters != admitted.parameters
            || body.no_result != admitted.no_result
        {
            return Err("first-call signature disagrees with admitted ABI".into());
        }
        if body.is_identity_descriptor() {
            body.materialize_identity_body();
            eprintln!("DESCRIPTOR_MATERIALIZE {} {:?}", index, call.generic_arguments);
        }
        self.trace("resolve", index);
        Ok(Some(body))
    }
    pub fn trace(&self, event: &str, index: usize) {
        if let Some(call) = self.calls.get(&index) {
            let template = self
                .templates
                .functions
                .iter()
                .find(|f| f.definition == call.definition)
                .expect("retained template");
            eprintln!(
                "FIRST_CALL {event} {} {:?}",
                template.origin.as_ref().unwrap().name,
                call.generic_arguments
            );
        }
    }
}
