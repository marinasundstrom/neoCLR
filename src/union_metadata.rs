//! Read compiler-authored nominal case declarations without inspecting carrier storage.
use crate::{
    Fault, Module,
    metadata::{AttributeArgument as Arg, Type},
};

pub(crate) struct Case {
    pub name: String,
    pub ordinal: i32,
    pub ty: Type,
}

fn metadata_name(
    module: &Module,
    definition: &crate::metadata::TypeDef,
    depth: usize,
) -> Result<String, Fault> {
    if depth > 32 {
        return Err(Fault::new("union case nesting limit exceeded"));
    }
    let origin = definition
        .origin
        .as_ref()
        .ok_or_else(|| Fault::new("missing union case source identity"))?;
    if let Some(parent) = crate::type_identity::declaring_definition(module, definition) {
        let parent_origin = parent
            .origin
            .as_ref()
            .ok_or_else(|| Fault::new("missing union case parent source identity"))?;
        if parent_origin.assembly != origin.assembly || parent_origin.module != origin.module {
            return Err(Fault::new("foreign union case declaring type"));
        }
        Ok(format!(
            "{}+{}",
            metadata_name(module, parent, depth + 1)?,
            origin.name
        ))
    } else {
        Ok(origin.name.clone())
    }
}

pub(crate) fn cases(module: &Module, owner: &Type) -> Result<Vec<Case>, Fault> {
    let definition = module
        .type_definition(owner)
        .ok_or_else(|| Fault::new("union cases require a nominal declaration"))?;
    let marker = |attribute: &crate::metadata::CustomAttribute, expected| {
        attribute.target_token.is_none()
            && attribute
                .constructor
                .owner
                .as_ref()
                .and_then(|t| crate::reflection_source::name(module, t))
                == Some(expected)
    };
    if !definition
        .custom_attributes
        .iter()
        .any(|a| marker(a, "System.Runtime.CompilerServices.UnionAttribute"))
    {
        return Err(Fault::new("union cases require a union declaration"));
    }
    let origin = definition
        .origin
        .as_ref()
        .ok_or_else(|| Fault::new("union declaration requires source identity"))?;
    let mut result = Vec::new();
    for attribute in &definition.custom_attributes {
        if !marker(
            attribute,
            "Raven.Runtime.CompilerServices.RavenUnionCaseAttribute",
        ) {
            continue;
        }
        let [
            Arg::String(Some(physical)),
            Arg::String(Some(name)),
            Arg::Int32(ordinal),
        ] = attribute.arguments.as_slice()
        else {
            return Err(Fault::new("invalid union case declaration"));
        };
        if name.is_empty()
            || *ordinal < 0
            || !attribute.named_arguments.is_empty()
            || attribute.constructor.parameters != [Type::String, Type::String, Type::Int32]
            || result
                .iter()
                .any(|c: &Case| c.name == *name || c.ordinal == *ordinal)
        {
            return Err(Fault::new("invalid or duplicate union case declaration"));
        }
        let mut candidates = Vec::new();
        for candidate in &module.types {
            if candidate
                .origin
                .as_ref()
                .is_some_and(|o| o.assembly == origin.assembly && o.module == origin.module)
                && metadata_name(module, candidate, 0)? == *physical
            {
                candidates.push(candidate);
            }
        }
        let mut candidates = candidates.into_iter();
        let case = candidates
            .next()
            .ok_or_else(|| Fault::new("missing scoped union case type"))?;
        if candidates.next().is_some() || result.iter().any(|c| c.ty == case.open_type()) {
            return Err(Fault::new("ambiguous or duplicate union case type"));
        }
        result.push(Case {
            name: name.clone(),
            ordinal: *ordinal,
            ty: case.open_type(),
        });
    }
    result.sort_by_key(|c| c.ordinal);
    if result.is_empty()
        || result.len() > 256
        || result
            .iter()
            .enumerate()
            .any(|(i, c)| c.ordinal != i as i32)
    {
        return Err(Fault::new(
            "union cases require contiguous declaration ordinals",
        ));
    }
    Ok(result)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::metadata::CustomAttribute;
    use serde_json::json;

    fn fixture() -> Module {
        let mut m = crate::assemble(".module Cases\n.type Choice<T>\n.end\n.type Present<T>\n.end\n.type Absent\n.end\n.type UnionMarker\n.end\n.type CaseMarker\n.end\n").unwrap();
        for (i, name) in [
            "Demo.Choice`1",
            "Demo.Choice+Present`1",
            "Demo.Choice+Absent",
            "System.Runtime.CompilerServices.UnionAttribute",
            "Raven.Runtime.CompilerServices.RavenUnionCaseAttribute",
        ]
        .iter()
        .enumerate()
        {
            m.types[i].origin = Some(serde_json::from_value(json!({"assembly":"Demo", "module":"Demo.dll", "name":name,"token":0x02000001u32+i as u32})).unwrap());
        }
        let marker: CustomAttribute = serde_json::from_value(json!({"constructor":{"name":"UnionMarker..ctor","owner":{"Named":"UnionMarker"},"parameters":[]}})).unwrap();
        m.types[0].custom_attributes.push(marker);
        for (ordinal, physical, name) in [
            (1, "Demo.Choice+Absent", "Absent"),
            (0, "Demo.Choice+Present`1", "Present"),
        ] {
            m.types[0].custom_attributes.push(serde_json::from_value(json!({"constructor":{"name":"CaseMarker..ctor","owner":{"Named":"CaseMarker"},"parameters":["String","String","Int32"]},"arguments":[{"String":physical},{"String":name},{"Int32":ordinal}]})).unwrap());
        }
        m
    }

    #[test]
    fn case_declarations_preserve_scope_order_and_open_type_parameters() {
        let m = fixture();
        let result = cases(&m, &m.types[0].open_type()).unwrap();
        assert_eq!(
            result
                .iter()
                .map(|c| (c.name.as_str(), c.ordinal))
                .collect::<Vec<_>>(),
            [("Present", 0), ("Absent", 1)]
        );
        assert_eq!(result[0].ty, m.types[1].open_type());
        assert_eq!(result[1].ty, m.types[2].open_type());
        assert_eq!(
            m.functions.len(),
            0,
            "discovery never needs executable constructors"
        );
    }

    #[test]
    fn nested_case_names_follow_declaring_identity_not_simple_name() {
        let mut m = fixture();
        m.types[0].origin.as_mut().unwrap().name = "Demo.Choice".into();
        for (index, name) in [(1, "Present`1"), (2, "Absent")] {
            m.types[index].declaring_type = m.types[0].definition.clone();
            m.types[index].origin.as_mut().unwrap().name = name.into();
        }
        let result = cases(&m, &m.types[0].open_type()).unwrap();
        let descriptor = crate::type_identity::describe_definition(
            &m,
            m.type_definition(&result[0].ty).unwrap(),
        )
        .unwrap();
        assert_eq!(descriptor.generic_arguments.len(), 1);
        assert_eq!(result[0].name, "Present");
        m.types[1].declaring_type = m.types[1].definition.clone();
        assert!(cases(&m, &m.types[0].open_type()).is_err());
    }

    #[test]
    fn case_declarations_reject_missing_foreign_duplicate_and_malformed_metadata() {
        for mutation in 0..6 {
            let mut m = fixture();
            match mutation {
                0 => m.types[1].origin.as_mut().unwrap().assembly = "Foreign".into(),
                1 => m.types[1].origin.as_mut().unwrap().module = "Other.dll".into(),
                2 => {
                    let duplicate = m.types[0].custom_attributes[1].clone();
                    m.types[0].custom_attributes.push(duplicate);
                }
                3 => m.types[0].custom_attributes[1].arguments[2] = Arg::Int32(3),
                4 => m.types[0].custom_attributes[1].arguments[0] = Arg::Int32(0),
                _ => {
                    m.types[0].custom_attributes.remove(0);
                }
            }
            assert!(
                cases(&m, &m.types[0].open_type()).is_err(),
                "mutation {mutation}"
            );
        }
        let m = fixture();
        assert!(cases(&m, &Type::Union(vec![Type::Int32, Type::Boolean])).is_err());
    }
}
