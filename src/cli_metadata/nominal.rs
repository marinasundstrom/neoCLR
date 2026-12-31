//! Bounded local nominal declarations. Core definitions are supplied explicitly;
//! their names alone cannot establish the runtime Object/ValueType foundation.
use super::*;
use crate::metadata::{Field, ModuleReference, TypeDef};
use crate::metadata_origin::{AssemblyMetadata, MetadataOrigin, SourceAccess};

struct Definition {
    generic_parameters: Vec<String>,
    generic_tokens: Vec<u32>,
    variance: Vec<crate::metadata::Variance>,
    generic_constraints: Vec<crate::metadata::GenericConstraint>,
    declaring: Option<usize>,
    namespace_empty: bool,
    full_name: String,
    source_name: String,
    flags: u32,
    name: String,
    base: usize,
    fields: usize,
    methods: usize,
}
struct Reference {
    full_name: String,
    arity: usize,
    scope: usize,
    name: String,
}
struct FieldRow {
    flags: u16,
    name: String,
    signature: usize,
}
#[derive(Clone)]
struct FieldOperand {
    owner: Type,
    ty: Type,
    index: usize,
    is_static: bool,
    is_value: bool,
    is_enum: bool,
    imported_readonly: bool,
}
struct MethodRow {
    generic_constraints: Vec<crate::metadata::GenericConstraint>,
    generic_parameters: Vec<String>,
    generic_tokens: Vec<u32>,
    impl_flags: u16,
    parameters: usize,
    flags: u16,
    name: String,
    signature: usize,
    rva: u32,
}
struct Member {
    parent: usize,
    name: String,
    signature: usize,
}
struct Assembly {
    name: String,
    version: String,
    full: String,
}
fn assembly(
    c: &mut Cursor<'_>,
    heaps: &Heaps<'_>,
    sizes: u8,
    reference: bool,
) -> Result<Assembly, Fault> {
    if !reference && !matches!(c.u32()?, 0 | 0x8004) {
        return Err(invalid("unsupported assembly hash algorithm"));
    }
    let version = format!("{}.{}.{}.{}", c.u16()?, c.u16()?, c.u16()?, c.u16()?);
    if c.u32()? != 0 {
        return Err(invalid("unsupported assembly identity flags"));
    }
    let key = heaps.blob(c.index(sizes & 4 != 0)?)?;
    if (!reference && !key.is_empty()) || (reference && !matches!(key.len(), 0 | 8)) {
        return Err(invalid("unsupported assembly public key/token"));
    }
    let name = heaps.string(c.index(sizes & 1 != 0)?)?;
    if name.is_empty() || !heaps.string(c.index(sizes & 1 != 0)?)?.is_empty() {
        return Err(invalid("profile requires neutral assembly identity"));
    }
    if reference && !heaps.blob(c.index(sizes & 4 != 0)?)?.is_empty() {
        return Err(invalid("assembly reference hash unsupported"));
    }
    let token = if key.is_empty() {
        "null".into()
    } else {
        key.iter().map(|b| format!("{b:02x}")).collect::<String>()
    };
    let full = format!("{name}, Version={version}, Culture=neutral, PublicKeyToken={token}");
    Ok(Assembly {
        name,
        version,
        full,
    })
}
fn qualified(namespace: String, name: String) -> Result<String, Fault> {
    if name.is_empty() || name.contains(['.', '`', '+']) || namespace.chars().any(char::is_control)
    {
        return Err(invalid("unsupported nominal metadata name"));
    }
    Ok(if namespace.is_empty() {
        name
    } else {
        format!("{namespace}.{name}")
    })
}
struct ReferenceAncestry {
    base: Option<Type>,
    interfaces: Vec<Type>,
}

struct Types {
    primitives: BTreeMap<u32, (Type, bool)>,
    features: u32,
    specifications: Vec<Type>,
    // MethodDef or MemberRef token plus caller-scoped instantiation arguments.
    method_specs: Vec<(usize, Vec<Type>)>,
    imported_method_arities: BTreeMap<usize, usize>,
    constructed_method_arguments: BTreeMap<usize, Vec<Type>>,
    definitions: Vec<Definition>,
    references: Vec<Reference>,
    assemblies: Vec<Assembly>,
    values: Vec<bool>,
    enums: Vec<bool>,
    imported_values: BTreeMap<usize, bool>,
    imported_ancestry: BTreeMap<(String, String, usize), ReferenceAncestry>,
    imported_primitives: BTreeMap<usize, Type>,
    imported_enums: HashSet<usize>,
    imported_generic_owners: HashSet<usize>,
    imported_value_storage: HashSet<usize>,
}
// Compare a provider's local nominal signatures in the consumer's explicit scope.
// Signature parsing has already bounded depth and validated constituent tokens.
fn exported_field_type(ty: &Type, module: &str) -> Result<Type, Fault> {
    let nested = |ty: &Type| exported_field_type(ty, module);
    Ok(match ty {
        Type::Named(name) => Type::Scoped {
            module: module.into(),
            name: name.clone(),
            arguments: vec![],
        },
        Type::Constructed {
            definition,
            arguments,
        } => Type::Scoped {
            module: module.into(),
            name: definition.clone(),
            arguments: arguments.iter().map(nested).collect::<Result<_, _>>()?,
        },
        Type::Scoped {
            module: scope,
            name,
            arguments,
        } => Type::Scoped {
            module: scope.clone(),
            name: name.clone(),
            arguments: arguments.iter().map(nested).collect::<Result<_, _>>()?,
        },
        Type::ArrayRef(element) => Type::ArrayRef(Box::new(nested(element)?)),
        Type::Array(element) => Type::Array(Box::new(nested(element)?)),
        Type::Ptr(element) => Type::Ptr(Box::new(nested(element)?)),
        Type::ByRef(element) => Type::ByRef(Box::new(nested(element)?)),
        Type::ReadOnlyByRef(element) => Type::ReadOnlyByRef(Box::new(nested(element)?)),
        Type::InterfaceRef(element) => Type::InterfaceRef(Box::new(nested(element)?)),
        Type::Function(function) => Type::Function(Box::new(function.map_types(nested)?)),
        Type::FunctionReturn(function) => Type::FunctionReturn(Box::new(nested(function)?)),
        Type::Tuple(elements) => Type::Tuple(elements.map_types(nested)?),
        Type::Union(elements) => {
            Type::Union(elements.iter().map(nested).collect::<Result<_, _>>()?)
        }
        Type::Intersection(elements) => {
            Type::Intersection(elements.iter().map(nested).collect::<Result<_, _>>()?)
        }
        other => other.clone(),
    })
}
impl Types {
    fn value_specification(&self, row: usize) -> Result<&Type, Fault> {
        let ty = self
            .specifications
            .get(row.wrapping_sub(1))
            .ok_or_else(|| invalid("invalid TypeSpec token"))?;
        if ty.contains_self() {
            return Err(invalid(
                "Self TypeSpec requires interface inheritance context",
            ));
        }
        Ok(ty)
    }

    fn attribute_type_name(
        &self,
        text: &str,
        current: &Assembly,
        catalog: Option<&DeclarationCatalog<'_, '_, '_>>,
    ) -> Result<Type, Fault> {
        fn convert(
            types: &Types,
            name: &super::type_names::SerializedTypeName,
            current: &Assembly,
            catalog: Option<&DeclarationCatalog<'_, '_, '_>>,
        ) -> Result<Type, Fault> {
            let scope = name.assembly.as_deref().unwrap_or(&current.full);
            let (mut result, arity) = if scope == current.full {
                let (row, definition) = types
                    .definitions
                    .iter()
                    .enumerate()
                    .skip(1)
                    .find(|(_, d)| d.full_name == name.name)
                    .ok_or_else(|| invalid("missing local attribute type identity"))?;
                (
                    types.resolve((row + 1) << 2)?,
                    definition.generic_parameters.len(),
                )
            } else {
                let assembly = types
                    .assemblies
                    .iter()
                    .find(|a| a.full == scope)
                    .ok_or_else(|| invalid("missing scoped attribute assembly identity"))?;
                let declaration = catalog
                    .ok_or_else(|| invalid("attribute type dependency requires explicit catalog"))?
                    .resolve(scope, &name.name)?;
                let resolved = declaration
                    .storage
                    .cloned()
                    .unwrap_or_else(|| Type::Scoped {
                        module: assembly.name.clone(),
                        name: declaration.definition.name.clone(),
                        arguments: vec![],
                    });
                (resolved, declaration.definition.generic_parameters.len())
            };
            if !name.arguments.is_empty() {
                if name.arguments.len() != arity {
                    return Err(invalid("attribute type generic arity mismatch"));
                }
                let arguments = name
                    .arguments
                    .iter()
                    .map(|a| convert(types, a, current, catalog))
                    .collect::<Result<Vec<_>, _>>()?;
                result = match result {
                    Type::Named(definition) => Type::Constructed {
                        definition,
                        arguments,
                    },
                    Type::Scoped { module, name, .. } => Type::Scoped {
                        module,
                        name,
                        arguments,
                    },
                    _ => {
                        return Err(invalid(
                            "attribute type construction requires nominal definition",
                        ));
                    }
                };
            }
            for _ in 0..name.vectors {
                result = Type::ArrayRef(Box::new(result));
            }
            Ok(result)
        }
        convert(
            self,
            &super::type_names::SerializedTypeName::parse(text)?,
            current,
            catalog,
        )
    }
    fn resolve(&self, coded: usize) -> Result<Type, Fault> {
        let row = (coded >> 2)
            .checked_sub(1)
            .ok_or_else(|| invalid("nil type token"))?;
        match coded & 3 {
            0 => {
                let d = self
                    .definitions
                    .get(row)
                    .filter(|_| row > 0)
                    .ok_or_else(|| invalid("invalid TypeDef token"))?;
                Ok(self
                    .primitives
                    .get(&(0x02000001 + row as u32))
                    .map_or_else(|| Type::Named(d.name.clone()), |p| p.0.clone()))
            }
            1 => {
                if let Some(primitive) = self.imported_primitives.get(&row) {
                    return Ok(primitive.clone());
                }
                self.reference_identity(row)
            }
            _ => Err(invalid(
                "TypeSpec/unknown type token outside nominal profile",
            )),
        }
    }
    fn reference_identity(&self, row: usize) -> Result<Type, Fault> {
        let r = self
            .references
            .get(row)
            .ok_or_else(|| invalid("invalid TypeRef token"))?;
        let a = self
            .assemblies
            .get(r.scope)
            .ok_or_else(|| invalid("invalid ResolutionScope"))?;
        Ok(Type::Scoped {
            module: a.name.clone(),
            name: r.name.clone(),
            arguments: vec![],
        })
    }
    fn class_base(&self, coded: usize, arity: usize) -> Result<Type, Fault> {
        if coded & 3 != 2 {
            return self.resolve(coded);
        }
        let ty = self
            .specifications
            .get((coded >> 2).wrapping_sub(1))
            .ok_or_else(|| invalid("invalid class base TypeSpec"))?;
        if !matches!(ty, Type::Constructed { arguments, .. } | Type::Scoped { arguments, .. } if !arguments.is_empty())
            || ty.contains_self()
        {
            return Err(invalid(
                "class base TypeSpec requires a nominal construction",
            ));
        }
        ty.substitute_method_parameters(&[])?;
        ty.substitute_type_parameters(
            &(0..arity)
                .map(|i| Type::TypeParameter(i as u16))
                .collect::<Vec<_>>(),
        )
    }

    fn cast_target(&self, token: u32) -> Result<Type, Fault> {
        if token >> 24 == 0x1b {
            let ty = self.value_specification(token as usize & 0xffffff)?;
            if !matches!(
                ty,
                Type::Boolean
                    | Type::SByte
                    | Type::Byte
                    | Type::Int16
                    | Type::UInt16
                    | Type::Int32
                    | Type::UInt32
                    | Type::Int64
                    | Type::UInt64
                    | Type::IntPtr
                    | Type::UIntPtr
                    | Type::Single
                    | Type::Double
                    | Type::Constructed { .. }
                    | Type::Scoped { .. }
                    | Type::ArrayRef(_)
                    | Type::Function(_)
                    | Type::Union(_)
                    | Type::Intersection(_)
                    | Type::TypeParameter(_)
                    | Type::MethodTypeParameter(_)
            ) {
                return Err(invalid(
                    "cast TypeSpec requires scalar, constructed nominal, array, function, composition or generic parameter type",
                ));
            }
            return Ok(ty.clone());
        }
        let tag = match token >> 24 {
            2 => 0,
            1 => 1,
            _ => return Err(invalid("invalid castclass token")),
        };
        let ty = self.resolve((((token & 0xffffff) << 2) | tag) as usize)?;
        if tag == 1
            && !self.imported_reference(&ty)
            && !self
                .imported_value_storage
                .contains(&((token as usize & 0xffffff).wrapping_sub(1)))
            && !matches!(&ty, Type::Scoped { name, .. } if matches!(name.as_str(), "System.Object" | "System.String"))
        {
            return Err(invalid(
                "external reference test/cast requires a resolved reference/struct or core Object/String",
            ));
        }
        Ok(
            if matches!(&ty, Type::Scoped { name, .. } if name == "System.String") {
                Type::String
            } else {
                ty
            },
        )
    }
    fn object_type(&self) -> Result<Type, Fault> {
        let mut roots = self
            .references
            .iter()
            .enumerate()
            .filter(|(_, r)| r.name == "System.Object")
            .map(|(index, _)| ((index + 1) << 2) | 1)
            .chain(
                self.definitions
                    .iter()
                    .enumerate()
                    .filter(|(_, d)| d.name == "System.Object" && d.base == 0)
                    .map(|(index, _)| (index + 1) << 2),
            );
        let root = roots
            .next()
            .ok_or_else(|| invalid("boxing requires explicit Object scope"))?;
        if roots.next().is_some() {
            return Err(invalid("ambiguous Object scope"));
        }
        self.resolve(root)
    }
    fn init_modifier(&self, c: &mut Cursor<'_>) -> Result<bool, Fault> {
        if c.data.get(c.offset) != Some(&0x1f) {
            return Ok(false);
        }
        c.u8()?;
        let coded = c.compressed()?;
        let row = (coded >> 2).checked_sub(1);
        let marker_name = match coded & 3 {
            0 => row
                .and_then(|r| self.definitions.get(r))
                .map(|d| d.name.as_str()),
            1 => row
                .and_then(|r| self.references.get(r))
                .map(|r| r.name.as_str()),
            _ => None,
        };
        if marker_name != Some("System.Runtime.CompilerServices.IsExternalInit")
            || c.data.get(c.offset) != Some(&1)
        {
            return Err(invalid("unsupported required return modifier"));
        }
        Ok(true)
    }
    fn signature(&self, c: &mut Cursor<'_>, allow_void: bool) -> Result<Type, Fault> {
        self.signature_scoped(c, allow_void, 0)
    }
    fn signature_scoped(
        &self,
        c: &mut Cursor<'_>,
        allow_void: bool,
        arity: usize,
    ) -> Result<Type, Fault> {
        self.signature_method(c, allow_void, arity, 0)
    }
    fn signature_method(
        &self,
        c: &mut Cursor<'_>,
        allow_void: bool,
        arity: usize,
        method_arity: usize,
    ) -> Result<Type, Fault> {
        let ty = self.signature_depth(c, allow_void, 0)?;
        ty.substitute_type_parameters(
            &(0..arity)
                .map(|i| Type::TypeParameter(i as u16))
                .collect::<Vec<_>>(),
        )?;
        ty.substitute_method_parameters(
            &(0..method_arity)
                .map(|i| Type::MethodTypeParameter(i as u16))
                .collect::<Vec<_>>(),
        )?;
        if ty.contains_self() {
            return Err(invalid("Self requires an interface method owner"));
        }
        Ok(ty)
    }
    fn parameter_signature(
        &self,
        c: &mut Cursor<'_>,
        arity: usize,
        method_arity: usize,
        allow_self: bool,
    ) -> Result<Type, Fault> {
        let byref = c.data.get(c.offset) == Some(&0x10);
        if byref {
            c.u8()?;
        }
        let ty = if allow_self {
            self.signature_depth(c, false, 0)?
        } else {
            self.signature_method(c, false, arity, method_arity)?
        };
        Ok(if byref { Type::ByRef(Box::new(ty)) } else { ty })
    }
    fn signature_depth(
        &self,
        c: &mut Cursor<'_>,
        allow_void: bool,
        depth: usize,
    ) -> Result<Type, Fault> {
        if depth > 32 {
            return Err(invalid("signature nesting exceeds 32"));
        }
        match c.u8()? {
            0x15 if self.features != 0 => {
                let category = c.u8()?;
                let coded = c.compressed()?;
                let row = (coded >> 2).wrapping_sub(1);
                if !matches!(category, 0x11 | 0x12) {
                    return Err(invalid("invalid GENERICINST category"));
                }
                let (arity, value) = match coded & 3 {
                    0 => {
                        let definition = self
                            .definitions
                            .get(row)
                            .ok_or_else(|| invalid("invalid GENERICINST definition"))?;
                        (definition.generic_parameters.len(), self.values[row])
                    }
                    1 => {
                        let reference = self
                            .references
                            .get(row)
                            .ok_or_else(|| invalid("invalid GENERICINST reference"))?;
                        let value =
                            self.imported_values.get(&row).copied().ok_or_else(|| {
                                invalid("GENERICINST requires resolved dependency")
                            })?;
                        (reference.arity, value)
                    }
                    _ => return Err(invalid("invalid GENERICINST definition token")),
                };
                if value != (category == 0x11) {
                    return Err(invalid("GENERICINST category mismatch"));
                }
                let count = c.compressed()?;
                if count == 0 || count != arity {
                    return Err(invalid("GENERICINST arity mismatch"));
                }
                let mut arguments = Vec::with_capacity(count);
                for _ in 0..count {
                    arguments.push(self.signature_depth(c, false, depth + 1)?);
                }
                match self.resolve(coded)? {
                    Type::Named(definition) => Ok(Type::Constructed {
                        definition,
                        arguments,
                    }),
                    Type::Scoped { module, name, .. } => Ok(Type::Scoped {
                        module,
                        name,
                        arguments,
                    }),
                    _ => Err(invalid("GENERICINST requires nominal definition")),
                }
            }
            0x13 if self.features != 0 => {
                let ordinal = c.compressed()?;
                if ordinal >= 32 {
                    return Err(invalid("type parameter ordinal exceeds limit"));
                }
                Ok(Type::TypeParameter(ordinal as u16))
            }
            0x0f if self.features != 0 => {
                let target = self.signature_depth(c, true, depth + 1)?;
                let supported = match &target {
                    Type::Named(name)
                    | Type::Constructed {
                        definition: name, ..
                    } => self
                        .definitions
                        .iter()
                        .position(|d| &d.name == name)
                        .is_some_and(|i| self.values[i]),
                    Type::Scoped { .. } => self
                        .imported_value_storage
                        .iter()
                        .any(|i| self.resolve(((i + 1) << 2) | 1).is_ok_and(|t| t == target)),
                    Type::Ptr(_)
                    | Type::TypeParameter(_)
                    | Type::Void
                    | Type::Boolean
                    | Type::SByte
                    | Type::Byte
                    | Type::Int16
                    | Type::UInt16
                    | Type::Int32
                    | Type::UInt32
                    | Type::Int64
                    | Type::UInt64
                    | Type::IntPtr
                    | Type::UIntPtr
                    | Type::Single
                    | Type::Double
                    | Type::Value => true,
                    _ => false,
                };
                let mut layers = 1;
                let mut inner = &target;
                while let Type::Ptr(next) = inner {
                    layers += 1;
                    inner = next;
                }
                if !supported || layers > 16 {
                    return Err(invalid("unsupported unmanaged pointer target"));
                }
                Ok(Type::Ptr(Box::new(target)))
            }
            0x1d if self.features != 0 => Ok(Type::ArrayRef(Box::new(self.signature_depth(
                c,
                false,
                depth + 1,
            )?))),
            0x1e if self.features != 0 => {
                let index = c.compressed()?;
                if index >= 32 {
                    return Err(invalid("MVAR index exceeds profile"));
                }
                Ok(Type::MethodTypeParameter(index as u16))
            }
            0x55 if self.features & 8192 != 0 => {
                let operand = self.signature_depth(c, false, depth + 1)?;
                if !matches!(
                    operand,
                    Type::TypeParameter(_) | Type::MethodTypeParameter(_)
                ) {
                    return Err(invalid("open function result projection requires VAR/MVAR"));
                }
                Type::function_return(operand)
            }
            0x54 if self.features & 64 != 0 => Ok(Type::SelfType),
            0x53 if self.features & 32 != 0 => {
                // Managed structural callable, not CLI FNPTR. Default, nongeneric,
                // by-value method signature; target/receiver are instance data.
                if c.u8()? != 0 {
                    return Err(invalid("unsupported function calling convention"));
                }
                let count = c.compressed()?;
                if count > 16 {
                    return Err(invalid("function arity exceeds 16"));
                }
                let no_result = c.data.get(c.offset) == Some(&1);
                let returns = self.signature_depth(c, true, depth + 1)?;
                let mut parameters = Vec::with_capacity(count);
                for _ in 0..count {
                    parameters.push(self.signature_depth(c, false, depth + 1)?);
                }
                fn nesting(ty: &Type) -> usize {
                    match ty {
                        Type::ArrayRef(t) | Type::FunctionReturn(t) => 1 + nesting(t),
                        Type::Tuple(t) => 1 + t.iter().map(nesting).max().unwrap_or(0),
                        Type::Union(t) | Type::Intersection(t) => {
                            1 + t.iter().map(nesting).max().unwrap_or(0)
                        }
                        Type::Function(f) => {
                            1 + f
                                .parameters
                                .iter()
                                .chain([&f.returns])
                                .map(nesting)
                                .max()
                                .unwrap_or(0)
                        }
                        _ => 0,
                    }
                }
                if parameters
                    .iter()
                    .chain([&returns])
                    .any(|t| nesting(t) >= 16)
                {
                    return Err(invalid("function component nesting exceeds limit"));
                }
                Ok(Type::Function(Box::new(crate::metadata::FunctionType {
                    no_result,
                    returns,
                    parameters,
                    out_parameters: vec![],
                    out_when_true: vec![],
                })))
            }
            0x52 if self.features & 8 != 0 => {
                let count = c.compressed()?;
                if !(2..=256).contains(&count) {
                    return Err(invalid("invalid intersection arity"));
                }
                let mut parts = Vec::with_capacity(count);
                for _ in 0..count {
                    parts.push(self.signature_depth(c, false, depth + 1)?);
                }
                crate::compositions::check_shape(&Type::Intersection(parts.clone()))?;
                Ok(crate::compositions::normalized(false, parts))
            }
            0x51 if self.features & 4 != 0 => {
                let count = c.compressed()?;
                if !(2..=256).contains(&count) {
                    return Err(invalid("invalid union arity"));
                }
                let mut parts = Vec::with_capacity(count);
                for _ in 0..count {
                    parts.push(self.signature_depth(c, false, depth + 1)?);
                }
                crate::compositions::check_shape(&Type::Union(parts.clone()))?;
                Ok(crate::compositions::normalized(true, parts))
            }
            4 => Ok(Type::SByte),
            5 => Ok(Type::Byte),
            6 => Ok(Type::Int16),
            7 => Ok(Type::UInt16),
            2 if self.features != 0 => Ok(Type::Boolean),
            0x50 if self.features & 2 != 0 => {
                let count = c.compressed()?;
                if !(1..=256).contains(&count) {
                    return Err(invalid("invalid tuple arity"));
                }
                let mut elements = Vec::with_capacity(count);
                let mut names = Vec::with_capacity(count);
                for _ in 0..count {
                    let length = c.compressed()?;
                    if length > 1024 {
                        return Err(invalid("tuple name exceeds limit"));
                    }
                    let name = std::str::from_utf8(c.take(length)?)
                        .map_err(invalid)?
                        .to_owned();
                    names.push((!name.is_empty()).then_some(name));
                    elements.push(self.signature_depth(c, false, depth + 1)?);
                }
                Ok(Type::Tuple(crate::metadata::TupleSignature::new(
                    elements, names,
                )?))
            }
            1 if allow_void => Ok(Type::Void),
            8 => Ok(Type::Int32),
            9 if self.features != 0 => Ok(Type::UInt32),
            10 if self.features != 0 => Ok(Type::Int64),
            11 if self.features != 0 => Ok(Type::UInt64),
            12 if self.features != 0 => Ok(Type::Single),
            13 if self.features != 0 => Ok(Type::Double),
            14 if self.features != 0 => Ok(Type::String),
            0x18 if self.features != 0 => Ok(Type::IntPtr),
            0x19 if self.features != 0 => Ok(Type::UIntPtr),
            0x1c if self.features != 0 => {
                let mut roots = self
                    .references
                    .iter()
                    .enumerate()
                    .filter(|(_, reference)| reference.name == "System.Object");
                let (index, _) = roots
                    .next()
                    .ok_or_else(|| invalid("OBJECT requires an explicit core Object reference"))?;
                if roots.next().is_some() {
                    return Err(invalid("ambiguous core Object reference"));
                }
                self.resolve(((index + 1) << 2) | 1)
            }
            tag @ (0x11 | 0x12) => {
                let token = c.compressed()?;
                let ty = self.resolve(token)?;
                if token & 3 == 0
                    && !self.definitions[(token >> 2) - 1]
                        .generic_parameters
                        .is_empty()
                {
                    return Err(invalid("generic signature requires GENERICINST"));
                }
                if token & 3 == 1 && self.references[(token >> 2) - 1].arity != 0 {
                    return Err(invalid("generic signature requires GENERICINST"));
                }
                // The selected provider's declaration is authoritative for imports;
                // the signature tag alone cannot establish value classification.
                let value = if token & 3 == 0 {
                    self.values[(token >> 2) - 1]
                } else {
                    self.imported_values
                        .get(&((token >> 2) - 1))
                        .copied()
                        .unwrap_or(false)
                };
                if value != (tag == 0x11) {
                    return Err(invalid(
                        "CLASS/VALUETYPE signature disagrees with declaration",
                    ));
                }
                Ok(ty)
            }
            _ => Err(invalid("unsupported nominal signature")),
        }
    }
    fn imported_reference(&self, ty: &Type) -> bool {
        let Type::Scoped {
            module,
            name,
            arguments,
        } = ty
        else {
            return false;
        };
        self.references
            .iter()
            .enumerate()
            .any(|(index, reference)| {
                self.imported_values.get(&index) == Some(&false)
                    && reference.name == *name
                    && reference.arity == arguments.len()
                    && self
                        .assemblies
                        .get(reference.scope)
                        .is_some_and(|assembly| assembly.name == *module)
            })
    }
    fn value(&self, ty: &Type) -> bool {
        matches!(
            ty,
            Type::Boolean
                | Type::SByte
                | Type::Byte
                | Type::Int16
                | Type::UInt16
                | Type::Int32
                | Type::UInt32
                | Type::Int64
                | Type::UInt64
                | Type::IntPtr
                | Type::UIntPtr
                | Type::Single
                | Type::Double
        ) || self.imported_values.iter().any(|(index, value)| {
            *value
                && self
                    .resolve(((index + 1) << 2) | 1)
                    .as_ref()
                    .is_ok_and(|resolved| match (resolved, ty) {
                        (
                            Type::Scoped { module, name, .. },
                            Type::Scoped {
                                module: actual_module,
                                name: actual_name,
                                arguments,
                            },
                        ) => {
                            module == actual_module
                                && name == actual_name
                                && self.references[*index].arity == arguments.len()
                        }
                        _ => resolved == ty,
                    })
        }) || self
            .primitives
            .values()
            .any(|(kind, _)| kind != &Type::String && kind == ty)
            || self.definitions.iter().zip(&self.values).any(|(d, v)| {
                *v && match ty {
                    Type::Named(name) => name == &d.name && d.generic_parameters.is_empty(),
                    Type::Constructed {
                        definition,
                        arguments,
                    } => definition == &d.name && arguments.len() == d.generic_parameters.len(),
                    _ => false,
                }
            })
    }
}
fn origin(a: &Assembly, physical: &str, name: String, token: u32) -> MetadataOrigin {
    MetadataOrigin {
        full_name: Some(name.clone()),
        assembly: a.full.clone(),
        module: physical.into(),
        name,
        token,
        publicly_visible: None,
        member_access: None,
        declaring_type_token: None,
        field_tokens: vec![],
        field_access: vec![],
        field_readonly: vec![],
        property_tokens: vec![],
        parameter_tokens: vec![],
        return_token: None,
        generic_parameter_tokens: vec![],
        nullable_annotations: vec![],
    }
}
fn access(flags: u16) -> Result<Visibility, Fault> {
    match flags & 7 {
        1 => Ok(Visibility::Private),
        3 => Ok(Visibility::Internal),
        6 => Ok(Visibility::Public),
        _ => Err(invalid("unsupported member accessibility")),
    }
}
fn source_access(v: Visibility) -> SourceAccess {
    match v {
        Visibility::Private => SourceAccess::Private,
        Visibility::Internal => SourceAccess::Assembly,
        Visibility::Protected => SourceAccess::Family,
        _ => SourceAccess::Public,
    }
}
fn owned_ranges(starts: &[usize], count: usize) -> Result<Vec<usize>, Fault> {
    if starts.is_empty() && count == 0 {
        return Ok(vec![]);
    }
    if starts.first() != Some(&1)
        || starts.iter().any(|s| *s == 0 || *s > count + 1)
        || starts.windows(2).any(|w| w[0] > w[1])
    {
        return Err(invalid("invalid member ownership ranges"));
    }
    let mut owners = vec![0; count];
    for i in 0..starts.len() {
        for owner in &mut owners[starts[i] - 1..starts.get(i + 1).copied().unwrap_or(count + 1) - 1]
        {
            *owner = i;
        }
    }
    Ok(owners)
}

#[allow(clippy::too_many_arguments)] // The metadata tables share the lifetime of the input image.
pub(super) fn collect<'a, 'image>(
    image: &'a pe::Image<'image>,
    heaps: &Heaps<'image>,
    mut c: Cursor<'_>,
    rows: &[usize; 64],
    sizes: u8,
    physical: String,
    extensions: Option<extensions::Extensions>,
    catalog: Option<&DeclarationCatalog<'_, '_, '_>>,
) -> Result<Declarations<'a, 'image>, Fault> {
    let s = sizes & 1 != 0;
    let b = sizes & 4 != 0;
    // Every admitted table has <=4096 rows, so all simple and these coded indexes
    // fit in two bytes. Heap widths still follow the CLI flags.
    let mut raw_references = vec![];
    for _ in 0..rows[1] {
        raw_references.push((
            c.u16()? as usize,
            heaps.string(c.index(s)?)?,
            heaps.string(c.index(s)?)?,
        ));
    }
    fn reference_at(
        raw: &[(usize, String, String)],
        index: usize,
        depth: usize,
        extended: bool,
    ) -> Result<Reference, Fault> {
        if depth >= 16 {
            return Err(invalid("cyclic/deep nested TypeRef scope"));
        }
        let (scope, name, ns) = raw
            .get(index)
            .ok_or_else(|| invalid("invalid TypeRef scope"))?;
        if scope >> 2 == 0 || !matches!(scope & 3, 2 | 3) || scope & 3 == 3 && !extended {
            return Err(invalid(
                "TypeRef requires AssemblyRef-rooted ResolutionScope",
            ));
        }
        let (simple, arity) = if let Some((simple, suffix)) = name.split_once('`') {
            let arity = suffix
                .parse::<usize>()
                .map_err(|_| invalid("invalid TypeRef arity"))?;
            if !extended || !(1..=32).contains(&arity) || suffix != arity.to_string() {
                return Err(invalid("invalid TypeRef arity"));
            }
            (simple.to_owned(), arity)
        } else {
            (name.clone(), 0)
        };
        let local = qualified(ns.clone(), simple)?;
        if scope & 3 == 3 {
            if !ns.is_empty() {
                return Err(invalid("nested TypeRef requires empty namespace"));
            }
            let parent = reference_at(raw, (scope >> 2) - 1, depth + 1, extended)?;
            Ok(Reference {
                arity,
                scope: parent.scope,
                name: format!("{}.{}", parent.full_name.replace('+', "."), local),
                full_name: format!("{}+{name}", parent.full_name),
            })
        } else {
            Ok(Reference {
                arity,
                scope: (scope >> 2) - 1,
                name: local,
                full_name: if ns.is_empty() {
                    name.clone()
                } else {
                    format!("{ns}.{name}")
                },
            })
        }
    }
    let references = (0..raw_references.len())
        .map(|index| reference_at(&raw_references, index, 0, extensions.is_some()))
        .collect::<Result<Vec<_>, _>>()?;
    let mut definitions = vec![];
    for _ in 0..rows[2] {
        let flags = c.u32()?;
        let name = heaps.string(c.index(s)?)?;
        let ns = heaps.string(c.index(s)?)?;
        definitions.push(Definition {
            generic_parameters: vec![],
            generic_constraints: vec![],
            generic_tokens: vec![],
            variance: vec![],
            declaring: None,
            namespace_empty: ns.is_empty(),
            full_name: String::new(),
            source_name: String::new(),
            flags,
            name: {
                let simple = name.split_once('`').map_or(name.as_str(), |(head, _)| head);
                qualified(ns.clone(), simple.to_owned())?;
                if ns.is_empty() {
                    name
                } else {
                    format!("{ns}.{name}")
                }
            },
            base: c.u16()? as usize,
            fields: c.u16()? as usize,
            methods: c.u16()? as usize,
        });
    }
    let mut fields = vec![];
    for _ in 0..rows[4] {
        fields.push(FieldRow {
            flags: c.u16()?,
            name: heaps.string(c.index(s)?)?,
            signature: c.index(b)?,
        });
    }
    let mut methods = vec![];
    for _ in 0..rows[6] {
        let rva = c.u32()?;
        let impl_flags = c.u16()?;
        if !matches!(impl_flags, 0 | 0x1000) {
            return Err(invalid("unsupported method implementation flags"));
        }
        let m = MethodRow {
            generic_constraints: vec![],
            generic_parameters: vec![],
            generic_tokens: vec![],
            impl_flags,
            flags: c.u16()?,
            name: heaps.string(c.index(s)?)?,
            signature: c.index(b)?,
            rva,
            parameters: c.u16()? as usize,
        };
        methods.push(m);
    }
    let parameter_owners = owned_ranges(
        &methods.iter().map(|m| m.parameters).collect::<Vec<_>>(),
        rows[8],
    )?;
    let mut parameter_rows = vec![];
    for _ in 0..rows[8] {
        let flags = c.u16()?;
        if !matches!(flags, 0 | 2 | 0x1010) {
            return Err(invalid("Param flags outside profile"));
        }
        parameter_rows.push((c.u16()? as usize, heaps.string(c.index(s)?)?, flags));
    }
    let mut interface_edges = vec![];
    for _ in 0..rows[9] {
        interface_edges.push((c.u16()? as usize, c.u16()? as usize));
    }
    let mut members = vec![];
    for _ in 0..rows[10] {
        members.push(Member {
            parent: c.u16()? as usize,
            name: heaps.string(c.index(s)?)?,
            signature: c.index(b)?,
        });
    }
    let mut constant_rows = std::collections::HashMap::new();
    let mut parameter_constants = std::collections::HashMap::new();
    for _ in 0..rows[11] {
        let kind = c.u16()?;
        let parent = c.u16()? as usize;
        let value = heaps.blob(c.index(b)?)?;
        if parent & 3 == 1 {
            let row = (parent >> 2)
                .checked_sub(1)
                .ok_or_else(|| invalid("invalid parameter constant owner"))?;
            if row >= parameter_rows.len()
                || parameter_constants
                    .insert(row, parameter_constant(kind, value)?)
                    .is_some()
            {
                return Err(invalid("invalid or duplicate parameter constant"));
            }
            continue;
        }
        if !matches!((kind, value.len()), (13, 8) | (8, 4) | (12, 4))
            || parent & 3 != 0
            || parent >> 2 == 0
            || parent >> 2 > fields.len()
            || constant_rows
                .insert(
                    (parent >> 2) - 1,
                    (
                        kind,
                        if kind == 8 || kind == 12 {
                            u32::from_le_bytes(value.try_into().unwrap()) as u64
                        } else {
                            u64::from_le_bytes(value.try_into().unwrap())
                        },
                    ),
                )
                .is_some()
        {
            return Err(invalid("invalid module Constant row"));
        }
    }
    if rows[12] > 512 {
        return Err(invalid("too many custom attributes"));
    }
    let mut attributes = vec![];
    let mut parameter_arrays = HashSet::new();
    let mut nullable_parameters = BTreeMap::new();
    let mut parameter_marker_members = HashSet::new();
    let mut attribute_members = HashSet::new();
    let mut attribute_types = HashSet::new();
    for _ in 0..rows[12] {
        let parent = c.index(
            [0, 1, 2, 4, 6, 8, 9, 10, 17, 23, 27, 32, 35, 42]
                .iter()
                .any(|i| rows[*i] >= 2048),
        )?;
        let constructor = c.u16()? as usize;
        let blob = c.index(b)?;
        let type_owner = parent & 31 == 3 && parent >> 5 >= 2 && parent >> 5 <= rows[2];
        let parameter_owner = parent & 31 == 4 && parent >> 5 > 0 && parent >> 5 <= rows[8];
        let method_owner = parent & 31 == 0 && parent >> 5 > 0 && parent >> 5 <= rows[6];
        let field_owner = parent & 31 == 1 && parent >> 5 > 0 && parent >> 5 <= rows[4];
        let property_owner = parent & 31 == 9 && parent >> 5 > 0 && parent >> 5 <= rows[23];
        let generic_owner = parent & 31 == 19 && parent >> 5 > 0 && parent >> 5 <= rows[42];
        if !(matches!(parent, 39 | 46)
            || type_owner
            || parameter_owner
            || method_owner
            || field_owner
            || property_owner
            || generic_owner)
            || constructor >> 3 == 0
        {
            return Err(invalid(
                "invalid assembly/module/type/method attribute owner or constructor",
            ));
        }
        let signature = match constructor & 7 {
            2 => {
                let method = methods
                    .get((constructor >> 3) - 1)
                    .ok_or_else(|| invalid("invalid attribute MethodDef"))?;
                if method.name != ".ctor" || method.flags & 0x17 != 6 {
                    return Err(invalid("requires public instance attribute constructor"));
                }
                method.signature
            }
            3 => {
                let member = members
                    .get((constructor >> 3) - 1)
                    .ok_or_else(|| invalid("invalid attribute MemberRef"))?;
                if member.parent & 7 != 1
                    || member.parent >> 3 == 0
                    || member.parent >> 3 > references.len()
                    || member.name != ".ctor"
                {
                    return Err(invalid("requires external attribute constructor"));
                }
                attribute_members.insert((constructor >> 3) - 1);
                attribute_types.insert((member.parent >> 3) - 1);
                member.signature
            }
            _ => return Err(invalid("invalid attribute constructor tag")),
        };
        if parameter_owner {
            let marker_name = if constructor & 7 == 2 {
                let owners = owned_ranges(
                    &definitions.iter().map(|d| d.methods).collect::<Vec<_>>(),
                    methods.len(),
                )?;
                let owner = owners[(constructor >> 3) - 1];
                if owner == 0 {
                    return Err(invalid("parameter marker requires a nominal owner"));
                }
                &definitions[owner].name
            } else {
                let member_index = (constructor >> 3) - 1;
                let member = &members[member_index];
                &references[(member.parent >> 3) - 1].name
            };
            if matches!(
                marker_name.as_str(),
                "System.ParamArrayAttribute" | "System.Runtime.CompilerServices.NullableAttribute"
            ) && constructor & 7 == 3
            {
                parameter_marker_members.insert((constructor >> 3) - 1);
            }
            if marker_name == "System.ParamArrayAttribute" {
                if heaps.blob(signature)? != [0x20, 0, 1]
                    || heaps.blob(blob)? != [1, 0, 0, 0]
                    || !parameter_arrays.insert((parent >> 5) - 1)
                {
                    return Err(invalid("invalid/duplicate parameter-array marker"));
                }
                continue;
            }
            if marker_name != "System.Runtime.CompilerServices.NullableAttribute" {
                attributes.push((parent, constructor, blob, signature));
                continue;
            }
            let row = (parent >> 5) - 1;
            let annotation = super::attributes::nullable(
                heaps.blob(signature)?,
                heaps.blob(blob)?,
                parameter_rows[row].0 as i32 - 1,
            )?;
            if nullable_parameters.insert(row, annotation).is_some() {
                return Err(invalid("duplicate nullable annotation"));
            }
        } else {
            attributes.push((parent, constructor, blob, signature));
        }
    }
    let mut local_blobs = vec![];
    for _ in 0..rows[17] {
        local_blobs.push(c.index(b)?);
    }
    let mut property_maps = vec![];
    for _ in 0..rows[21] {
        property_maps.push((c.u16()? as usize, c.u16()? as usize));
    }
    let mut property_rows = vec![];
    for _ in 0..rows[23] {
        if c.u16()? != 0 {
            return Err(invalid("unsupported property flags"));
        }
        property_rows.push((heaps.string(c.index(s)?)?, c.index(b)?));
    }
    let mut property_accessors = vec![(None, None); rows[23]];
    let mut associated_methods = HashSet::new();
    for _ in 0..rows[24] {
        let kind = c.u16()?;
        let method = c.u16()? as usize;
        let association = c.u16()? as usize;
        if !matches!(kind, 1 | 2)
            || method == 0
            || method > methods.len()
            || association & 1 != 1
            || association >> 1 == 0
            || association >> 1 > rows[23]
            || !associated_methods.insert(method)
        {
            return Err(invalid("invalid property method semantics"));
        }
        let pair = &mut property_accessors[(association >> 1) - 1];
        let slot = if kind == 2 { &mut pair.0 } else { &mut pair.1 };
        if slot.replace(method - 1).is_some() {
            return Err(invalid("duplicate property accessor"));
        }
    }
    let mut method_impls = vec![];
    let mut explicit_bodies = HashSet::new();
    let mut explicit_slots = HashSet::new();
    if rows[25] > 4096 || rows[25] != 0 && extensions.is_none() {
        return Err(invalid("unsupported MethodImpl count/profile"));
    }
    for _ in 0..rows[25] {
        let owner = c.u16()? as usize;
        let body = c.u16()? as usize;
        let declaration = c.u16()? as usize;
        if owner < 2
            || owner > definitions.len()
            || body & 1 != 0
            || body >> 1 == 0
            || body >> 1 > methods.len()
            || declaration >> 1 == 0
            || declaration >> 1
                > if declaration & 1 == 0 {
                    methods.len()
                } else {
                    members.len()
                }
            || !explicit_slots.insert((owner, declaration))
        {
            return Err(invalid("invalid/duplicate MethodImpl"));
        }
        explicit_bodies.insert((body >> 1) - 1);
        method_impls.push((owner - 1, (body >> 1) - 1, declaration));
    }
    let mut spec_blobs = vec![];
    for _ in 0..rows[27] {
        spec_blobs.push(c.index(b)?);
    }
    let a = assembly(&mut c, heaps, sizes, false)?;
    let mut assemblies = vec![];
    let mut names = HashSet::new();
    for _ in 0..rows[35] {
        let reference = assembly(&mut c, heaps, sizes, true)?;
        if reference.name == a.name || !names.insert(reference.name.clone()) {
            return Err(invalid("duplicate/self assembly reference"));
        }
        assemblies.push(reference);
    }
    if rows[41] != 0 && extensions.is_none() {
        return Err(invalid("nested declarations require extended CLI"));
    }
    for _ in 0..rows[41] {
        let child = c.u16()? as usize;
        let parent = c.u16()? as usize;
        if child < 2
            || child > definitions.len()
            || parent < 2
            || parent > definitions.len()
            || child == parent
            || definitions[child - 1]
                .declaring
                .replace(parent - 1)
                .is_some()
        {
            return Err(invalid("invalid/duplicate nested ownership"));
        }
    }
    let mut previous_generic_owner = 0;
    for row in 0..rows[42] {
        let number = c.u16()? as usize;
        let flags = c.u16()?;
        let function_constraint = extensions
            .as_ref()
            .is_some_and(|e| e.function_constraints.contains(&(0x2a000001 + row as u32)));
        if function_constraint && flags & !3 != 0 {
            return Err(invalid(
                "function constraint conflicts with CLI category flags",
            ));
        }
        let owner = c.u16()? as usize;
        let name = heaps.string(c.index(s)?)?;
        let index = owner >> 1;
        if owner < previous_generic_owner {
            return Err(invalid("generic parameters out of owner order"));
        }
        previous_generic_owner = owner;
        if owner & 1 != 0 {
            if extensions.is_none()
                || index == 0
                || index > methods.len()
                || flags & !28 != 0
                || flags & 12 == 12
            {
                return Err(invalid("requires supported method generic owner/flags"));
            }
            let method = &mut methods[index - 1];
            if number != method.generic_parameters.len()
                || number >= 32
                || name.is_empty()
                || name.chars().any(char::is_control)
                || method.generic_parameters.contains(&name)
            {
                return Err(invalid("invalid method generic parameter"));
            }
            for (bit, kind) in [
                (4, crate::metadata::ConstraintKind::ReferenceType),
                (8, crate::metadata::ConstraintKind::ValueType),
                (16, crate::metadata::ConstraintKind::DefaultConstructor),
            ] {
                if flags & bit != 0 {
                    method
                        .generic_constraints
                        .push(crate::metadata::GenericConstraint {
                            parameter: number as u16,
                            kind,
                        });
                }
            }
            if function_constraint {
                method
                    .generic_constraints
                    .push(crate::metadata::GenericConstraint {
                        parameter: number as u16,
                        kind: crate::metadata::ConstraintKind::FunctionType,
                    });
            }
            method.generic_parameters.push(name);
            method.generic_tokens.push(0x2a000001 + row as u32);
            continue;
        }
        if extensions.is_none()
            || flags & !31 != 0
            || flags & 3 == 3
            || flags & 12 == 12
            || owner & 1 != 0
            || index < 2
            || index > definitions.len()
        {
            return Err(invalid("unsupported generic parameter owner/flags/order"));
        }
        if flags & 3 != 0 && definitions[index - 1].flags & 0x20 == 0 {
            return Err(invalid("variance requires interface owner"));
        }
        let d = &mut definitions[index - 1];
        if number != d.generic_parameters.len()
            || number >= 32
            || name.is_empty()
            || name.chars().any(char::is_control)
            || d.generic_parameters.contains(&name)
        {
            return Err(invalid("invalid generic parameter number/name"));
        }
        for (bit, kind) in [
            (4, crate::metadata::ConstraintKind::ReferenceType),
            (8, crate::metadata::ConstraintKind::ValueType),
            (16, crate::metadata::ConstraintKind::DefaultConstructor),
        ] {
            if flags & bit != 0 {
                d.generic_constraints
                    .push(crate::metadata::GenericConstraint {
                        parameter: number as u16,
                        kind,
                    });
            }
        }
        if function_constraint {
            d.generic_constraints
                .push(crate::metadata::GenericConstraint {
                    parameter: number as u16,
                    kind: crate::metadata::ConstraintKind::FunctionType,
                });
        }
        d.variance.push(match flags & 3 {
            1 => crate::metadata::Variance::Covariant,
            2 => crate::metadata::Variance::Contravariant,
            _ => crate::metadata::Variance::Invariant,
        });
        d.generic_parameters.push(name);
        d.generic_tokens.push(0x2a000001 + row as u32);
    }
    let mut method_spec_blobs = vec![];
    for _ in 0..rows[43] {
        let method = c.u16()? as usize;
        let blob = c.index(b)?;
        if extensions.is_none()
            || method >> 1 == 0
            || method >> 1
                > if method & 1 == 0 {
                    methods.len()
                } else {
                    members.len()
                }
        {
            return Err(invalid("invalid MethodSpec method"));
        }
        let token = (if method & 1 == 0 {
            0x06000000
        } else {
            0x0a000000
        }) | (method >> 1);
        method_spec_blobs.push((token, blob));
    }
    let mut nominal_bounds = Vec::new();
    let mut previous_constraint_owner = 0;
    let mut constraint_targets = HashSet::new();
    for _ in 0..rows[44] {
        let owner = c.u16()? as usize;
        let bound = c.u16()? as usize;
        if extensions.is_none()
            || owner == 0
            || owner > rows[42]
            || owner < previous_constraint_owner
            || !constraint_targets.insert((owner, bound))
            || match bound & 3 {
                0 => bound >> 2 < 2 || bound >> 2 > definitions.len(),
                1 => bound >> 2 == 0 || bound >> 2 > rows[1],
                2 => bound >> 2 == 0 || bound >> 2 > rows[27],
                _ => true,
            }
        {
            return Err(invalid(
                "invalid/duplicate generic constraint owner or target",
            ));
        }
        if extensions.as_ref().is_some_and(|e| {
            e.function_constraints
                .contains(&(0x2a000000 + owner as u32))
        }) {
            return Err(invalid(
                "function constraint cannot combine with nominal bound",
            ));
        }
        previous_constraint_owner = owner;
        nominal_bounds.push((0x2a000000 + owner as u32, bound));
    }
    for d in &definitions {
        let count = d.generic_parameters.len();
        if count == 0 && d.name.contains('`')
            || count != 0
                && (d.name.matches('`').count() != 1 || !d.name.ends_with(&format!("`{count}")))
        {
            return Err(invalid("generic declaration arity/name/category mismatch"));
        }
    }
    let mut nested_names = vec![];
    for (index, definition) in definitions.iter().enumerate() {
        let visibility = definition.flags & 7;
        if definition.declaring.is_some() {
            if !definition.namespace_empty || !matches!(visibility, 2 | 5) {
                return Err(invalid("invalid nested visibility/namespace"));
            }
        } else if visibility > 1 {
            return Err(invalid("nested visibility requires owner"));
        }
        let mut seen = HashSet::new();
        let mut names = vec![definition.name.clone()];
        let mut current = index;
        while let Some(parent) = definitions[current].declaring {
            if !seen.insert(current) || seen.len() >= 16 {
                return Err(invalid("cyclic/deep nested ownership"));
            }
            names.push(definitions[parent].name.clone());
            current = parent;
        }
        names.reverse();
        nested_names.push((names.join("."), names.join("+")));
    }
    for (definition, (name, full_name)) in definitions.iter_mut().zip(nested_names) {
        definition.name = if definition.generic_parameters.is_empty() {
            name
        } else {
            name.rsplit_once('`').unwrap().0.to_owned()
        };
        definition.full_name = full_name;
        definition.source_name = definition.name.clone();
    }
    // Internal CLI declarations are assembly-owned even when their source names
    // coincide. Keep private execution keys separate from reflection origins.
    // Public names and explicit runtime bindings retain their existing keys.
    let private_prefix = {
        use sha2::{Digest, Sha256};
        format!("NeoCli_{:x}.", Sha256::digest(a.full.as_bytes()))
    };
    let mut private_roots = HashSet::new();
    for (index, definition) in definitions.iter().enumerate().skip(1) {
        if definition.declaring.is_none()
            && definition.flags & 7 == 0
            && !extensions.as_ref().is_some_and(|e| {
                e.primitives.contains_key(&(0x02000001 + index as u32))
                    || e.memory_views.contains_key(&(0x02000001 + index as u32))
            })
        {
            private_roots.insert(index);
        }
    }
    for index in 1..definitions.len() {
        let mut root = index;
        while let Some(parent) = definitions[root].declaring {
            root = parent;
        }
        if private_roots.contains(&root) {
            definitions[index].name = format!("{private_prefix}{}", definitions[index].name);
        }
    }
    let trailing = &c.data[c.offset..];
    if trailing.len() > 4 || trailing.iter().any(|v| *v != 0) {
        return Err(invalid("unexpected table data"));
    }
    let mut types = Types {
        primitives: extensions
            .as_ref()
            .map_or_else(BTreeMap::new, |e| e.primitives.clone()),
        features: extensions.as_ref().map_or(0, |e| e.features),
        definitions,
        references,
        assemblies,
        values: vec![false; rows[2]],
        enums: vec![false; rows[2]],
        specifications: vec![],
        method_specs: vec![],
        imported_method_arities: BTreeMap::new(),
        constructed_method_arguments: BTreeMap::new(),
        imported_values: BTreeMap::new(),
        imported_ancestry: BTreeMap::new(),
        imported_primitives: BTreeMap::new(),
        imported_enums: HashSet::new(),
        imported_generic_owners: HashSet::new(),
        imported_value_storage: HashSet::new(),
    };
    // The catalog is declaration-only and exact-scope validated. Keep only
    // reference ancestry, not provider fields, bodies or executable metadata.
    if let Some(catalog) = catalog {
        for provider in catalog.providers.values() {
            let scope = &provider.module.name;
            for (index, definition) in provider.module.types.iter().enumerate() {
                if provider.types.values[index + 1] {
                    continue;
                }
                let key = (
                    scope.clone(),
                    definition.name.clone(),
                    definition.generic_parameters.len(),
                );
                let ancestry = ReferenceAncestry {
                    base: definition
                        .base
                        .as_ref()
                        .map(|t| exported_field_type(t, scope))
                        .transpose()?,
                    interfaces: definition
                        .implements
                        .iter()
                        .map(|t| exported_field_type(t, scope))
                        .collect::<Result<_, _>>()?,
                };
                if types.imported_ancestry.insert(key, ancestry).is_some() {
                    return Err(invalid("ambiguous dependency reference ancestry"));
                }
            }
        }
    }
    let root = &types.definitions[0];
    if root.name != "<Module>" || root.flags != 0 || root.base != 0 {
        return Err(invalid("invalid module pseudo-type"));
    }
    // This slice imports the core references, not a CLR core library. Exact assembly
    // identity is retained and checked at linking; host-selected root checks enforce
    // the actual runtime foundation. No implicit binding to bundled System occurs.
    let mut nominal_member_types = HashSet::new();
    if extensions.is_some() {
        for member in &members {
            if member.parent & 7 == 1
                && matches!(
                    heaps.blob(member.signature)?.first(),
                    Some(0 | 0x10 | 0x20 | 0x30 | 6)
                )
            {
                nominal_member_types.insert((member.parent >> 3).wrapping_sub(1));
            }
        }
    }
    for (_, target) in &interface_edges {
        if target & 3 == 1 {
            nominal_member_types.insert((target >> 2).wrapping_sub(1));
        }
    }
    // Declaration collection must admit the TypeRef behind imported InterfaceImpl
    // constructions before a dependency catalog is available. Full signatures are
    // validated below, including owner generic scope and resolved interface kind.
    for (_, target) in &interface_edges {
        if target & 3 == 2 {
            let blob = *spec_blobs
                .get((target >> 2).wrapping_sub(1))
                .ok_or_else(|| invalid("invalid interface TypeSpec"))?;
            let mut signature = Cursor::new(heaps.blob(blob)?);
            if signature.u8()? == 0x15 && signature.u8()? == 0x12 {
                let definition = signature.compressed()?;
                if definition & 3 == 1 {
                    nominal_member_types.insert((definition >> 2).wrapping_sub(1));
                }
            }
        }
    }
    for definition in types.definitions.iter().skip(1) {
        if definition.base & 3 == 1 {
            nominal_member_types.insert((definition.base >> 2).wrapping_sub(1));
        } else if definition.base & 3 == 2 {
            let blob = *spec_blobs
                .get((definition.base >> 2).wrapping_sub(1))
                .ok_or_else(|| invalid("invalid class base TypeSpec"))?;
            let mut signature = Cursor::new(heaps.blob(blob)?);
            if signature.u8()? == 0x15 && signature.u8()? == 0x12 {
                let target = signature.compressed()?;
                if target & 3 == 1 {
                    nominal_member_types.insert((target >> 2).wrapping_sub(1));
                }
            }
        }
    }
    for (scope, _, _) in &raw_references {
        if scope & 3 == 3 {
            nominal_member_types.insert((scope >> 2) - 1);
        }
    }
    for (index, r) in types.references.iter().enumerate() {
        if let Some(catalog) = catalog {
            let assembly = types
                .assemblies
                .get(r.scope)
                .ok_or_else(|| invalid("invalid dependency scope"))?;
            if catalog.providers.contains_key(assembly.full.as_str()) {
                let metadata_name = &r.full_name;
                let resolved = catalog.resolve(&assembly.full, metadata_name)?;
                if resolved.definition.generic_parameters.len() != r.arity {
                    return Err(invalid("imported TypeRef arity disagrees with declaration"));
                }
                let scalar = resolved.storage.filter(|storage| {
                    matches!(
                        storage,
                        Type::Boolean
                            | Type::SByte
                            | Type::Byte
                            | Type::Int16
                            | Type::UInt16
                            | Type::Int32
                            | Type::UInt32
                            | Type::Int64
                            | Type::UInt64
                            | Type::IntPtr
                            | Type::UIntPtr
                            | Type::Single
                            | Type::Double
                    )
                });
                if scalar.is_none()
                    && resolved.storage.is_some_and(|storage| {
                        !matches!(
                            storage,
                            Type::String | Type::Char | Type::RuntimeTypeHandle | Type::Void
                        )
                    })
                {
                    return Err(invalid(format!(
                        "imported primitive storage requires binding admission: {}",
                        r.full_name
                    )));
                }
                if let Some(storage) = scalar {
                    types.imported_primitives.insert(index, storage.clone());
                    types.imported_value_storage.insert(index);
                }
                types.imported_values.insert(index, resolved.is_value_type);
                if resolved.definition.generic_parameters.is_empty() {
                    types.imported_generic_owners.insert(index);
                }
                if resolved.definition.enum_info.is_some() {
                    types.imported_enums.insert(index);
                    types.imported_value_storage.insert(index);
                }
                // Only the explicitly supplied provider's validated binding establishes
                // intrinsic handle/unit storage; a matching TypeRef name is insufficient.
                if let Some(storage @ (Type::RuntimeTypeHandle | Type::Void)) = resolved.storage {
                    types.imported_primitives.insert(index, storage.clone());
                    if *storage == Type::Void {
                        types.imported_value_storage.insert(index);
                    }
                }
                if resolved.is_value_type
                    && resolved.definition.enum_info.is_none()
                    && ((resolved.storage.is_none()
                        && resolved.definition.representation
                            == crate::metadata::Representation::Record)
                        || (resolved.storage == Some(&Type::Char)
                            && resolved.definition.representation
                                == crate::metadata::Representation::Runtime))
                {
                    types.imported_value_storage.insert(index);
                }
            }
        }
        if r.scope >= types.assemblies.len()
            || !matches!(
                r.name.as_str(),
                "System.Object"
                    | "System.ValueType"
                    | "System.Enum"
                    | "System.Attribute"
                    | "System.String"
                    | "System.Runtime.CompilerServices.IsExternalInit"
            ) && !attribute_types.contains(&index)
                && !nominal_member_types.contains(&index)
                && !types.imported_values.contains_key(&index)
        {
            return Err(invalid(format!(
                "unsupported external type in nominal profile: {}",
                r.full_name
            )));
        }
    }
    let mut imported_base_fields = BTreeMap::new();
    for definition in types.definitions.iter().skip(1) {
        if definition.base & 3 != 1 {
            continue;
        }
        let index = (definition.base >> 2).wrapping_sub(1);
        let reference = types
            .references
            .get(index)
            .ok_or_else(|| invalid("invalid class base reference"))?;
        if matches!(
            reference.name.as_str(),
            "System.Object" | "System.ValueType" | "System.Enum" | "System.Attribute"
        ) {
            continue;
        }
        if reference.arity != 0 {
            return Err(invalid(
                "imported generic base requires constructed signature",
            ));
        }
        let catalog = catalog
            .ok_or_else(|| invalid("imported class base requires dependency declarations"))?;
        let assembly = &types.assemblies[reference.scope].full;
        let count =
            catalog.class_base_fields(assembly, &reference.full_name, 0, &mut HashSet::new())?;
        imported_base_fields.insert(definition.base, count);
    }
    let mut type_names = HashSet::new();
    for (i, d) in types.definitions.iter().enumerate().skip(1) {
        let root = d.name == "System.Object" && d.base == 0 && d.flags & !0x100000 == 0x81;
        let primitive = types.primitives.get(&(0x02000001 + i as u32));
        let memory_view = extensions
            .as_ref()
            .and_then(|e| e.memory_views.get(&(0x02000001 + i as u32)))
            .copied();
        let foundation = d.name == "System.ValueType"
            && d.flags & !0x100000 == 0x81
            && d.base & 3 == 0
            && types
                .definitions
                .get((d.base >> 2).wrapping_sub(1))
                .is_some_and(|p| p.name == "System.Object");
        if extensions
            .as_ref()
            .is_some_and(|e| e.closed_hierarchies.contains(&(0x02000001 + i as u32)))
            && (root
                || foundation
                || types.values[i]
                || !d.generic_parameters.is_empty()
                || d.declaring.is_some()
                || d.flags & 0x180 != 0x80)
        {
            return Err(invalid("invalid closed-hierarchy declaration"));
        }
        if memory_view.is_some_and(|kind| {
            d.name != kind.name()
                || d.generic_parameters.len() != 1
                || d.declaring.is_some()
                || d.flags & 0x1b8 != 0x108
        }) {
            return Err(invalid("memory-view binding disagrees with declaration"));
        }
        if primitive.is_some_and(|(kind, _)| {
            Type::from_name(&d.name) != *kind
                || if *kind == Type::String {
                    d.flags & 0xa0 != 0
                } else {
                    d.flags & 0x1b8 != 0x108
                }
        }) {
            return Err(invalid("primitive binding disagrees with declaration"));
        }
        let source_name = d.source_name.as_str();
        if !type_names.insert((&d.source_name, d.generic_parameters.len()))
            || (source_name.starts_with("System.")
                && (!matches!(Type::from_name(source_name), Type::Named(_))
                    || matches!(
                        source_name,
                        "System.Object"
                            | "System.ValueType"
                            | "System.Memory"
                            | "System.ReadOnlyMemory"
                            | "System.Span"
                            | "System.ReadOnlySpan"
                    ))
                && !root
                && !foundation
                && primitive.is_none()
                && memory_view.is_none())
            || d.flags & !0x001001bf != 0
            || d.flags & 0x18 == 0x10
        {
            return Err(invalid("unsupported nominal TypeDef flags/name/layout"));
        }
        if d.flags & 0x20 != 0 {
            if types.features & 8 == 0 || d.flags & !0xa1 != 0 || d.flags & 0x80 == 0 || d.base != 0
            {
                return Err(invalid("unsupported interface declaration"));
            }
            continue;
        }
        if root {
            continue;
        }
        if d.base & 3 == 0
            && !types
                .definitions
                .get((d.base >> 2).wrapping_sub(1))
                .ok_or_else(|| invalid("invalid generic base token"))?
                .generic_parameters
                .is_empty()
        {
            return Err(invalid("generic base requires constructed signature"));
        }
        if d.base & 3 == 2 {
            if primitive.is_some() || memory_view.is_some() {
                return Err(invalid("runtime storage requires canonical ancestry"));
            }
            // Validate constructed ancestry after all TypeSpecs have been read.
            continue;
        }
        let base = types.resolve(d.base)?;
        if imported_base_fields.contains_key(&d.base)
            && primitive.is_none()
            && memory_view.is_none()
        {
            continue;
        }
        let name = match base {
            Type::Named(name)
                if matches!(
                    name.as_str(),
                    "System.ValueType" | "System.Object" | "System.Enum"
                ) =>
            {
                name
            }
            Type::Named(_) if primitive.is_none() && d.name != "System.Enum" => continue,
            Type::Scoped { name, .. } => name,
            _ => return Err(invalid("nominal profile requires class or core ancestry")),
        };
        if primitive.is_some_and(|(kind, _)| {
            name != if *kind == Type::String {
                "System.Object"
            } else {
                "System.ValueType"
            }
        }) {
            return Err(invalid("primitive requires its canonical core ancestry"));
        }
        if memory_view.is_some() && name != "System.ValueType" {
            return Err(invalid("memory view requires ValueType ancestry"));
        }
        let enum_foundation = d.name == "System.Enum"
            && name == "System.ValueType"
            && d.base & 3 == 0
            && d.flags & !0x100000 == 0x81
            && d.generic_parameters.is_empty()
            && d.declaring.is_none();
        if source_name == "System.Enum" && !enum_foundation {
            return Err(invalid("invalid local Enum foundation"));
        }
        if (name == "System.ValueType" || name == "System.Enum") && !enum_foundation {
            if d.flags & 0x80 != 0 {
                return Err(invalid("CLI value types cannot be abstract"));
            }
            if d.flags & 0x100 == 0 {
                return Err(invalid("CLI value types must be sealed"));
            }
            types.values[i] = true;
            if name == "System.Enum" {
                if !matches!(d.flags & !0x100000, 0x100 | 0x101) {
                    return Err(invalid("invalid enum flags"));
                }
                types.enums[i] = true;
            }
        } else if !enum_foundation && name != "System.Object" && name != "System.Attribute" {
            return Err(invalid("invalid nominal base"));
        }
    }
    if let Some(manifest) = extensions
        .as_ref()
        .and_then(|e| e.declaration_modules.as_ref())
    {
        for definition in types
            .definitions
            .iter()
            .skip(1)
            .filter(|d| d.declaring.is_none())
        {
            let namespace = definition
                .full_name
                .rsplit_once('.')
                .map_or("", |(ns, _)| ns);
            if !manifest.names.iter().any(|name| name == namespace) {
                return Err(invalid("missing declaration module owner"));
            }
        }
    }
    let mut structural_bounds = Vec::new();
    let mut class_bound_parameters = HashSet::new();
    for (parameter_token, target) in nominal_bounds {
        if target & 3 == 2 {
            structural_bounds.push((parameter_token, target >> 2));
            continue;
        }
        let (bound_type, interface) = if target & 3 == 0 {
            let index = (target >> 2) - 1;
            let bound = &types.definitions[index];
            if types.values[index]
                || !bound.generic_parameters.is_empty()
                || bound.flags & 0x180 == 0x180
            {
                return Err(invalid("requires nongeneric class/interface bound"));
            }
            (
                Type::Named(bound.name.clone()),
                Some(bound.flags & 0x20 != 0),
            )
        } else {
            let index = (target >> 2) - 1;
            let reference = &types.references[index];
            if reference.arity != 0 || types.imported_values.get(&index) == Some(&true) {
                return Err(invalid("requires nongeneric reference constraint"));
            }
            let interface = if let Some(catalog) = catalog {
                let assembly = &types.assemblies[reference.scope];
                let resolved = catalog.resolve(&assembly.full, &reference.full_name)?;
                let provider = catalog.providers[assembly.full.as_str()];
                let row = &provider.types.definitions[(resolved.token & 0xffffff) as usize - 1];
                if resolved.is_value_type
                    || !resolved.definition.generic_parameters.is_empty()
                    || row.flags & 0x180 == 0x180
                {
                    return Err(invalid(
                        "imported constraint must resolve to a nongeneric class/interface",
                    ));
                }
                Some(
                    resolved.definition.representation
                        == crate::metadata::Representation::Interface,
                )
            } else {
                None
            };
            types.imported_values.insert(index, false);
            (types.resolve(target)?, interface)
        };
        if interface == Some(false) && !class_bound_parameters.insert(parameter_token) {
            return Err(invalid("multiple class bounds"));
        }
        let (tokens, constraints) = if let Some(method) = methods
            .iter_mut()
            .find(|m| m.generic_tokens.contains(&parameter_token))
        {
            (&method.generic_tokens, &mut method.generic_constraints)
        } else {
            let owner = types
                .definitions
                .iter_mut()
                .find(|d| d.generic_tokens.contains(&parameter_token))
                .ok_or_else(|| invalid("missing constraint parameter"))?;
            (&owner.generic_tokens, &mut owner.generic_constraints)
        };
        let parameter = tokens.iter().position(|t| *t == parameter_token).unwrap() as u16;
        if interface == Some(false)
            && constraints.iter().any(|c| {
                c.parameter == parameter
                    && matches!(c.kind, crate::metadata::ConstraintKind::ValueType)
            })
        {
            return Err(invalid("value constraint conflicts with class bound"));
        }
        constraints.push(crate::metadata::GenericConstraint {
            parameter,
            kind: crate::metadata::ConstraintKind::TypeBound(bound_type),
        });
    }
    let mut seen_specs = HashSet::new();
    for blob in spec_blobs {
        let bytes = heaps.blob(blob)?;
        if !matches!(
            bytes.first(),
            Some(2 | 4..=14 | 0x0f | 0x13 | 0x15 | 0x18 | 0x19 | 0x1d | 0x1e | 0x50..=0x53 | 0x55)
        ) || !seen_specs.insert(bytes)
        {
            return Err(invalid(
                "TypeSpec requires a unique supported scalar, structural, VAR/MVAR or GENERICINST signature",
            ));
        }
        let mut signature = Cursor::new(bytes);
        let ty = types.signature_depth(&mut signature, false, 0)?;
        let arity = if matches!(bytes[0], 0x0f | 0x13 | 0x15 | 0x51 | 0x52 | 0x53 | 0x55) {
            32
        } else {
            0
        };
        ty.substitute_type_parameters(&(0..arity).map(Type::TypeParameter).collect::<Vec<_>>())?;
        let method_arity = if matches!(bytes[0], 0x15 | 0x1e | 0x51 | 0x52 | 0x53 | 0x55) {
            32
        } else {
            0
        };
        ty.substitute_method_parameters(
            &(0..method_arity)
                .map(Type::MethodTypeParameter)
                .collect::<Vec<_>>(),
        )?;
        if ty.contains_self() && bytes[0] != 0x15 {
            return Err(invalid("Self TypeSpec requires an interface construction"));
        }
        signature.end()?;
        types.specifications.push(ty);
    }
    for (parameter_token, specification) in structural_bounds {
        let bound = types.specifications[specification - 1].clone();
        fn reference_parts(ty: &Type, types: &Types) -> bool {
            match ty {
                Type::Union(parts) | Type::Intersection(parts) => {
                    parts.iter().all(|p| reference_parts(p, types))
                }
                Type::Named(name) => types.definitions.iter().enumerate().any(|(i, d)| {
                    &d.name == name
                        && !types.values[i]
                        && d.generic_parameters.is_empty()
                        && d.flags & 0x180 != 0x180
                }),
                Type::Constructed {
                    definition,
                    arguments,
                } => {
                    !crate::constraints::symbolic(ty)
                        && types.definitions.iter().enumerate().any(|(i, d)| {
                            &d.name == definition
                                && !types.values[i]
                                && d.generic_parameters.len() == arguments.len()
                                && d.flags & 0x180 != 0x180
                        })
                }
                // Signature decoding checks CLASS/category and arity against the
                // dependency catalog when available. Linked validation checks the
                // complete composition after resolving scoped names.
                Type::Scoped { .. } => !crate::constraints::symbolic(ty),
                _ => false,
            }
        }
        if !matches!(bound, Type::Union(_) | Type::Intersection(_))
            || !reference_parts(&bound, &types)
        {
            return Err(invalid(
                "structural method constraint requires closed reference union/intersection",
            ));
        }
        let method = methods
            .iter_mut()
            .find(|m| m.generic_tokens.contains(&parameter_token))
            .ok_or_else(|| invalid("structural constraint requires method parameter"))?;
        let parameter = method
            .generic_tokens
            .iter()
            .position(|t| *t == parameter_token)
            .unwrap() as u16;
        if method.generic_constraints.iter().any(|c| {
            c.parameter == parameter
                && !matches!(c.kind, crate::metadata::ConstraintKind::TypeBound(_))
        }) {
            return Err(invalid(
                "structural constraint conflicts with special constraint",
            ));
        }
        method
            .generic_constraints
            .push(crate::metadata::GenericConstraint {
                parameter,
                kind: crate::metadata::ConstraintKind::TypeBound(bound),
            });
    }
    let mut inherited_fields = vec![0; types.definitions.len()];
    for (i, d) in types.definitions.iter().enumerate().skip(1) {
        let mut parent = d.base;
        let mut arity = d.generic_parameters.len();
        let mut seen = HashSet::new();
        seen.insert(i);
        while parent != 0 {
            if parent & 3 == 1 {
                inherited_fields[i] += imported_base_fields.get(&parent).copied().unwrap_or(0);
                break;
            }
            let constructed = parent & 3 == 2;
            let index = if constructed {
                let base = types.class_base(parent, arity)?;
                if matches!(base, Type::Scoped { .. }) {
                    let catalog = catalog.ok_or_else(|| {
                        invalid("imported class base requires dependency declarations")
                    })?;
                    inherited_fields[i] +=
                        catalog.scoped_base_fields(&types, &base, &mut HashSet::new())?;
                    break;
                }
                let Type::Constructed {
                    definition,
                    arguments,
                } = base
                else {
                    unreachable!()
                };
                types
                    .definitions
                    .iter()
                    .position(|t| {
                        t.name == definition && t.generic_parameters.len() == arguments.len()
                    })
                    .ok_or_else(|| invalid("missing constructed class base"))?
            } else if parent & 3 == 0 {
                (parent >> 2).wrapping_sub(1)
            } else {
                return Err(invalid("invalid class base token"));
            };
            let base = types
                .definitions
                .get(index)
                .ok_or_else(|| invalid("invalid class base"))?;
            if index == 0
                || !seen.insert(index)
                || seen.len() > 63
                || types.values[index]
                || base.flags & 0x120 != 0
                || !constructed && !base.generic_parameters.is_empty()
            {
                return Err(invalid("invalid/cyclic/deep/sealed class ancestry"));
            }
            let end = types
                .definitions
                .get(index + 1)
                .map_or(fields.len() + 1, |d| d.fields);
            let range = fields
                .get(base.fields - 1..end - 1)
                .ok_or_else(|| invalid("invalid inherited field range"))?;
            inherited_fields[i] += range.iter().filter(|f| f.flags & 0x10 == 0).count();
            parent = base.base;
            arity = base.generic_parameters.len();
        }
    }
    let mut bases = vec![Vec::new(); types.definitions.len()];
    let mut interface_signatures = vec![Vec::new(); types.definitions.len()];
    for (owner, target) in interface_edges {
        if owner < 2 || owner > types.definitions.len() {
            return Err(invalid("invalid interface owner"));
        }
        let signature = match target & 3 {
            0 | 1 => types.resolve(target)?,
            2 => types
                .specifications
                .get((target >> 2).wrapping_sub(1))
                .cloned()
                .ok_or_else(|| invalid("invalid interface TypeSpec"))?,
            _ => {
                return Err(invalid(
                    "interface requires local definition or construction",
                ));
            }
        };
        signature.substitute_method_parameters(&[])?;
        if signature.contains_self() && types.definitions[owner - 1].flags & 0x20 == 0 {
            return Err(invalid("Self interface edge requires interface owner"));
        }
        signature.substitute_type_parameters(
            &(0..types.definitions[owner - 1].generic_parameters.len())
                .map(|i| Type::TypeParameter(i as u16))
                .collect::<Vec<_>>(),
        )?;
        if let Type::Scoped {
            module,
            name,
            arguments,
        } = &signature
        {
            let reference = types
                .references
                .iter()
                .find(|r| {
                    r.name == *name
                        && r.arity == arguments.len()
                        && types.assemblies[r.scope].name == *module
                })
                .ok_or_else(|| invalid("missing imported interface reference"))?;
            if reference.arity != arguments.len()
                || interface_signatures[owner - 1].len() >= 256
                || interface_signatures[owner - 1].contains(&signature)
            {
                return Err(invalid("invalid/duplicate imported base interface"));
            }
            if let Some(catalog) = catalog {
                let assembly = &types.assemblies[reference.scope];
                let metadata_name = &reference.full_name;
                let resolved = catalog.resolve(&assembly.full, metadata_name)?;
                if resolved.definition.representation != crate::metadata::Representation::Interface
                {
                    return Err(invalid("imported base must resolve to an interface"));
                }
            }
            interface_signatures[owner - 1].push(signature);
            continue;
        }
        let name = match &signature {
            Type::Named(name) => name,
            Type::Constructed { definition, .. } if target & 3 == 2 => definition,
            _ => return Err(invalid("invalid interface signature")),
        };
        let parent = types
            .definitions
            .iter()
            .position(|d| &d.name == name)
            .ok_or_else(|| invalid("missing interface definition"))?;
        if types.definitions[parent].flags & 0x20 == 0
            || (target & 3 == 0 && !types.definitions[parent].generic_parameters.is_empty())
            || interface_signatures[owner - 1].len() >= 256
            || interface_signatures[owner - 1].contains(&signature)
        {
            return Err(invalid("invalid/duplicate local base interface"));
        }
        bases[owner - 1].push(parent);
        interface_signatures[owner - 1].push(signature);
    }
    fn height(
        index: usize,
        depth: usize,
        bases: &[Vec<usize>],
        heights: &mut [i32],
    ) -> Result<i32, Fault> {
        if depth > 256 || heights[index] == -1 {
            return Err(invalid("cyclic/deep interface inheritance"));
        }
        if heights[index] > 0 {
            return Ok(heights[index]);
        }
        heights[index] = -1;
        let mut result = 1;
        for &parent in &bases[index] {
            result = result.max(1 + height(parent, depth + 1, bases, heights)?);
        }
        if result > 256 {
            return Err(invalid("interface inheritance exceeds depth limit"));
        }
        heights[index] = result;
        Ok(result)
    }
    let mut heights = vec![0; bases.len()];
    for i in 1..bases.len() {
        height(i, 1, &bases, &mut heights)?;
    }
    let mut seen_method_specs = HashSet::new();
    for (method, blob) in method_spec_blobs {
        let bytes = heaps.blob(blob)?;
        let row = (method & 0xffffff) - 1;
        let arity = if method >> 24 == 6 {
            methods[row].generic_parameters.len()
        } else {
            let member = &members[row];
            let mut signature = Cursor::new(heaps.blob(member.signature)?);
            let convention = signature.u8()?;
            let global = member.parent & 7 == 5 && convention == 0x10;
            let nominal = member.parent & 7 == 1
                && matches!(convention, 0x10 | 0x30)
                && types
                    .imported_generic_owners
                    .contains(&((member.parent >> 3).wrapping_sub(1)));
            let constructed = member.parent & 7 == 4
                && matches!(convention, 0x10 | 0x30)
                && matches!(
                    types.value_specification(member.parent >> 3)?,
                    Type::Constructed { .. } | Type::Scoped { .. }
                );
            if !global && !nominal && !constructed {
                return Err(invalid(
                    "imported MethodSpec requires a generic global or nominal-owner MemberRef",
                ));
            }
            let arity = signature.compressed()?;
            if arity == 0 || arity > 32 {
                return Err(invalid("invalid imported method arity"));
            }
            arity
        };
        if arity == 0 || !seen_method_specs.insert((method, bytes)) {
            return Err(invalid("invalid/duplicate MethodSpec"));
        }
        let mut signature = Cursor::new(bytes);
        if signature.u8()? != 0x0a || signature.compressed()? != arity {
            return Err(invalid("MethodSpec arity mismatch"));
        }
        let mut arguments = vec![];
        for _ in 0..arity {
            arguments.push(types.signature_method(&mut signature, false, 32, 32)?);
        }
        signature.end()?;
        types.method_specs.push((method, arguments));
    }
    let field_owners = owned_ranges(
        &types
            .definitions
            .iter()
            .map(|d| d.fields)
            .collect::<Vec<_>>(),
        fields.len(),
    )?;
    let method_owners = owned_ranges(
        &types
            .definitions
            .iter()
            .map(|d| d.methods)
            .collect::<Vec<_>>(),
        methods.len(),
    )?;
    let mut module = Module {
        native_descriptors: vec![],
        friend_access: Default::default(),
        object_root: None,
        assemblies: vec![AssemblyMetadata {
            module_custom_attributes: Default::default(),
            custom_attributes: vec![],
            declaration_modules: extensions
                .as_ref()
                .and_then(|e| e.declaration_modules.clone()),
            name: a.name.clone(),
            full_name: a.full.clone(),
            modules: vec![physical.clone()],
            references: types.assemblies.iter().map(|r| r.full.clone()).collect(),
            value_type_references: vec![],
            native_module_bindings: vec![],
            native_type_bindings: vec![],
            array_backing: extensions
                .as_ref()
                .and_then(|e| e.array_backing)
                .map(|token| crate::metadata::TypeDefId {
                    module: a.name.clone(),
                    revision: Some(a.version.clone()),
                    index: (token & 0xffffff) - 2,
                }),
            constants: vec![],
        }],
        format: if types.features & (8192 | 65536) != 0 {
            6
        } else {
            5
        },
        name: a.name.clone(),
        revision: Some(a.version.clone()),
        references: Some(
            types
                .assemblies
                .iter()
                .map(|r| ModuleReference::Assembly {
                    name: r.name.clone(),
                    revision: r.version.clone(),
                    assembly: r.full.clone(),
                })
                .collect(),
        ),
        entry: String::new(),
        types: vec![],
        functions: vec![],
    };
    let mut field_indices = vec![0; fields.len()];
    let mut field_types = vec![absent_field(); fields.len()];
    let field_is_static: Vec<bool> = fields.iter().map(|f| f.flags & 0x10 != 0).collect();
    for (i, d) in types.definitions.iter().enumerate().skip(1) {
        let interface = d.flags & 0x20 != 0;
        if interface
            && (field_owners.contains(&i) || types.features & 64 == 0 && method_owners.contains(&i))
        {
            return Err(invalid("extended interface must be empty"));
        }
        let mut actual_fields = vec![];
        let mut static_fields = vec![];
        let mut enum_members = vec![];
        let mut literal_fields = vec![];
        if types.enums[i] && (method_owners.contains(&i) || !bases[i].is_empty()) {
            return Err(invalid(
                "enum methods/interfaces outside existing enum contract",
            ));
        }
        let mut o = origin(
            &a,
            &physical,
            if d.generic_parameters.is_empty() {
                d.source_name.clone()
            } else {
                d.full_name.clone()
            },
            0x02000001 + i as u32,
        );
        o.publicly_visible = Some(matches!(d.flags & 7, 1 | 2));
        o.full_name = Some(d.full_name.clone());
        o.declaring_type_token = d.declaring.map(|p| 0x02000001 + p as u32);
        let mut names = HashSet::new();
        for (f, row) in fields
            .iter()
            .enumerate()
            .filter(|(f, _)| field_owners[*f] == i)
        {
            if types.enums[i] && row.flags == 0x8056 {
                let mut sig = Cursor::new(heaps.blob(row.signature)?);
                if row.name.is_empty()
                    || row.name == "value__"
                    || !names.insert(&row.name)
                    || sig.u8()? != 6
                    || types.signature(&mut sig, false)? != types.resolve((i + 1) << 2)?
                {
                    return Err(invalid("invalid enum literal field"));
                }
                sig.end()?;
                let (kind, bits) = constant_rows
                    .remove(&f)
                    .ok_or_else(|| invalid("missing enum constant"))?;
                if kind != 8 {
                    return Err(invalid("enum literal requires Int32 constant"));
                }
                enum_members.push(crate::metadata::EnumMember {
                    name: row.name.clone(),
                    value: bits as u32 as i32,
                });
                continue;
            }
            if !types.enums[i] && row.flags & 0x40 != 0 {
                if !matches!(row.flags, 0x8051 | 0x8053 | 0x8056)
                    || row.name.is_empty()
                    || !names.insert(&row.name)
                    || literal_fields.len() >= 256
                {
                    return Err(invalid("invalid literal field flags/name"));
                }
                let mut signature = Cursor::new(heaps.blob(row.signature)?);
                if signature.u8()? != 6 {
                    return Err(invalid("requires literal FIELD signature"));
                }
                let ty = types.signature(&mut signature, false)?;
                signature.end()?;
                let (kind, bits) = constant_rows
                    .remove(&f)
                    .ok_or_else(|| invalid("missing literal constant"))?;
                let value = match (ty, kind) {
                    (Type::Int32, 8) => crate::metadata::LiteralValue::Int32(bits as u32 as i32),
                    (Type::Single, 12) => crate::metadata::LiteralValue::Single {
                        single_bits: format!("{bits:08x}"),
                    },
                    (Type::Double, 13) => crate::metadata::LiteralValue::Double {
                        double_bits: format!("{bits:016x}"),
                    },
                    _ => return Err(invalid("literal signature/constant mismatch")),
                };
                literal_fields.push(crate::metadata::LiteralField {
                    name: row.name.clone(),
                    value,
                    visibility: access(row.flags & 7)?,
                });
                continue;
            }
            let enum_storage = types.enums[i] && row.flags == 0x606 && row.name == "value__";
            if (!enum_storage && row.flags & !0x37 != 0)
                || row.name.is_empty()
                || !names.insert(&row.name)
            {
                return Err(invalid("unsupported/duplicate field"));
            }
            let visibility = access(row.flags & 7)?;
            let mut sig = Cursor::new(heaps.blob(row.signature)?);
            if sig.u8()? != 6 {
                return Err(invalid("requires FIELD signature"));
            }
            let field_type = types.signature_scoped(&mut sig, false, d.generic_parameters.len())?;
            if !matches!(
                field_type,
                Type::Boolean
                    | Type::SByte
                    | Type::Byte
                    | Type::Int16
                    | Type::UInt16
                    | Type::Int32
                    | Type::UInt32
                    | Type::Int64
                    | Type::UInt64
                    | Type::IntPtr
                    | Type::UIntPtr
                    | Type::Value
                    | Type::RuntimeTypeHandle
                    | Type::Void
                    | Type::Single
                    | Type::Double
                    | Type::String
                    | Type::Named(_)
                    | Type::TypeParameter(_)
                    | Type::Function(_)
                    | Type::FunctionReturn(_)
                    | Type::Tuple(_)
                    | Type::Intersection(_)
                    | Type::Union(_)
                    | Type::ArrayRef(_)
                    | Type::Ptr(_)
                    | Type::Constructed { .. }
                    | Type::Scoped { .. }
            ) {
                return Err(invalid(
                    "profile fields require supported scalar, callable or nominal storage",
                ));
            }
            field_types[f] = field_type.clone();
            sig.end()?;
            if field_is_static[f] {
                field_indices[f] = static_fields.len();
                static_fields.push(crate::metadata::StaticField {
                    name: row.name.clone(),
                    ty: field_type,
                    visibility,
                    readonly: row.flags & 0x20 != 0,
                });
                continue;
            }
            field_indices[f] = inherited_fields[i] + actual_fields.len();
            actual_fields.push(Field {
                deferred: false,
                visibility: if types.enums[i] {
                    Visibility::Private
                } else {
                    visibility
                },
                name: row.name.clone(),
                ty: field_type,
            });
            o.field_tokens.push(0x04000001 + f as u32);
            o.field_access.push(source_access(visibility));
            o.field_readonly.push(row.flags & 0x20 != 0);
        }
        if !types.enums[i] {
            o.field_tokens = fields
                .iter()
                .enumerate()
                .filter(|(f, _)| field_owners[*f] == i)
                .map(|(f, _)| 0x04000001 + f as u32)
                .collect();
        }
        if types.enums[i]
            && (actual_fields.len() != 1
                || actual_fields[0].name != "value__"
                || actual_fields[0].ty != Type::Int32
                || fields.iter().enumerate().any(|(f, row)| {
                    field_owners[f] == i && row.flags != 0x8056 && row.flags != 0x606
                }))
        {
            return Err(invalid("enum requires one Int32 value__ field"));
        }
        let primitive = types.primitives.get(&(0x02000001 + i as u32));
        let memory_view = extensions
            .as_ref()
            .and_then(|e| e.memory_views.get(&(0x02000001 + i as u32)))
            .copied();
        if primitive.is_some_and(|(kind, reference)| {
            (!actual_fields.is_empty() || !static_fields.is_empty())
                || *reference && !literal_fields.is_empty()
                || methods.iter().enumerate().any(|(m, row)| {
                    method_owners[m] == i
                        && (*reference
                            || row.name == ".ctor" && *kind != Type::String
                            || row.name == ".cctor")
                })
                || *reference && !bases[i].is_empty()
        }) {
            return Err(invalid("invalid primitive members"));
        }
        if matches!(
            d.name.as_str(),
            "System.Object" | "System.ValueType" | "System.Enum"
        ) && (!actual_fields.is_empty() || !static_fields.is_empty())
        {
            return Err(invalid(
                "Object/ValueType/Enum foundation must be fieldless",
            ));
        }
        if !d.generic_parameters.is_empty()
            && (primitive.is_some()
                || types.enums[i]
                || matches!(
                    d.name.as_str(),
                    "System.Object" | "System.ValueType" | "System.Enum"
                ))
        {
            return Err(invalid("generic intrinsic/enum declaration unsupported"));
        }
        o.generic_parameter_tokens = d.generic_tokens.clone();
        module.types.push(TypeDef {
            memory_view,
            before_field_init: d.flags & 0x100000 != 0,
            native_interface: None,
            native_object_root: false,
            native_array_element: None,
            #[cfg(feature = "native-metadata")]
            native_memory_view_element: None,
            native_string_view: false,
            native_access_definition: None,
            primitive_reference: primitive.is_some_and(|p| p.1),
            origin: Some(o),
            is_reference_type: !interface && !types.values[i] && primitive.is_none(),
            enum_info: types.enums[i].then_some(crate::metadata::EnumInfo {
                underlying: Type::Int32,
                flags: false,
                members: enum_members,
            }),
            visibility: if matches!(d.flags & 7, 1 | 2) {
                Visibility::Public
            } else {
                Visibility::Internal
            },
            definition: None,
            declaring_type: d.declaring.map(|p| crate::metadata::TypeDefId {
                module: a.name.clone(),
                revision: Some(a.version.clone()),
                index: (p - 1) as u32,
            }),
            custom_attributes: vec![],
            name: d.name.clone(),
            fields: actual_fields,
            static_fields,
            literal_fields,
            implements: interface_signatures[i].clone(),
            base: if interface || d.base == 0 || memory_view.is_some() {
                None
            } else {
                Some(types.class_base(d.base, d.generic_parameters.len())?)
            },
            is_abstract: !interface && d.flags & 0x80 != 0,
            is_sealed: d.flags & 0x100 != 0,
            is_closed_hierarchy: extensions
                .as_ref()
                .is_some_and(|e| e.closed_hierarchies.contains(&(0x02000001 + i as u32))),
            properties: vec![],
            representation: if primitive.is_some() {
                crate::metadata::Representation::Runtime
            } else if interface {
                crate::metadata::Representation::Interface
            } else {
                crate::metadata::Representation::Record
            },
            generic_parameters: d.generic_parameters.iter().cloned().map(Some).collect(),
            associated_type: None,
            associated_types: Vec::new(),
            callable_signature: None,
            generic_variance: if d
                .variance
                .iter()
                .any(|v| *v != crate::metadata::Variance::Invariant)
            {
                d.variance.clone()
            } else {
                vec![]
            },
            generic_constraints: d.generic_constraints.clone(),
            packing: None,
            minimum_size: None,
        });
    }
    fn visit_layout(
        index: usize,
        module: &Module,
        active: &mut HashSet<usize>,
        complete: &mut HashSet<usize>,
        depth: usize,
    ) -> Result<(), Fault> {
        let definition = &module.types[index];
        if definition.is_reference_type
            || definition.representation == crate::metadata::Representation::Interface
            || complete.contains(&index)
        {
            return Ok(());
        }
        if depth >= 64 || !active.insert(index) {
            return Err(invalid("recursive/deep value storage"));
        }
        for field in &definition.fields {
            if let Type::Named(name) = &field.ty {
                if let Some(child) = module.types.iter().position(|t| &t.name == name) {
                    visit_layout(child, module, active, complete, depth + 1)?;
                }
            }
        }
        active.remove(&index);
        complete.insert(index);
        Ok(())
    }
    let mut complete_layouts = HashSet::new();
    for index in 0..module.types.len() {
        visit_layout(
            index,
            &module,
            &mut HashSet::new(),
            &mut complete_layouts,
            0,
        )?;
    }
    let mut constant_names = HashSet::new();
    for (index, field) in fields.iter().enumerate() {
        let namespace = extensions
            .as_ref()
            .map(|e| e.namespace(0x04000001 + index as u32))
            .unwrap_or_default();
        if field_owners[index] != 0 {
            if !namespace.is_empty() {
                return Err(invalid("instance field cannot own namespace"));
            }
            continue;
        }
        let (kind, bits) = constant_rows
            .remove(&index)
            .ok_or_else(|| invalid("missing module constant value"))?;
        if kind != 13
            || types.features & 128 == 0
            || !matches!(field.flags, 0x8053 | 0x8056)
            || heaps.blob(field.signature)? != [6, 13]
            || !f64::from_bits(bits).is_finite()
            || field.name.trim().is_empty()
            || field.name.contains('.')
            || field.name.chars().any(char::is_control)
            || !constant_names.insert((namespace.clone(), field.name.clone()))
        {
            return Err(invalid("invalid module constant field"));
        }
        module.assemblies[0]
            .constants
            .push(crate::metadata_origin::AssemblyConstant {
                namespace,
                name: field.name.clone(),
                ty: "Double".into(),
                bits: format!("{bits:016x}"),
                visibility: if field.flags == 0x8056 {
                    "public"
                } else {
                    "internal"
                }
                .into(),
            });
    }
    if !constant_rows.is_empty() {
        return Err(invalid("constant must belong to a module literal field"));
    }
    let mut overloads = HashSet::new();
    let mut init_setters = vec![false; methods.len()];
    for (i, m) in methods.iter().enumerate() {
        let owner = method_owners[i];
        let ctor = m.name == ".ctor";
        let initializer = m.name == ".cctor";
        let flags = if associated_methods.contains(&(i + 1)) && !ctor {
            m.flags & !0x800
        } else {
            m.flags
        };
        let contract = owner != 0 && types.definitions[owner].flags & 0x20 != 0;
        let instance = flags & 0x10 == 0;
        let abstract_method = flags & 0x400 != 0;
        let explicit_implementation = explicit_bodies.contains(&i) && flags & !0x80 == 0x161;
        // A base method may implement an interface introduced only by a derived class.
        let final_virtual_newslot = flags & !0x80 == 0x166 || explicit_implementation;
        if explicit_bodies.contains(&i) && !explicit_implementation {
            return Err(invalid(
                "explicit MethodImpl body requires private final virtual newslot flags",
            ));
        }
        if m.impl_flags == 0x1000 && (owner != 0 || instance || abstract_method || m.rva != 0) {
            return Err(invalid("internal call requires a bodyless global function"));
        }
        if m.name.is_empty()
            || if contract {
                types.features & 64 == 0
                    || if abstract_method {
                        flags & !0x90 != 0x546 || m.rva != 0
                    } else {
                        flags & !0x80 != 0x16 || m.rva == 0
                    }
                    || ctor
                    || initializer
            } else {
                flags & !0x1df7 != 0
                    || (flags & 0x20 != 0 && !final_virtual_newslot)
                    || (abstract_method
                        && (owner == 0
                            || types.definitions[owner].flags & 0x80 == 0
                            || m.rva != 0
                            || !matches!(flags & !0x80, 0x546 | 0x446)))
                    || (flags & 0x140 != 0
                        && (owner == 0
                            || ctor
                            || if final_virtual_newslot {
                                false
                            } else {
                                if types.values[owner] {
                                    flags & !0x80 != 0x46
                                } else {
                                    !matches!(flags & !0x80, 0x146 | 0x46 | 0x546 | 0x446)
                                }
                            }))
                    || (ctor && (owner == 0 || flags & 0x1810 != 0x1800))
                    || (initializer && (owner == 0 || !matches!(flags, 0x1811 | 0x1891)))
                    || (!ctor && !initializer && (flags & 0x1800 != 0 || (owner == 0 && instance)))
            }
        {
            return Err(invalid("unsupported MethodDef flags/constructor"));
        }
        let visibility = if ctor && flags & 7 == 4 {
            Visibility::Protected
        } else {
            access(flags)?
        };
        let mut sig = Cursor::new(heaps.blob(m.signature)?);
        let method_arity = m.generic_parameters.len();
        if sig.u8()?
            != (if instance { 0x20 } else { 0 }) | (if method_arity != 0 { 0x10 } else { 0 })
        {
            return Err(invalid("method signature/flags disagree"));
        }
        if method_arity != 0 && (ctor || initializer || sig.compressed()? != method_arity) {
            return Err(invalid("generic method arity/constructor mismatch"));
        }
        let count = sig.compressed()?;
        if count > 256 {
            return Err(invalid("too many parameters"));
        }
        init_setters[i] = types.init_modifier(&mut sig)?;
        if init_setters[i] && (!instance || ctor) {
            return Err(invalid("init modifier requires instance setter"));
        }
        let no_result = sig.data.get(sig.offset) == Some(&1);
        let returns = if contract {
            types.signature_depth(&mut sig, true, 0)?
        } else {
            types.signature_method(
                &mut sig,
                true,
                types.definitions[owner].generic_parameters.len(),
                method_arity,
            )?
        };
        if (ctor || initializer) && !no_result {
            return Err(invalid("constructor must return void"));
        }
        if initializer && count != 0 {
            return Err(invalid("initializer requires no parameters"));
        }
        let mut parameters = vec![];
        for _ in 0..count {
            parameters.push(types.parameter_signature(
                &mut sig,
                types.definitions[owner].generic_parameters.len(),
                method_arity,
                contract,
            )?);
        }
        sig.end()?;
        let type_arguments = (0..types.definitions[owner].generic_parameters.len())
            .map(|n| Type::TypeParameter(n as u16))
            .collect::<Vec<_>>();
        for ty in parameters.iter().chain(std::iter::once(&returns)) {
            ty.substitute_type_parameters(&type_arguments)?;
            ty.substitute_method_parameters(
                &(0..method_arity)
                    .map(|i| Type::MethodTypeParameter(i as u16))
                    .collect::<Vec<_>>(),
            )?;
        }
        let namespace = extensions
            .as_ref()
            .map(|e| e.namespace(0x06000001 + i as u32))
            .unwrap_or_default();
        if let Some(manifest) = extensions
            .as_ref()
            .and_then(|e| e.declaration_modules.as_ref())
        {
            if owner == 0 && !manifest.names.contains(&namespace) {
                return Err(invalid("missing declaration module owner"));
            }
        }
        if !namespace.is_empty() && owner != 0 {
            return Err(invalid("namespace relationship requires global function"));
        }
        if extensions.is_some() && owner == 0 && m.name.contains('.') {
            return Err(invalid("extended global function requires simple name"));
        }
        if !overloads.insert((
            owner,
            namespace.clone(),
            m.name.clone(),
            parameters.clone(),
            instance,
            method_arity,
        )) {
            return Err(invalid("duplicate method signature"));
        }
        let name = if owner == 0 {
            if namespace.is_empty() {
                m.name.clone()
            } else {
                format!("{namespace}.{}", m.name)
            }
        } else {
            format!("{}.{}", types.definitions[owner].name, m.name)
        };
        let mut o = origin(&a, &physical, m.name.clone(), 0x06000001 + i as u32);
        o.full_name = Some(
            if owner != 0 && !types.definitions[owner].generic_parameters.is_empty() {
                format!("{}.{}", types.definitions[owner].full_name, m.name)
            } else if owner != 0 {
                format!("{}.{}", types.definitions[owner].source_name, m.name)
            } else {
                name.clone()
            },
        );
        o.member_access = Some(source_access(visibility));
        o.parameter_tokens = vec![0; count];
        let mut parameter_names = if parameter_owners.contains(&i) {
            vec![None; count]
        } else {
            vec![]
        };
        let mut previous_sequence = None;
        let mut parameter_defaults = vec![None; count];
        let mut out_parameters = vec![];
        for (row, (sequence, name, flags)) in parameter_rows
            .iter()
            .enumerate()
            .filter(|(row, _)| parameter_owners[*row] == i)
        {
            if previous_sequence.is_some_and(|previous| *sequence <= previous) || *sequence > count
            {
                return Err(invalid("invalid Param sequence"));
            }
            if *flags == 2 {
                if *sequence == 0 || !matches!(parameters[sequence - 1], Type::ByRef(_)) {
                    return Err(invalid("out requires a byref parameter"));
                }
                out_parameters.push(sequence - 1);
            }
            let default = parameter_constants.remove(&row);
            if (*flags == 0x1010) != default.is_some() || *sequence == 0 && default.is_some() {
                return Err(invalid("invalid parameter default flags"));
            }
            if let Some(default) = default {
                let ty = &parameters[sequence - 1];
                let valid = if default.kind == "Null" {
                    matches!(
                        ty,
                        Type::String
                            | Type::ArrayRef(_)
                            | Type::Function(_)
                            | Type::Named(_)
                            | Type::Scoped { .. }
                            | Type::Constructed { .. }
                    )
                } else {
                    Type::from_name(&default.kind) == *ty
                };
                if !valid {
                    return Err(invalid("parameter default type mismatch"));
                }
                parameter_defaults[sequence - 1] = Some(default);
            }
            previous_sequence = Some(*sequence);
            if *sequence == 0 {
                if !name.is_empty() {
                    return Err(invalid("return parameter cannot have a name"));
                }
                o.return_token = Some(0x08000001 + row as u32);
            } else {
                o.parameter_tokens[sequence - 1] = 0x08000001 + row as u32;
                parameter_names[sequence - 1] = (!name.is_empty()).then(|| name.clone());
            }
            if parameter_arrays.remove(&row)
                && (*sequence == 0
                    || *sequence != parameters.len()
                    || !matches!(parameters[sequence - 1], Type::ArrayRef(_)))
            {
                return Err(invalid("parameter-array requires final by-value vector"));
            }
            if let Some(annotation) = nullable_parameters.remove(&row) {
                o.nullable_annotations.push(annotation);
            }
        }
        o.generic_parameter_tokens = m.generic_tokens.clone();
        let mut function_type = None;
        let mut boxed_arguments = None;
        if let Some((token, boxed)) = extensions
            .as_ref()
            .and_then(|e| e.dependent_signatures.get(&(0x06000001 + i as u32)))
        {
            if m.name == ".ctor"
                || m.name == ".cctor"
                || m.impl_flags == 0x1000
                || abstract_method == *boxed
                || parameter_owners.contains(&i)
            {
                return Err(invalid(
                    "dependent method requires unannotated abstract declaration or boxed implementation",
                ));
            }
            let ty = &types.specifications[(token & 0xffffff) as usize - 1];
            let constrained = match ty {
                Type::TypeParameter(index) if owner != 0 => types.definitions[owner]
                    .generic_constraints
                    .iter()
                    .any(|c| {
                        c.parameter == *index
                            && c.kind == crate::metadata::ConstraintKind::FunctionType
                    }),
                Type::MethodTypeParameter(index) => m.generic_constraints.iter().any(|c| {
                    c.parameter == *index && c.kind == crate::metadata::ConstraintKind::FunctionType
                }),
                _ => false,
            };
            if !constrained {
                return Err(invalid(
                    "dependent signature requires function-constrained parameter",
                ));
            }
            if *boxed {
                if no_result
                    || returns != types.object_type()?
                    || parameters != [Type::ArrayRef(Box::new(returns.clone()))]
                {
                    return Err(invalid(
                        "dependent implementation requires Object(Object[]) transport",
                    ));
                }
                boxed_arguments = Some(returns.clone());
            } else if !no_result || !parameters.is_empty() {
                return Err(invalid(
                    "abstract dependent transport requires void/no parameters",
                ));
            }
            function_type = Some(ty.clone());
        }
        module.functions.push(Function {
            native_interface_slot: None,
            function_type,
            boxed_arguments,
            value_default_slot: None,
            projects_callable_binding: false,
            namespace,
            sequence_points: vec![],
            visibility,
            definition: None,
            custom_attributes: vec![],
            origin: Some(o),
            name,
            owner: if owner == 0 {
                None
            } else if types.definitions[owner].generic_parameters.is_empty() {
                Some(types.resolve((owner + 1) << 2)?)
            } else {
                Some(Type::Constructed {
                    definition: module.types[owner - 1].name.clone(),
                    arguments: (0..types.definitions[owner].generic_parameters.len())
                        .map(|i| Type::TypeParameter(i as u16))
                        .collect(),
                })
            },
            instance,
            parameters,
            parameter_names,
            parameter_defaults: if parameter_defaults.iter().any(Option::is_some) {
                parameter_defaults
            } else {
                vec![]
            },
            out_parameters,
            out_when_true: vec![],
            readonly_parameters: vec![],
            receiver_byref: instance && types.values[owner],
            receiver_readonly: false,
            is_virtual: flags & 0x60 == 0x40 && instance,
            is_override: !contract && flags & 0x140 == 0x40,
            interface_implementations: vec![],
            generic_constraints: m.generic_constraints.clone(),
            generic_parameters: m.generic_parameters.iter().cloned().map(Some).collect(),
            generic_arguments: vec![],
            is_abstract: abstract_method,
            no_result,
            returns,
            locals: vec![],
            local_names: vec![],
            body: vec![],
            impl_flags: m.impl_flags,
            pinvoke: None,
        });
    }
    for (index, marked) in init_setters.iter().enumerate() {
        if *marked
            && !property_accessors
                .iter()
                .any(|(_, setter)| *setter == Some(index))
        {
            return Err(invalid("init modifier requires associated property setter"));
        }
    }
    let property_owner_indices = owned_ranges(
        &property_maps
            .iter()
            .map(|(_, start)| *start)
            .collect::<Vec<_>>(),
        property_rows.len(),
    )?;
    let mut previous_owner = 1;
    let mut previous_start = 0;
    for &(owner, start) in &property_maps {
        if owner <= previous_owner
            || owner > types.definitions.len()
            || start <= previous_start
            || start > property_rows.len()
        {
            return Err(invalid("invalid PropertyMap owner/range"));
        }
        previous_owner = owner;
        previous_start = start;
    }
    for (index, (name, signature)) in property_rows.into_iter().enumerate() {
        let owner = property_maps[property_owner_indices[index]].0 - 1;
        if types.enums[owner] {
            return Err(invalid("enum properties outside existing enum contract"));
        }
        let mut blob = Cursor::new(heaps.blob(signature)?);
        let header = blob.u8()?;
        if !matches!(header, 0x08 | 0x28)
            || name.trim().is_empty()
            || name.chars().any(char::is_control)
        {
            return Err(invalid("invalid property name/signature"));
        }
        let count = blob.compressed()?;
        if count > 256 {
            return Err(invalid("property parameter limit"));
        }
        let arity = types.definitions[owner].generic_parameters.len();
        // Properties share their interface owner's Self scope, not a method scope.
        // Validate the owner and generic parameters after reading the whole signature.
        let ty = types.signature_depth(&mut blob, false, 0)?;
        let mut parameters = vec![];
        for _ in 0..count {
            parameters.push(types.signature_depth(&mut blob, false, 0)?);
        }
        blob.end()?;
        for value in parameters.iter().chain(std::iter::once(&ty)) {
            value.substitute_method_parameters(&[])?;
            value.substitute_type_parameters(
                &(0..arity)
                    .map(|i| Type::TypeParameter(i as u16))
                    .collect::<Vec<_>>(),
            )?;
        }
        if types.definitions[owner].flags & 0x20 == 0
            && (ty.contains_self() || parameters.iter().any(Type::contains_self))
        {
            return Err(invalid("Self property requires interface owner"));
        }
        let (getter, setter) = property_accessors[index];
        if getter.is_none() && setter.is_none() {
            return Err(invalid("property requires accessors"));
        }
        for (accessor, is_setter) in getter
            .iter()
            .map(|i| (*i, false))
            .chain(setter.iter().map(|i| (*i, true)))
        {
            let function = &module.functions[accessor];
            let mut expected = parameters.clone();
            if is_setter {
                expected.push(ty.clone());
            }
            if method_owners[accessor] != owner
                || function.instance != (header == 0x28)
                || methods[accessor].name == ".ctor"
                || function.parameters != expected
                || function.no_result != is_setter
                || function.returns != if is_setter { Type::Void } else { ty.clone() }
            {
                return Err(invalid("property accessor contract mismatch"));
            }
        }
        let property = crate::metadata::Property {
            name,
            instance: header == 0x28,
            ty,
            parameters,
            getter: getter.map(|i| target(&module.functions[i])),
            setter: setter.map(|i| target(&module.functions[i])),
            init_only: setter.is_some_and(|i| init_setters[i]),
        };
        let definition = &mut module.types[owner - 1];
        if definition.properties.len() >= 256
            || definition
                .properties
                .iter()
                .any(|p| p.name == property.name && p.parameters == property.parameters)
        {
            return Err(invalid("duplicate property or property limit"));
        }
        definition.properties.push(property);
        definition
            .origin
            .as_mut()
            .unwrap()
            .property_tokens
            .push(0x17000001 + index as u32);
    }
    for (index, member) in members.iter().enumerate() {
        let mut signature = Cursor::new(heaps.blob(member.signature)?);
        let convention = signature.u8()?;
        if member.parent & 7 == 5 && convention == 0x10
            || matches!(member.parent & 7, 1 | 4) && matches!(convention, 0x10 | 0x30)
        {
            let arity = signature.compressed()?;
            if arity == 0 || arity > 32 {
                return Err(invalid("invalid imported method arity"));
            }
            types.imported_method_arities.insert(index, arity);
            if member.parent & 7 == 4 {
                let owner = types.value_specification(member.parent >> 3)?;
                match owner {
                    Type::Constructed { arguments, .. } | Type::Scoped { arguments, .. } => {
                        types
                            .constructed_method_arguments
                            .insert(index, arguments.clone());
                    }
                    _ => return Err(invalid("generic constructed member requires nominal owner")),
                }
            }
        }
    }
    // Enum-valued attributes require a real local or explicitly resolved enum declaration.
    let attribute_enum = |coded: usize, descriptor: bool| {
        if descriptor {
            let ty = types.resolve(coded)?;
            if matches!(&ty, Type::Named(name) | Type::Scoped { name, .. } if matches!(name.as_str(), "System.Type" | "System.Introspection.TypeInfo"))
            {
                return Ok(ty);
            }
            return Err(invalid(
                "attribute CLASS parameter requires a type descriptor",
            ));
        }
        let row = (coded >> 2).wrapping_sub(1);
        let valid = match coded & 3 {
            0 => types.enums.get(row).copied().unwrap_or(false),
            1 => types.imported_enums.contains(&row),
            _ => false,
        };
        if !valid {
            return Err(invalid(
                "attribute parameter requires an admitted Int32 enum",
            ));
        }
        types.resolve(coded)
    };
    let mut external = vec![];
    let mut field_members = BTreeMap::new();
    let mut imported_field_members = BTreeMap::new();
    for (i, member) in members.into_iter().enumerate() {
        let namespace = extensions
            .as_ref()
            .map(|e| e.namespace(0x0a000001 + i as u32))
            .unwrap_or_default();
        if extensions.is_some() && member.parent & 7 == 5 {
            let a = types
                .assemblies
                .get((member.parent >> 3).wrapping_sub(1))
                .ok_or_else(|| invalid("invalid function import assembly"))?;
            let name = qualified(namespace.clone(), member.name)?;
            let mut sig = Cursor::new(heaps.blob(member.signature)?);
            let convention = sig.u8()?;
            if !matches!(convention, 0 | 0x10) {
                return Err(invalid("import requires static default/generic signature"));
            }
            let method_arity = if convention == 0x10 {
                let arity = sig.compressed()?;
                if arity == 0 || arity > 32 {
                    return Err(invalid("invalid imported method arity"));
                }
                arity
            } else {
                0
            };
            let count = sig.compressed()?;
            if count > 256 {
                return Err(invalid("too many import parameters"));
            }
            let no_result = sig.data.get(sig.offset) == Some(&1);
            let returns = types.signature_method(&mut sig, true, 0, method_arity)?;
            let mut parameters = vec![];
            for _ in 0..count {
                parameters.push(types.parameter_signature(&mut sig, 0, method_arity, false)?);
            }
            sig.end()?;
            external.push(Some((
                FunctionRef {
                    import: Some(crate::metadata::FunctionImport {
                        no_result: Some(no_result),
                        module: a.name.clone(),
                        revision: a.version.clone(),
                        namespace,
                        returns: returns.clone(),
                    }),
                    definition: None,
                    name,
                    owner: None,
                    instance: false,
                    generic_arguments: vec![],
                    parameters,
                },
                (!no_result).then_some(returns),
            )));
            continue;
        }
        if !namespace.is_empty() {
            return Err(invalid("namespace relationship requires global import"));
        }
        if parameter_marker_members.contains(&i) {
            external.push(None);
            continue;
        }
        if attribute_members.contains(&i) {
            let owner = types.resolve(((member.parent >> 3) << 2) | 1)?;
            let name = &types.references[(member.parent >> 3) - 1].name;
            external.push(Some((
                super::attributes::constructor(
                    owner,
                    name,
                    heaps.blob(member.signature)?,
                    attribute_enum,
                )?,
                None,
            )));
            continue;
        }
        if heaps.blob(member.signature)?.first() == Some(&6) && matches!(member.parent & 7, 1 | 4) {
            let owner = if member.parent & 7 == 1 {
                types.resolve(((member.parent >> 3) << 2) | 1)?
            } else {
                types.value_specification(member.parent >> 3)?.clone()
            };
            if let Type::Scoped {
                module: assembly_name,
                name,
                arguments,
            } = &owner
            {
                let assembly = types
                    .assemblies
                    .iter()
                    .find(|a| &a.name == assembly_name)
                    .ok_or_else(|| invalid("missing imported field assembly"))?;
                let catalog = catalog
                    .ok_or_else(|| invalid("imported field requires dependency declarations"))?;
                let metadata_name = &types
                    .references
                    .iter()
                    .find(|r| {
                        r.name == *name
                            && r.arity == arguments.len()
                            && types.assemblies[r.scope].name == *assembly_name
                    })
                    .ok_or_else(|| invalid("missing imported field reference"))?
                    .full_name;
                let resolved = catalog.resolve(&assembly.full, metadata_name)?;
                let provider = catalog.providers[&assembly.full.as_str()];
                let definition_row = (resolved.token & 0xffffff) as usize - 1;
                let mut signature = Cursor::new(heaps.blob(member.signature)?);
                signature.u8()?;
                let declared = types.signature_scoped(&mut signature, false, arguments.len())?;
                signature.end()?;
                let origin = resolved
                    .definition
                    .origin
                    .as_ref()
                    .ok_or_else(|| invalid("missing imported field origin"))?;
                let candidates = origin
                    .field_tokens
                    .iter()
                    .filter_map(|token| {
                        let row = (token & 0xffffff) as usize - 1;
                        // Field rows are retained by their metadata identity; never use MemberRef RID as a layout ordinal.
                        (provider.field_owners[row] == definition_row
                            && provider.field_names[row] == member.name)
                            .then_some(row)
                    })
                    .collect::<Vec<_>>();
                if candidates.len() != 1 {
                    return Err(invalid("missing or ambiguous imported field"));
                }
                let row = candidates[0];
                if provider.field_flags[row] & 7 != 6
                    || exported_field_type(&provider.field_types[row], assembly_name)? != declared
                {
                    return Err(invalid("imported field accessibility/signature mismatch"));
                }
                imported_field_members.insert(
                    i,
                    FieldOperand {
                        owner: owner.clone(),
                        ty: declared.substitute_type_parameters(arguments)?,
                        index: provider.field_indices[row],
                        is_static: provider.field_is_static[row],
                        is_value: resolved.is_value_type,
                        is_enum: resolved.definition.enum_info.is_some(),
                        imported_readonly: provider.field_flags[row] & 0x20 != 0,
                    },
                );
                external.push(None);
                continue;
            }
        }
        if member.parent & 7 == 4 && heaps.blob(member.signature)?.first() == Some(&6) {
            let owner = types.value_specification(member.parent >> 3)?.clone();
            if let Type::Tuple(elements) = &owner {
                let index = member
                    .name
                    .strip_prefix("Item")
                    .and_then(|n| n.parse::<usize>().ok())
                    .and_then(|n| n.checked_sub(1))
                    .filter(|&n| member.name == format!("Item{}", n + 1) && n < elements.len())
                    .ok_or_else(|| invalid("invalid tuple field position"))?;
                let mut signature = Cursor::new(heaps.blob(member.signature)?);
                signature.u8()?;
                let field_type = types.signature_scoped(&mut signature, false, 32)?;
                signature.end()?;
                if field_type != elements[index] {
                    return Err(invalid("tuple field signature mismatch"));
                }
                field_members.insert(i, (owner, index));
                external.push(None);
                continue;
            }
            let Type::Constructed {
                definition,
                arguments,
            } = &owner
            else {
                return Err(invalid(
                    "field MemberRef requires constructed nominal owner",
                ));
            };
            let owner_row = types
                .definitions
                .iter()
                .position(|d| {
                    &d.name == definition && d.generic_parameters.len() == arguments.len()
                })
                .ok_or_else(|| invalid("missing constructed field owner"))?;
            let mut signature = Cursor::new(heaps.blob(member.signature)?);
            signature.u8()?;
            let field_type = types.signature_scoped(&mut signature, false, arguments.len())?;
            signature.end()?;
            let matches = fields
                .iter()
                .enumerate()
                .filter(|(row, field)| {
                    field_owners[*row] == owner_row
                        && field.name == member.name
                        && field_types[*row] == field_type
                        && field_type != absent_field()
                })
                .map(|(row, _)| row)
                .collect::<Vec<_>>();
            if matches.len() != 1 {
                return Err(invalid("constructed field definition/signature mismatch"));
            }
            field_members.insert(i, (owner, matches[0]));
            external.push(None);
            continue;
        }
        if member.parent & 7 == 4
            && matches!(
                heaps.blob(member.signature)?.first(),
                Some(0 | 0x10 | 0x20 | 0x30)
            )
        {
            let owner = types.value_specification(member.parent >> 3)?.clone();
            if let Type::Tuple(elements) = &owner {
                let mut signature = Cursor::new(heaps.blob(member.signature)?);
                if member.name != ".ctor"
                    || signature.u8()? != 0x20
                    || signature.compressed()? != elements.len()
                    || signature.u8()? != 1
                {
                    return Err(invalid("invalid tuple constructor signature"));
                }
                for element in elements.iter() {
                    if types.signature_scoped(&mut signature, false, 32)? != *element {
                        return Err(invalid("tuple constructor parameter mismatch"));
                    }
                }
                signature.end()?;
                external.push(Some((
                    FunctionRef {
                        import: None,
                        definition: None,
                        name: "$Tuple..ctor".into(),
                        owner: Some(owner.clone()),
                        instance: true,
                        generic_arguments: vec![],
                        parameters: elements.iter().cloned().collect(),
                    },
                    None,
                )));
                continue;
            }
            if let Type::Scoped {
                module: assembly_name,
                name: owner_name,
                arguments,
            } = &owner
            {
                if arguments.is_empty()
                    || member.name.is_empty()
                    || member.name.contains('.') && member.name != ".ctor"
                {
                    return Err(invalid(
                        "unsupported imported constructed method name/owner",
                    ));
                }
                let assembly = types
                    .assemblies
                    .iter()
                    .find(|a| &a.name == assembly_name)
                    .ok_or_else(|| invalid("missing constructed member assembly"))?;
                let mut signature = Cursor::new(heaps.blob(member.signature)?);
                let convention = signature.u8()?;
                let instance = convention & 0x20 != 0;
                let method_arity = if convention & 0x10 != 0 {
                    signature.compressed()?
                } else {
                    0
                };
                if method_arity != 0 && member.name == ".ctor" {
                    return Err(invalid("generic constructor"));
                }
                let count = signature.compressed()?;
                if count > 256 {
                    return Err(invalid("too many constructed method parameters"));
                }
                let init = types.init_modifier(&mut signature)?;
                if init && method_arity != 0 {
                    return Err(invalid("generic init setter"));
                }
                let no_result = signature.data.get(signature.offset) == Some(&1);
                let returns =
                    types.signature_method(&mut signature, true, arguments.len(), method_arity)?;
                let returns = if method_arity == 0 {
                    returns.substitute_type_parameters(arguments)?
                } else {
                    returns
                };
                let mut parameters = Vec::with_capacity(count);
                for _ in 0..count {
                    let parameter = types.parameter_signature(
                        &mut signature,
                        arguments.len(),
                        method_arity,
                        false,
                    )?;
                    parameters.push(if method_arity == 0 {
                        parameter.substitute_type_parameters(arguments)?
                    } else {
                        parameter
                    });
                }
                signature.end()?;
                let reference = FunctionRef {
                    import: Some(crate::metadata::FunctionImport {
                        no_result: Some(no_result),
                        module: assembly.name.clone(),
                        revision: assembly.version.clone(),
                        namespace: String::new(),
                        returns: returns.clone(),
                    }),
                    definition: None,
                    name: format!("{owner_name}.{}", member.name),
                    owner: Some(owner.clone()),
                    instance,
                    generic_arguments: vec![],
                    parameters,
                };
                validate_imported_init(&types, catalog, assembly, &reference, init)?;
                external.push(Some((reference, (!no_result).then_some(returns))));
                continue;
            }
            if let Type::Constructed {
                definition,
                arguments,
            } = &owner
            {
                let mut signature = Cursor::new(heaps.blob(member.signature)?);
                let convention = signature.u8()?;
                let instance = convention & 0x20 != 0;
                let method_arity = if convention & 0x10 != 0 {
                    signature.compressed()?
                } else {
                    0
                };
                if method_arity != 0 && member.name == ".ctor" {
                    return Err(invalid("generic constructor"));
                }
                let count = signature.compressed()?;
                if count > 256 {
                    return Err(invalid("too many constructed method parameters"));
                }
                let init = types.init_modifier(&mut signature)?;
                let no_result = signature.data.get(signature.offset) == Some(&1);
                let returns =
                    types.signature_method(&mut signature, true, arguments.len(), method_arity)?;
                let mut parameters = vec![];
                for _ in 0..count {
                    parameters.push(types.parameter_signature(
                        &mut signature,
                        arguments.len(),
                        method_arity,
                        false,
                    )?);
                }
                signature.end()?;
                let name = format!("{definition}.{}", member.name);
                // Resolve declaration ownership before applying runtime type mappings
                // (for example System.Array<T> becomes ArrayRef<T>).
                let owner_row = types
                    .definitions
                    .iter()
                    .position(|d| {
                        &d.name == definition && d.generic_parameters.len() == arguments.len()
                    })
                    .ok_or_else(|| invalid("missing constructed method owner"))?;
                let matches = module
                    .functions
                    .iter()
                    .enumerate()
                    .filter(|(row, f)| {
                        method_owners[*row] == owner_row
                            && f.name == name
                            && f.generic_parameters.len() == method_arity
                            && f.instance == instance
                            && if let Some(function) = &f.function_type {
                                function.substitute_type_parameters(arguments).is_ok_and(|ty|
                                    matches!(ty, Type::Function(shape) if shape.parameters == parameters && shape.returns == returns && shape.no_result == no_result))
                            } else {
                                f.parameters == parameters && f.returns == returns && f.no_result == no_result
                            }
                    })
                    .map(|(i, _)| i)
                    .collect::<Vec<_>>();
                if matches.len() != 1 {
                    return Err(invalid("constructed method definition/signature mismatch"));
                }
                if init != init_setters[matches[0]]
                    || init
                        && heaps.blob(member.signature)?
                            != heaps.blob(methods[matches[0]].signature)?
                {
                    return Err(invalid("constructed init modifier mismatch"));
                }
                let mut reference = target(&module.functions[matches[0]]);
                reference.definition = Some(crate::metadata::MemberId {
                    module: module.name.clone(),
                    revision: module.revision.clone(),
                    index: matches[0] as u32,
                });
                reference.parameters = parameters
                    .iter()
                    .map(|p| {
                        if method_arity == 0 {
                            p.substitute_type_parameters(arguments)
                        } else {
                            Ok(p.clone())
                        }
                    })
                    .collect::<Result<_, _>>()?;
                let result = if method_arity == 0 {
                    returns.substitute_type_parameters(arguments)?
                } else {
                    returns
                };
                reference.owner = reference
                    .owner
                    .as_ref()
                    .map(|owner| owner.substitute_type_parameters(arguments))
                    .transpose()?;
                external.push(Some((reference, (!no_result).then_some(result))));
                continue;
            }
        }
        if types.features & 32 != 0 && member.parent & 7 == 4 {
            let owner = types.value_specification(member.parent >> 3)?.clone();
            let Type::Function(shape) = &owner else {
                return Err(invalid("callable member requires function TypeSpec"));
            };
            let bytes = heaps.blob(member.signature)?;
            let (name, parameters, result) = if member.name == ".ctor" {
                if bytes != [0x20, 2, 1, 0x1c, 0x18] {
                    return Err(invalid("invalid callable constructor signature"));
                }
                ("$Function..ctor", vec![], None)
            } else if member.name == "Invoke" {
                let mut sig = Cursor::new(bytes);
                if sig.u8()? != 0x20
                    || sig.compressed()? != shape.parameters.len()
                    || types.signature_method(&mut sig, true, 32, 32)? != shape.returns
                {
                    return Err(invalid("callable Invoke signature mismatch"));
                }
                for parameter in &shape.parameters {
                    if types.signature_method(&mut sig, false, 32, 32)? != *parameter {
                        return Err(invalid("callable Invoke parameter mismatch"));
                    }
                }
                sig.end()?;
                (
                    "$Function.Invoke",
                    shape.parameters.clone(),
                    (!shape.no_result).then(|| shape.returns.clone()),
                )
            } else {
                return Err(invalid("unsupported callable member"));
            };
            external.push(Some((
                FunctionRef {
                    import: None,
                    definition: None,
                    name: name.into(),
                    owner: Some(owner),
                    instance: true,
                    generic_arguments: vec![],
                    parameters,
                },
                result,
            )));
            continue;
        }
        if member.parent & 7 != 1 || member.parent >> 3 == 0 {
            return Err(invalid("unsupported MemberRef owner"));
        }
        // Preserve the declaring identity for member lookup before mapping receiver storage.
        let owner_row = (member.parent >> 3) - 1;
        let owner = types.reference_identity(owner_row)?;
        if extensions.is_some()
            && !(member.name == ".ctor"
                && matches!(&owner, Type::Scoped { name, .. } if name == "System.Object" || name == "System.Attribute"))
            && matches!(
                heaps.blob(member.signature)?.first(),
                Some(0 | 0x10 | 0x20 | 0x30)
            )
        {
            let Type::Scoped {
                module: assembly_name,
                name: owner_name,
                ..
            } = &owner
            else {
                return Err(invalid("nominal member requires scoped owner"));
            };
            let assembly = types
                .assemblies
                .iter()
                .find(|a| &a.name == assembly_name)
                .ok_or_else(|| invalid("missing nominal member assembly"))?;
            if member.name.is_empty() || member.name.contains('.') && member.name != ".ctor" {
                return Err(invalid("invalid nominal member name"));
            }
            let mut sig = Cursor::new(heaps.blob(member.signature)?);
            let convention = sig.u8()?;
            let instance = convention & 0x20 != 0;
            let arity = if convention & 0x10 != 0 {
                if member.name == ".ctor"
                    || !types
                        .imported_generic_owners
                        .contains(&((member.parent >> 3) - 1))
                {
                    return Err(invalid(
                        "generic nominal import requires a nongeneric nominal owner",
                    ));
                }
                sig.compressed()?
            } else {
                0
            };
            let count = sig.compressed()?;
            if count > 256 {
                return Err(invalid("too many member parameters"));
            }
            let init = types.init_modifier(&mut sig)?;
            if init && arity != 0 {
                return Err(invalid("generic init setter"));
            }
            let no_result = sig.data.get(sig.offset) == Some(&1);
            let returns = types.signature_method(&mut sig, true, 0, arity)?;
            if member.name == ".ctor" && (!instance || !no_result) {
                return Err(invalid("constructor must be instance and return void"));
            }
            let mut parameters = vec![];
            for _ in 0..count {
                parameters.push(types.parameter_signature(&mut sig, 0, arity, false)?);
            }
            sig.end()?;
            let reference = FunctionRef {
                import: Some(crate::metadata::FunctionImport {
                    no_result: Some(no_result),
                    module: assembly.name.clone(),
                    revision: assembly.version.clone(),
                    namespace: String::new(),
                    returns: returns.clone(),
                }),
                definition: None,
                name: format!("{owner_name}.{}", member.name),
                owner: Some(owner.clone()),
                instance,
                generic_arguments: vec![],
                parameters,
            };
            validate_imported_init(&types, catalog, assembly, &reference, init)?;
            let mut reference = reference;
            if let Some(storage) = types.imported_primitives.get(&owner_row) {
                reference.owner = Some(storage.clone());
            } else if instance && owner_name == "System.String" {
                reference.owner = Some(Type::String);
            }
            external.push(Some((reference, (!no_result).then_some(returns))));
            continue;
        }
        if !matches!(&owner,Type::Scoped{name,..} if name=="System.Object" || name=="System.Attribute")
            || member.name != ".ctor"
            || heaps.blob(member.signature)? != [0x20, 0, 1]
        {
            return Err(invalid(
                "only Object/Attribute constructor MemberRef admitted",
            ));
        }
        external.push(Some((
            FunctionRef {
                import: None,
                definition: None,
                name: match &owner {
                    Type::Scoped { name, .. } => format!("{name}..ctor"),
                    _ => unreachable!(),
                },
                owner: Some(owner),
                instance: true,
                generic_arguments: vec![],
                parameters: vec![],
            },
            None,
        )));
    }
    let mut attribute_bytes = 0usize;
    for (parent, constructor, blob, signature) in attributes {
        let signature = heaps.blob(signature)?;
        let data = heaps.blob(blob)?;
        attribute_bytes = attribute_bytes
            .checked_add(data.len() + signature.len())
            .ok_or_else(|| invalid("attribute budget overflow"))?;
        if attribute_bytes > 4 * 1024 * 1024 {
            return Err(invalid("attribute data exceeds limit"));
        }
        let constructor = if constructor & 7 == 2 {
            let method = &module.functions[(constructor >> 3) - 1];
            if method.receiver_byref {
                return Err(invalid("attribute constructor requires a reference class"));
            }
            let owner = method
                .owner
                .clone()
                .ok_or_else(|| invalid("attribute constructor must have nominal owner"))?;
            super::attributes::constructor(
                owner,
                method
                    .name
                    .strip_suffix("..ctor")
                    .ok_or_else(|| invalid("attribute constructor name"))?,
                signature,
                attribute_enum,
            )?
        } else {
            external[(constructor >> 3) - 1]
                .as_ref()
                .ok_or_else(|| invalid("field is not attribute constructor"))?
                .0
                .clone()
        };
        let structural = |token: u32| -> Result<Type, Fault> {
            if token >> 24 != 0x1b || token & 0xffffff == 0 {
                return Err(invalid("structural attribute requires TypeSpec token"));
            }
            let ty = types
                .specifications
                .get((token & 0xffffff) as usize - 1)
                .ok_or_else(|| invalid("invalid structural attribute TypeSpec"))?;
            fn structural(ty: &Type) -> bool {
                match ty {
                    Type::Tuple(_)
                    | Type::Union(_)
                    | Type::Intersection(_)
                    | Type::Function(_)
                    | Type::FunctionReturn(_) => true,
                    Type::ArrayRef(t) => structural(t),
                    Type::Constructed { arguments, .. } | Type::Scoped { arguments, .. } => {
                        arguments.iter().any(structural)
                    }
                    _ => false,
                }
            }
            if !structural(ty) || ty.contains_self() {
                return Err(invalid(
                    "attribute TypeSpec requires closed structural type",
                ));
            }
            ty.substitute_type_parameters(&[])?
                .substitute_method_parameters(&[])
        };
        let mut attribute = super::attributes::decode_with_types(
            constructor,
            data,
            &super::attributes::descriptor_parameters(signature)?,
            |name| types.attribute_type_name(name, &a, catalog),
            if types.features & 32768 != 0 {
                Some(&structural)
            } else {
                None
            },
        )?;
        let target = if parent & 31 == 4 {
            let row = (parent >> 5) - 1;
            attribute.target_token = Some(0x08000001 + row as u32);
            &mut module.functions[parameter_owners[row]].custom_attributes
        } else if parent & 31 == 1 {
            let row = (parent >> 5) - 1;
            let owner = field_owners[row];
            if owner == 0 || fields[row].flags & 0x40 != 0 {
                return Err(invalid("attributes require nominal nonliteral field"));
            }
            attribute.target_token = Some(0x04000001 + row as u32);
            &mut module.types[owner - 1].custom_attributes
        } else if parent & 31 == 9 {
            let row = (parent >> 5) - 1;
            let owner = property_maps[property_owner_indices[row]].0 - 2;
            attribute.target_token = Some(0x17000001 + row as u32);
            &mut module.types[owner].custom_attributes
        } else if parent & 31 == 19 {
            let token = 0x2a000000 + (parent >> 5) as u32;
            attribute.target_token = Some(token);
            if let Some(index) = module.functions.iter().position(|f| {
                f.origin
                    .as_ref()
                    .is_some_and(|o| o.generic_parameter_tokens.contains(&token))
            }) {
                &mut module.functions[index].custom_attributes
            } else {
                let index = module
                    .types
                    .iter()
                    .position(|t| {
                        t.origin
                            .as_ref()
                            .is_some_and(|o| o.generic_parameter_tokens.contains(&token))
                    })
                    .ok_or_else(|| invalid("missing generic parameter attribute owner"))?;
                &mut module.types[index].custom_attributes
            }
        } else if parent == 46 {
            &mut module.assemblies[0].custom_attributes
        } else if parent & 31 == 0 {
            &mut module.functions[(parent >> 5) - 1].custom_attributes
        } else if parent & 31 == 3 {
            &mut module.types[(parent >> 5) - 2].custom_attributes
        } else {
            module.assemblies[0]
                .module_custom_attributes
                .entry(physical.clone())
                .or_default()
        };
        if target.len() >= 256 {
            return Err(invalid("too many attributes on owner"));
        }
        target.push(attribute);
    }
    for definition in &mut module.types {
        if let Some(info) = &mut definition.enum_info {
            let expected = match &definition.base {
                Some(Type::Scoped { module, .. }) => Some(Type::Scoped {
                    module: module.clone(),
                    name: "System.FlagsAttribute".into(),
                    arguments: vec![],
                }),
                _ => None,
            };
            let flags = definition
                .custom_attributes
                .iter()
                .filter(|a| a.constructor.owner == expected)
                .collect::<Vec<_>>();
            if flags.len() > 1
                || flags.iter().any(|a| {
                    !a.arguments.is_empty()
                        || !a.named_arguments.is_empty()
                        || !a.constructor.parameters.is_empty()
                })
            {
                return Err(invalid("invalid core FlagsAttribute contract"));
            }
            info.flags = !flags.is_empty();
        }
    }
    let mut resolved_slots = HashSet::new();
    for (owner, body, declaration) in method_impls {
        let (mut mapping, result, declaration_index) = if declaration & 1 == 0 {
            let index = (declaration >> 1) - 1;
            let contract = &module.functions[index];
            (
                target(contract),
                (!contract.no_result).then(|| contract.returns.clone()),
                Some(index),
            )
        } else {
            let (reference, result) = external[(declaration >> 1) - 1]
                .as_ref()
                .ok_or_else(|| invalid("MethodImpl declaration requires a method MemberRef"))?;
            let index = reference
                .definition
                .as_ref()
                .filter(|id| id.module == module.name)
                .map(|id| id.index as usize);
            (reference.clone(), result.clone(), index)
        };
        let implementation = &module.functions[body];
        let contract = declaration_index.map(|index| &module.functions[index]);
        let contract_owner = mapping
            .owner
            .as_ref()
            .ok_or_else(|| invalid("MethodImpl declaration requires an interface owner"))?;
        let mut pending = vec![module.types[owner - 1].open_type()];
        let mut seen = HashSet::new();
        let mut implemented = false;
        let mut external_ancestry = false;
        while let Some(current) = pending.pop() {
            if !seen.insert(current.clone()) {
                continue;
            }
            if seen.len() > 4096 {
                return Err(invalid("MethodImpl interface closure exceeds limit"));
            }
            let Some(definition) = module.type_definition(&current) else {
                external_ancestry |=
                    matches!(&current, Type::Scoped { module: scope, .. } if scope != &module.name);
                continue;
            };
            for edge in &definition.implements {
                let edge = edge.substitute_type_parameters(current.generic_arguments())?;
                if &edge == contract_owner {
                    implemented = true;
                }
                pending.push(edge);
            }
            if let Some(base) = &definition.base {
                pending.push(base.substitute_type_parameters(current.generic_arguments())?);
            }
        }
        // Imported ancestry and interface ownership are validated when providers bind.
        if !(implemented || declaration_index.is_none() && external_ancestry)
            || !resolved_slots.insert((
                owner,
                contract_owner.clone(),
                mapping.name.clone(),
                mapping.parameters.clone(),
            ))
            || method_owners[body] != owner
            || types.definitions[owner].flags & 0x20 != 0
            || implementation.visibility != Visibility::Private
            || !implementation.instance
            || implementation.is_abstract
            || !implementation.generic_parameters.is_empty()
            || declaration_index.is_some_and(|index| {
                method_owners[index] == 0
                    || types.definitions[method_owners[index]].flags & 0x20 == 0
            })
            || contract.is_some_and(|contract| {
                !contract.instance || !contract.generic_parameters.is_empty()
            })
            || !mapping.instance
            || !mapping.generic_arguments.is_empty()
            || implementation.parameters != mapping.parameters
            || implementation.no_result != result.is_none()
            || result
                .as_ref()
                .is_some_and(|result| result != &implementation.returns)
        {
            return Err(invalid("invalid explicit interface implementation"));
        }
        mapping.definition = None;
        module.functions[body]
            .interface_implementations
            .push(mapping);
    }
    let mut locals = vec![];
    for blob in local_blobs {
        let mut sig = Cursor::new(heaps.blob(blob)?);
        if sig.u8()? != 7 {
            return Err(invalid("invalid local signature"));
        }
        let count = sig.compressed()?;
        if count > 256 {
            return Err(invalid("too many locals"));
        }
        let mut list = vec![];
        for _ in 0..count {
            list.push(types.parameter_signature(&mut sig, 32, 32, false)?);
        }
        sig.end()?;
        locals.push(list);
    }
    if let Some(token) = image.entry_point_token {
        let f = module
            .functions
            .get((token & 0xffffff) as usize - 1)
            .ok_or_else(|| invalid("invalid entry token"))?;
        if f.instance
            || f.is_abstract
            || !f.generic_parameters.is_empty()
            || !f.parameters.is_empty()
            || !(f.returns == Type::Int32 || f.no_result)
        {
            return Err(invalid("invalid entry signature"));
        }
        module.entry = f.name.clone();
    }
    crate::memory_view_contract::validate(&module)?;
    Ok(Declarations {
        image,
        heaps: *heaps,
        module,
        methods,
        types,
        external,
        field_members,
        imported_field_members,
        field_names: fields.iter().map(|f| f.name.clone()).collect(),
        field_flags: fields.iter().map(|f| f.flags).collect(),
        attribute_members,
        locals,
        field_owners,
        field_indices,
        field_types,
        field_is_static,
    })
}

/// Validated nominal metadata plus deferred bodies, bound to the original image.
/// This is an internal inspection stage, not an executable Module.
pub(super) struct Declarations<'a, 'image> {
    image: &'a pe::Image<'image>,
    heaps: Heaps<'image>,
    module: Module,
    methods: Vec<MethodRow>,
    types: Types,
    external: Vec<Option<(FunctionRef, Option<Type>)>>,
    field_members: BTreeMap<usize, (Type, usize)>,
    imported_field_members: BTreeMap<usize, FieldOperand>,
    field_names: Vec<String>,
    field_flags: Vec<u16>,
    attribute_members: HashSet<usize>,
    locals: Vec<Vec<Type>>,
    field_owners: Vec<usize>,
    field_indices: Vec<usize>,
    field_types: Vec<Type>,
    field_is_static: Vec<bool>,
}
// Internal declaration-only dependency view. Kept separate from executable linking;
// consumers must still run normal linking and verification after body lowering.
pub(super) struct DeclarationCatalog<'catalog, 'pe, 'image> {
    providers: BTreeMap<&'catalog str, &'catalog Declarations<'pe, 'image>>,
}

pub(super) struct ResolvedDeclaration<'a> {
    #[cfg(test)]
    pub(super) assembly: &'a str,
    pub(super) definition: &'a TypeDef,
    pub(super) token: u32,
    pub(super) is_value_type: bool,
    pub(super) storage: Option<&'a Type>,
}

impl<'catalog, 'pe, 'image> DeclarationCatalog<'catalog, 'pe, 'image> {
    pub(super) fn new(providers: &[&'catalog Declarations<'pe, 'image>]) -> Result<Self, Fault> {
        if providers.len() > 256 {
            return Err(invalid("dependency declaration limit exceeded"));
        }
        let mut identities = BTreeMap::new();
        let mut count = 0usize;
        for provider in providers {
            count = count
                .checked_add(provider.module.types.len())
                .ok_or_else(|| invalid("declaration count overflow"))?;
            if count > 65536 {
                return Err(invalid("dependency type limit exceeded"));
            }
            let identity = provider.module.assemblies[0].full_name.as_str();
            if identities.insert(identity, *provider).is_some() {
                return Err(invalid("duplicate dependency assembly identity"));
            }
        }
        Ok(Self {
            providers: identities,
        })
    }

    fn scoped_base_fields(
        &self,
        types: &Types,
        base: &Type,
        seen: &mut HashSet<(String, String)>,
    ) -> Result<usize, Fault> {
        let Type::Scoped {
            module,
            name,
            arguments,
        } = base
        else {
            return Err(invalid("imported class base requires scoped identity"));
        };
        let mut references = types.references.iter().filter(|r| {
            r.name == *name
                && r.arity == arguments.len()
                && types.assemblies[r.scope].name == *module
        });
        let reference = references
            .next()
            .ok_or_else(|| invalid("missing imported class base reference"))?;
        if references.any(|other| {
            other.full_name != reference.full_name
                || types.assemblies[other.scope].full != types.assemblies[reference.scope].full
        }) {
            return Err(invalid("ambiguous imported class base reference"));
        }
        self.class_base_fields(
            &types.assemblies[reference.scope].full,
            &reference.full_name,
            arguments.len(),
            seen,
        )
    }

    // Layout stays provider-owned. Count its declared instance fields through
    // exact metadata ancestry so local field operands use the linked prefix.
    fn class_base_fields(
        &self,
        assembly: &str,
        name: &str,
        arity: usize,
        seen: &mut HashSet<(String, String)>,
    ) -> Result<usize, Fault> {
        if seen.len() >= 63 || !seen.insert((assembly.to_owned(), name.to_owned())) {
            return Err(invalid("cyclic/deep imported class ancestry"));
        }
        let resolved = self.resolve(assembly, name)?;
        let definition = resolved.definition;
        if resolved.is_value_type
            || definition.is_sealed
            || definition.representation == crate::metadata::Representation::Interface
            || definition.generic_parameters.len() != arity
        {
            return Err(invalid(
                "imported base must be a nonsealed reference class with matching arity",
            ));
        }
        let provider = self.providers[assembly];
        let row = &provider.types.definitions[(resolved.token & 0xffffff) as usize - 1];
        let count = definition.fields.len();
        let inherited = match row.base & 3 {
            _ if row.base == 0 => 0,
            0 => {
                let parent = provider
                    .types
                    .definitions
                    .get((row.base >> 2).wrapping_sub(1))
                    .ok_or_else(|| invalid("invalid dependency base"))?;
                self.class_base_fields(assembly, &parent.full_name, 0, seen)?
            }
            1 => {
                let parent = provider
                    .types
                    .references
                    .get((row.base >> 2).wrapping_sub(1))
                    .ok_or_else(|| invalid("invalid dependency base reference"))?;
                // Canonical roots have no instance fields and are validated by
                // the selected object-root contract during ordinary linking.
                if parent.name == "System.Object" {
                    0
                } else {
                    self.class_base_fields(
                        &provider.types.assemblies[parent.scope].full,
                        &parent.full_name,
                        0,
                        seen,
                    )?
                }
            }
            2 => match provider
                .types
                .class_base(row.base, definition.generic_parameters.len())?
            {
                Type::Constructed {
                    definition,
                    arguments,
                } => {
                    let parent = provider
                        .types
                        .definitions
                        .iter()
                        .find(|d| {
                            d.name == definition && d.generic_parameters.len() == arguments.len()
                        })
                        .ok_or_else(|| invalid("missing dependency constructed base"))?;
                    self.class_base_fields(assembly, &parent.full_name, arguments.len(), seen)?
                }
                scoped @ Type::Scoped { .. } => {
                    self.scoped_base_fields(&provider.types, &scoped, seen)?
                }
                _ => return Err(invalid("invalid dependency base construction")),
            },
            _ => return Err(invalid("invalid dependency base token")),
        };
        count
            .checked_add(inherited)
            .ok_or_else(|| invalid("inherited field count overflow"))
    }

    pub(super) fn resolve(
        &self,
        assembly: &str,
        name: &str,
    ) -> Result<ResolvedDeclaration<'catalog>, Fault> {
        let provider = self
            .providers
            .get(assembly)
            .ok_or_else(|| invalid("missing exact dependency assembly"))?;
        let mut matches = provider
            .types
            .definitions
            .iter()
            .enumerate()
            .skip(1)
            .filter(|(_, declaration)| declaration.full_name == name);
        let (index, declaration) = matches
            .next()
            .ok_or_else(|| invalid("missing dependency type"))?;
        if matches.next().is_some() {
            return Err(invalid("ambiguous dependency type"));
        }
        let mut current = declaration;
        loop {
            let visibility = if current.declaring.is_some() { 2 } else { 1 };
            if current.flags & 7 != visibility {
                return Err(invalid("inaccessible dependency type"));
            }
            match current.declaring {
                Some(parent) => current = &provider.types.definitions[parent],
                None => break,
            }
        }
        let token = 0x02000001 + index as u32;
        Ok(ResolvedDeclaration {
            #[cfg(test)]
            assembly: provider.module.assemblies[0].full_name.as_str(),
            definition: &provider.module.types[index - 1],
            token,
            is_value_type: provider.types.values[index],
            storage: provider
                .types
                .primitives
                .get(&token)
                .map(|binding| &binding.0),
        })
    }
}

// Required init modifiers are part of the imported signature, not a runtime
// initialization barrier. Recheck unmarked imports too when providers are present:
// decode_set performs a final pass with the complete declaration catalog.
fn validate_imported_init(
    types: &Types,
    catalog: Option<&DeclarationCatalog<'_, '_, '_>>,
    assembly: &Assembly,
    reference: &FunctionRef,
    init: bool,
) -> Result<(), Fault> {
    let Some(provider) = catalog.and_then(|c| c.providers.get(assembly.full.as_str())) else {
        return if init {
            Err(invalid(
                "imported init setter requires dependency declarations",
            ))
        } else {
            Ok(())
        };
    };
    let Some(Type::Scoped {
        name, arguments, ..
    }) = &reference.owner
    else {
        return Err(invalid("imported init lookup requires scoped owner"));
    };
    let source = types
        .references
        .iter()
        .find(|r| {
            r.name == *name
                && r.arity == arguments.len()
                && types.assemblies[r.scope].full == assembly.full
        })
        .ok_or_else(|| invalid("missing imported method type reference"))?;
    let definition = provider.module.types.iter().find(|t| {
        t.origin
            .as_ref()
            .is_some_and(|o| o.full_name.as_deref() == Some(&source.full_name))
    });
    let Some(definition) = definition else {
        return if init {
            Err(invalid("missing imported init owner"))
        } else {
            Ok(())
        };
    };
    let method_name = reference.name.rsplit('.').next().unwrap();
    let mut matched = None;
    for property in &definition.properties {
        let Some(setter) = &property.setter else {
            continue;
        };
        if setter.name != format!("{}.{}", definition.name, method_name)
            || setter.instance != reference.instance
        {
            continue;
        }
        let parameters = setter
            .parameters
            .iter()
            .map(|p| exported_field_type(p, &assembly.name)?.substitute_type_parameters(arguments))
            .collect::<Result<Vec<_>, Fault>>()?;
        if parameters != reference.parameters {
            continue;
        }
        if matched.replace(property.init_only).is_some() {
            return Err(invalid("ambiguous imported setter"));
        }
    }
    if init != matched.unwrap_or(false)
        || init
            && (!reference.instance
                || reference
                    .import
                    .as_ref()
                    .is_none_or(|i| i.no_result != Some(true)))
    {
        return Err(invalid("imported init modifier mismatch"));
    }
    Ok(())
}

impl Declarations<'_, '_> {
    #[cfg(test)]
    pub(super) fn resolve_reference<'catalog>(
        &self,
        token: u32,
        catalog: &DeclarationCatalog<'catalog, '_, '_>,
    ) -> Result<ResolvedDeclaration<'catalog>, Fault> {
        if token >> 24 != 1 {
            return Err(invalid("dependency lookup requires TypeRef"));
        }
        let reference = self
            .types
            .references
            .get((token as usize & 0xffffff).wrapping_sub(1))
            .ok_or_else(|| invalid("invalid dependency TypeRef"))?;
        let assembly = self
            .types
            .assemblies
            .get(reference.scope)
            .ok_or_else(|| invalid("invalid dependency scope"))?;
        catalog.resolve(&assembly.full, &reference.full_name)
    }
    #[cfg(test)]
    pub(super) fn assembly_identity(&self) -> &str {
        &self.module.assemblies[0].full_name
    }

    #[cfg(test)]
    pub(super) fn types(&self) -> &[TypeDef] {
        &self.module.types
    }
    #[cfg(test)]
    pub(super) fn first_body_rva(&self) -> u32 {
        self.methods.iter().find(|m| m.rva != 0).unwrap().rva
    }
    #[cfg(test)]
    pub(super) fn bodies_are_deferred(&self) -> bool {
        self.module.functions.iter().all(|f| f.body.is_empty())
    }

    pub(super) fn lower(self) -> Result<Module, Fault> {
        let Self {
            image,
            heaps,
            mut module,
            methods,
            types,
            external,
            field_members,
            imported_field_members,
            field_names: _,
            field_flags: _,
            attribute_members,
            locals,
            field_owners,
            field_indices,
            field_types,
            field_is_static,
        } = self;
        let mut budget = 1024 * 1024usize;
        let mut literal_bytes = 0usize;
        for (i, m) in methods.iter().enumerate() {
            if module.functions[i].is_abstract || module.functions[i].is_internal_call() {
                continue;
            }
            let body = image.method_body(m.rva).map_err(invalid)?;
            for instruction in
                cil::decode_extended(body.code, types.features & 2048 != 0).map_err(invalid)?
            {
                let token = match instruction.operation {
                    cil::Operation::Call(t)
                    | cil::Operation::CallVirtual(t)
                    | cil::Operation::Construct(t)
                    | cil::Operation::LoadFunction(t)
                    | cil::Operation::LoadVirtualFunction(t)
                    | cil::Operation::ConstrainedCall { method: t, .. } => t,
                    _ => continue,
                };
                if token >> 24 == 10
                    && attribute_members.contains(&((token & 0xffffff) as usize).wrapping_sub(1))
                {
                    return Err(invalid("attribute constructor imports are metadata-only"));
                }
            }
            budget = budget
                .checked_sub(body.code.len())
                .ok_or_else(|| invalid("cumulative body limit"))?;
            module.functions[i].locals = match body.local_signature {
                Some(t) => locals
                    .get((t & 0xffffff) as usize - 1)
                    .ok_or_else(|| invalid("invalid local signature token"))?
                    .clone(),
                None => vec![],
            };
            let arity = module.functions[i]
                .owner
                .as_ref()
                .map_or(0, |owner| owner.generic_arguments().len());
            let arguments = (0..arity)
                .map(|n| Type::TypeParameter(n as u16))
                .collect::<Vec<_>>();
            for local in &module.functions[i].locals {
                local.substitute_type_parameters(&arguments)?;
                local.substitute_method_parameters(
                    &(0..module.functions[i].generic_parameters.len())
                        .map(|n| Type::MethodTypeParameter(n as u16))
                        .collect::<Vec<_>>(),
                )?;
            }
            let (code, temporaries) = lower_nominal(
                &module,
                i,
                &body,
                &types,
                &external,
                &field_members,
                &imported_field_members,
                &field_owners,
                &field_indices,
                &field_types,
                &field_is_static,
                &heaps,
                &mut literal_bytes,
            )?;
            module.functions[i].locals.extend(temporaries);
            module.functions[i].body = code;
        }
        Ok(module)
    }
}

fn target(f: &Function) -> FunctionRef {
    FunctionRef {
        import: None,
        definition: None,
        name: f.name.clone(),
        owner: f.owner.clone(),
        instance: f.instance,
        generic_arguments: vec![],
        parameters: f.parameters.clone(),
    }
}
fn is_enum(module: &Module, types: &Types, ty: &Type) -> bool {
    module
        .type_definition(ty)
        .is_some_and(|d| d.enum_info.is_some())
        // This set is populated only from the selected provider's declaration.
        || types.imported_enums.iter().any(|row| {
            types.resolve(((row + 1) << 2) | 1).is_ok_and(|imported| imported == *ty)
        })
}
// CLI floating values share one evaluation category. Native Single remains a
// storage type: promote loads here and round Single consumers in StackLowering.
fn load_stack_value(module: &Module, types: &Types, ty: &Type, code: &mut Vec<Instruction>) {
    if is_enum(module, types, ty) {
        code.push(Instruction::ConvertInt32);
    } else if *ty == Type::UIntPtr {
        code.push(Instruction::ConvertNativeInt);
    } else if *ty == Type::Single {
        code.push(Instruction::ConvertFloat64);
    }
}
fn stack_type(module: &Module, types: &Types, ty: &Type) -> Type {
    if is_enum(module, types, ty)
        || matches!(
            ty,
            Type::Boolean | Type::SByte | Type::Byte | Type::Int16 | Type::UInt16 | Type::UInt32
        )
    {
        Type::Int32
    } else if *ty == Type::UInt64 {
        Type::Int64
    } else if *ty == Type::UIntPtr {
        Type::IntPtr
    } else if *ty == Type::Single {
        Type::Double
    } else {
        ty.clone()
    }
}
fn pop(stack: &mut Vec<Type>) -> Result<Type, Fault> {
    stack
        .pop()
        .ok_or_else(|| invalid("evaluation stack underflow"))
}
fn expect(module: &Module, types: &Types, stack: &mut Vec<Type>, ty: &Type) -> Result<(), Fault> {
    if pop(stack)? != stack_type(module, types, ty) {
        return Err(invalid("CLI evaluation stack type mismatch"));
    }
    Ok(())
}
// The external core is not loaded during persistence validation. Preserve scope;
// normal linking still validates the supplied declaration and selected Object root.
fn cli_object_reference(module: &Module, ty: &Type) -> bool {
    module.is_object_reference_type(ty)
        || matches!(ty, Type::Scoped { name, arguments, .. } if name == "System.Object" && arguments.is_empty())
}
// Private analysis markers cannot collide with admitted metadata names.
fn absent_field() -> Type {
    Type::Named("\0cli-absent-field".into())
}
fn literal_null() -> Type {
    Type::Named("\0cli-literal-null".into())
}
// Unit is an inhabited stack value; literal null needs a distinct marker.
// Runtime nulls have a storage type; materialize into a private reference slot and
// adapt to the consumer's reference type without allocating an object.
fn object_operand(module: &Module, types: &Types, ty: &Type) -> bool {
    *ty == literal_null()
        || (!matches!(ty, Type::Union(_))
            && (cli_object_reference(module, ty) || types.imported_reference(ty)))
}
fn null_storage() -> Type {
    Type::ArrayRef(Box::new(Type::Int32))
}
// Persistence validation runs before the selected external core is linked. Walk
// already-validated local and explicit catalog class/interface edges, without
// requiring provider bodies.
fn reference_upcast(module: &Module, types: &Types, source: &Type, target: &Type) -> bool {
    reference_upcast_at(module, types, source, target, 0)
}
fn reference_upcast_at(
    module: &Module,
    types: &Types,
    source: &Type,
    target: &Type,
    depth: usize,
) -> bool {
    if depth >= 64 {
        return false;
    }
    if !(cli_object_reference(module, source) || types.imported_reference(source))
        || !(cli_object_reference(module, target) || types.imported_reference(target))
    {
        return false;
    }
    let mut pending = vec![(source.clone(), source.clone())];
    let mut seen = HashSet::new();
    while let Some((current, implementing)) = pending.pop() {
        if &current == target {
            return true;
        }
        if let (
            Type::Constructed {
                definition: from,
                arguments: a,
            },
            Type::Constructed {
                definition: to,
                arguments: b,
            },
        ) = (&current, target)
        {
            if from == to
                && a.len() == b.len()
                && module.type_definition(&current).is_some_and(|d| {
                    d.representation == crate::metadata::Representation::Interface
                        && a.len() == d.generic_parameters.len()
                        && a.iter().zip(b).enumerate().all(|(i, (left, right))| {
                            left == right
                                || match d.generic_variance.get(i) {
                                    Some(crate::metadata::Variance::Covariant) => {
                                        reference_upcast_at(module, types, left, right, depth + 1)
                                    }
                                    Some(crate::metadata::Variance::Contravariant) => {
                                        reference_upcast_at(module, types, right, left, depth + 1)
                                    }
                                    _ => false,
                                }
                        })
                })
            {
                return true;
            }
        }
        if seen.len() >= 4096 {
            return false;
        }
        if !seen.insert((current.clone(), implementing.clone())) {
            continue;
        }
        let ancestry = match &current {
            Type::Scoped {
                module,
                name,
                arguments,
            } => types
                .imported_ancestry
                .get(&(module.clone(), name.clone(), arguments.len()))
                .map(|d| (&d.base, d.interfaces.as_slice())),
            _ => module
                .type_definition(&current)
                .map(|d| (&d.base, d.implements.as_slice())),
        };
        if let Some((base, interfaces)) = ancestry {
            if let Some(parent) = base {
                if let Ok(parent) = parent.substitute_type_parameters(current.generic_arguments()) {
                    pending.push((parent.clone(), parent));
                }
            }
            pending.extend(interfaces.iter().filter_map(|t| {
                t.substitute_type_parameters(current.generic_arguments())
                    .and_then(|t| t.substitute_self(&implementing))
                    .ok()
                    .map(|t| (t, implementing.clone()))
            }));
        }
    }
    false
}

struct StackLowering<'a> {
    types: &'a Types,
    base: usize,
    locals: Vec<Type>,
    slots: std::collections::HashMap<(usize, Type), usize>,
}
impl StackLowering<'_> {
    fn slot(&mut self, position: usize, ty: Type) -> Result<usize, Fault> {
        if let Some(index) = self.slots.get(&(position, ty.clone())) {
            return Ok(*index);
        }
        if self.locals.len() >= 4096 {
            return Err(invalid("CLI boundary temporary budget exceeded"));
        }
        let index = self.base + self.locals.len();
        self.locals.push(ty.clone());
        self.slots.insert((position, ty), index);
        Ok(index)
    }
    fn adapt(
        &mut self,
        module: &Module,
        actual: &[Type],
        required: &[Type],
    ) -> Result<Vec<Instruction>, Fault> {
        if actual.len() != required.len() {
            return Err(invalid("stack height mismatch"));
        }
        for (a, r) in actual.iter().zip(required) {
            if *a != stack_type(module, self.types, r)
                && !reference_upcast(module, self.types, a, r)
                && !matches!((a, r), (Type::Ptr(_), Type::Ptr(_)))
                && !(*a == literal_null()
                    && *r != literal_null()
                    && (object_operand(module, self.types, r) || matches!(r, Type::Union(_))))
            {
                return Err(invalid(format!(
                    "CLI evaluation stack type mismatch: {a:?} to {r:?}"
                )));
            }
        }
        // Ordinary upcasts are implicit in native storage/call contracts. Avoid
        // obscuring constructor initialization with unnecessary temporary stores.
        let Some(first_conversion) = actual.iter().zip(required).position(|(a, r)| {
            *a == literal_null() && a != r
                || is_enum(module, self.types, r)
                || matches!(r, Type::Single | Type::UIntPtr)
                || a != r && matches!((a, r), (Type::Ptr(_), Type::Ptr(_)))
        }) else {
            return Ok(vec![]);
        };
        let mut code = vec![];
        let mut slots = vec![];
        // Leave the unchanged lower stack intact, including managed receivers.
        for (position, (a, r)) in actual
            .iter()
            .zip(required)
            .enumerate()
            .skip(first_conversion)
            .rev()
        {
            if *a == literal_null() && a != r {
                // The verifier knows this value is literal null. Re-materialize
                // its destination storage type without a runtime object cast.
                code.push(Instruction::Pop);
                code.push(Instruction::Load(self.slot(usize::MAX, r.clone())?));
            }
            if a != r {
                if let (Type::Ptr(_), Type::Ptr(target)) = (a, r) {
                    code.push(Instruction::PointerCast((**target).clone()));
                }
            }
            if is_enum(module, self.types, r) {
                code.push(Instruction::New(r.clone()));
            } else if *r == Type::UIntPtr {
                code.push(Instruction::ConvertNativeUInt);
            } else if *r == Type::Single {
                code.push(Instruction::ConvertFloat32);
            }
            let slot = self.slot(
                position,
                if *r == literal_null() {
                    null_storage()
                } else {
                    r.clone()
                },
            )?;
            code.push(Instruction::Store(slot));
            slots.push(slot);
        }
        code.extend(slots.into_iter().rev().map(Instruction::Load));
        Ok(code)
    }
    fn consume(
        &mut self,
        module: &Module,
        stack: &mut Vec<Type>,
        required: &[Type],
        code: &mut Vec<Instruction>,
    ) -> Result<(), Fault> {
        let start = stack
            .len()
            .checked_sub(required.len())
            .ok_or_else(|| invalid("evaluation stack underflow"))?;
        code.extend(self.adapt(module, &stack[start..], required)?);
        stack.truncate(start);
        Ok(())
    }
}
fn array_index_type(stack: &[Type], store: bool) -> Result<Type, Fault> {
    let position = stack
        .len()
        .checked_sub(if store { 2 } else { 1 })
        .ok_or_else(|| invalid("array index stack underflow"))?;
    match &stack[position] {
        Type::Int32 | Type::IntPtr => Ok(stack[position].clone()),
        _ => Err(invalid("array index requires Int32 or native integer")),
    }
}

fn reference_equality(code: &mut Vec<Instruction>) {
    code.push(Instruction::ReferenceEqual);
}
#[allow(clippy::too_many_arguments)] // Lowering consumes the declarations and scope validated for this image.
fn lower_nominal(
    module: &Module,
    index: usize,
    body: &pe::MethodBody<'_>,
    types: &Types,
    external: &[Option<(FunctionRef, Option<Type>)>],
    field_members: &BTreeMap<usize, (Type, usize)>,
    imported_field_members: &BTreeMap<usize, FieldOperand>,
    field_owners: &[usize],
    field_indices: &[usize],
    field_types: &[Type],
    field_is_static: &[bool],
    heaps: &Heaps<'_>,
    literal_bytes: &mut usize,
) -> Result<(Vec<Instruction>, Vec<Type>), Fault> {
    let f = &module.functions[index];
    let type_arguments = f
        .owner
        .as_ref()
        .map_or_else(Vec::new, |owner| owner.generic_arguments().to_vec());
    let specification = |token: u32| -> Result<Type, Fault> {
        if token >> 24 != 0x1b {
            return Err(invalid("extended initobj/ldtoken requires TypeSpec"));
        }
        let ty = types.value_specification((token & 0xffffff) as usize)?;
        ty.substitute_type_parameters(&type_arguments)?
            .substitute_method_parameters(
                &(0..f.generic_parameters.len())
                    .map(|i| Type::MethodTypeParameter(i as u16))
                    .collect::<Vec<_>>(),
            )
    };
    let runtime_type = |token: u32| -> Result<Type, Fault> {
        match token >> 24 {
            0x1b => specification(token),
            0x02 => types.resolve(((token & 0xffffff) << 2) as usize),
            0x01 => types.resolve((((token & 0xffffff) << 2) | 1) as usize),
            _ => Err(invalid("ldtoken requires TypeDef, TypeRef or TypeSpec")),
        }
    };
    let initialization_type = |token: u32| -> Result<Type, Fault> {
        if token >> 24 == 0x1b {
            return specification(token);
        }
        let tag = match token >> 24 {
            2 => {
                let definition = types
                    .definitions
                    .get((token & 0xffffff).wrapping_sub(1) as usize)
                    .ok_or_else(|| invalid("invalid initobj TypeDef"))?;
                if !definition.generic_parameters.is_empty() {
                    return Err(invalid("initobj requires an instantiated generic owner"));
                }
                0
            }
            1 => 1,
            _ => return Err(invalid("initobj requires TypeDef, TypeRef or TypeSpec")),
        };
        let ty = types.resolve((((token & 0xffffff) << 2) | tag) as usize)?;
        if tag == 1 {
            let row = (token as usize & 0xffffff).wrapping_sub(1);
            if types.imported_values.get(&row) == Some(&true)
                && !types.imported_value_storage.contains(&row)
            {
                return Err(invalid("initobj requires supported imported value storage"));
            }
        }
        Ok(
            if matches!(&ty, Type::Scoped { name, .. } if name == "System.String") {
                Type::String
            } else {
                ty
            },
        )
    };
    let field_operand = |token: u32| -> Result<FieldOperand, Fault> {
        if token >> 24 == 0x0a {
            if let Some(field) =
                imported_field_members.get(&((token & 0xffffff).wrapping_sub(1) as usize))
            {
                let mut field = field.clone();
                field.owner = field.owner.substitute_type_parameters(&type_arguments)?;
                field.ty = field.ty.substitute_type_parameters(&type_arguments)?;
                return Ok(field);
            }
        }
        let (row, owner) = if token >> 24 == 0x0a {
            let (owner, row) = field_members
                .get(&((token & 0xffffff).wrapping_sub(1) as usize))
                .ok_or_else(|| invalid("invalid field MemberRef token"))?;
            (*row, owner.substitute_type_parameters(&type_arguments)?)
        } else if token >> 24 == 4 {
            let row = (token & 0xffffff).wrapping_sub(1) as usize;
            let owner = *field_owners
                .get(row)
                .ok_or_else(|| invalid("invalid Field token"))?;
            if owner == 0 {
                return Err(invalid("global field unsupported"));
            }
            (
                row,
                if types.definitions[owner].generic_parameters.is_empty() {
                    Type::Named(types.definitions[owner].name.clone())
                } else {
                    module.types[owner - 1].open_type()
                },
            )
        } else {
            return Err(invalid("field access requires FieldDef or field MemberRef"));
        };
        if let Type::Tuple(elements) = &owner {
            let element = elements[row].clone();
            return Ok(FieldOperand {
                owner,
                ty: element,
                index: row,
                is_static: false,
                is_value: true,
                is_enum: false,
                imported_readonly: false,
            });
        }
        if field_types[row] == absent_field() {
            return Err(invalid("literal field unsupported"));
        }
        let field_type = match &owner {
            Type::Constructed { arguments, .. } => {
                field_types[row].substitute_type_parameters(arguments)?
            }
            _ => field_types[row].clone(),
        };
        Ok(FieldOperand {
            owner,
            ty: field_type,
            index: field_indices[row],
            is_static: field_is_static[row],
            is_value: types.values[field_owners[row]],
            is_enum: types.enums[field_owners[row]],
            imported_readonly: false,
        })
    };
    let storage_type = |token: u32| -> Result<Type, Fault> {
        if token >> 24 == 1 {
            let row = (token as usize & 0xffffff).wrapping_sub(1);
            if !types.imported_value_storage.contains(&row) {
                return Err(invalid(
                    "value operand requires resolved ordinary struct storage",
                ));
            }
            return types.resolve((((token & 0xffffff) << 2) | 1) as usize);
        }
        if token >> 24 != 2 {
            return Err(invalid("value operand requires TypeDef/TypeRef"));
        }
        let ty = types.resolve(((token & 0xffffff) << 2) as usize)?;
        if !module.type_definition(&ty).is_some_and(|d| {
            !d.is_reference_type
                && matches!(
                    d.representation,
                    crate::metadata::Representation::Record
                        | crate::metadata::Representation::Runtime
                )
        }) {
            return Err(invalid("ldobj/stobj requires local value storage"));
        }
        Ok(ty)
    };
    let boxing_type = |token: u32| -> Result<Type, Fault> {
        if token >> 24 != 0x1b {
            return storage_type(token);
        }
        let ty = specification(token)?;
        let deferred_type = matches!(
            ty,
            Type::TypeParameter(_) | Type::MethodTypeParameter(_) | Type::FunctionReturn(_)
        );
        if !deferred_type
            && !types.value(&ty)
            && !matches!(
                ty,
                Type::Boolean
                    | Type::SByte
                    | Type::Byte
                    | Type::Int16
                    | Type::UInt16
                    | Type::Int32
                    | Type::UInt32
                    | Type::Int64
                    | Type::UInt64
                    | Type::IntPtr
                    | Type::UIntPtr
                    | Type::Single
                    | Type::Double
            )
        {
            return Err(invalid(
                "boxing operand requires value storage, a generic parameter or a function result projection",
            ));
        }
        Ok(ty)
    };
    let args = f.argument_types();
    let mut instructions = super::finally::expand(
        body,
        terminal_failures(
            cil::decode_extended(body.code, types.features & 2048 != 0).map_err(invalid)?,
        )?,
        args.iter().chain(&f.locals).chain([&f.returns]).cloned(),
    )?;
    // CLI delegate construction is admitted as a checked, indivisible sequence.
    // Method pointers never escape to storage or arbitrary calli in this profile.
    let resolve = |token: u32| -> Result<(FunctionRef, Option<Type>), Fault> {
        let spec = if token >> 24 == 0x2b {
            Some(
                types
                    .method_specs
                    .get((token & 0xffffff).wrapping_sub(1) as usize)
                    .ok_or_else(|| invalid("invalid MethodSpec token"))?,
            )
        } else {
            None
        };
        let token = spec.map_or(token, |(method, _)| *method as u32);
        if token >> 24 == 10
            && spec.is_none()
            && types
                .imported_method_arities
                .contains_key(&((token as usize & 0xffffff) - 1))
        {
            return Err(invalid("generic import call requires MethodSpec"));
        }
        let (mut reference, mut result) = if token >> 24 == 6 {
            let f = module
                .functions
                .get((token & 0xffffff).wrapping_sub(1) as usize)
                .ok_or_else(|| invalid("invalid method token"))?;
            if matches!(f.owner, Some(Type::Constructed { .. } | Type::ArrayRef(_))) {
                return Err(invalid(
                    "generic method owner requires a constructed MemberRef",
                ));
            }
            if spec.is_none() && !f.generic_parameters.is_empty() {
                return Err(invalid("generic call requires MethodSpec"));
            }
            let mut reference = target(f);
            reference.definition = Some(crate::metadata::MemberId {
                module: module.name.clone(),
                revision: module.revision.clone(),
                index: (token & 0xffffff) - 1,
            });
            (reference, (!f.no_result).then(|| f.returns.clone()))
        } else {
            external
                .get((token & 0xffffff).wrapping_sub(1) as usize)
                .and_then(Option::as_ref)
                .cloned()
                .ok_or_else(|| invalid("invalid method MemberRef token"))?
        };
        if let Some((_, arguments)) = spec {
            let method_arguments = (0..f.generic_parameters.len())
                .map(|n| Type::MethodTypeParameter(n as u16))
                .collect::<Vec<_>>();
            let arguments = arguments
                .iter()
                .map(|t| {
                    t.substitute_type_parameters(&type_arguments)?
                        .substitute_method_parameters(&method_arguments)
                })
                .collect::<Result<Vec<_>, Fault>>()?;
            // Substitute declaration VAR/MVAR together: an owner argument may itself
            // contain a caller MVAR, which must not be rebound as a callee parameter.
            let owners = types
                .constructed_method_arguments
                .get(&((token as usize & 0xffffff) - 1))
                .filter(|_| token >> 24 == 10)
                .map(Vec::as_slice);
            reference.parameters = reference
                .parameters
                .iter()
                .map(|t| t.substitute_parameters(owners, Some(&arguments)))
                .collect::<Result<_, _>>()?;
            result = result
                .map(|t| t.substitute_parameters(owners, Some(&arguments)))
                .transpose()?;
            if let Some(import) = &mut reference.import {
                import.returns = import
                    .returns
                    .substitute_parameters(owners, Some(&arguments))?;
            }
            reference.generic_arguments = arguments;
        }
        reference.owner = reference
            .owner
            .as_ref()
            .map(|t| t.substitute_type_parameters(&type_arguments))
            .transpose()?;
        reference.parameters = reference
            .parameters
            .iter()
            .map(|t| t.substitute_type_parameters(&type_arguments))
            .collect::<Result<_, _>>()?;
        Ok((
            reference,
            result
                .map(|t| t.substitute_type_parameters(&type_arguments))
                .transpose()?,
        ))
    };
    let mut bindings = std::collections::HashMap::new();
    let mut interiors = std::collections::HashSet::new();
    for i in 0..instructions.len().saturating_sub(2) {
        if let (
            cil::Operation::LoadNull,
            cil::Operation::LoadFunction(method),
            cil::Operation::Construct(ctor),
        ) = (
            &instructions[i].operation,
            &instructions[i + 1].operation,
            &instructions[i + 2].operation,
        ) {
            let (constructor, _) = resolve(*ctor)?;
            if constructor.name != "$Function..ctor"
                || !matches!(constructor.owner, Some(Type::Function(_)))
            {
                continue;
            }
            let owner = constructor.owner.unwrap();
            let Type::Function(shape) = &owner else {
                unreachable!()
            };
            let (target, result) = resolve(*method)?;
            if target.instance
                || target.parameters != shape.parameters
                || result != (!shape.no_result).then(|| shape.returns.clone())
            {
                return Err(invalid("static callable target/shape mismatch"));
            }
            bindings.insert(i, (owner, target));
            interiors.insert(instructions[i + 1].offset);
            interiors.insert(instructions[i + 2].offset);
            for instruction in &mut instructions[i..i + 3] {
                instruction.operation = cil::Operation::Nop;
            }
        }
    }
    for i in 0..instructions.len().saturating_sub(2) {
        if let (
            cil::Operation::Dup,
            cil::Operation::LoadVirtualFunction(method),
            cil::Operation::Construct(ctor),
        ) = (
            &instructions[i].operation,
            &instructions[i + 1].operation,
            &instructions[i + 2].operation,
        ) {
            let (constructor, _) = resolve(*ctor)?;
            if constructor.name != "$Function..ctor" {
                continue;
            }
            let Some(owner @ Type::Function(_)) = constructor.owner else {
                continue;
            };
            let Type::Function(shape) = &owner else {
                unreachable!()
            };
            let (target, result) = resolve(*method)?;
            if !target.instance
                || !target
                    .owner
                    .as_ref()
                    .is_some_and(|owner| cli_object_reference(module, owner))
                || target.parameters != shape.parameters
                || result != (!shape.no_result).then(|| shape.returns.clone())
            {
                return Err(invalid("virtual callable target/shape mismatch"));
            }
            bindings.insert(i, (owner, target));
            interiors.insert(instructions[i + 1].offset);
            interiors.insert(instructions[i + 2].offset);
            for instruction in &mut instructions[i..i + 3] {
                instruction.operation = cil::Operation::Nop;
            }
        }
    }
    for i in 0..instructions.len().saturating_sub(1) {
        if let (cil::Operation::LoadFunction(method), cil::Operation::Construct(ctor)) =
            (&instructions[i].operation, &instructions[i + 1].operation)
        {
            let (constructor, _) = resolve(*ctor)?;
            if constructor.name != "$Function..ctor" {
                continue;
            }
            let Some(owner @ Type::Function(_)) = constructor.owner else {
                continue;
            };
            let Type::Function(shape) = &owner else {
                unreachable!()
            };
            let (target, result) = resolve(*method)?;
            if !target.instance
                || !target.owner.as_ref().is_some_and(|owner| {
                    cli_object_reference(module, owner)
                        && !module.type_definition(owner).is_some_and(|definition| {
                            definition.representation == crate::metadata::Representation::Interface
                        })
                })
                || target.parameters != shape.parameters
                || result != (!shape.no_result).then(|| shape.returns.clone())
            {
                return Err(invalid("instance callable target/shape mismatch"));
            }
            // BindFunction dispatches virtual slots. Do not reinterpret a direct
            // CLI ldftn of a virtual method as ldvirtftn (for example base.M).
            if target
                .definition
                .as_ref()
                .and_then(|id| module.functions.get(id.index as usize))
                .is_some_and(|method| method.is_virtual || method.is_abstract)
            {
                return Err(invalid(
                    "direct virtual ldftn binding is outside the callable profile",
                ));
            }
            bindings.insert(i, (owner, target));
            interiors.insert(instructions[i + 1].offset);
            for instruction in &mut instructions[i..i + 2] {
                instruction.operation = cil::Operation::Nop;
            }
        }
    }
    // Normalize adjacent initialization without losing the runtime verifier's
    // managed-pointer provenance and definite-assignment checks.
    let mut local_initializers = std::collections::HashMap::new();
    for i in 0..instructions.len().saturating_sub(1) {
        if let (cil::Operation::LoadLocalAddress(local), cil::Operation::InitializeObject(token)) =
            (&instructions[i].operation, &instructions[i + 1].operation)
        {
            let local = *local as usize;
            let ty = initialization_type(*token)?;
            if f.locals.get(local) != Some(&ty) {
                return Err(invalid("initobj local/type mismatch"));
            }
            local_initializers.insert(i, (local, ty));
            interiors.insert(instructions[i + 1].offset);
            instructions[i].operation = cil::Operation::Nop;
            instructions[i + 1].operation = cil::Operation::Nop;
        }
    }
    for instruction in &mut instructions {
        if let cil::Operation::Call(token) = instruction.operation {
            let (target, _) = resolve(token)?;
            if target.name == "$Function.Invoke" && matches!(target.owner, Some(Type::Function(_)))
            {
                instruction.operation = cil::Operation::CallVirtual(token);
            }
        }
        let targets: &[usize] = match &instruction.operation {
            cil::Operation::Branch(t)
            | cil::Operation::BranchTrue(t)
            | cil::Operation::BranchFalse(t)
            | cil::Operation::BranchCompare(_, t) => std::slice::from_ref(t),
            cil::Operation::Switch(ts) => ts,
            cil::Operation::LoadFunction(_) | cil::Operation::LoadVirtualFunction(_) => {
                return Err(invalid(
                    "method pointer requires adjacent callable construction",
                ));
            }
            _ => &[],
        };
        if targets.iter().any(|t| interiors.contains(t)) {
            return Err(invalid(
                "branch enters indivisible construction/initialization",
            ));
        }
    }
    let offsets: std::collections::BTreeMap<_, _> = instructions
        .iter()
        .enumerate()
        .map(|(i, instruction)| (instruction.offset, i))
        .collect();
    let mut lowering = StackLowering {
        types,
        base: f.locals.len(),
        locals: vec![],
        slots: Default::default(),
    };
    let null_slot = if instructions
        .iter()
        .any(|i| matches!(i.operation, cil::Operation::LoadNull))
    {
        Some(lowering.slot(usize::MAX, null_storage())?)
    } else {
        None
    };
    let mut prefix = vec![];

    if body.init_locals {
        for (i, ty) in f.locals.iter().enumerate() {
            prefix.extend([
                Instruction::LocalAddress(i),
                Instruction::InitializeObject(ty.clone()),
            ]);
        }
    }
    // Validate framing/targets even for unreachable instructions. Execution lowering
    // retains reachable instructions; declaration reading preserves original bytes.
    for ins in &instructions {
        match ins.operation {
            cil::Operation::NewArray(token)
            | cil::Operation::LoadArrayElement(token)
            | cil::Operation::ArrayAddress(token)
            | cil::Operation::StoreArrayElement(token) => {
                initialization_type(token)?;
            }
            cil::Operation::PackValue(token)
            | cil::Operation::IsValue(token)
            | cil::Operation::UnpackValue(token)
            | cil::Operation::InitializeObject(token) => {
                initialization_type(token)?;
            }
            cil::Operation::ConstrainedCall {
                implementing_type,
                method,
                instance,
            } => {
                runtime_type(implementing_type)?;
                let (target, _) = resolve(method)?;
                if target.instance != instance
                    || target.owner.is_none()
                    || target.name.ends_with("..ctor")
                {
                    return Err(invalid("constrained call target mode mismatch"));
                }
            }
            cil::Operation::LoadTypeToken(token) => {
                runtime_type(token)?;
            }
            cil::Operation::LoadObject(token) | cil::Operation::StoreObject(token) => {
                initialization_type(token)?;
            }
            cil::Operation::BoxValue(token) | cil::Operation::UnboxAny(token) => {
                boxing_type(token)?;
                types.object_type()?;
            }
            cil::Operation::IsInstance(token)
                if types.value(&types.cast_target(token)?)
                    || matches!(
                        types.cast_target(token)?,
                        Type::TypeParameter(_) | Type::MethodTypeParameter(_)
                    ) =>
            {
                boxing_type(token)?;
                types.object_type()?;
            }
            cil::Operation::CastClass(token) | cil::Operation::IsInstance(token) => {
                let target = types.cast_target(token)?;
                if !cli_object_reference(module, &target) && !types.imported_reference(&target) {
                    return Err(invalid("castclass requires class/interface or core Object"));
                }
            }
            cil::Operation::LoadString(token) | cil::Operation::Fail(token) => {
                let value = heaps.user_string(token)?;
                *literal_bytes = literal_bytes
                    .checked_add(value.len())
                    .ok_or_else(|| invalid("literal budget overflow"))?;
                if *literal_bytes > 4 * 1024 * 1024 {
                    return Err(invalid("decoded string literals exceed limit"));
                }
            }
            cil::Operation::Call(t)
            | cil::Operation::CallVirtual(t)
            | cil::Operation::Construct(t) => {
                let count = if t >> 24 == 6 {
                    module.functions.len()
                } else if t >> 24 == 0x2b {
                    types.method_specs.len()
                } else {
                    external.len()
                };
                if (t & 0xffffff) as usize > count
                    || t >> 24 == 10
                        && field_members.contains_key(&((t & 0xffffff).wrapping_sub(1) as usize))
                {
                    return Err(invalid("invalid method token"));
                }
                let (target, _) = resolve(t)?;
                if matches!(ins.operation, cil::Operation::Construct(_))
                    && (t >> 24 != 6
                        && !matches!(
                            target.owner,
                            Some(Type::Constructed { .. } | Type::Tuple(_))
                        )
                        && !(target.import.is_some()
                            && matches!(&target.owner, Some(Type::Scoped { .. }))))
                {
                    return Err(invalid("newobj requires a supported constructor"));
                }
            }
            cil::Operation::LoadField(t)
            | cil::Operation::LoadFieldAddress(t)
            | cil::Operation::StoreField(t)
            | cil::Operation::LoadStaticField(t)
            | cil::Operation::StoreStaticField(t) => {
                let field = field_operand(t)?;
                if matches!(field.owner, Type::Tuple(_)) {
                    if !matches!(
                        ins.operation,
                        cil::Operation::LoadField(_) | cil::Operation::StoreField(_)
                    ) {
                        return Err(invalid("tuple field requires ldfld or stfld"));
                    }
                    continue;
                }
                if field.imported_readonly
                    && matches!(
                        ins.operation,
                        cil::Operation::StoreField(_)
                            | cil::Operation::StoreStaticField(_)
                            | cil::Operation::LoadFieldAddress(_)
                    )
                {
                    return Err(invalid("cannot modify imported readonly field"));
                }
                if field.is_static
                    != matches!(
                        ins.operation,
                        cil::Operation::LoadStaticField(_) | cil::Operation::StoreStaticField(_)
                    )
                {
                    return Err(invalid("field opcode/static flag mismatch"));
                }
            }
            cil::Operation::LoadArgument(i)
            | cil::Operation::LoadArgumentAddress(i)
            | cil::Operation::StoreArgument(i)
                if i as usize >= args.len() =>
            {
                return Err(invalid("invalid argument index"));
            }
            cil::Operation::LoadLocal(i)
            | cil::Operation::StoreLocal(i)
            | cil::Operation::LoadLocalAddress(i)
                if i as usize >= f.locals.len() =>
            {
                return Err(invalid("invalid local index"));
            }
            _ => (),
        }
    }
    // Track CLI evaluation types here. The runtime verifier owns local/reference
    // assignment, including writes through forwarded out arguments. A local-only
    // initialization lattice would incorrectly reject those writes.
    let mut states = vec![None; instructions.len()];
    states[0] = Some(Vec::<Type>::new());
    let mut pending = std::collections::VecDeque::from([0usize]);
    let mut chunks = vec![vec![]; instructions.len()];
    let mut outputs = vec![vec![]; instructions.len()];
    let mut edges = vec![vec![]; instructions.len()];
    let mut steps = 0usize;
    let mut state_slots = 0;
    while let Some(pc) = pending.pop_front() {
        let state = states[pc].as_ref().unwrap();
        steps += 1 + state.len();
        if steps > 1_048_576 {
            return Err(invalid("control-flow work budget exceeded"));
        }
        let ins = &instructions[pc];
        let mut stack = state.clone();
        let mut code = vec![];
        match ins.operation.clone() {
            cil::Operation::NewArray(token) => {
                let element = initialization_type(token)?;
                if !matches!(pop(&mut stack)?, Type::Int32 | Type::IntPtr) {
                    return Err(invalid("array length requires Int32 or native integer"));
                }
                stack.push(Type::ArrayRef(Box::new(element.clone())));
                code.push(Instruction::NewArray(element));
            }
            cil::Operation::ArrayLength => {
                let array = stack
                    .last()
                    .ok_or_else(|| invalid("stack underflow"))?
                    .clone();
                let array = if array == literal_null() {
                    Type::ArrayRef(Box::new(Type::Byte))
                } else if matches!(array, Type::ArrayRef(_)) {
                    array
                } else {
                    return Err(invalid("ldlen requires an array reference"));
                };
                lowering.consume(module, &mut stack, &[array], &mut code)?;
                code.push(Instruction::ArrayLength);
                // Runtime storage is UIntPtr; CLI uses the common native-int stack category.
                code.push(Instruction::ConvertNativeInt);
                stack.push(Type::IntPtr);
            }
            operation @ (cil::Operation::LoadArrayInt32
            | cil::Operation::StoreArrayInt32
            | cil::Operation::LoadArrayInt8
            | cil::Operation::LoadArrayUInt8
            | cil::Operation::StoreArrayInt8
            | cil::Operation::LoadArrayInt16
            | cil::Operation::LoadArrayUInt16
            | cil::Operation::StoreArrayInt16
            | cil::Operation::LoadArrayInt64
            | cil::Operation::StoreArrayInt64
            | cil::Operation::LoadArrayNativeInt
            | cil::Operation::StoreArrayNativeInt
            | cil::Operation::LoadArraySingle
            | cil::Operation::StoreArraySingle
            | cil::Operation::LoadArrayDouble
            | cil::Operation::StoreArrayDouble) => {
                let (store, storage) = match operation {
                    cil::Operation::LoadArrayInt8 => (false, Type::SByte),
                    cil::Operation::LoadArrayUInt8 => (false, Type::Byte),
                    cil::Operation::StoreArrayInt8 => (true, Type::SByte),
                    cil::Operation::LoadArrayInt16 => (false, Type::Int16),
                    cil::Operation::LoadArrayUInt16 => (false, Type::UInt16),
                    cil::Operation::StoreArrayInt16 => (true, Type::Int16),
                    cil::Operation::LoadArrayInt32 => (false, Type::Int32),
                    cil::Operation::StoreArrayInt32 => (true, Type::Int32),
                    cil::Operation::LoadArrayNativeInt => (false, Type::IntPtr),
                    cil::Operation::StoreArrayNativeInt => (true, Type::IntPtr),
                    cil::Operation::LoadArrayInt64 => (false, Type::Int64),
                    cil::Operation::StoreArrayInt64 => (true, Type::Int64),
                    cil::Operation::LoadArraySingle => (false, Type::Single),
                    cil::Operation::StoreArraySingle => (true, Type::Single),
                    cil::Operation::LoadArrayDouble => (false, Type::Double),
                    cil::Operation::StoreArrayDouble => (true, Type::Double),
                    _ => unreachable!(),
                };
                let depth = if store { 3 } else { 2 };
                let position = stack
                    .len()
                    .checked_sub(depth)
                    .ok_or_else(|| invalid("evaluation stack underflow"))?;
                let array = &stack[position];
                let element = if *array == literal_null() {
                    storage.clone()
                } else if let Type::ArrayRef(element) = array {
                    element.as_ref().clone()
                } else {
                    return Err(invalid(
                        "compact array operation requires an array reference",
                    ));
                };
                let compatible = match storage {
                    Type::SByte | Type::Byte => {
                        matches!(element, Type::SByte | Type::Byte | Type::Boolean)
                    }
                    Type::Int16 | Type::UInt16 => matches!(element, Type::Int16 | Type::UInt16),
                    Type::Int32 => {
                        matches!(element, Type::Int32 | Type::UInt32)
                            || is_enum(module, types, &element)
                    }
                    Type::Int64 => matches!(element, Type::Int64 | Type::UInt64),
                    Type::IntPtr => matches!(element, Type::IntPtr | Type::UIntPtr),
                    _ => element == storage,
                };
                if !compatible {
                    return Err(invalid(if storage == Type::Int32 {
                        "I4 array operation requires Int32 storage"
                    } else {
                        "compact array operation has incompatible element storage"
                    }));
                }
                let mut operands = vec![
                    Type::ArrayRef(Box::new(element.clone())),
                    array_index_type(&stack, store)?,
                ];
                if store {
                    operands.push(element.clone());
                }
                lowering.consume(module, &mut stack, &operands, &mut code)?;
                if store {
                    code.push(Instruction::StoreArrayElement(element));
                } else {
                    code.push(Instruction::ArrayElement(element.clone()));
                    load_stack_value(module, types, &element, &mut code);
                    // Compact loads choose extension independently of the array's
                    // signed/unsigned storage identity. Stores truncate in storage.
                    match storage {
                        Type::SByte => code.push(Instruction::ConvertInt8),
                        Type::Byte => code.push(Instruction::ConvertUInt8),
                        Type::Int16 => code.push(Instruction::ConvertInt16),
                        Type::UInt16 => code.push(Instruction::ConvertUInt16),
                        _ => {}
                    }
                    stack.push(stack_type(module, types, &element));
                }
            }
            operation @ (cil::Operation::LoadArrayReference
            | cil::Operation::StoreArrayReference) => {
                let store = matches!(operation, cil::Operation::StoreArrayReference);
                let position = stack
                    .len()
                    .checked_sub(if store { 3 } else { 2 })
                    .ok_or_else(|| invalid("evaluation stack underflow"))?;
                let null_array = stack[position] == literal_null();
                let element = if null_array {
                    // A literal-null array has no element contract. Preserve the
                    // stored reference category so null faults do not require an upcast.
                    if store
                        && stack.last().is_some_and(|value| {
                            *value != literal_null() && object_operand(module, types, value)
                        })
                    {
                        stack.last().unwrap().clone()
                    } else {
                        // A definitely-null receiver cannot yield an element. Use
                        // the existing null transport type, not a fabricated Object scope.
                        null_storage()
                    }
                } else if let Type::ArrayRef(element) = &stack[position] {
                    element.as_ref().clone()
                } else {
                    return Err(invalid(
                        "reference array operation requires an array reference",
                    ));
                };
                if !cli_object_reference(module, &element) && !types.imported_reference(&element) {
                    return Err(invalid(
                        "reference array operation requires reference element storage",
                    ));
                }
                let mut operands = vec![
                    Type::ArrayRef(Box::new(element.clone())),
                    array_index_type(&stack, store)?,
                ];
                if store {
                    operands.push(element.clone());
                }
                lowering.consume(module, &mut stack, &operands, &mut code)?;
                if store {
                    code.push(Instruction::StoreArrayElement(element));
                } else {
                    code.push(Instruction::ArrayElement(element.clone()));
                    // Keep the unreachable result reference-polymorphic, with the
                    // same runtime storage used by ldnull and its consumer adaptations.
                    stack.push(if null_array { literal_null() } else { element });
                }
            }
            cil::Operation::ArrayAddress(token) => {
                let element = initialization_type(token)?;
                let index_type = array_index_type(&stack, false)?;
                lowering.consume(
                    module,
                    &mut stack,
                    &[Type::ArrayRef(Box::new(element.clone())), index_type],
                    &mut code,
                )?;
                stack.push(Type::ByRef(Box::new(element.clone())));
                code.push(Instruction::ArrayAddress(element));
            }
            operation @ (cil::Operation::LoadArrayElement(_)
            | cil::Operation::StoreArrayElement(_)) => {
                let (token, store) = match operation {
                    cil::Operation::LoadArrayElement(t) => (t, false),
                    cil::Operation::StoreArrayElement(t) => (t, true),
                    _ => unreachable!(),
                };
                let element = initialization_type(token)?;
                let mut operands = vec![
                    Type::ArrayRef(Box::new(element.clone())),
                    array_index_type(&stack, store)?,
                ];
                if store {
                    operands.push(element.clone());
                }
                lowering.consume(module, &mut stack, &operands, &mut code)?;
                if store {
                    code.push(Instruction::StoreArrayElement(element));
                } else {
                    stack.push(stack_type(module, types, &element));
                    code.push(Instruction::ArrayElement(element.clone()));
                    load_stack_value(module, types, &element, &mut code);
                }
            }
            cil::Operation::InitializeObject(token) => {
                let ty = initialization_type(token)?;
                expect(
                    module,
                    types,
                    &mut stack,
                    &Type::ByRef(Box::new(ty.clone())),
                )?;
                code.push(Instruction::InitializeObject(ty));
            }
            operation @ (cil::Operation::LoadObject(_) | cil::Operation::StoreObject(_)) => {
                let (token, store) = match operation {
                    cil::Operation::LoadObject(token) => (token, false),
                    cil::Operation::StoreObject(token) => (token, true),
                    _ => unreachable!(),
                };
                let ty = initialization_type(token)?;
                if store {
                    lowering.consume(
                        module,
                        &mut stack,
                        &[Type::ByRef(Box::new(ty.clone())), ty.clone()],
                        &mut code,
                    )?;
                    code.push(Instruction::StoreObject(ty));
                } else {
                    expect(
                        module,
                        types,
                        &mut stack,
                        &Type::ByRef(Box::new(ty.clone())),
                    )?;
                    stack.push(stack_type(module, types, &ty));
                    code.push(Instruction::LoadObject(ty.clone()));
                    load_stack_value(module, types, &ty, &mut code);
                }
            }
            cil::Operation::BoxValue(token) => {
                let ty = boxing_type(token)?;
                lowering.consume(module, &mut stack, std::slice::from_ref(&ty), &mut code)?;
                code.push(Instruction::BoxValue(ty));
                stack.push(types.object_type()?);
            }
            cil::Operation::UnboxAny(token) => {
                let ty = boxing_type(token)?;
                let source = pop(&mut stack)?;
                if !object_operand(module, types, &source) && !matches!(source, Type::Union(_)) {
                    return Err(invalid(
                        "unbox.any requires object reference or union storage",
                    ));
                }
                if source == literal_null() {
                    code.extend(lowering.adapt(module, &[source], &[types.object_type()?])?);
                } else if source == Type::String {
                    // Native String storage needs its Object reference view before
                    // the exact boxed-value query; this never boxes the string.
                    code.push(Instruction::CastClass(types.object_type()?));
                }
                code.push(Instruction::UnboxAny(ty.clone()));
                stack.push(stack_type(module, types, &ty));
                load_stack_value(module, types, &ty, &mut code);
            }
            cil::Operation::CastClass(token) | cil::Operation::IsInstance(token) => {
                let ty = types.cast_target(token)?;
                let value_test = matches!(ins.operation, cil::Operation::IsInstance(_))
                    && (types.value(&ty)
                        || matches!(ty, Type::TypeParameter(_) | Type::MethodTypeParameter(_)));
                let result = if value_test {
                    types.object_type()?
                } else {
                    ty.clone()
                };
                if !value_test
                    && !cli_object_reference(module, &ty)
                    && !types.imported_reference(&ty)
                {
                    return Err(invalid("castclass requires class/interface target"));
                }
                let source = pop(&mut stack)?;
                if source == literal_null() {
                    code.extend(lowering.adapt(
                        module,
                        &[source],
                        std::slice::from_ref(&result),
                    )?);
                } else {
                    if !cli_object_reference(module, &source) && !types.imported_reference(&source)
                    {
                        return Err(invalid("castclass requires class/interface receiver"));
                    }
                    code.push(if matches!(ins.operation, cil::Operation::IsInstance(_)) {
                        Instruction::IsInstance(ty.clone())
                    } else {
                        Instruction::CastClass(ty.clone())
                    });
                }
                stack.push(result);
            }
            cil::Operation::LoadTypeToken(token) => {
                let ty = runtime_type(token)?;
                stack.push(Type::RuntimeTypeHandle);
                code.push(Instruction::LoadTypeToken(ty));
            }
            operation @ (cil::Operation::ConvertFloat32
            | cil::Operation::ConvertFloat64
            | cil::Operation::ConvertFloatUnsigned) => {
                let source = pop(&mut stack)?;
                if !matches!(
                    source,
                    Type::Int32 | Type::Int64 | Type::IntPtr | Type::Double
                ) || matches!(operation, cil::Operation::ConvertFloatUnsigned)
                    && source == Type::Double
                {
                    return Err(invalid(
                        "floating conversion requires a numeric operand; conv.r.un requires an integer",
                    ));
                }
                code.push(match operation {
                    cil::Operation::ConvertFloat32 => Instruction::ConvertFloat32,
                    cil::Operation::ConvertFloat64 => Instruction::ConvertFloat64,
                    _ => Instruction::ConvertFloatUnsigned,
                });
                if matches!(operation, cil::Operation::ConvertFloat32) {
                    // Round to binary32, then retain the common CLI F evaluation category.
                    code.push(Instruction::ConvertFloat64);
                }
                stack.push(Type::Double);
            }
            operation @ (cil::Operation::CheckedInt8
            | cil::Operation::CheckedUInt8
            | cil::Operation::CheckedInt16
            | cil::Operation::CheckedUInt16
            | cil::Operation::CheckedInt32
            | cil::Operation::CheckedUInt32
            | cil::Operation::CheckedInt64
            | cil::Operation::CheckedUInt64
            | cil::Operation::CheckedNativeInt
            | cil::Operation::CheckedNativeUInt
            | cil::Operation::CheckedInt8Unsigned
            | cil::Operation::CheckedUInt8Unsigned
            | cil::Operation::CheckedInt16Unsigned
            | cil::Operation::CheckedUInt16Unsigned
            | cil::Operation::CheckedInt32Unsigned
            | cil::Operation::CheckedUInt32Unsigned
            | cil::Operation::CheckedInt64Unsigned
            | cil::Operation::CheckedUInt64Unsigned
            | cil::Operation::CheckedNativeIntUnsigned
            | cil::Operation::CheckedNativeUIntUnsigned) => {
                if !matches!(
                    pop(&mut stack)?,
                    Type::Int32 | Type::Int64 | Type::IntPtr | Type::Double
                ) {
                    return Err(invalid(
                        "checked conversion requires I4, I8, native int or F",
                    ));
                }
                let (result, instruction) = match operation {
                    cil::Operation::CheckedInt8 => (Type::Int32, Instruction::CheckedInt8),
                    cil::Operation::CheckedUInt8 => (Type::Int32, Instruction::CheckedUInt8),
                    cil::Operation::CheckedInt16 => (Type::Int32, Instruction::CheckedInt16),
                    cil::Operation::CheckedUInt16 => (Type::Int32, Instruction::CheckedUInt16),
                    cil::Operation::CheckedInt32 => (Type::Int32, Instruction::CheckedInt32),
                    cil::Operation::CheckedUInt32 => (Type::Int32, Instruction::CheckedUInt32),
                    cil::Operation::CheckedInt64 => (Type::Int64, Instruction::CheckedInt64),
                    cil::Operation::CheckedUInt64 => (Type::Int64, Instruction::CheckedUInt64),
                    cil::Operation::CheckedNativeInt => {
                        (Type::IntPtr, Instruction::CheckedNativeInt)
                    }
                    cil::Operation::CheckedNativeUInt => {
                        (Type::IntPtr, Instruction::CheckedNativeUInt)
                    }
                    cil::Operation::CheckedInt8Unsigned => {
                        (Type::Int32, Instruction::CheckedInt8Unsigned)
                    }
                    cil::Operation::CheckedUInt8Unsigned => {
                        (Type::Int32, Instruction::CheckedUInt8Unsigned)
                    }
                    cil::Operation::CheckedInt16Unsigned => {
                        (Type::Int32, Instruction::CheckedInt16Unsigned)
                    }
                    cil::Operation::CheckedUInt16Unsigned => {
                        (Type::Int32, Instruction::CheckedUInt16Unsigned)
                    }
                    cil::Operation::CheckedInt32Unsigned => {
                        (Type::Int32, Instruction::CheckedInt32Unsigned)
                    }
                    cil::Operation::CheckedUInt32Unsigned => {
                        (Type::Int32, Instruction::CheckedUInt32Unsigned)
                    }
                    cil::Operation::CheckedInt64Unsigned => {
                        (Type::Int64, Instruction::CheckedInt64Unsigned)
                    }
                    cil::Operation::CheckedUInt64Unsigned => {
                        (Type::Int64, Instruction::CheckedUInt64Unsigned)
                    }
                    cil::Operation::CheckedNativeIntUnsigned => {
                        (Type::IntPtr, Instruction::CheckedNativeIntUnsigned)
                    }
                    cil::Operation::CheckedNativeUIntUnsigned => {
                        (Type::IntPtr, Instruction::CheckedNativeUIntUnsigned)
                    }
                    _ => unreachable!(),
                };
                stack.push(result);
                code.push(instruction);
                if matches!(
                    operation,
                    cil::Operation::CheckedNativeUInt | cil::Operation::CheckedNativeUIntUnsigned
                ) {
                    code.push(Instruction::ConvertNativeInt);
                }
            }
            cil::Operation::ConvertNativeUInt if matches!(stack.last(), Some(Type::Ptr(_))) => {
                // Preserve the address and tracking until a destination signature
                // supplies the pointee type. No dereference or integer fabrication.
            }
            operation @ (cil::Operation::ConvertInt64
            | cil::Operation::ConvertUInt64
            | cil::Operation::ConvertInt32
            | cil::Operation::ConvertUInt32
            | cil::Operation::ConvertInt8
            | cil::Operation::ConvertUInt8
            | cil::Operation::ConvertInt16
            | cil::Operation::ConvertUInt16
            | cil::Operation::ConvertNativeInt
            | cil::Operation::ConvertNativeUInt) => {
                if !matches!(
                    pop(&mut stack)?,
                    Type::Int32 | Type::Int64 | Type::IntPtr | Type::Double
                ) {
                    return Err(invalid(
                        "integer conversion requires I4, I8, native int or F",
                    ));
                }
                stack.push(
                    if matches!(
                        operation,
                        cil::Operation::ConvertInt64 | cil::Operation::ConvertUInt64
                    ) {
                        Type::Int64
                    } else if matches!(
                        operation,
                        cil::Operation::ConvertNativeInt | cil::Operation::ConvertNativeUInt
                    ) {
                        Type::IntPtr
                    } else {
                        Type::Int32
                    },
                );
                code.push(match operation {
                    cil::Operation::ConvertNativeInt => Instruction::ConvertNativeInt,
                    cil::Operation::ConvertNativeUInt => Instruction::ConvertNativeUInt,
                    cil::Operation::ConvertInt64 => Instruction::ConvertInt64,
                    cil::Operation::ConvertUInt64 => Instruction::ConvertUInt64,
                    cil::Operation::ConvertInt32 => Instruction::ConvertInt32,
                    cil::Operation::ConvertUInt32 => Instruction::ConvertUInt32,
                    cil::Operation::ConvertInt8 => Instruction::ConvertInt8,
                    cil::Operation::ConvertUInt8 => Instruction::ConvertUInt8,
                    cil::Operation::ConvertInt16 => Instruction::ConvertInt16,
                    _ => Instruction::ConvertUInt16,
                });
                if matches!(operation, cil::Operation::ConvertNativeUInt) {
                    code.push(Instruction::ConvertNativeInt);
                }
            }
            operation @ (cil::Operation::ShiftLeft
            | cil::Operation::ShiftRight
            | cil::Operation::ShiftRightUnsigned) => {
                expect(module, types, &mut stack, &Type::Int32)?;
                let ty = pop(&mut stack)?;
                if !matches!(ty, Type::Int32 | Type::Int64 | Type::IntPtr) {
                    return Err(invalid("shift requires I4/I8/native value and I4 count"));
                }
                stack.push(ty);
                code.push(match operation {
                    cil::Operation::ShiftLeft => Instruction::ShiftLeft,
                    cil::Operation::ShiftRight => Instruction::ShiftRight,
                    _ => Instruction::ShiftRightUnsigned,
                });
            }
            operation @ (cil::Operation::Add
            | cil::Operation::AddChecked
            | cil::Operation::AddCheckedUnsigned
            | cil::Operation::MultiplyChecked
            | cil::Operation::MultiplyCheckedUnsigned
            | cil::Operation::SubtractChecked
            | cil::Operation::SubtractCheckedUnsigned
            | cil::Operation::Subtract
            | cil::Operation::Multiply
            | cil::Operation::Negate
            | cil::Operation::BitNot
            | cil::Operation::Divide
            | cil::Operation::DivideUnsigned
            | cil::Operation::RemainderUnsigned
            | cil::Operation::Remainder) => {
                let ty = stack
                    .pop()
                    .ok_or_else(|| invalid("arithmetic stack underflow"))?;
                let integer_only = matches!(
                    operation,
                    cil::Operation::BitNot
                        | cil::Operation::AddChecked
                        | cil::Operation::AddCheckedUnsigned
                        | cil::Operation::MultiplyChecked
                        | cil::Operation::MultiplyCheckedUnsigned
                        | cil::Operation::SubtractChecked
                        | cil::Operation::SubtractCheckedUnsigned
                        | cil::Operation::DivideUnsigned
                        | cil::Operation::RemainderUnsigned
                );
                // Single loads already widen to the CLI F evaluation category.
                if !matches!(ty, Type::Int32 | Type::Int64 | Type::IntPtr)
                    && (integer_only || ty != Type::Double)
                {
                    return Err(invalid("unsupported CLI arithmetic operand type"));
                }
                if !matches!(operation, cil::Operation::Negate | cil::Operation::BitNot) {
                    expect(module, types, &mut stack, &ty)?;
                }
                stack.push(ty);
                code.push(match operation {
                    cil::Operation::AddChecked => Instruction::AddChecked,
                    cil::Operation::AddCheckedUnsigned => Instruction::AddCheckedUnsigned,
                    cil::Operation::MultiplyChecked => Instruction::MulChecked,
                    cil::Operation::MultiplyCheckedUnsigned => Instruction::MulCheckedUnsigned,
                    cil::Operation::SubtractChecked => Instruction::SubChecked,
                    cil::Operation::SubtractCheckedUnsigned => Instruction::SubCheckedUnsigned,
                    cil::Operation::Add => Instruction::Add,
                    cil::Operation::Subtract => Instruction::Sub,
                    cil::Operation::Multiply => Instruction::Mul,
                    cil::Operation::BitNot => Instruction::BitNot,
                    cil::Operation::DivideUnsigned => Instruction::DivideUnsigned,
                    cil::Operation::RemainderUnsigned => Instruction::RemainderUnsigned,
                    cil::Operation::Divide => Instruction::Divide,
                    cil::Operation::Remainder => Instruction::Remainder,
                    _ => Instruction::Negate,
                });
            }
            operation @ (cil::Operation::BitAnd
            | cil::Operation::BitOr
            | cil::Operation::BitXor) => {
                let ty = stack
                    .pop()
                    .ok_or_else(|| invalid("bitwise stack underflow"))?;
                if !matches!(ty, Type::Int32 | Type::Int64 | Type::IntPtr) {
                    return Err(invalid(
                        "bitwise operands require I4, I8 or native stack values",
                    ));
                }
                expect(module, types, &mut stack, &ty)?;
                stack.push(stack_type(module, types, &ty));
                code.push(match operation {
                    cil::Operation::BitAnd => Instruction::BitAnd,
                    cil::Operation::BitOr => Instruction::BitOr,
                    _ => Instruction::BitXor,
                });
            }
            operation @ (cil::Operation::Equal
            | cil::Operation::Less
            | cil::Operation::Greater
            | cil::Operation::LessUnsigned
            | cil::Operation::GreaterUnsigned) => {
                let ty = pop(&mut stack)?;
                if ty == literal_null()
                    && stack.last().is_some_and(|left| {
                        matches!(left, Type::Union(_)) || object_operand(module, types, left)
                    })
                    && matches!(
                        operation,
                        cil::Operation::Equal | cil::Operation::GreaterUnsigned
                    )
                {
                    // Preserve native null tests, including the boxed result of isinst.
                    // This does not admit general union reference equality.
                    pop(&mut stack)?;
                    code.extend([Instruction::Pop, Instruction::ReferenceIsNull]);
                    if matches!(operation, cil::Operation::GreaterUnsigned) {
                        code.extend([Instruction::Int(0), Instruction::Equal]);
                    }
                } else if object_operand(module, types, &ty) {
                    let left = pop(&mut stack)?;
                    if !object_operand(module, types, &left) {
                        return Err(invalid("reference comparison requires two object operands"));
                    }
                    match operation {
                        cil::Operation::Equal => reference_equality(&mut code),
                        cil::Operation::GreaterUnsigned if ty == literal_null() => {
                            reference_equality(&mut code);
                            code.extend([Instruction::Int(0), Instruction::Equal]);
                        }
                        _ => {
                            return Err(invalid(
                                "only ceq and cgt.un against literal null admitted for object references",
                            ));
                        }
                    }
                } else {
                    if !matches!(ty, Type::Int32 | Type::Int64 | Type::IntPtr | Type::Double)
                        && !(matches!(ty, Type::Ptr(_))
                            && matches!(operation, cil::Operation::Equal))
                    {
                        return Err(invalid(
                            "comparison requires numeric operands or matching pointers for ceq",
                        ));
                    }
                    expect(module, types, &mut stack, &ty)?;
                    code.push(match operation {
                        cil::Operation::Equal => Instruction::Equal,
                        cil::Operation::Less => Instruction::Less,
                        cil::Operation::LessUnsigned => Instruction::LessUnsigned,
                        cil::Operation::GreaterUnsigned => Instruction::GreaterUnsigned,
                        _ => Instruction::Greater,
                    });
                }
                stack.push(Type::Int32);
            }
            cil::Operation::LoadNull => {
                stack.push(literal_null());
                code.push(Instruction::Load(null_slot.unwrap()));
            }
            cil::Operation::Nop => {
                if let Some((local, ty)) = local_initializers.get(&pc) {
                    if stack.len() + 1 > body.max_stack as usize {
                        return Err(invalid("local initialization exceeds maxstack"));
                    }
                    code.push(Instruction::LocalAddress(*local));
                    code.push(Instruction::InitializeObject(ty.clone()));
                }
                if let Some((function_type, target)) = bindings.get(&pc) {
                    if stack.len() + (if target.instance { 1 } else { 2 }) > body.max_stack as usize
                    {
                        return Err(invalid("callable construction exceeds maxstack"));
                    }
                    if target.instance {
                        let receiver = target
                            .owner
                            .as_ref()
                            .ok_or_else(|| invalid("bound instance lacks owner"))?;
                        lowering.consume(
                            module,
                            &mut stack,
                            std::slice::from_ref(receiver),
                            &mut code,
                        )?;
                    }
                    stack.push(function_type.clone());
                    code.push(Instruction::BindFunction {
                        function_type: function_type.clone(),
                        target: target.clone(),
                    });
                }
            }
            cil::Operation::LoadString(token) => {
                stack.push(Type::String);
                code.push(Instruction::String(heaps.user_string(token)?));
            }
            cil::Operation::Int64(v) => {
                stack.push(Type::Int64);
                code.push(Instruction::Int64(v));
            }
            cil::Operation::Int32(v) => {
                stack.push(Type::Int32);
                code.push(Instruction::Int(v));
            }
            cil::Operation::Float32(bits) => {
                stack.push(Type::Double);
                code.push(Instruction::Float32 { bits });
                code.push(Instruction::ConvertFloat64);
            }
            cil::Operation::Float64(bits) => {
                stack.push(Type::Double);
                code.push(Instruction::Float64 { bits });
            }
            cil::Operation::LoadArgumentAddress(i) => {
                let ty = args
                    .get(i as usize)
                    .ok_or_else(|| invalid("invalid argument index"))?;
                if matches!(ty, Type::ByRef(_)) {
                    return Err(invalid("address of managed pointer outside profile"));
                }
                stack.push(Type::ByRef(Box::new(ty.clone())));
                code.push(Instruction::ArgumentAddress(i as usize));
            }
            cil::Operation::LoadLocalAddress(i) => {
                stack.push(Type::ByRef(Box::new(f.locals[i as usize].clone())));
                code.push(Instruction::LocalAddress(i as usize));
            }
            cil::Operation::StoreArgument(i) => {
                let ty = args
                    .get(i as usize)
                    .ok_or_else(|| invalid("invalid argument index"))?;
                lowering.consume(module, &mut stack, std::slice::from_ref(ty), &mut code)?;
                code.push(Instruction::StoreArg(i as usize));
            }
            cil::Operation::LoadArgument(i) => {
                stack.push(stack_type(
                    module,
                    types,
                    args.get(i as usize)
                        .ok_or_else(|| invalid("invalid argument index"))?,
                ));
                code.push(Instruction::Arg(i as usize));
                load_stack_value(module, types, &args[i as usize], &mut code);
            }
            cil::Operation::LoadLocal(i) => {
                stack.push(stack_type(module, types, &f.locals[i as usize]));
                code.push(Instruction::Load(i as usize));
                load_stack_value(module, types, &f.locals[i as usize], &mut code);
            }
            cil::Operation::StoreLocal(i) => {
                let ty = f
                    .locals
                    .get(i as usize)
                    .ok_or_else(|| invalid("invalid local index"))?;
                lowering.consume(module, &mut stack, std::slice::from_ref(ty), &mut code)?;
                code.push(Instruction::Store(i as usize));
            }
            cil::Operation::Dup => {
                stack.push(
                    stack
                        .last()
                        .ok_or_else(|| invalid("stack underflow"))?
                        .clone(),
                );
                code.push(Instruction::Dup);
            }
            cil::Operation::Pop => {
                pop(&mut stack)?;
                code.push(Instruction::Pop);
            }
            cil::Operation::ConstrainedCall {
                implementing_type,
                method,
                instance,
            } => {
                let self_type = runtime_type(implementing_type)?;
                let (target, result) = resolve(method)?;
                if target.instance != instance
                    || target.owner.is_none()
                    || target.name.ends_with("..ctor")
                {
                    return Err(invalid("constrained call target mode mismatch"));
                }
                let mut required = Vec::new();
                if instance {
                    required.push(Type::ByRef(Box::new(self_type.clone())));
                }
                for parameter in &target.parameters {
                    required.push(parameter.substitute_self(&self_type)?);
                }
                lowering.consume(module, &mut stack, &required, &mut code)?;
                code.push(Instruction::CallSelf {
                    borrowed: instance,
                    self_type: self_type.clone(),
                    target,
                });
                if let Some(result) = result {
                    let result = result.substitute_self(&self_type)?;
                    stack.push(stack_type(module, types, &result));
                    load_stack_value(module, types, &result, &mut code);
                }
            }
            cil::Operation::CallVirtual(t) => {
                let (target, result) = resolve(t)?;
                let callable = target.name == "$Function.Invoke"
                    && matches!(target.owner, Some(Type::Function(_)));
                let imported_reference = target.import.is_some()
                    && target
                        .owner
                        .as_ref()
                        .is_some_and(|owner| types.imported_reference(owner));
                if !callable
                    && ((!matches!(t >> 24, 6 | 0x2b)
                        && !matches!(target.owner, Some(Type::Constructed { .. }))
                        && !imported_reference)
                        || !target.instance
                        || target.name.ends_with("..ctor")
                        || !target.owner.as_ref().is_some_and(|owner| {
                            module.is_object_reference_type(owner) || imported_reference
                        }))
                {
                    return Err(invalid(
                        "callvirt requires a resolved class/interface instance or structural Invoke",
                    ));
                }
                let mut required = vec![target.owner.clone().unwrap()];
                required.extend(target.parameters.clone());
                lowering.consume(module, &mut stack, &required, &mut code)?;
                code.push(if callable {
                    Instruction::Call(target)
                } else {
                    Instruction::CallVirtual(target)
                });
                if let Some(ty) = result {
                    stack.push(stack_type(module, types, &ty));
                    load_stack_value(module, types, &ty, &mut code);
                }
            }
            cil::Operation::Call(t) | cil::Operation::Construct(t) => {
                let construct = matches!(ins.operation, cil::Operation::Construct(_));
                let (target, result) = resolve(t)?;
                if !construct && matches!(target.owner, Some(Type::Tuple(_))) {
                    return Err(invalid("tuple constructor requires newobj"));
                }
                if matches!(target.owner, Some(Type::Function(_))) {
                    return Err(invalid("invalid callable construction/call"));
                }
                if construct
                    && (!target.instance
                        || !target.name.ends_with("..ctor")
                        || (t >> 24 != 6
                            && !matches!(
                                target.owner,
                                Some(Type::Constructed { .. } | Type::Tuple(_))
                            )
                            && !(target.import.is_some()
                                && matches!(&target.owner, Some(Type::Scoped { .. })))))
                {
                    return Err(invalid("newobj requires a supported constructor"));
                }
                // Adapt the whole argument suffix to preserve order when null is
                // below other arguments. Receiver adaptation is included for calls.
                let mut required = target.parameters.clone();
                if target.instance
                    && !construct
                    && (t >> 24 != 10
                        || target.import.is_some()
                        || matches!(target.owner, Some(Type::Constructed { .. })))
                {
                    let owner = target.owner.as_ref().unwrap();
                    required.insert(
                        0,
                        if types.value(owner) {
                            Type::ByRef(Box::new(owner.clone()))
                        } else {
                            owner.clone()
                        },
                    );
                }
                let start = stack
                    .len()
                    .checked_sub(required.len())
                    .ok_or_else(|| invalid("call stack underflow"))?;
                let required_stack = required
                    .iter()
                    .map(|ty| stack_type(module, types, ty))
                    .collect::<Vec<_>>();
                code.extend(lowering.adapt(module, &stack[start..], &required)?);
                for (slot, ty) in stack[start..].iter_mut().zip(required_stack) {
                    *slot = ty;
                }
                for ty in target.parameters.iter().rev() {
                    expect(module, types, &mut stack, ty)?;
                }
                if construct {
                    let owner = target.owner.clone().unwrap();
                    stack.push(owner.clone());
                    if matches!(owner, Type::Tuple(_)) {
                        code.push(Instruction::New(owner));
                    } else {
                        code.push(Instruction::Construct(target));
                    }
                } else {
                    if target.instance {
                        let owner = target.owner.as_ref().unwrap();
                        let receiver = pop(&mut stack)?;
                        // Only the declared class constructor can call its direct
                        // core Object/Attribute constructor. Preserve the actual call.
                        if t >> 24 == 10
                            && target.import.is_none()
                            && !matches!(target.owner, Some(Type::Constructed { .. }))
                        {
                            let current = f
                                .owner
                                .as_ref()
                                .and_then(|ty| module.type_definition(ty))
                                .ok_or_else(|| {
                                    invalid("base constructor requires instance owner")
                                })?;
                            if !f.instance
                                || !f.name.ends_with("..ctor")
                                || !(current.is_reference_type
                                    || f.owner == Some(Type::String)
                                        && current.representation
                                            == crate::metadata::Representation::Runtime)
                                || current.base.as_ref() != Some(owner)
                                || f.owner.as_ref() != Some(&receiver)
                            {
                                return Err(invalid("invalid core base constructor call"));
                            }
                        } else {
                            let expected = if types.value(owner) {
                                Type::ByRef(Box::new(owner.clone()))
                            } else {
                                owner.clone()
                            };
                            if receiver != expected {
                                return Err(invalid("instance receiver mismatch"));
                            }
                        }
                    }
                    code.push(Instruction::Call(target));
                    if let Some(ty) = result {
                        stack.push(stack_type(module, types, &ty));
                        load_stack_value(module, types, &ty, &mut code);
                    }
                }
            }
            cil::Operation::LoadStaticField(t) | cil::Operation::StoreStaticField(t) => {
                let field = field_operand(t)?;
                let owner = field.owner;
                let field_type = field.ty;
                if matches!(ins.operation, cil::Operation::StoreStaticField(_)) {
                    lowering.consume(module, &mut stack, &[field_type], &mut code)?;
                    code.push(Instruction::SetStaticField {
                        owner,
                        index: field.index,
                    });
                } else {
                    code.push(Instruction::StaticField {
                        owner,
                        index: field.index,
                    });
                    stack.push(stack_type(module, types, &field_type));
                    load_stack_value(module, types, &field_type, &mut code);
                }
            }
            cil::Operation::LoadField(t)
            | cil::Operation::LoadFieldAddress(t)
            | cil::Operation::StoreField(t) => {
                let field = field_operand(t)?;
                let (field_ty, field_type) = (field.owner, field.ty);
                let store = matches!(ins.operation, cil::Operation::StoreField(_));
                let address = matches!(ins.operation, cil::Operation::LoadFieldAddress(_));
                let width = if store { 2 } else { 1 };
                let start = stack
                    .len()
                    .checked_sub(width)
                    .ok_or_else(|| invalid("field evaluation stack underflow"))?;
                let mut required = stack[start..].to_vec();
                if required[0] == literal_null() || field.is_enum && required[0] == Type::Int32 {
                    required[0] = field_ty.clone();
                }
                if store {
                    required[1] = field_type.clone();
                }
                code.extend(lowering.adapt(module, &stack[start..], &required)?);
                stack[start..].clone_from_slice(&required);
                if store {
                    pop(&mut stack)?;
                }
                let receiver = pop(&mut stack)?;
                let byref = receiver == Type::ByRef(Box::new(field_ty.clone()));
                if receiver != field_ty
                    && !byref
                    && !reference_upcast(module, types, &receiver, &field_ty)
                {
                    return Err(invalid("Field token owner differs from receiver"));
                }
                if (store || address) && field.is_value && !byref {
                    return Err(invalid(
                        "value field write/address requires addressed receiver",
                    ));
                }
                code.push(if store {
                    Instruction::SetField(field.index)
                } else if address {
                    Instruction::FieldAddress(field.index)
                } else {
                    Instruction::Field(field.index)
                });
                if store && byref {
                    code.push(Instruction::Pop);
                } // native stfld-byref returns inhabited unit; CLI does not.
                if address {
                    stack.push(Type::ByRef(Box::new(field_type.clone())));
                } else if !store {
                    stack.push(stack_type(module, types, &field_type));
                    load_stack_value(module, types, &field_type, &mut code);
                }
            }
            cil::Operation::Fail(token) => {
                if !stack.is_empty() {
                    return Err(invalid("terminal failure requires an empty stack"));
                }
                code.push(Instruction::Fault(heaps.user_string(token)?));
            }
            cil::Operation::PackValue(token) => {
                let ty = initialization_type(token)?;
                lowering.consume(module, &mut stack, std::slice::from_ref(&ty), &mut code)?;
                code.push(Instruction::PackValue(ty));
                stack.push(Type::Value);
            }
            cil::Operation::IsValue(token) | cil::Operation::UnpackValue(token) => {
                let ty = initialization_type(token)?;
                expect(module, types, &mut stack, &Type::Value)?;
                if matches!(ins.operation, cil::Operation::IsValue(_)) {
                    code.push(Instruction::IsValue(ty));
                    stack.push(Type::Int32);
                } else {
                    code.push(Instruction::UnpackValue(ty.clone()));
                    stack.push(stack_type(module, types, &ty));
                    load_stack_value(module, types, &ty, &mut code);
                }
            }
            cil::Operation::Return => {
                if !f.no_result {
                    lowering.consume(
                        module,
                        &mut stack,
                        std::slice::from_ref(&f.returns),
                        &mut code,
                    )?;
                }
                if !stack.is_empty() {
                    return Err(invalid("return stack mismatch"));
                }
                code.push(Instruction::Return);
            }
            cil::Operation::BranchCompare(comparison, target) => {
                let ty = pop(&mut stack)?;
                if object_operand(module, types, &ty) {
                    let left = pop(&mut stack)?;
                    if !object_operand(module, types, &left)
                        || !matches!(
                            comparison,
                            cil::Comparison::Equal | cil::Comparison::NotEqual
                        )
                    {
                        return Err(invalid(
                            "object branches require beq/bne.un and two reference operands",
                        ));
                    }
                    reference_equality(&mut code);
                } else {
                    if !matches!(ty, Type::Int32 | Type::Int64 | Type::IntPtr | Type::Double)
                        && !(matches!(ty, Type::Ptr(_))
                            && matches!(
                                comparison,
                                cil::Comparison::Equal | cil::Comparison::NotEqual
                            ))
                    {
                        return Err(invalid(
                            "comparison branch requires numeric operands or matching pointers for beq/bne.un",
                        ));
                    }
                    expect(module, types, &mut stack, &ty)?;
                    use cil::Comparison::*;
                    code.push(match comparison {
                        GreaterOrEqual if ty == Type::Double => Instruction::LessUnsigned,
                        LessOrEqual if ty == Type::Double => Instruction::GreaterUnsigned,
                        GreaterOrEqualUnsigned if ty == Type::Double => Instruction::Less,
                        LessOrEqualUnsigned if ty == Type::Double => Instruction::Greater,
                        Equal | NotEqual => Instruction::Equal,
                        Less | GreaterOrEqual => Instruction::Less,
                        Greater | LessOrEqual => Instruction::Greater,
                        LessUnsigned | GreaterOrEqualUnsigned => Instruction::LessUnsigned,
                        GreaterUnsigned | LessOrEqualUnsigned => Instruction::GreaterUnsigned,
                    });
                }
                use cil::Comparison::*;
                code.push(match comparison {
                    Equal | Less | Greater | LessUnsigned | GreaterUnsigned => {
                        Instruction::BranchTrue(offsets[&target])
                    }
                    NotEqual
                    | GreaterOrEqual
                    | LessOrEqual
                    | GreaterOrEqualUnsigned
                    | LessOrEqualUnsigned => Instruction::BranchFalse(offsets[&target]),
                });
            }
            cil::Operation::EndFinally => {
                if !stack.is_empty() {
                    return Err(invalid("finally must finish with an empty stack"));
                }
            }
            cil::Operation::Leave(target) => {
                code.extend(stack.drain(..).map(|_| Instruction::Pop));
                code.push(Instruction::Branch(offsets[&target]));
            }
            cil::Operation::Switch(targets) => {
                expect(module, types, &mut stack, &Type::Int32)?;
                code.push(Instruction::Switch(
                    targets.iter().map(|t| offsets[t]).collect(),
                ));
            }
            cil::Operation::Branch(target) => code.push(Instruction::Branch(offsets[&target])),
            cil::Operation::BranchTrue(target) | cil::Operation::BranchFalse(target) => {
                let condition = pop(&mut stack)?;
                if object_operand(module, types, &condition) {
                    code.extend([
                        Instruction::ReferenceIsNull,
                        Instruction::Int(0),
                        Instruction::Equal,
                    ]);
                } else if !matches!(condition, Type::Int32 | Type::Int64 | Type::IntPtr) {
                    return Err(invalid(
                        "conditional branch requires I4, I8, native int or object reference",
                    ));
                }
                code.push(if matches!(ins.operation, cil::Operation::BranchTrue(_)) {
                    Instruction::BranchTrue(offsets[&target])
                } else {
                    Instruction::BranchFalse(offsets[&target])
                });
            }
            _ => return Err(invalid("instruction outside nominal profile")),
        }
        if stack.len() > body.max_stack as usize {
            return Err(invalid("declared maxstack exceeded"));
        }
        chunks[pc] = code;
        let successors = match &ins.operation {
            cil::Operation::Return | cil::Operation::Fail(_) => vec![],
            cil::Operation::Branch(target) | cil::Operation::Leave(target) => vec![offsets[target]],
            cil::Operation::BranchTrue(target)
            | cil::Operation::BranchFalse(target)
            | cil::Operation::BranchCompare(_, target) => {
                vec![offsets[target], pc + 1]
            }
            cil::Operation::Switch(targets) => {
                targets.iter().map(|t| offsets[t]).chain([pc + 1]).collect()
            }
            _ => vec![pc + 1],
        };
        // A table can fan out to many edges; include edge merge work in the
        // existing budget before copying stacks or constructing null adapters.
        steps = steps
            .checked_add(successors.len().saturating_mul(1 + stack.len()))
            .filter(|work| *work <= 1_048_576)
            .ok_or_else(|| invalid("control-flow edge budget exceeded"))?;
        outputs[pc] = stack.clone();
        edges[pc] = successors.clone();
        for next in successors {
            if next >= instructions.len() {
                return Err(invalid("reachable fallthrough outside method"));
            }
            match &mut states[next] {
                Some(previous_stack) => {
                    if previous_stack.len() != stack.len() {
                        return Err(invalid("incompatible evaluation stacks at branch join"));
                    }
                    let mut changed = false;
                    for (previous, current) in previous_stack.iter_mut().zip(&stack) {
                        if previous == current {
                            continue;
                        }
                        if *previous == literal_null() && object_operand(module, types, current) {
                            *previous = current.clone();
                            changed = true;
                        } else if *current != literal_null()
                            || !object_operand(module, types, previous)
                        {
                            return Err(invalid("incompatible evaluation stacks at branch join"));
                        }
                    }
                    if changed {
                        pending.push_back(next);
                    }
                }
                slot @ None => {
                    state_slots += stack.len();
                    if state_slots > 1_048_576 {
                        return Err(invalid("control-flow state budget exceeded"));
                    }
                    *slot = Some(stack.clone());
                    pending.push_back(next);
                }
            }
        }
    }
    // Reconcile null/reference types on each edge before the runtime verifier sees
    // a join. Conditional taken edges use out-of-line adapters; fallthrough stays inline.
    for pc in 0..instructions.len() {
        for (edge, &next) in edges[pc].iter().enumerate() {
            let mut adapter =
                lowering.adapt(module, &outputs[pc], states[next].as_ref().unwrap())?;
            if adapter.is_empty() {
                continue;
            }
            let branch = matches!(
                instructions[pc].operation,
                cil::Operation::Branch(_)
                    | cil::Operation::Leave(_)
                    | cil::Operation::BranchTrue(_)
                    | cil::Operation::BranchFalse(_)
                    | cil::Operation::BranchCompare(_, _)
            );
            if matches!(&instructions[pc].operation, cil::Operation::Switch(targets) if edge < targets.len())
            {
                let target = chunks.len();
                adapter.push(Instruction::Branch(next));
                match chunks[pc].last_mut().unwrap() {
                    Instruction::Switch(targets) => targets[edge] = target,
                    _ => unreachable!(),
                }
                chunks.push(adapter);
            } else if branch && edge == 0 {
                let target = chunks.len();
                adapter.push(Instruction::Branch(next));
                match chunks[pc].last_mut().unwrap() {
                    Instruction::Branch(t)
                    | Instruction::BranchTrue(t)
                    | Instruction::BranchFalse(t) => *t = target,
                    _ => unreachable!(),
                }
                chunks.push(adapter);
            } else {
                chunks[pc].extend(adapter);
            }
        }
    }
    let mut null_prefix = vec![];
    for (offset, ty) in lowering.locals.iter().enumerate() {
        let slot = lowering.base + offset;
        if lowering.slots.get(&(usize::MAX, ty.clone())) == Some(&slot) {
            null_prefix.extend([
                Instruction::LocalAddress(slot),
                Instruction::InitializeObject(ty.clone()),
            ]);
        }
    }
    null_prefix.append(&mut prefix);
    prefix = null_prefix;
    let mut positions = Vec::with_capacity(chunks.len());
    let mut position = prefix.len();
    for chunk in &chunks {
        positions.push(position);
        position = position
            .checked_add(chunk.len())
            .filter(|size| *size <= 1_048_576)
            .ok_or_else(|| invalid("lowered instruction budget exceeded"))?;
    }
    for chunk in chunks {
        for mut instruction in chunk {
            match &mut instruction {
                Instruction::Branch(target)
                | Instruction::BranchTrue(target)
                | Instruction::BranchFalse(target) => *target = positions[*target],
                Instruction::Switch(targets) => {
                    for target in targets {
                        *target = positions[*target];
                    }
                }
                _ => (),
            }
            prefix.push(instruction);
        }
    }
    Ok((prefix, lowering.locals))
}

// The existing native fail instruction owns an immediate diagnostic. Preserve that
// contract with a bounded ldstr/throw pair, without adding guest exceptions.
fn terminal_failures(code: Vec<cil::Instruction>) -> Result<Vec<cil::Instruction>, Fault> {
    use cil::Operation as Op;
    let mut result: Vec<cil::Instruction> = Vec::with_capacity(code.len());
    let mut removed = HashSet::new();
    for instruction in code {
        if instruction.operation == Op::Throw {
            let previous = result
                .last_mut()
                .ok_or_else(|| invalid("throw requires a literal diagnostic"))?;
            let Op::LoadString(token) = previous.operation else {
                return Err(invalid("throw requires an adjacent ldstr diagnostic"));
            };
            previous.operation = Op::Fail(token);
            removed.insert(instruction.offset);
        } else {
            result.push(instruction);
        }
    }
    for instruction in &result {
        let targets: &[usize] = match &instruction.operation {
            Op::Branch(target)
            | Op::BranchTrue(target)
            | Op::BranchFalse(target)
            | Op::BranchCompare(_, target)
            | Op::Leave(target) => std::slice::from_ref(target),
            Op::Switch(targets) => targets,
            _ => &[],
        };
        if targets.iter().any(|target| removed.contains(target)) {
            return Err(invalid("cannot branch into a literal throw pair"));
        }
    }
    Ok(result)
}

// CLI constants preserve the existing optional-argument metadata contract; callers
// still supply every argument. Floating defaults retain their exact bit patterns.
fn parameter_constant(
    kind: u16,
    bytes: &[u8],
) -> Result<crate::metadata::ParameterDefault, crate::Fault> {
    let (kind, value) = match (kind, bytes.len()) {
        (2, 1) if bytes[0] <= 1 => ("Boolean", (bytes[0] != 0).to_string()),
        (4, 1) => ("SByte", (bytes[0] as i8).to_string()),
        (5, 1) => ("Byte", bytes[0].to_string()),
        (6, 2) => (
            "Int16",
            i16::from_le_bytes(bytes.try_into().unwrap()).to_string(),
        ),
        (7, 2) => (
            "UInt16",
            u16::from_le_bytes(bytes.try_into().unwrap()).to_string(),
        ),
        (8, 4) => (
            "Int32",
            i32::from_le_bytes(bytes.try_into().unwrap()).to_string(),
        ),
        (9, 4) => (
            "UInt32",
            u32::from_le_bytes(bytes.try_into().unwrap()).to_string(),
        ),
        (10, 8) => (
            "Int64",
            i64::from_le_bytes(bytes.try_into().unwrap()).to_string(),
        ),
        (11, 8) => (
            "UInt64",
            u64::from_le_bytes(bytes.try_into().unwrap()).to_string(),
        ),
        (12, 4) => (
            "Single",
            format!("{:08x}", u32::from_le_bytes(bytes.try_into().unwrap())),
        ),
        (13, 8) => (
            "Double",
            format!("{:016x}", u64::from_le_bytes(bytes.try_into().unwrap())),
        ),
        (14, n) if n % 2 == 0 => {
            let utf16 = bytes
                .chunks_exact(2)
                .map(|pair| u16::from_le_bytes([pair[0], pair[1]]))
                .collect::<Vec<_>>();
            (
                "String",
                String::from_utf16(&utf16)
                    .map_err(|_| invalid("invalid parameter string constant"))?,
            )
        }
        (18, 4) if bytes == [0, 0, 0, 0] => ("Null", String::new()),
        _ => return Err(invalid("invalid parameter constant kind or bytes")),
    };
    Ok(crate::metadata::ParameterDefault {
        kind: kind.into(),
        value,
    })
}

#[cfg(test)]
mod terminal_failure_tests {
    use super::*;
    use cil::Operation as Op;
    fn ins(offset: usize, operation: Op) -> cil::Instruction {
        cil::Instruction { offset, operation }
    }
    #[test]
    fn literal_throw_is_terminal_and_preserves_diagnostic_token() {
        let result =
            terminal_failures(vec![ins(0, Op::LoadString(0x70000001)), ins(5, Op::Throw)]).unwrap();
        assert_eq!(result, vec![ins(0, Op::Fail(0x70000001))]);
    }
    #[test]
    fn reject_nonliteral_throw_and_entry_into_the_pair() {
        for code in [
            vec![ins(0, Op::Throw)],
            vec![ins(0, Op::LoadNull), ins(1, Op::Throw)],
            vec![
                ins(0, Op::Branch(10)),
                ins(5, Op::LoadString(0x70000001)),
                ins(10, Op::Throw),
            ],
            vec![
                ins(0, Op::Switch(vec![14])),
                ins(9, Op::LoadString(0x70000001)),
                ins(14, Op::Throw),
            ],
        ] {
            assert!(terminal_failures(code).is_err());
        }
    }
}
