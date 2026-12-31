//! Metadata-only queries. Results own snapshots and never retain guest objects.
use crate::{
    Fault, Limits, Module, TypeDescriptor, TypeIdentity, Value,
    metadata::{Function, Representation, Type, Visibility},
    metadata_origin::{SourceAccess, member_access},
};

struct QueryContext<'a> {
    module: &'a Module,
    source: bool,
}
impl std::ops::Deref for QueryContext<'_> {
    type Target = Module;
    fn deref(&self) -> &Module {
        self.module
    }
}

#[derive(Clone, Copy)]
pub(crate) enum Query {
    CustomAttributes,
    DeclaringType,
    MetadataToken,
    Module,
    Fields,
    Methods,
    Constructors,
    Properties,
    Interfaces,
    GenericArguments,
    GenericDefinition,
    MakeArray,
    ApplyGenericArgument,
    ApplyGenericArgumentCheck,
    Constituents,
    UnionCases,
    TupleElements,
    TupleNames,
    ElementType,
    CallableSignature,
    BaseType,
    Shape,
    DisplayName,
    EnumNames,
    EnumValues,
    EnumFormat,
    EnumUnderlying,
    EnumCount,
    EnumName,
    EnumBits,
    EnumBox,
}

impl Query {
    pub(crate) fn binding(name: &str) -> Option<(Self, bool, Type)> {
        let (query, integer, result) = match name {
            "neoCLR.Runtime.MemberCustomAttributes" => (
                Self::CustomAttributes,
                true,
                "System.Introspection.CustomAttributeData[]",
            ),
            "neoCLR.Runtime.TypeDeclaringType" => (
                Self::DeclaringType,
                false,
                "System.Optional<System.Introspection.TypeInfo>",
            ),
            "neoCLR.Runtime.TypeMetadataToken" => (Self::MetadataToken, false, "Int32"),
            "neoCLR.Runtime.TypeModule" => (Self::Module, false, "System.Introspection.ModuleInfo"),
            "neoCLR.Runtime.TypeFields" => (Self::Fields, true, "System.Introspection.FieldInfo[]"),
            "neoCLR.Runtime.TypeConstructors" => (
                Self::Constructors,
                true,
                "System.Introspection.ConstructorInfo[]",
            ),
            "neoCLR.Runtime.TypeMethods" => {
                (Self::Methods, true, "System.Introspection.MethodInfo[]")
            }
            "neoCLR.Runtime.TypeProperties" => (
                Self::Properties,
                true,
                "System.Introspection.PropertyInfo[]",
            ),
            "neoCLR.Runtime.TypeInterfaces" => (Self::Interfaces, false, "System.Type[]"),
            "neoCLR.Runtime.TypeTupleNames" => (Self::TupleNames, false, "String[]"),
            "neoCLR.Runtime.TypeTupleElements" => (Self::TupleElements, false, "System.Type[]"),
            "neoCLR.Runtime.TypeUnionCases" => (
                Self::UnionCases,
                false,
                "System.Introspection.UnionCaseInfo[]",
            ),
            "neoCLR.Runtime.TypeConstituents" => (Self::Constituents, false, "System.Type[]"),
            "neoCLR.Runtime.TypeApplyGenericArgument" => {
                (Self::ApplyGenericArgument, true, "RuntimeTypeHandle")
            }
            "neoCLR.Runtime.TypeApplyGenericArgumentCheck" => {
                (Self::ApplyGenericArgumentCheck, true, "Int32")
            }
            "neoCLR.Runtime.TypeMakeArray" => (Self::MakeArray, false, "RuntimeTypeHandle"),
            "neoCLR.Runtime.TypeGenericDefinition" => {
                (Self::GenericDefinition, false, "RuntimeTypeHandle")
            }
            "neoCLR.Runtime.TypeGenericArguments" => {
                (Self::GenericArguments, false, "System.Type[]")
            }
            "neoCLR.Runtime.TypeBaseType" => {
                (Self::BaseType, false, "System.Optional<System.Type>")
            }
            "neoCLR.Runtime.TypeCallableSignature" => (
                Self::CallableSignature,
                false,
                "System.Optional<System.Type>",
            ),
            "neoCLR.Runtime.TypeElementType" => {
                (Self::ElementType, false, "System.Optional<System.Type>")
            }
            "neoCLR.Runtime.EnumCount" => (Self::EnumCount, false, "Int32"),
            "neoCLR.Runtime.EnumName" => (Self::EnumName, true, "String"),
            "neoCLR.Runtime.EnumBits" => (Self::EnumBits, true, "Int32"),
            "neoCLR.Runtime.EnumBox" => (Self::EnumBox, true, "System.Object"),
            "neoCLR.Runtime.TypeEnumNames" => (Self::EnumNames, false, "String[]"),
            "neoCLR.Runtime.TypeEnumValues" => (Self::EnumValues, false, "System.Object[]"),
            "neoCLR.Runtime.EnumFormat" => (Self::EnumFormat, true, "String"),
            "neoCLR.Runtime.TypeEnumUnderlying" => (Self::EnumUnderlying, false, "System.Type"),
            "neoCLR.Runtime.TypeShape" => (Self::Shape, true, "Boolean"),
            "neoCLR.Runtime.TypeDisplayName" => (Self::DisplayName, true, "String"),
            _ => return None,
        };
        Some((
            query,
            integer,
            crate::assembler::parse_type(result).expect("reflection signature"),
        ))
    }

    pub(crate) fn invoke(
        self,
        module: &Module,
        args: &[Value],
        limits: &Limits,
    ) -> Result<Value, Fault> {
        self.invoke_profile(module, args, limits, false)
    }

    pub(crate) fn invoke_profile(
        self,
        module: &Module,
        args: &[Value],
        limits: &Limits,
        source: bool,
    ) -> Result<Value, Fault> {
        let context = QueryContext { module, source };
        let module = &context;
        let snapshot;
        let descriptor = if matches!(self, Self::CustomAttributes) {
            let Some(Value::ObjectReference(reference)) = args.first() else {
                return Err(Fault::new("attribute query requires TypeInfo"));
            };
            snapshot = reference.reference.read()?;
            let Value::Object { ty, fields } = &snapshot else {
                return Err(Fault::new("invalid TypeInfo snapshot"));
            };
            if crate::reflection_source::name(module, ty)
                != Some("System.Introspection.RuntimeNominalTypeInfo")
                || fields.len() != 1
            {
                return Err(Fault::new("invalid TypeInfo provider"));
            }
            fields.first()
        } else {
            args.first()
        };
        let Some(Value::RuntimeTypeHandle(handle)) = descriptor else {
            return Err(Fault::new("reflection requires type handle"));
        };
        let ty = from_identity(module, &handle.identity)?;
        if crate::compositions::is_compound(&ty)
            && matches!(
                self,
                Self::Fields
                    | Self::Methods
                    | Self::Constructors
                    | Self::Properties
                    | Self::Interfaces
                    | Self::BaseType
                    | Self::CustomAttributes
            )
        {
            return Err(Fault::new(
                "composition member and hierarchy queries are not supported",
            ));
        }
        let argument = match args.get(1) {
            Some(Value::Int32(n)) => *n,
            None => 0,
            _ => return Err(Fault::new("invalid reflection argument")),
        };
        // Method signatures admit descriptive open parameters. Other member
        // queries still require a closed owner in this preview.
        if handle.identity.contains_generic_parameters()
            && matches!(
                self,
                Self::Fields
                    | Self::Constructors
                    | Self::Properties
                    | Self::Interfaces
                    | Self::BaseType
            )
        {
            return Err(Fault::new(
                "open generic member reflection requires a closed type",
            ));
        }
        let definition = module.type_definition(&ty);
        let arguments = type_arguments(&ty);
        match self {
            Self::CustomAttributes => custom_attributes(module, &ty, argument, limits),
            Self::DeclaringType => {
                if let TypeIdentity::MethodGenericParameter { declaring_type, .. } =
                    &handle.identity
                {
                    return option(
                        module,
                        type_contract(module),
                        declaring_type
                            .as_deref()
                            .map(|id| {
                                crate::type_identity::describe_identity(module, id)
                                    .map(|descriptor| snapshot_type(module, descriptor))
                            })
                            .transpose()?,
                    );
                }
                let parent = match &handle.identity {
                    TypeIdentity::Definition { .. } => {
                        handle.declaring_type.as_ref().and_then(|id| {
                            module
                                .types
                                .iter()
                                .find(|d| d.definition.as_ref() == Some(id))
                        })
                    }
                    TypeIdentity::GenericParameter { definition, .. } => module
                        .types
                        .iter()
                        .find(|d| d.definition.as_ref() == Some(definition)),
                    _ => None,
                };
                option(
                    module,
                    type_contract(module),
                    parent
                        .map(|d| {
                            crate::type_identity::describe_definition(module, d)
                                .map(|v| snapshot_type(module, v))
                        })
                        .transpose()?,
                )
            }
            Self::MetadataToken => Ok(Value::Int32(crate::metadata_tokens::type_token(
                module,
                &handle.identity,
            )?)),
            Self::Module => {
                let d = crate::metadata_tokens::definition(module, &handle.identity)
                    .ok_or_else(|| Fault::new("missing type module"))?;
                crate::assembly_info::type_module_value(module, d)
            }
            Self::Shape => Ok(Value::Boolean(match argument {
                21 => {
                    matches!(&handle.identity, TypeIdentity::Definition { arguments, .. } if !arguments.is_empty())
                }
                22 => handle.identity.is_generic_definition(),
                23 => {
                    matches!(&handle.identity, TypeIdentity::Definition { arguments, .. } if !arguments.is_empty())
                        && !handle.identity.is_generic_definition()
                }
                24 => handle.identity.contains_generic_parameters(),
                20 => {
                    matches!(handle.identity, TypeIdentity::Definition { .. })
                        && definition.is_some_and(|d| d.before_field_init)
                }
                17 => matches!(
                    handle.identity,
                    TypeIdentity::GenericParameter { .. }
                        | TypeIdentity::MethodGenericParameter { .. }
                ),
                18 | 19 => match &handle.identity {
                    TypeIdentity::GenericParameter { definition, index } => {
                        let owner = module
                            .types
                            .iter()
                            .find(|d| d.definition.as_ref() == Some(definition))
                            .ok_or_else(|| Fault::new("missing generic parameter owner"))?;
                        let variance = owner
                            .generic_variance
                            .get(usize::from(*index))
                            .copied()
                            .unwrap_or(crate::metadata::Variance::Invariant);
                        variance
                            == if argument == 18 {
                                crate::metadata::Variance::Covariant
                            } else {
                                crate::metadata::Variance::Contravariant
                            }
                    }
                    _ => false,
                },
                12 => matches!(handle.identity, TypeIdentity::Definition { .. }),
                13 => matches!(handle.identity, TypeIdentity::Function { .. }),
                14 => matches!(handle.identity, TypeIdentity::Union(_)),
                15 => matches!(handle.identity, TypeIdentity::Intersection(_)),
                16 => matches!(handle.identity, TypeIdentity::Tuple(_)),
                8 => definition.is_some_and(|d| {
                    (d.is_reference_type || d.representation == Representation::Interface)
                        && !d.is_sealed
                        && !d.is_closed_hierarchy
                }),
                9 => definition.is_some_and(|d| d.is_closed_hierarchy),
                10 => definition.is_some_and(|d| {
                    d.custom_attributes.iter().any(|attribute| {
                        attribute.target_token.is_none()
                            && attribute
                                .constructor
                                .owner
                                .as_ref()
                                .and_then(|owner| crate::reflection_source::name(module, owner))
                                == Some("System.Runtime.CompilerServices.UnionAttribute")
                    })
                }),
                6 => definition.is_some_and(|d| d.enum_info.is_some()),
                7 => match &ty {
                    Type::Void
                    | Type::Single
                    | Type::Double
                    | Type::Int32
                    | Type::SByte
                    | Type::Byte
                    | Type::Int16
                    | Type::UInt16
                    | Type::Char
                    | Type::UInt32
                    | Type::Int64
                    | Type::UInt64
                    | Type::IntPtr
                    | Type::UIntPtr
                    | Type::Boolean
                    | Type::Value
                    | Type::RuntimeTypeHandle
                    | Type::Array(_)
                    | Type::Tuple(_)
                    | Type::Union(_) => true,
                    Type::Named(_) | Type::Constructed { .. } | Type::Scoped { .. } => definition
                        .is_some_and(|d| {
                            !d.is_reference_type && d.representation != Representation::Interface
                        }),
                    Type::String
                    | Type::Intersection(_)
                    | Type::FunctionReturn(_)
                    | Type::Function(_)
                    | Type::ByRef(_)
                    | Type::ReadOnlyByRef(_)
                    | Type::ArrayRef(_)
                    | Type::InterfaceRef(_)
                    | Type::Ptr(_)
                    | Type::TypeParameter(_)
                    | Type::MethodTypeParameter(_)
                    | Type::SelfType => false,
                },
                11 => publicly_visible(module, &ty),
                0 => matches!(ty, Type::Array(_) | Type::ArrayRef(_)),
                1 => matches!(ty, Type::ByRef(_) | Type::ReadOnlyByRef(_)),
                2 => matches!(ty, Type::Ptr(_)),
                4 => matches!(ty, Type::ReadOnlyByRef(_)),
                5 => definition.is_some_and(|d| {
                    d.is_abstract || d.representation == Representation::Interface
                }),
                3 => definition.is_some_and(|d| d.representation == Representation::Interface),
                _ => return Err(Fault::new("unknown type shape query")),
            })),
            Self::DisplayName => Ok(Value::String(
                (match argument {
                    0 if handle.identity.contains_generic_parameters() => handle.name.clone(),
                    0 if definition.is_some_and(|d| {
                        d.origin.is_some()
                            || !d.generic_parameters.is_empty()
                                && handle.generic_arguments.iter().any(|a| {
                                    matches!(a.identity, TypeIdentity::GenericParameter { .. })
                                })
                    }) =>
                    {
                        handle.name.clone()
                    }
                    0 => crate::type_identity::signature_name(&ty)?,
                    1 => {
                        let mut outer = definition;
                        while let Some(parent) = outer
                            .and_then(|d| crate::type_identity::declaring_definition(module, d))
                        {
                            outer = Some(parent);
                        }
                        outer
                            .and_then(|d| {
                                d.origin
                                    .as_ref()
                                    .map_or(d.name.as_str(), |o| o.name.as_str())
                                    .rsplit_once('.')
                            })
                            .map_or("", |(namespace, _)| namespace)
                            .to_owned()
                    }
                    _ => return Err(Fault::new("unknown type name query")),
                })
                .into(),
            )),
            Self::EnumCount | Self::EnumName | Self::EnumBits | Self::EnumBox => {
                let info = definition
                    .and_then(|d| d.enum_info.as_ref())
                    .ok_or_else(|| Fault::new("enum parsing requires an enum type"))?;
                if info.underlying != Type::Int32 {
                    return Err(Fault::new(
                        "enum parsing requires the supported Int32 representation",
                    ));
                }
                match self {
                    Self::EnumCount => Ok(Value::Int32(info.members.len() as i32)),
                    Self::EnumBox => Ok(Value::Erased(Box::new(Value::Object {
                        ty: ty.clone(),
                        fields: vec![Value::Int32(argument)],
                    }))),
                    _ => {
                        let member = info
                            .members
                            .get(argument as usize)
                            .ok_or_else(|| Fault::new("enum member index out of range"))?;
                        Ok(if matches!(self, Self::EnumName) {
                            Value::String(member.name.clone().into())
                        } else {
                            Value::Int32(member.value)
                        })
                    }
                }
            }
            Self::EnumNames | Self::EnumValues | Self::EnumFormat | Self::EnumUnderlying => {
                let info = definition
                    .and_then(|d| d.enum_info.as_ref())
                    .ok_or_else(|| Fault::new("enum reflection requires an enum type"))?;
                if matches!(self, Self::EnumUnderlying) {
                    return type_value(module, &info.underlying);
                }
                if matches!(self, Self::EnumFormat) {
                    return Ok(Value::String(crate::enums::format(info, argument).into()));
                }
                let members = crate::enums::members(info);
                if matches!(self, Self::EnumValues) {
                    return array(
                        "System.Object",
                        members.into_iter().map(|member| {
                            // Internal snapshot request: materialization creates an
                            // exact enum box, not a box of its underlying integer.
                            Ok(Value::Erased(Box::new(Value::Object {
                                ty: ty.clone(),
                                fields: vec![Value::Int32(member.value)],
                            })))
                        }),
                        limits,
                    );
                }
                array(
                    "String",
                    members
                        .into_iter()
                        .map(|m| Ok(Value::String(m.name.clone().into()))),
                    limits,
                )
            }
            Self::ApplyGenericArgument | Self::ApplyGenericArgumentCheck => {
                let Some(Value::RuntimeTypeHandle(value)) = args.get(2) else {
                    return Err(Fault::new(
                        "generic construction requires an argument handle",
                    ));
                };
                let result =
                    crate::type_identity::apply_generic_argument(module, handle, argument, value);
                if matches!(self, Self::ApplyGenericArgumentCheck) {
                    Ok(Value::Int32(if result.is_ok() { 0 } else { 1 }))
                } else {
                    result.map(|value| Value::RuntimeTypeHandle(Box::new(value)))
                }
            }
            Self::MakeArray => {
                if handle.identity.contains_generic_parameters()
                    || matches!(
                        ty,
                        Type::Void
                            | Type::ByRef(_)
                            | Type::ReadOnlyByRef(_)
                            | Type::Ptr(_)
                            | Type::RuntimeTypeHandle
                    )
                {
                    return Err(Fault::new("unsupported array element type"));
                }
                Ok(Value::RuntimeTypeHandle(Box::new(
                    crate::type_identity::describe(module, &Type::ArrayRef(Box::new(ty)))?,
                )))
            }
            Self::GenericDefinition => Ok(Value::RuntimeTypeHandle(Box::new(
                crate::type_identity::generic_definition(module, handle)?,
            ))),
            Self::BaseType => option(
                module,
                type_contract(module),
                crate::inheritance::base(module, &ty)?
                    .as_ref()
                    .map(|base| type_value(module, base))
                    .transpose()?,
            ),
            Self::CallableSignature => option(
                module,
                type_contract(module),
                definition
                    .and_then(|owner| owner.callable_signature.as_ref())
                    .map(|signature| {
                        crate::type_identity::describe_member(module, signature, Some(handle), None)
                            .map(|descriptor| snapshot_type(module, descriptor))
                    })
                    .transpose()?,
            ),
            Self::ElementType => option(
                module,
                type_contract(module),
                match &handle.identity {
                    TypeIdentity::Array(t)
                    | TypeIdentity::ArrayRef(t)
                    | TypeIdentity::ByRef(t)
                    | TypeIdentity::ReadOnlyByRef(t)
                    | TypeIdentity::Ptr(t) => Some(snapshot_type(
                        module,
                        crate::type_identity::describe_identity(module, t)?,
                    )),
                    _ => None,
                },
            ),
            Self::TupleNames => {
                if !matches!(ty, Type::Tuple(_)) {
                    return Err(Fault::new("name query requires a structural tuple"));
                }
                array(
                    "String",
                    handle.tuple_elements.iter().enumerate().map(|(index, _)| {
                        let name = handle
                            .tuple_element_names
                            .get(index)
                            .and_then(|name| name.clone())
                            .unwrap_or_else(|| format!("Item{}", index + 1));
                        Ok(Value::String(name.into()))
                    }),
                    limits,
                )
            }
            Self::TupleElements => {
                if !matches!(ty, Type::Tuple(_)) {
                    return Err(Fault::new("element query requires a structural tuple"));
                }
                array(
                    type_contract(module),
                    handle
                        .tuple_elements
                        .iter()
                        .map(|d| Ok(snapshot_type(module, d.clone()))),
                    limits,
                )
            }
            Self::UnionCases => array(
                "System.Introspection.UnionCaseInfo",
                crate::union_metadata::cases(module, &ty)?
                    .into_iter()
                    .map(|case| {
                        Ok(Value::Object {
                            ty: Type::from_name("System.Introspection.UnionCaseInfo"),
                            fields: vec![
                                Value::String(case.name.into()),
                                Value::Int32(case.ordinal),
                                snapshot_type(
                                    module,
                                    crate::type_identity::describe_definition(
                                        module,
                                        module.type_definition(&case.ty).ok_or_else(|| {
                                            Fault::new("missing union case definition")
                                        })?,
                                    )?,
                                ),
                            ],
                        })
                    }),
                limits,
            ),
            Self::Constituents => {
                if !crate::compositions::is_compound(&ty) {
                    return Err(Fault::new(
                        "constituent query requires a structural composition",
                    ));
                }
                array(
                    type_contract(module),
                    handle
                        .constituents
                        .iter()
                        .map(|d| Ok(snapshot_type(module, d.clone()))),
                    limits,
                )
            }
            Self::GenericArguments => array(
                type_contract(module),
                handle
                    .generic_arguments
                    .iter()
                    .map(|d| Ok(snapshot_type(module, d.clone()))),
                limits,
            ),
            Self::Interfaces => {
                let interfaces = if definition.is_some() {
                    crate::interfaces::closure(module, &ty)?
                } else {
                    Vec::new()
                };
                array(
                    type_contract(module),
                    interfaces
                        .iter()
                        .filter(|t| **t != ty)
                        .map(|t| type_value(module, t)),
                    limits,
                )
            }
            Self::Fields => {
                validate_flags(argument)?;
                let mut fields = vec![];
                if let Some(d) = definition {
                    let declarations = d
                        .fields
                        .iter()
                        .enumerate()
                        .map(|(i, f)| {
                            (
                                f.name.as_str(),
                                f.ty.clone(),
                                crate::metadata_origin::field_access(d, i),
                                false,
                                d.origin
                                    .as_ref()
                                    .is_some_and(|o| o.field_readonly.get(i) == Some(&true)),
                                None,
                            )
                        })
                        .chain(d.static_fields.iter().map(|f| {
                            (
                                f.name.as_str(),
                                f.ty.clone(),
                                match f.visibility {
                                    Visibility::Public => SourceAccess::Public,
                                    Visibility::Internal => SourceAccess::Assembly,
                                    Visibility::Private => SourceAccess::Private,
                                    Visibility::Protected => SourceAccess::Family,
                                },
                                true,
                                f.readonly,
                                None,
                            )
                        }))
                        .chain(d.literal_fields.iter().map(|f| {
                            (
                                f.name.as_str(),
                                f.value.ty(),
                                match f.visibility {
                                    Visibility::Public => SourceAccess::Public,
                                    Visibility::Internal => SourceAccess::Assembly,
                                    Visibility::Private => SourceAccess::Private,
                                    Visibility::Protected => SourceAccess::Family,
                                },
                                true,
                                false,
                                Some(f.value.clone()),
                            )
                        }))
                        .chain(d.enum_info.iter().flat_map(|e| &e.members).map(|member| {
                            (
                                member.name.as_str(),
                                ty.clone(),
                                SourceAccess::Public,
                                true,
                                false,
                                Some(crate::metadata::LiteralValue::Int32(member.value)),
                            )
                        }));
                    for (index, (name, ty, access, is_static, readonly, constant)) in
                        declarations.enumerate()
                    {
                        if !selected(
                            argument,
                            if access == SourceAccess::Public {
                                Visibility::Public
                            } else {
                                Visibility::Private
                            },
                            is_static,
                        ) {
                            continue;
                        }
                        fields.push(member_record(
                            module,
                            crate::metadata_tokens::member(module, d, index, false)?,
                            "System.Introspection.FieldInfo",
                            vec![
                                Value::String(name.into()),
                                snapshot_type(module, (**handle).clone()),
                                type_value(module, &ty.substitute_type_parameters(arguments)?)?,
                                Value::Boolean(access == SourceAccess::Public),
                                Value::Boolean(access == SourceAccess::Private),
                                Value::Boolean(access == SourceAccess::Assembly),
                                Value::Boolean(is_static),
                                index_value(index)?,
                                Value::Boolean(readonly),
                                Value::Boolean(constant.is_some()),
                                constant
                                    .map(|n| {
                                        n.instruction().map(|op| {
                                            Value::Erased(Box::new(match op {
                                                crate::metadata::Instruction::Int(v) => {
                                                    Value::Int32(v)
                                                }
                                                crate::metadata::Instruction::Float32 { bits } => {
                                                    Value::Single(f32::from_bits(bits))
                                                }
                                                crate::metadata::Instruction::Float64 { bits } => {
                                                    Value::Double(f64::from_bits(bits))
                                                }
                                                _ => unreachable!("literal instruction"),
                                            }))
                                        })
                                    })
                                    .transpose()?
                                    .unwrap_or_else(|| {
                                        Value::NullObjectReference(Type::from_name("System.Object"))
                                    }),
                            ],
                        )?);
                    }
                }
                array(
                    "System.Introspection.FieldInfo",
                    fields.into_iter().map(Ok),
                    limits,
                )
            }
            Self::Methods | Self::Constructors => {
                let constructors = matches!(self, Self::Constructors);
                validate_flags(argument)?;
                if matches!(ty, Type::Function(_)) && !constructors {
                    let members = [
                        crate::function_objects::contract(module, &ty)?,
                        crate::function_objects::function_getter(module, &ty)?,
                        crate::function_objects::to_string_contract(module, &ty)?,
                        crate::function_objects::object_contract(module, &ty, "Equals")?,
                        crate::function_objects::object_contract(module, &ty, "GetHashCode")?,
                    ];
                    return array(
                        "System.Introspection.MethodInfo",
                        members
                            .iter()
                            .filter(|_| selected(argument, Visibility::Public, false))
                            .map(|f| method(module, &ty, f, &[], limits)),
                        limits,
                    );
                }
                let owner = definition.map(|d| d.open_type());
                array(
                    if constructors {
                        "System.Introspection.ConstructorInfo"
                    } else {
                        "System.Introspection.MethodInfo"
                    },
                    module
                        .functions
                        .iter()
                        .filter(|f| {
                            owner.is_some()
                                && f.owner == owner
                                && (f.name.ends_with("..ctor")
                                    || crate::type_initialization::is_initializer(f))
                                    == constructors
                                && selected(
                                    argument,
                                    if member_access(f) == SourceAccess::Public {
                                        Visibility::Public
                                    } else {
                                        Visibility::Private
                                    },
                                    !f.instance,
                                )
                        })
                        .map(|f| method(module, &ty, f, arguments, limits)),
                    limits,
                )
            }
            Self::Properties => {
                validate_flags(argument)?;
                if matches!(ty, Type::Function(_)) {
                    let getter = crate::function_objects::function_getter(module, &ty)?;
                    return array(
                        "System.Introspection.PropertyInfo",
                        selected(argument, Visibility::Public, false).then(|| {
                            member_record(
                                module,
                                0,
                                "System.Introspection.PropertyInfo",
                                vec![
                                    Value::String("Function".into()),
                                    type_value(module, &ty)?,
                                    type_value(module, &getter.returns)?,
                                    Value::Boolean(false),
                                    Value::Boolean(true),
                                    Value::Boolean(false),
                                    Value::Int32(-1),
                                    array(
                                        "System.Introspection.ParameterInfo",
                                        std::iter::empty(),
                                        limits,
                                    )?,
                                    option(
                                        module,
                                        "System.Introspection.MethodInfo",
                                        Some(method(module, &ty, &getter, &[], limits)?),
                                    )?,
                                    option(module, "System.Introspection.MethodInfo", None)?,
                                ],
                            )
                        }),
                        limits,
                    );
                }
                array(
                    "System.Introspection.PropertyInfo",
                    definition
                        .into_iter()
                        .flat_map(|d| d.properties.iter().enumerate())
                        .filter_map(|(index, p)| {
                            let result = (|| {
                                let mut p = p.clone();
                                p.map_types(|t| t.substitute_type_parameters(arguments))?;
                                let getter = p
                                    .getter
                                    .as_ref()
                                    .map(|r| crate::vm::resolve(module, r))
                                    .transpose()?;
                                let setter = p
                                    .setter
                                    .as_ref()
                                    .map(|r| crate::vm::resolve(module, r))
                                    .transpose()?;
                                // A public accessor makes the property public; private accessors do not
                                // make a public property part of a NonPublic-only enumeration.
                                let public = getter
                                    .iter()
                                    .chain(&setter)
                                    .any(|f| member_access(f) == SourceAccess::Public);
                                if !selected(
                                    argument,
                                    if public {
                                        Visibility::Public
                                    } else {
                                        Visibility::Private
                                    },
                                    !p.instance,
                                ) {
                                    return Ok(None);
                                }
                                let parameters = parameters(
                                    module,
                                    getter.as_ref().or(setter.as_ref()),
                                    &ty,
                                    3, // Property identity, distinct from its accessor method.
                                    index,
                                    &p.parameters,
                                    &[],
                                    &[],
                                    &[],
                                    &[],
                                    limits,
                                )?;
                                let get = getter
                                    .as_ref()
                                    .map(|f| method(module, &ty, f, &[], limits))
                                    .transpose()?;
                                let set = setter
                                    .as_ref()
                                    .map(|f| method(module, &ty, f, &[], limits))
                                    .transpose()?;
                                Ok(Some(member_record(
                                    module,
                                    crate::metadata_tokens::member(
                                        module,
                                        definition.unwrap(),
                                        index,
                                        true,
                                    )?,
                                    "System.Introspection.PropertyInfo",
                                    vec![
                                        Value::String(p.name.into()),
                                        snapshot_type(module, (**handle).clone()),
                                        type_value(module, &p.ty)?,
                                        Value::Boolean(!p.instance),
                                        Value::Boolean(getter.is_some()),
                                        Value::Boolean(setter.is_some()),
                                        index_value(index)?,
                                        parameters,
                                        option(module, "System.Introspection.MethodInfo", get)?,
                                        option(module, "System.Introspection.MethodInfo", set)?,
                                    ],
                                )?))
                            })();
                            match result {
                                Ok(None) => None,
                                Ok(Some(v)) => Some(Ok(v)),
                                Err(e) => Some(Err(e)),
                            }
                        }),
                    limits,
                )
            }
        }
    }
}

fn selected(flags: i32, visibility: Visibility, is_static: bool) -> bool {
    flags & if is_static { 8 } else { 4 } != 0
        && flags
            & if visibility == Visibility::Public {
                16
            } else {
                32
            }
            != 0
}
fn validate_flags(flags: i32) -> Result<(), Fault> {
    if flags & !62 != 0 {
        Err(Fault::new("unsupported BindingFlags bits"))
    } else {
        Ok(())
    }
}
fn type_arguments(ty: &Type) -> &[Type] {
    ty.generic_arguments()
}
fn index_value(index: usize) -> Result<Value, Fault> {
    Ok(Value::Int32(
        i32::try_from(index).map_err(|_| Fault::new("metadata index exceeds Int32"))?,
    ))
}
fn record(name: &str, fields: Vec<Value>) -> Value {
    Value::Object {
        ty: Type::from_name(name),
        fields,
    }
}
/// Shared metadata-only recipe used by interpreted and retained native queries.
#[cfg(feature = "native-metadata")]
pub(crate) fn custom_attribute_snapshot(
    module: &Module,
    owner: &Type,
    token: i32,
) -> Result<Value, Fault> {
    custom_attributes(
        &QueryContext {
            module,
            source: true,
        },
        owner,
        token,
        &Limits::default(),
    )
}

fn custom_attributes(
    module: &QueryContext,
    owner: &Type,
    argument: i32,
    limits: &Limits,
) -> Result<Value, Fault> {
    let mut attributes = Vec::new();
    if let Some(d) = module.type_definition(owner) {
        let token = u32::try_from(argument).map_err(|_| Fault::new("invalid attribute target"))?;
        if token != 0 {
            let handle = crate::type_identity::describe_loaded(module, owner)?;
            let own = crate::metadata_tokens::type_token(module, &handle.identity)? as u32;
            attributes.extend(d.custom_attributes.iter().filter(|a| {
                a.target_token == Some(token) || a.target_token.is_none() && token == own
            }));
            for f in &module.functions {
                if let (Some(origin), Some(owner)) = (&f.origin, &d.origin) {
                    if origin.assembly == owner.assembly && origin.module == owner.module {
                        attributes.extend(f.custom_attributes.iter().filter(|a| {
                            a.target_token == Some(token)
                                || a.target_token.is_none() && token == origin.token
                        }));
                    }
                }
            }
        }
    }
    array(
        "System.Introspection.CustomAttributeData",
        attributes
            .into_iter()
            .map(|a| attribute_data(module, a, limits)),
        limits,
    )
}

fn attribute_data(
    module: &QueryContext,
    attribute: &crate::metadata::CustomAttribute,
    limits: &Limits,
) -> Result<Value, Fault> {
    use crate::metadata::AttributeArgument as A;
    let owner = attribute
        .constructor
        .owner
        .as_ref()
        .ok_or_else(|| Fault::new("missing attribute type"))?;
    let constructor = crate::vm::resolve(module, &attribute.constructor)?;
    let arguments = array(
        "System.Introspection.CustomAttributeTypedArgument",
        attribute
            .arguments
            .iter()
            .zip(&attribute.constructor.parameters)
            .map(|(argument, ty)| {
                let value = match argument {
                    A::Type(ty) => Value::Erased(Box::new(type_value(module, ty)?)),
                    A::String(Some(value)) => {
                        Value::Erased(Box::new(Value::String(value.clone().into())))
                    }
                    A::String(None) => Value::NullObjectReference(Type::from_name("System.Object")),
                    // Like CLR CustomAttributeTypedArgument, enum identity is in ArgumentType;
                    // Value is its underlying integral value, not a boxed enum instance.
                    A::Int32(value) => Value::Erased(Box::new(Value::Int32(*value))),
                    A::Boolean(value) => Value::Erased(Box::new(Value::Boolean(*value))),
                };
                Ok(record(
                    "System.Introspection.CustomAttributeTypedArgument",
                    vec![type_value(module, ty)?, value],
                ))
            }),
        limits,
    )?;
    // Preserve fixed-only snapshots for the independent legacy bootstrap profile.
    // A library without the named-data descriptor must reject, never drop, named data.
    let supports_named = module.types.iter().any(|definition| {
        crate::reflection_source::name(module, &Type::Named(definition.name.clone()))
            == Some("System.Introspection.CustomAttributeNamedArgument")
    });
    if !supports_named && !attribute.named_arguments.is_empty() {
        return Err(Fault::new(
            "named attribute inspection requires the updated CustomAttributeNamedArgument library contract",
        ));
    }
    let mut fields = vec![
        type_value(module, owner)?,
        method(module, owner, &constructor, &[], limits)?,
        arguments,
    ];
    if !supports_named {
        return Ok(record("System.Introspection.CustomAttributeData", fields));
    }
    let named = array(
        "System.Introspection.CustomAttributeNamedArgument",
        attribute.named_arguments.iter().map(|argument| {
            let (ty, value) = match &argument.value {
                A::Type(ty) => (
                    Type::from_name(type_contract(module)),
                    Value::Erased(Box::new(type_value(module, ty)?)),
                ),
                A::String(value) => (
                    Type::String,
                    match value {
                        Some(value) => Value::Erased(Box::new(Value::String(value.clone().into()))),
                        None => Value::NullObjectReference(Type::from_name("System.Object")),
                    },
                ),
                A::Int32(value) => (Type::Int32, Value::Erased(Box::new(Value::Int32(*value)))),
                A::Boolean(value) => (
                    Type::Boolean,
                    Value::Erased(Box::new(Value::Boolean(*value))),
                ),
            };
            Ok(record(
                "System.Introspection.CustomAttributeNamedArgument",
                vec![
                    Value::String(argument.name.clone().into()),
                    Value::Boolean(argument.is_field),
                    record(
                        "System.Introspection.CustomAttributeTypedArgument",
                        vec![type_value(module, &ty)?, value],
                    ),
                ],
            ))
        }),
        limits,
    )?;
    fields.push(named);
    Ok(record("System.Introspection.CustomAttributeData", fields))
}

fn member_record(
    module: &QueryContext,
    token: i32,
    name: &str,
    mut fields: Vec<Value>,
) -> Result<Value, Fault> {
    if type_contract(module) == "System.Introspection.TypeInfo" {
        fields.insert(2, Value::Int32(token));
        fields.insert(3, option(module, "System.Introspection.ModuleInfo", None)?);
    } else if name == "System.Introspection.FieldInfo" {
        // The legacy System.Type profile has an eight-field descriptor layout.
        // The appended facts belong to the source-owned TypeInfo provider API.
        fields.truncate(8);
    }
    Ok(record(name, fields))
}
fn type_contract(module: &QueryContext) -> &'static str {
    if module.source
        || module
            .type_definition(&Type::from_name("System.Introspection.TypeInfo"))
            .is_some_and(|d| d.representation == Representation::Interface)
    {
        "System.Introspection.TypeInfo"
    } else {
        "System.Type"
    }
}
pub(crate) fn wrap_type(module: &Module, descriptor: TypeDescriptor, source: bool) -> Value {
    snapshot_type(&QueryContext { module, source }, descriptor)
}
fn snapshot_type(module: &QueryContext, descriptor: TypeDescriptor) -> Value {
    record(
        type_contract(module),
        vec![Value::RuntimeTypeHandle(Box::new(descriptor))],
    )
}
fn type_value(module: &QueryContext, ty: &Type) -> Result<Value, Fault> {
    Ok(snapshot_type(
        module,
        crate::type_identity::describe_loaded(module, ty)?,
    ))
}
fn option(module: &QueryContext, name: &str, value: Option<Value>) -> Result<Value, Fault> {
    if module.source {
        // A private snapshot recipe, consumed before any value reaches guest code.
        // The expected signature supplies the scoped Option/case identities.
        return Ok(record(
            "$ReflectionSnapshot.Option",
            match value {
                Some(value) => vec![Value::Boolean(true), value],
                None => vec![Value::Boolean(false)],
            },
        ));
    }
    let element = crate::assembler::parse_type(name)?;
    let ty = Type::Constructed {
        definition: "System.Optional".into(),
        arguments: vec![element.clone()],
    };
    let some_type = Type::Constructed {
        definition: "System.Optional.Some".into(),
        arguments: vec![element],
    };
    let none_type = Type::from_name("System.Optional.None");
    let layout = crate::inheritance::fields(module, &ty)?;
    let fields = match layout.as_slice() {
        [stored] if stored.ty == Type::Value => {
            // The separate Neo bootstrap profile retains its erased carrier ABI.
            let case = match value {
                Some(value) => Value::Object {
                    ty: some_type,
                    fields: vec![value],
                },
                None => record("System.Optional.None", vec![]),
            };
            vec![Value::Erased(Box::new(case))]
        }
        [tag, some, none]
            if tag.ty == Type::Byte && some.ty == some_type && none.ty == none_type =>
        {
            // Raven's library profile stores a discriminator and both case records.
            // Validate the closed storage contract before publishing the snapshot.
            let (tag, payload) = match value {
                Some(value) => (
                    1,
                    Value::Object {
                        ty: some_type,
                        fields: vec![value],
                    },
                ),
                None => (2, crate::initialization::default_value(module, &some_type)?),
            };
            vec![
                Value::Byte(tag),
                payload,
                record("System.Optional.None", vec![]),
            ]
        }
        _ => return Err(Fault::new("unsupported reflection Option storage contract")),
    };
    Ok(Value::Object { ty, fields })
}

pub(crate) fn array(
    name: &str,
    values: impl IntoIterator<Item = Result<Value, Fault>>,
    limits: &Limits,
) -> Result<Value, Fault> {
    let element = crate::assembler::parse_type(name)?;
    let mut elements = Vec::new();
    let mut usage = crate::arrays::Usage::default();
    for value in values {
        let mut unit = Value::Array {
            element: element.clone(),
            elements: vec![value?],
        };
        crate::arrays::measure(&unit, &mut usage, limits)?;
        let Value::Array { elements: one, .. } = &mut unit else {
            unreachable!()
        };
        elements.push(one.pop().unwrap());
    }
    Ok(Value::Array { element, elements })
}
fn has_method_metadata(module: &Module, f: &Function) -> bool {
    f.origin.is_some()
        || f.definition.as_ref().is_some_and(|id| {
            module
                .assemblies
                .iter()
                .any(|a| a.modules.contains(&id.module))
        })
}

fn member_owner(
    module: &Module,
    owner: &Type,
    f: &Function,
) -> Result<Option<TypeDescriptor>, Fault> {
    if f.owner.is_none() {
        return Ok(None);
    }
    if let Ok(descriptor) = crate::type_identity::describe_loaded(module, owner) {
        return Ok(Some(descriptor));
    }
    let definition = module
        .type_definition(owner)
        .ok_or_else(|| Fault::new("missing open method owner"))?;
    let descriptor = crate::type_identity::describe_definition(module, definition)?;
    Ok(Some(crate::type_identity::describe_member(
        module,
        owner,
        Some(&descriptor),
        None,
    )?))
}

fn member_type_value(
    module: &QueryContext,
    ty: &Type,
    owner: Option<&TypeDescriptor>,
    f: &Function,
) -> Result<Value, Fault> {
    Ok(snapshot_type(
        module,
        crate::type_identity::describe_member(module, ty, owner, Some(f))?,
    ))
}

// Keep the independent CLI parameter tables explicit at this metadata boundary.
#[allow(clippy::too_many_arguments)]
fn parameters(
    module: &QueryContext,
    function: Option<&Function>,
    declaring_type: &Type,
    member_kind: i32,
    member_index: usize,
    types: &[Type],
    names: &[Option<String>],
    out: &[usize],
    conditional: &[usize],
    readonly: &[usize],
    limits: &Limits,
) -> Result<Value, Fault> {
    let descriptor = function
        .map(|f| member_owner(module, declaring_type, f))
        .transpose()?
        .flatten();
    array(
        "System.Introspection.ParameterInfo",
        types.iter().enumerate().map(|(i, ty)| {
            let qualified = match ty {
                Type::ByRef(target) if readonly.contains(&i) => Type::ReadOnlyByRef(target.clone()),
                _ => ty.clone(),
            };
            let mut fields = vec![
                Value::String(
                    names
                        .get(i)
                        .and_then(|n| n.clone())
                        .unwrap_or_default()
                        .into(),
                ),
                index_value(i)?,
                if let Some(f) = function {
                    member_type_value(module, &qualified, descriptor.as_ref(), f)?
                } else {
                    type_value(module, &qualified)?
                },
                Value::Boolean(out.contains(&i)),
                Value::Boolean(conditional.contains(&i)),
                Value::Boolean(readonly.contains(&i) || matches!(ty, Type::ReadOnlyByRef(_))),
            ];
            if type_contract(module) == "System.Introspection.TypeInfo" {
                let f = function
                    .ok_or_else(|| Fault::new("parameter snapshot requires declaring member"))?;
                let synthesized = f.function_type.is_some() || !has_method_metadata(module, f);
                fields.push(Value::Int32(if synthesized {
                    0
                } else {
                    crate::metadata_tokens::parameter(module, f, i)?
                }));
                fields.push(option(
                    module,
                    "System.Introspection.ModuleInfo",
                    if synthesized {
                        None
                    } else {
                        Some(crate::assembly_info::function_module_value(module, f)?)
                    },
                )?);
                // Retain a compact owner key, not a member snapshot containing
                // this parameter list. Equality does not depend on token presence.
                fields.push(member_type_value(
                    module,
                    declaring_type,
                    descriptor.as_ref(),
                    f,
                )?);
                fields.push(Value::Int32(member_kind));
                fields.push(index_value(member_index)?);
                fields.push(Value::String(
                    format!(
                        "{:?}|{:?}|{member_kind}|{member_index}|{:?}",
                        f.definition, declaring_type, f.generic_arguments
                    )
                    .into(),
                ));
            }
            Ok(record("System.Introspection.ParameterInfo", fields))
        }),
        limits,
    )
}
fn method(
    module: &QueryContext,
    owner: &Type,
    f: &Function,
    arguments: &[Type],
    limits: &Limits,
) -> Result<Value, Fault> {
    let projected;
    let f = if let Some(signature) = &f.function_type {
        let mut value = f.clone();
        let signature = signature.substitute_type_parameters(arguments)?;
        value.function_type = Some(signature.clone());
        if matches!(signature, Type::Function(_)) {
            value.materialize_function_signature()?;
        } else {
            value.parameters.clear();
            value.parameter_names.clear();
            value.returns = Type::function_return(signature)?;
            value.no_result = false;
        }
        projected = value;
        &projected
    } else {
        f
    };
    let owner_descriptor = member_owner(module, owner, f)?;
    let is_generic = !f.generic_parameters.is_empty() || !f.generic_arguments.is_empty();
    let is_definition = is_generic && f.generic_arguments.is_empty();
    let generic_arguments = f
        .generic_arguments
        .iter()
        .map(|argument| {
            crate::type_identity::describe_member(module, argument, owner_descriptor.as_ref(), None)
        })
        .collect::<Result<Vec<_>, _>>()?;
    let contains_parameters = is_definition
        || generic_arguments
            .iter()
            .any(|argument| argument.identity.contains_generic_parameters())
        || owner_descriptor
            .as_ref()
            .is_some_and(|o| o.identity.contains_generic_parameters());
    let synthesized = f.definition.is_none() && matches!(owner, Type::Function(_));
    let definition_index = if synthesized {
        -1
    } else {
        i32::try_from(
            f.definition
                .as_ref()
                .ok_or_else(|| Fault::new("missing method identity"))?
                .index,
        )
        .map_err(|_| Fault::new("method definition index overflow"))?
    };
    let parameter_types = f
        .parameters
        .iter()
        .map(|t| t.substitute_type_parameters(arguments))
        .collect::<Result<Vec<_>, _>>()?;
    let mut result = member_record(
        module,
        if has_method_metadata(module, f) {
            crate::metadata_tokens::method(f)?
        } else {
            0
        },
        if f.name.ends_with("..ctor") || crate::type_initialization::is_initializer(f) {
            "System.Introspection.ConstructorInfo"
        } else {
            "System.Introspection.MethodInfo"
        },
        vec![
            Value::String(
                // Imported bodies may use escaped names. Preserve source names
                // for display without changing dispatch identities.
                if synthesized {
                    f.name.strip_prefix("$Function.").unwrap()
                } else {
                    f.origin
                        .as_ref()
                        .map(|origin| origin.name.as_str())
                        .unwrap_or_else(|| {
                            f.name
                                .strip_prefix(&format!(
                                    "{}.",
                                    owner.definition_name().unwrap_or("")
                                ))
                                .unwrap_or(&f.name)
                        })
                }
                .into(),
            ),
            member_type_value(module, owner, owner_descriptor.as_ref(), f)?,
            member_type_value(
                module,
                &f.returns.substitute_type_parameters(arguments)?,
                owner_descriptor.as_ref(),
                f,
            )?,
            Value::Boolean(!f.instance),
            Value::Boolean(member_access(f) == SourceAccess::Public),
            Value::Boolean(member_access(f) == SourceAccess::Private),
            Value::Boolean(member_access(f) == SourceAccess::Assembly),
            Value::Boolean(f.receiver_byref),
            Value::Int32(definition_index),
            parameters(
                module,
                Some(f),
                owner,
                if f.owner.is_none() { 4 } else { 2 }, // Module targets have no declaring-type identity.
                if synthesized {
                    match f.name.as_str() {
                        "$Function.Invoke" => 0,
                        "$Function.get_Function" => 1,
                        "$Function.ToString" => 2,
                        "$Function.Equals" => 3,
                        "$Function.GetHashCode" => 4,
                        _ => return Err(Fault::new("unknown synthesized Function member")),
                    }
                } else {
                    definition_index as usize
                },
                &parameter_types,
                &f.parameter_names,
                &f.out_parameters,
                &f.out_when_true,
                &f.readonly_parameters,
                limits,
            )?,
            Value::Boolean(f.receiver_readonly),
            Value::Boolean(
                f.is_virtual
                    || (crate::interfaces::is_contract(module, f)
                        && !crate::interfaces::is_helper(f)),
            ),
            Value::Boolean(f.is_override),
            Value::Boolean(crate::interfaces::is_bodyless(module, f)),
        ],
    )?;
    if type_contract(module) == "System.Introspection.TypeInfo"
        && !f.name.ends_with("..ctor")
        && !crate::type_initialization::is_initializer(f)
    {
        if let Value::Object { fields, .. } = &mut result {
            fields.extend([
                Value::Boolean(is_generic),
                Value::Boolean(is_definition),
                Value::Boolean(contains_parameters),
            ]);
            fields.push(Value::String(
                format!(
                    "{:?}|{:?}|{}|{:?}",
                    f.definition, owner, f.name, f.generic_arguments
                )
                .into(),
            ));
            let signature = f.function_type.clone().unwrap_or_else(|| {
                Type::Function(Box::new(crate::metadata::FunctionType {
                    parameters: f.parameters.clone(),
                    returns: f.returns.clone(),
                    no_result: f.no_result,
                    out_parameters: f.out_parameters.clone(),
                    out_when_true: f.out_when_true.clone(),
                }))
            });
            fields.push(member_type_value(
                module,
                &signature.substitute_type_parameters(arguments)?,
                owner_descriptor.as_ref(),
                f,
            )?);
        }
    }
    Ok(result)
}

/// Source recipes for ownerless function discovery, without creating a live binding.
pub(crate) fn module_function_snapshot(
    module: &Module,
    target: &Function,
    source: bool,
) -> Result<Value, Fault> {
    if target.owner.is_some() || target.instance {
        return Err(Fault::new(
            "module function snapshot requires a static ownerless definition",
        ));
    }
    let context = QueryContext { module, source };
    // Reuse the bound-function signature key privately. It is not a declaring type.
    let shape = Type::Function(Box::new(crate::metadata::FunctionType {
        parameters: target.argument_types(),
        returns: target.returns.clone(),
        no_result: target.no_result,
        out_parameters: target.out_parameters.clone(),
        out_when_true: target.out_when_true.clone(),
    }));
    let mut result = method(&context, &shape, target, &[], &Limits::default())?;
    if let Value::Object { fields, .. } = &mut result {
        fields[1] = Value::NullObjectReference(Type::from_name("System.Introspection.TypeInfo"));
        fields[3] = option(
            &context,
            "System.Introspection.ModuleInfo",
            Some(crate::assembly_info::function_module_value(module, target)?),
        )?;
    }
    Ok(result)
}

/// Method-level annotations only; parameter/return annotations are separate targets.
#[cfg(feature = "native-metadata")]
pub(crate) fn module_function_attributes(
    module: &Module,
    target: &Function,
    source: bool,
) -> Result<Value, Fault> {
    module_function_attributes_at(
        module,
        target,
        crate::metadata_tokens::method(target)?,
        source,
    )
}

pub(crate) fn module_function_attributes_at(
    module: &Module,
    target: &Function,
    token: i32,
    source: bool,
) -> Result<Value, Fault> {
    let context = QueryContext { module, source };
    let method = crate::metadata_tokens::method(target)?;
    array(
        "System.Introspection.CustomAttributeData",
        target
            .custom_attributes
            .iter()
            .filter(|attribute| {
                attribute
                    .target_token
                    .map_or(token == method, |selected| selected == token as u32)
            })
            .map(|attribute| attribute_data(&context, attribute, &Limits::default())),
        &Limits::default(),
    )
}

/// The binding's target descriptor, never the signature's synthesized Invoke.
pub(crate) fn bound_function(
    module: &Module,
    binding: &crate::Function,
    target: &Function,
    limits: &Limits,
) -> Result<Value, Fault> {
    bound_function_shape(module, &binding.ty, target, limits)
}

pub(crate) fn bound_function_shape(
    module: &Module,
    shape: &Type,
    target: &Function,
    limits: &Limits,
) -> Result<Value, Fault> {
    let context = QueryContext {
        module,
        // Source-owned descriptors have scoped physical names after linking.
        // Inspect their source identity rather than treating that as the legacy
        // System.Type profile with a shorter MethodInfo layout.
        source: module.types.iter().any(|definition| {
            definition.representation == Representation::Interface
                && definition
                    .origin
                    .as_ref()
                    .is_some_and(|origin| origin.name == "System.Introspection.TypeInfo")
        }),
    };
    let module = &context;
    let owner = target.owner.as_ref().unwrap_or(shape);
    // A module function has no nominal owner. Use the shape only as the internal
    // parameter identity key, and clear the public declaring type below.
    let mut result = method(module, owner, target, &[], limits)?;
    if let Value::Object { fields, .. } = &mut result {
        if target.owner.is_none() {
            fields[1] = Value::NullObjectReference(Type::from_name(type_contract(module)));
        }
        if type_contract(module) == "System.Introspection.TypeInfo"
            && has_method_metadata(module, target)
        {
            fields[3] = option(
                module,
                "System.Introspection.ModuleInfo",
                Some(crate::assembly_info::function_module_value(module, target)?),
            )?;
        }
    }
    Ok(result)
}

pub(crate) fn from_identity(module: &Module, identity: &TypeIdentity) -> Result<Type, Fault> {
    let nested = |id| from_identity(module, id).map(Box::new);
    Ok(match identity {
        TypeIdentity::Tuple(parts) => Type::Tuple(
            parts
                .iter()
                .map(|t| from_identity(module, t))
                .collect::<Result<Vec<_>, _>>()?
                .into(),
        ),
        TypeIdentity::Union(parts) | TypeIdentity::Intersection(parts) => {
            let parts = parts
                .iter()
                .map(|t| from_identity(module, t))
                .collect::<Result<Vec<_>, _>>()?;
            let ty = if matches!(identity, TypeIdentity::Union(_)) {
                Type::Union(parts)
            } else {
                Type::Intersection(parts)
            };
            crate::compositions::validate(module, &ty)?;
            ty
        }
        TypeIdentity::Function {
            parameters,
            returns,
            no_result,
            out_parameters,
            out_when_true,
        } => Type::Function(Box::new(crate::metadata::FunctionType {
            parameters: parameters
                .iter()
                .map(|t| from_identity(module, t))
                .collect::<Result<_, _>>()?,
            returns: *nested(returns)?,
            no_result: *no_result,
            out_parameters: out_parameters.clone(),
            out_when_true: out_when_true.clone(),
        })),
        TypeIdentity::GenericParameter { index, .. } => Type::TypeParameter(*index),
        TypeIdentity::MethodGenericParameter {
            definition, index, ..
        } => {
            let method = module
                .functions
                .iter()
                .find(|f| f.definition.as_ref() == Some(definition))
                .ok_or_else(|| Fault::new("method parameter belongs to another load set"))?;
            if usize::from(*index) >= method.generic_parameters.len() {
                return Err(Fault::new("method parameter index out of range"));
            }
            Type::MethodTypeParameter(*index)
        }
        TypeIdentity::FunctionReturn(t) => Type::function_return(*nested(t)?)?,
        TypeIdentity::ByRef(t) => Type::ByRef(nested(t)?),
        TypeIdentity::ReadOnlyByRef(t) => Type::ReadOnlyByRef(nested(t)?),
        TypeIdentity::Array(t) => Type::Array(nested(t)?),
        TypeIdentity::ArrayRef(t) => Type::ArrayRef(nested(t)?),
        TypeIdentity::Ptr(t) => Type::Ptr(nested(t)?),
        TypeIdentity::InterfaceRef(t) => Type::InterfaceRef(nested(t)?),
        TypeIdentity::Definition {
            definition,
            arguments,
        } => {
            let d = module
                .types
                .iter()
                .find(|d| d.definition.as_ref() == Some(definition))
                .ok_or_else(|| Fault::new("type handle belongs to another load set"))?;
            let arguments = arguments
                .iter()
                .map(|id| from_identity(module, id))
                .collect::<Result<Vec<_>, _>>()?;
            d.open_type().substitute_type_parameters(&arguments)?
        }
    })
}

/// Resolve the source-owned ModuleInfo provider in the contract's own assembly.
/// The descriptive name selects a known ABI; it never replaces the nominal identity.
pub(crate) fn source_module_provider(module: &Module, contract: &Type) -> Result<Type, Fault> {
    let interface = module
        .type_definition(contract)
        .ok_or_else(|| Fault::new("missing source ModuleInfo contract"))?;
    let origin = interface
        .origin
        .as_ref()
        .ok_or_else(|| Fault::new("missing source ModuleInfo identity"))?;
    if origin.name != "System.Introspection.ModuleInfo"
        || interface.representation != Representation::Interface
        || !interface.generic_parameters.is_empty()
        || interface.declaring_type.is_some()
    {
        return Err(Fault::new("invalid source ModuleInfo contract"));
    }
    let mut candidates = module.types.iter().filter(|definition| {
        definition.origin.as_ref().is_some_and(|candidate| {
            candidate.assembly == origin.assembly
                && candidate.module == origin.module
                && candidate.name == "System.Introspection.RuntimeModuleInfo"
        })
    });
    let provider = candidates
        .next()
        .ok_or_else(|| Fault::new("missing source ModuleInfo provider"))?;
    if candidates.next().is_some()
        || !provider.generic_parameters.is_empty()
        || provider.declaring_type.is_some()
        || !provider.is_reference_type
        || provider.is_abstract
    {
        return Err(Fault::new(
            "invalid or ambiguous source ModuleInfo provider",
        ));
    }
    let ty = provider.open_type();
    let fields = crate::inheritance::fields(module, &ty)?;
    if !module.reference_assignable(&ty, contract)
        || fields.len() != 2
        || fields.iter().any(|field| field.ty != Type::String)
        || fields[0].name != "StoredIdentity"
        || fields[1].name != "StoredName"
    {
        return Err(Fault::new("source ModuleInfo provider layout mismatch"));
    }
    Ok(ty)
}

pub(crate) fn materialize_result(
    module: &Module,
    heap: &mut crate::ManagedHeap,
    limits: &Limits,
    value: Value,
    expected: &Type,
) -> Result<Value, Fault> {
    if crate::reflection_source::uses_source(module, expected) {
        return crate::reflection_source::materialize(module, heap, limits, value, expected);
    }
    if expected != &Type::from_name("System.Introspection.ModuleInfo")
        && matches!(&value, Value::Object { ty, .. } if ty == &Type::from_name("System.Introspection.ModuleInfo"))
    {
        let ty = source_module_provider(module, expected)?;
        let Value::Object { fields, .. } = value else {
            unreachable!()
        };
        if fields.len() != 2
            || fields
                .iter()
                .any(|field| !matches!(field, Value::String(_)))
        {
            return Err(Fault::new("source ModuleInfo snapshot mismatch"));
        }
        if heap.len() >= limits.heap_objects {
            return Err(Fault::coded(
                crate::FaultCode::HeapLimitExceeded,
                "heap object limit exceeded",
            ));
        }
        let index = heap.allocate(Value::Object { ty, fields })?;
        return Ok(Value::ObjectReference(crate::value::ObjectReference {
            reference: heap.address(index)?,
            view: Some(expected.clone()),
        }));
    }
    materialize(module, heap, limits, value)
}

/// Project trusted metadata snapshots into the library's declared storage categories.
/// This is deliberately confined to reflection results, never arbitrary host inputs.
pub(crate) fn materialize(
    module: &Module,
    heap: &mut crate::ManagedHeap,
    limits: &Limits,
    value: Value,
) -> Result<Value, Fault> {
    fn build(
        module: &Module,
        heap: &mut crate::ManagedHeap,
        limits: &Limits,
        value: Value,
        depth: usize,
    ) -> Result<Value, Fault> {
        if depth > 64 {
            return Err(Fault::new("reflection snapshot nesting limit exceeded"));
        }
        match value {
            Value::Erased(value) if matches!(&*value, Value::Object { ty, .. } if module.type_definition(ty).is_some_and(|definition| definition.enum_info.is_some())) =>
            {
                let Value::Object { ref ty, ref fields } = *value else {
                    return Err(Fault::new("invalid boxed enum snapshot"));
                };
                if module
                    .type_definition(ty)
                    .is_none_or(|d| d.enum_info.is_none())
                    || !matches!(fields.as_slice(), [Value::Int32(_)])
                {
                    return Err(Fault::new("invalid boxed enum snapshot"));
                }
                if heap.len() >= limits.heap_objects {
                    return Err(Fault::coded(
                        crate::FaultCode::HeapLimitExceeded,
                        "heap object limit exceeded",
                    ));
                }
                let index = heap.allocate(*value)?;
                Ok(Value::ObjectReference(crate::value::ObjectReference {
                    reference: heap.address(index)?,
                    view: Some(Type::from_name("System.Object")),
                }))
            }
            Value::Erased(value)
                if matches!(
                    &*value,
                    Value::String(_) | Value::Int32(_) | Value::Boolean(_)
                ) =>
            {
                if heap.len() >= limits.heap_objects {
                    return Err(Fault::coded(
                        crate::FaultCode::HeapLimitExceeded,
                        "heap object limit exceeded",
                    ));
                }
                let index = heap.allocate(*value)?;
                Ok(Value::ObjectReference(crate::value::ObjectReference {
                    reference: heap.address(index)?,
                    view: Some(Type::from_name("System.Object")),
                }))
            }
            Value::Object { ty, fields } => {
                // Native snapshots name the descriptive contract. The Raven profile
                // realizes it with an internal provider; the legacy value profile
                // continues to use its declared record representation.
                let view = module
                    .type_definition(&ty)
                    .is_some_and(|definition| {
                        definition.representation == Representation::Interface
                    })
                    .then(|| ty.clone());
                let ty = if view.is_some() {
                    let name = ty
                        .definition_name()
                        .ok_or_else(|| Fault::new("missing snapshot contract"))?;
                    let provider = match name {
                        "System.Introspection.AssemblyInfo" => {
                            "System.Introspection.RuntimeAssemblyInfo"
                        }
                        "System.Introspection.ModuleInfo" => {
                            "System.Introspection.RuntimeModuleInfo"
                        }
                        "System.Introspection.TypeInfo" => {
                            if matches!(fields.first(), Some(Value::RuntimeTypeHandle(handle)) if matches!(handle.identity, TypeIdentity::Definition { .. }))
                            {
                                "System.Introspection.RuntimeNominalTypeInfo"
                            } else if matches!(fields.first(), Some(Value::RuntimeTypeHandle(handle)) if matches!(handle.identity, TypeIdentity::GenericParameter { .. } | TypeIdentity::MethodGenericParameter { .. }))
                            {
                                "System.Introspection.RuntimeGenericParameterTypeInfo"
                            } else if matches!(fields.first(), Some(Value::RuntimeTypeHandle(handle)) if matches!(handle.identity, TypeIdentity::Function { .. }))
                            {
                                "System.Introspection.RuntimeFunctionTypeInfo"
                            } else if matches!(fields.first(), Some(Value::RuntimeTypeHandle(handle)) if matches!(handle.identity, TypeIdentity::Union(_)))
                            {
                                "System.Introspection.RuntimeUnionTypeInfo"
                            } else if matches!(fields.first(), Some(Value::RuntimeTypeHandle(handle)) if matches!(handle.identity, TypeIdentity::Intersection(_)))
                            {
                                "System.Introspection.RuntimeIntersectionTypeInfo"
                            } else if matches!(fields.first(), Some(Value::RuntimeTypeHandle(handle)) if matches!(handle.identity, TypeIdentity::Tuple(_)))
                            {
                                "System.Introspection.RuntimeTupleTypeInfo"
                            } else {
                                "System.Introspection.RuntimeTypeInfo"
                            }
                        }
                        "System.Introspection.ParameterInfo" => {
                            "System.Introspection.RuntimeParameterInfo"
                        }
                        "System.Introspection.FieldInfo" => "System.Introspection.RuntimeFieldInfo",
                        "System.Introspection.ConstructorInfo" => {
                            "System.Introspection.RuntimeConstructorInfo"
                        }
                        "System.Introspection.MethodInfo" => {
                            "System.Introspection.RuntimeMethodInfo"
                        }
                        "System.Introspection.PropertyInfo" => {
                            "System.Introspection.RuntimePropertyInfo"
                        }
                        _ => return Err(Fault::new("unsupported runtime snapshot contract")),
                    };
                    let provider = Type::from_name(provider);
                    if !module.is_reference_type(&provider)
                        || !module.reference_assignable(&provider, &ty)
                    {
                        return Err(Fault::new("missing runtime snapshot provider"));
                    }
                    provider
                } else {
                    ty
                };
                let layout = crate::inheritance::fields(module, &ty)?;
                if fields.len() != layout.len() {
                    return Err(Fault::new("reflection snapshot field count mismatch"));
                }
                let fields = fields
                    .into_iter()
                    .zip(&layout)
                    .map(|(v, field)| {
                        let v = build(module, heap, limits, v, depth + 1)?;
                        if let (Value::Array { element, .. }, Type::ArrayRef(expected)) =
                            (&v, &field.ty)
                        {
                            if element != expected.as_ref() {
                                return Err(Fault::new("reflection array element mismatch"));
                            }
                            if heap.len() >= limits.heap_objects {
                                return Err(Fault::coded(
                                    crate::FaultCode::HeapLimitExceeded,
                                    "heap object limit exceeded",
                                ));
                            }
                            let index = heap.allocate(v)?;
                            return Ok(Value::ObjectReference(crate::value::ObjectReference {
                                reference: heap.address(index)?,
                                view: Some(field.ty.clone()),
                            }));
                        }
                        Ok(v)
                    })
                    .collect::<Result<Vec<_>, Fault>>()?;
                let value = Value::Object {
                    ty: ty.clone(),
                    fields,
                };
                if module.is_reference_type(&ty) {
                    if heap.len() >= limits.heap_objects {
                        return Err(Fault::coded(
                            crate::FaultCode::HeapLimitExceeded,
                            "heap object limit exceeded",
                        ));
                    }
                    let index = heap.allocate(value)?;
                    Ok(Value::ObjectReference(crate::value::ObjectReference {
                        reference: heap.address(index)?,
                        view,
                    }))
                } else {
                    Ok(value)
                }
            }
            Value::Array { element, elements } => Ok(Value::Array {
                element,
                elements: elements
                    .into_iter()
                    .map(|v| build(module, heap, limits, v, depth + 1))
                    .collect::<Result<Vec<_>, _>>()?,
            }),
            Value::Erased(value) => Ok(Value::Erased(Box::new(build(
                module,
                heap,
                limits,
                *value,
                depth + 1,
            )?))),
            value => Ok(value),
        }
    }
    build(module, heap, limits, value, 0)
}

// Source visibility already includes every enclosing type. Compound types must
// also expose only visible element/argument types; visibility grants no execution.
fn publicly_visible(module: &Module, ty: &Type) -> bool {
    match ty {
        Type::Union(parts) => parts.iter().all(|t| publicly_visible(module, t)),
        Type::Function(shape) => shape
            .parameters
            .iter()
            .chain(std::iter::once(&shape.returns))
            .all(|t| publicly_visible(module, t)),
        Type::Array(t)
        | Type::ArrayRef(t)
        | Type::ByRef(t)
        | Type::ReadOnlyByRef(t)
        | Type::Ptr(t)
        | Type::InterfaceRef(t) => publicly_visible(module, t),
        Type::TypeParameter(_) | Type::MethodTypeParameter(_) => true,
        _ => {
            module.type_definition(ty).is_none_or(|d| {
                d.visibility == crate::metadata::Visibility::Public
                    && d.origin
                        .as_ref()
                        .is_none_or(|o| o.publicly_visible == Some(true))
            }) && ty
                .generic_arguments()
                .iter()
                .all(|t| publicly_visible(module, t))
        }
    }
}

#[cfg(test)]
mod visibility_tests {
    use super::*;

    #[test]
    fn union_visibility_requires_visible_constituents() {
        let mut module = crate::assemble(".module Visibility\n.type Item\n.end\n").unwrap();
        let union = Type::Union(vec![Type::Named("Item".into()), Type::Int32]);
        module.types[0].visibility = crate::metadata::Visibility::Public;
        assert!(publicly_visible(&module, &union));
        module.types[0].visibility = crate::metadata::Visibility::Private;
        assert!(!publicly_visible(&module, &union));
    }

    #[test]
    fn generic_parameter_variance_follows_declaration_identity() {
        let module = crate::assemble(".module VarianceInfo\n.interface Producer<T>\n.variance out\n.end\n.interface Consumer<T>\n.variance in\n.end\n.type class Fixed<T>\n.end\n").unwrap();
        for (i, expected) in [
            (0, [true, true, false]),
            (1, [true, false, true]),
            (2, [true, false, false]),
        ] {
            let descriptor =
                crate::type_identity::describe_definition(&module, &module.types[i]).unwrap();
            let parameter = &descriptor.generic_arguments[0];
            for (selector, expected) in (17..20).zip(expected) {
                assert_eq!(
                    Query::Shape
                        .invoke(
                            &module,
                            &[
                                Value::RuntimeTypeHandle(Box::new(parameter.clone())),
                                Value::Int32(selector)
                            ],
                            &Limits::default()
                        )
                        .unwrap(),
                    Value::Boolean(expected)
                );
            }
            for selector in 17..20 {
                assert_eq!(
                    Query::Shape
                        .invoke(
                            &module,
                            &[
                                Value::RuntimeTypeHandle(Box::new(descriptor.clone())),
                                Value::Int32(selector)
                            ],
                            &Limits::default()
                        )
                        .unwrap(),
                    Value::Boolean(false)
                );
            }
        }
    }

    #[test]
    fn nominal_union_marker_uses_source_identity_and_is_not_structural() {
        let mut module = crate::assemble(
            ".module Flags\n.type class Choice\n.end\n.type class InternalMarker\n.end\n",
        )
        .unwrap();
        module.types[1].origin = Some(serde_json::from_value(serde_json::json!({"assembly":"Runtime","module":"Runtime.dll","name":"System.Runtime.CompilerServices.UnionAttribute","token":33554433})).unwrap());
        module.types[0].custom_attributes.push(serde_json::from_value(serde_json::json!({"constructor":{"name":".ctor","owner":{"Named":"InternalMarker"},"instance":true,"parameters":[]}})).unwrap());
        let descriptor =
            crate::type_identity::describe_host(&module, &Type::from_name("Choice")).unwrap();
        for (selector, expected) in [(10, true), (14, false)] {
            let result = Query::Shape
                .invoke(
                    &module,
                    &[
                        Value::RuntimeTypeHandle(Box::new(descriptor.clone())),
                        Value::Int32(selector),
                    ],
                    &Limits::default(),
                )
                .unwrap();
            assert_eq!(result, Value::Boolean(expected));
        }
    }

    #[test]
    fn visibility_respects_source_nesting_and_compound_types() {
        let mut module = crate::assemble(".module Visibility\n.type Public\n.end\n.type internal Hidden\n.end\n.type Box<T>\n.end\n").unwrap();
        for (name, expected) in [
            ("Public", true),
            ("Hidden", false),
            ("Int32", true),
            ("arrayref<Public>", true),
            ("arrayref<Hidden>", false),
            ("Box<Public>", true),
            ("Box<Hidden>", false),
            ("Hidden&", false),
            ("Public*", true),
        ] {
            assert_eq!(
                publicly_visible(&module, &crate::assembler::parse_type(name).unwrap()),
                expected,
                "{name}"
            );
        }
        let public = &mut module.types[0];
        public.origin = Some(serde_json::from_str(r#"{"assembly":"Source","module":"Source.dll","name":"Outer/Nested","token":33554433,"publicly_visible":false}"#).unwrap());
        assert!(!publicly_visible(&module, &Type::from_name("Public")));
        module.types[0].origin.as_mut().unwrap().publicly_visible = None;
        assert!(!publicly_visible(&module, &Type::from_name("Public")));
        module.types[0].origin.as_mut().unwrap().publicly_visible = Some(true);
        assert!(publicly_visible(&module, &Type::from_name("Public")));
    }
}

#[cfg(test)]
mod source_module_tests {
    use super::*;

    fn fixture() -> Module {
        let mut module = crate::assemble(".module Test\n.interface Contract\n.end\n.type class Provider\n.implements Contract\n.field private StoredIdentity String\n.field private StoredName String\n.end\n").unwrap();
        for (index, name) in [
            "System.Introspection.ModuleInfo",
            "System.Introspection.RuntimeModuleInfo",
        ]
        .iter()
        .enumerate()
        {
            module.types[index].origin = Some(
                serde_json::from_value(serde_json::json!({
                    "assembly": "Descriptors", "module": "Descriptors.dll", "name": name,
                    "token": 0x02000001u32 + index as u32
                }))
                .unwrap(),
            );
        }
        module
    }

    #[test]
    fn provider_resolution_stays_in_the_contract_assembly_and_module() {
        let module = fixture();
        let contract = Type::from_name("Contract");
        assert_eq!(
            source_module_provider(&module, &contract).unwrap(),
            Type::from_name("Provider")
        );
        for different_assembly in [true, false] {
            let mut other = module.clone();
            let origin = other.types[1].origin.as_mut().unwrap();
            if different_assembly {
                origin.assembly = "Other".into();
            } else {
                origin.module = "Other.dll".into();
            }
            assert!(
                source_module_provider(&other, &contract)
                    .unwrap_err()
                    .to_string()
                    .contains("missing source ModuleInfo provider")
            );
        }
        let mut service = crate::assemble(".module Test\n.type System.Introspection.ModuleInfo\n.end\n.function neoCLR.Runtime.TypeModule(System.RuntimeTypeHandle handle) -> System.Introspection.ModuleInfo\n.methodimpl InternalCall\n.end\n").unwrap().functions.remove(0);
        service.returns = contract.clone();
        let uses = crate::services::uses(&module, &service).unwrap();
        assert!(
            uses.iter()
                .any(|usage| usage.service == crate::RuntimeService::TypeInspection)
        );
        let mut ambiguous = module.clone();
        let mut second = ambiguous.types[1].clone();
        second.name = "OtherProvider".into();
        ambiguous.types.push(second);
        assert!(
            source_module_provider(&ambiguous, &contract)
                .unwrap_err()
                .to_string()
                .contains("ambiguous")
        );
    }

    #[test]
    fn snapshots_preserve_selected_identity_and_enforce_heap_limits() {
        let module = fixture();
        let contract = Type::from_name("Contract");
        let snapshot = crate::assembly_info::module_value("Example", "Example.dll");
        let mut heap = crate::ManagedHeap::default();
        let result = materialize_result(
            &module,
            &mut heap,
            &Limits::default(),
            snapshot.clone(),
            &contract,
        )
        .unwrap();
        assert_eq!(result.ty(), contract);
        let Value::ObjectReference(reference) = result else {
            panic!()
        };
        assert_eq!(reference.concrete_type(), Type::from_name("Provider"));
        let Value::Object { fields, .. } = reference.reference.read().unwrap() else {
            panic!()
        };
        assert_eq!(
            fields,
            vec![
                Value::String("Example".into()),
                Value::String("Example.dll".into())
            ]
        );
        let limits = Limits {
            heap_objects: 0,
            ..Limits::default()
        };
        assert!(
            materialize_result(
                &module,
                &mut crate::ManagedHeap::default(),
                &limits,
                snapshot,
                &contract
            )
            .unwrap_err()
            .to_string()
            .contains("heap object limit")
        );
    }
}

#[cfg(test)]
mod attribute_contract_tests {
    use super::*;

    #[test]
    fn type_attribute_arguments_preserve_identity_and_reject_invalid_targets() {
        let mut module = crate::assemble(
            r#"
.module TypeAttributes
.type Marker
.method instance .ctor(System.Type target) -> Void
fault "attribute constructor must not execute"
.end
.end
.type Subject
.custom instance Marker::.ctor(System.Type) = [{"Type":{"Named":"Subject"}}]
.end
.function Main() -> Void
ldvoid
ret
.end
"#,
        )
        .unwrap();
        crate::vm::validate(&module).unwrap();
        let linked = crate::library::link(&module, crate::library::system().unwrap()).unwrap();
        let context = QueryContext {
            module: &linked,
            source: false,
        };
        let snapshot = attribute_data(
            &context,
            &module.types[1].custom_attributes[0],
            &Limits::default(),
        )
        .unwrap();
        let Value::Object { fields, .. } = snapshot else {
            panic!("attribute snapshot")
        };
        let Value::Array { elements, .. } = &fields[2] else {
            panic!("argument array")
        };
        let Value::Object { fields, .. } = &elements[0] else {
            panic!("typed argument")
        };
        let Value::Erased(value) = &fields[1] else {
            panic!("boxed type descriptor")
        };
        let Value::Object { fields, .. } = value.as_ref() else {
            panic!("type descriptor")
        };
        assert_eq!(
            fields[0],
            Value::RuntimeTypeHandle(Box::new(
                crate::type_identity::describe_loaded(&linked, &Type::Named("Subject".into()))
                    .unwrap()
            ))
        );
        module.types[1].custom_attributes[0].arguments[0] =
            crate::metadata::AttributeArgument::Type(Type::Named("Missing".into()));
        assert!(crate::vm::validate(&module).is_err());
        module.types[1].custom_attributes[0].arguments[0] =
            crate::metadata::AttributeArgument::Type(Type::TypeParameter(0));
        assert!(crate::vm::validate(&module).is_err());
    }

    #[test]
    fn legacy_library_rejects_named_data_explicitly() {
        let module = crate::assemble(
            r#"
.module AttributeContract
.type Marker
.field public Tag String
.method instance .ctor() -> Void
fault "attribute constructor must not execute"
.end
.end
.type Subject
.custom instance Marker::.ctor()
.end
.function Main() -> Void
ldvoid
ret
.end
"#,
        )
        .unwrap();
        let context = QueryContext {
            module: &module,
            source: false,
        };
        let mut attribute = module.types[1].custom_attributes[0].clone();
        attribute
            .named_arguments
            .push(crate::metadata::CustomAttributeNamedArgument {
                name: "Tag".into(),
                is_field: true,
                value: crate::metadata::AttributeArgument::String(Some("named".into())),
            });
        assert!(
            attribute_data(&context, &attribute, &Limits::default())
                .unwrap_err()
                .to_string()
                .contains("requires the updated CustomAttributeNamedArgument library contract")
        );
    }
}

#[cfg(test)]
mod generic_method_state_tests {
    use super::*;

    fn fields(value: &Value) -> &[Value] {
        let Value::Object { fields, .. } = value else {
            panic!("snapshot object")
        };
        fields
    }
    fn handle(value: &Value) -> &TypeDescriptor {
        let Value::RuntimeTypeHandle(handle) = &fields(value)[0] else {
            panic!("type handle")
        };
        handle
    }

    #[test]
    fn method_snapshots_distinguish_owner_and_method_parameters() {
        let module = crate::assemble(".module MethodState\n.type class Atom\n.end\n.type class Box<T>\n.method instance Read(T value) -> T\nldarg value\nret\n.end\n.method instance Echo<U>(U value) -> U\nldarg value\nret\n.end\n.method instance Other<U>(U value) -> U\nldarg value\nret\n.end\n.end\n").unwrap();
        let open = crate::type_identity::describe_definition(&module, &module.types[1]).unwrap();
        let closed = crate::type_identity::describe_loaded(
            &module,
            &Type::Constructed {
                definition: "Box".into(),
                arguments: vec![Type::Named("Atom".into())],
            },
        )
        .unwrap();
        for (owner, is_open) in [(open, true), (closed, false)] {
            let Value::Array { elements, .. } = Query::Methods
                .invoke_profile(
                    &module,
                    &[
                        Value::RuntimeTypeHandle(Box::new(owner.clone())),
                        Value::Int32(28),
                    ],
                    &Limits::default(),
                    true,
                )
                .unwrap()
            else {
                panic!("method vector")
            };
            assert_eq!(elements.len(), 3);
            let read = fields(&elements[0]);
            assert_eq!(
                &read[16..19],
                &[
                    Value::Boolean(false),
                    Value::Boolean(false),
                    Value::Boolean(is_open)
                ]
            );
            assert_eq!(
                handle(&read[4]).identity,
                owner.generic_arguments[0].identity
            );
            let echo = fields(&elements[1]);
            assert_eq!(
                &echo[16..19],
                &[
                    Value::Boolean(true),
                    Value::Boolean(true),
                    Value::Boolean(true)
                ]
            );
            let parameter = handle(&echo[4]);
            assert!(matches!(
                parameter.identity,
                TypeIdentity::MethodGenericParameter { index: 0, .. }
            ));
            assert!(parameter.identity.contains_generic_parameters());
            #[cfg(feature = "native-metadata")]
            {
                let mut target = module.clone();
                let token = crate::native_metadata::snapshot_token(&mut target, &module, parameter)
                    .unwrap();
                assert!(matches!(
                    token,
                    crate::metadata::Instruction::LoadMetadataToken(_)
                ));
                let mut forged = parameter.clone();
                forged.name = "forged".into();
                assert!(
                    crate::native_metadata::snapshot_token(&mut target, &module, &forged).is_err()
                );
                let function = &module.functions[1];
                let wrapped = crate::type_identity::describe_member(
                    &module,
                    &Type::ArrayRef(Box::new(Type::MethodTypeParameter(0))),
                    Some(&owner),
                    Some(function),
                )
                .unwrap();
                assert_eq!(
                    crate::type_identity::describe_identity(&module, &wrapped.identity).unwrap(),
                    wrapped
                );
                assert!(
                    crate::native_metadata::snapshot_token(&mut target, &module, &wrapped).is_ok()
                );
                assert_eq!(
                    Query::DisplayName
                        .invoke_profile(
                            &module,
                            &[
                                Value::RuntimeTypeHandle(Box::new(wrapped.clone())),
                                Value::Int32(0)
                            ],
                            &Limits::default(),
                            true
                        )
                        .unwrap(),
                    Value::String(wrapped.name.into())
                );
            }
            let Value::Array { elements: args, .. } = &echo[11] else {
                panic!("parameters")
            };
            assert_eq!(handle(&fields(&args[0])[2]).identity, parameter.identity);
            assert_ne!(
                handle(&fields(&elements[2])[4]).identity,
                parameter.identity
            );
        }
    }
}
