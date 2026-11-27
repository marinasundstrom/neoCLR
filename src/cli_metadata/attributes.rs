//! Standard CLI custom-attribute blobs; inspection never executes constructors.
use super::*;
use crate::metadata::{AttributeArgument, CustomAttribute, CustomAttributeNamedArgument};

fn argument_type(c: &mut Cursor<'_>) -> Result<Type, Fault> {
    match c.u8()? {
        2 => Ok(Type::Boolean),
        8 => Ok(Type::Int32),
        14 => Ok(Type::String),
        _ => Err(invalid("unsupported custom attribute argument type")),
    }
}
fn string(c: &mut Cursor<'_>) -> Result<Option<String>, Fault> {
    if c.data.get(c.offset) == Some(&255) {
        c.u8()?;
        return Ok(None);
    }
    let length = c.compressed()?;
    if length > 65536 {
        return Err(invalid("attribute string exceeds limit"));
    }
    Ok(Some(
        std::str::from_utf8(c.take(length)?)
            .map_err(invalid)?
            .to_owned(),
    ))
}
fn value(
    c: &mut Cursor<'_>,
    ty: &Type,
    descriptor: bool,
    resolve_type: &mut impl FnMut(&str) -> Result<Type, Fault>,
    structural: Option<&dyn Fn(u32) -> Result<Type, Fault>>,
) -> Result<AttributeArgument, Fault> {
    Ok(match ty {
        Type::String => AttributeArgument::String(string(c)?),
        _ if descriptor && c.data.get(c.offset) == Some(&0xfe) => {
            c.u8()?;
            let resolver = structural
                .ok_or_else(|| invalid("structural attribute requires extension feature"))?;
            AttributeArgument::Type(resolver(c.u32()?)?)
        }
        _ if descriptor => {
            let name = string(c)?.ok_or_else(|| invalid("null attribute type constant"))?;
            AttributeArgument::Type(resolve_type(&name)?)
        }
        Type::Int32 | Type::Named(_) | Type::Scoped { .. } => {
            AttributeArgument::Int32(c.u32()? as i32)
        }
        Type::Boolean => match c.u8()? {
            0 => AttributeArgument::Boolean(false),
            1 => AttributeArgument::Boolean(true),
            _ => return Err(invalid("invalid attribute Boolean")),
        },
        _ => return Err(invalid("unsupported attribute value")),
    })
}
pub(super) fn constructor(
    owner: Type,
    name: &str,
    signature: &[u8],
    mut enum_type: impl FnMut(usize, bool) -> Result<Type, Fault>,
) -> Result<FunctionRef, Fault> {
    let mut c = Cursor::new(signature);
    if c.u8()? != 0x20 {
        return Err(invalid("attribute constructor requires HASTHIS"));
    }
    let count = c.compressed()?;
    if count > 256 || c.u8()? != 1 {
        return Err(invalid("invalid attribute constructor signature"));
    }
    let mut parameters = vec![];
    for _ in 0..count {
        parameters.push(if matches!(c.data.get(c.offset), Some(0x11 | 0x12)) {
            let descriptor = c.u8()? == 0x12;
            enum_type(c.compressed()?, descriptor)?
        } else {
            argument_type(&mut c)?
        });
    }
    c.end()?;
    Ok(FunctionRef {
        import: None,
        definition: None,
        name: format!("{name}..ctor"),
        owner: Some(owner),
        instance: true,
        generic_arguments: vec![],
        parameters,
    })
}
pub(super) fn descriptor_parameters(signature: &[u8]) -> Result<Vec<usize>, Fault> {
    let mut c = Cursor::new(signature);
    c.u8()?;
    let count = c.compressed()?;
    c.u8()?;
    let mut indices = vec![];
    for index in 0..count {
        match c.u8()? {
            0x12 => {
                c.compressed()?;
                indices.push(index);
            }
            0x11 => {
                c.compressed()?;
            }
            2 | 8 | 14 => (),
            _ => return Err(invalid("unsupported attribute parameter category")),
        }
    }
    c.end()?;
    Ok(indices)
}

#[cfg(test)]
pub(super) fn decode(constructor: FunctionRef, blob: &[u8]) -> Result<CustomAttribute, Fault> {
    decode_with_types(
        constructor,
        blob,
        &[],
        |_| Err(invalid("type resolver not supplied")),
        None,
    )
}
pub(super) fn decode_with_types(
    constructor: FunctionRef,
    blob: &[u8],
    descriptors: &[usize],
    mut resolve_type: impl FnMut(&str) -> Result<Type, Fault>,
    structural: Option<&dyn Fn(u32) -> Result<Type, Fault>>,
) -> Result<CustomAttribute, Fault> {
    if blob.len() > 1048576 {
        return Err(invalid("attribute blob exceeds limit"));
    }
    let mut c = Cursor::new(blob);
    if c.u16()? != 1 {
        return Err(invalid("invalid attribute prolog"));
    }
    let mut arguments = vec![];
    for (index, ty) in constructor.parameters.iter().enumerate() {
        arguments.push(value(
            &mut c,
            ty,
            descriptors.contains(&index),
            &mut resolve_type,
            structural,
        )?);
    }
    let count = c.u16()?;
    if count > 256 {
        return Err(invalid("too many named attribute arguments"));
    }
    let mut named_arguments = vec![];
    let mut names = HashSet::new();
    for _ in 0..count {
        let is_field = match c.u8()? {
            0x53 => true,
            0x54 => false,
            _ => return Err(invalid("invalid named attribute kind")),
        };
        let ty = argument_type(&mut c)?;
        let name = string(&mut c)?.ok_or_else(|| invalid("null named argument name"))?;
        if name.trim().is_empty()
            || name.len() > 1024
            || name.chars().any(char::is_control)
            || !names.insert(name.clone())
        {
            return Err(invalid("invalid or duplicate named attribute argument"));
        }
        named_arguments.push(CustomAttributeNamedArgument {
            name,
            is_field,
            value: value(&mut c, &ty, false, &mut resolve_type, None)?,
        });
    }
    c.end()?;
    Ok(CustomAttribute {
        constructor,
        arguments,
        named_arguments,
        target_token: None,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn ctor(signature: &[u8]) -> FunctionRef {
        constructor(Type::Named("Marker".into()), "Marker", signature, |_, _| {
            Err(invalid("enum not configured"))
        })
        .unwrap()
    }

    #[test]
    fn standard_fixed_and_named_values_are_data_only() {
        let fixed = decode(
            ctor(&[0x20, 3, 1, 14, 8, 2]),
            &[1, 0, 0xff, 0xff, 0xff, 0xff, 0xff, 1, 0, 0],
        )
        .unwrap();
        assert_eq!(
            fixed.arguments,
            vec![
                AttributeArgument::String(None),
                AttributeArgument::Int32(-1),
                AttributeArgument::Boolean(true)
            ]
        );
        let named = decode(
            ctor(&[0x20, 0, 1]),
            &[1, 0, 2, 0, 0x53, 2, 1, b'F', 1, 0x54, 14, 1, b'P', 0],
        )
        .unwrap();
        assert!(named.named_arguments[0].is_field);
        assert_eq!(
            named.named_arguments[0].value,
            AttributeArgument::Boolean(true)
        );
        assert!(!named.named_arguments[1].is_field);
        assert_eq!(
            named.named_arguments[1].value,
            AttributeArgument::String(Some(String::new()))
        );
    }

    #[test]
    fn enum_fixed_values_keep_signature_identity_and_signed_payload() {
        let make = || {
            constructor(
                Type::Named("Marker".into()),
                "Marker",
                &[0x20, 1, 1, 0x11, 8],
                |token, descriptor| {
                    assert!(!descriptor);
                    assert_eq!(token, 8);
                    Ok(Type::Named("Choice".into()))
                },
            )
            .unwrap()
        };
        let attribute = decode(make(), &[1, 0, 0xff, 0xff, 0xff, 0xff, 0, 0]).unwrap();
        assert_eq!(
            attribute.constructor.parameters,
            vec![Type::Named("Choice".into())]
        );
        assert_eq!(attribute.arguments, vec![AttributeArgument::Int32(-1)]);
        assert!(decode(make(), &[1, 0, 0xff, 0xff, 0xff]).is_err());
        assert!(
            constructor(
                Type::Named("Marker".into()),
                "Marker",
                &[0x20, 1, 1, 0x11, 8],
                |_, _| Err(invalid("not an enum"))
            )
            .is_err()
        );
    }

    #[test]
    fn type_constants_use_signature_category_not_nominal_spelling() {
        for (category, descriptor) in [(0x12, true), (0x11, false)] {
            let signature = [0x20, 1, 1, category, 8];
            let make = || {
                constructor(
                    Type::Named("Marker".into()),
                    "Marker",
                    &signature,
                    |_, actual| {
                        assert_eq!(actual, descriptor);
                        Ok(Type::Named("System.Type".into()))
                    },
                )
                .unwrap()
            };
            let indices = descriptor_parameters(&signature).unwrap();
            let blob: &[u8] = if descriptor {
                &[1, 0, 1, b'T', 0, 0]
            } else {
                &[1, 0, 42, 0, 0, 0, 0, 0]
            };
            let attribute = decode_with_types(
                make(),
                blob,
                &indices,
                |name| {
                    assert!(descriptor);
                    assert_eq!(name, "T");
                    Ok(Type::Int32)
                },
                None,
            )
            .unwrap();
            assert_eq!(
                attribute.arguments,
                vec![if descriptor {
                    AttributeArgument::Type(Type::Int32)
                } else {
                    AttributeArgument::Int32(42)
                }]
            );
            if descriptor {
                assert!(
                    decode_with_types(
                        make(),
                        &[1, 0, 255, 0, 0],
                        &indices,
                        |_| panic!("null must not resolve"),
                        None
                    )
                    .is_err()
                );
            }
        }
    }

    #[test]
    fn malformed_or_unsupported_attribute_data_is_rejected() {
        for signature in [
            &[0, 0, 1][..],
            &[0x20, 0, 8],
            &[0x20, 1, 1, 0x12],
            &[0x20, 0, 1, 0],
        ] {
            assert!(
                constructor(Type::Named("Marker".into()), "Marker", signature, |_, _| {
                    Err(invalid("enum not configured"))
                })
                .is_err()
            );
        }
        for blob in [
            &[0, 0, 0, 0][..],
            &[1, 0],
            &[1, 0, 0, 0, 0],
            &[1, 0, 1, 0, 0x55, 2, 1, b'F', 1],
            &[1, 0, 1, 0, 0x53, 2, 1, b'F', 2],
            &[1, 0, 1, 0, 0x53, 14, 1, b'F', 1, 0xff],
            &[1, 0, 2, 0, 0x53, 2, 1, b'F', 1, 0x54, 2, 1, b'F', 0],
        ] {
            assert!(decode(ctor(&[0x20, 0, 1]), blob).is_err(), "{blob:?}");
        }
    }
}

// Compiler annotation data, not an executable custom-attribute constructor.
pub(super) fn nullable(
    signature: &[u8],
    data: &[u8],
    position: i32,
) -> Result<crate::metadata_origin::NullableAnnotation, Fault> {
    let uniform = signature == [0x20, 1, 1, 5];
    if !uniform && signature != [0x20, 1, 1, 0x1d, 5] {
        return Err(invalid("invalid nullable constructor"));
    }
    let mut c = Cursor::new(data);
    if c.u16()? != 1 {
        return Err(invalid("invalid nullable prolog"));
    }
    let count = if uniform { 1 } else { c.u32()? as usize };
    if !(1..=4096).contains(&count) {
        return Err(invalid("invalid nullable flag count"));
    }
    let flags = c.take(count)?.to_vec();
    if flags.iter().any(|flag| *flag > 2) || c.u16()? != 0 {
        return Err(invalid("invalid nullable flags/trailer"));
    }
    c.end()?;
    Ok(crate::metadata_origin::NullableAnnotation {
        position,
        flags,
        uniform,
    })
}
