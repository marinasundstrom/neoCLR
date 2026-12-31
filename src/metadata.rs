pub use crate::tuple_signature::TupleSignature;
use serde::{Deserialize, Serialize};

/// Signature types; nominal storage semantics are declared by TypeDef.
/// ByRef denotes a managed storage reference, not an ordinary class reference.
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum Type {
    Void,
    Single,
    Double,
    Int32,
    SByte,
    Byte,
    Int16,
    UInt16,
    Char,
    UInt32,
    Int64,
    UInt64,

    IntPtr,
    UIntPtr,
    Boolean,
    String,
    /// One explicitly erased, complete value; no reference identity or allocation policy.
    Value,
    /// Opaque read-only metadata descriptor, with no native address or payload storage.
    RuntimeTypeHandle,
    /// Structural managed invocation contract, independent of any named declaration.
    Function(Box<FunctionType>),
    /// Result-type projection; retained while the function operand is open.
    FunctionReturn(Box<Type>),
    /// Experimental reference union; requires explicit runtime feature admission.
    Union(Vec<Type>),
    /// Experimental reference intersection; requires explicit runtime feature admission.
    Intersection(Vec<Type>),
    Named(String),
    /// An explicit source-module scope, checked and bound during preparation.
    Scoped {
        module: String,
        name: String,
        arguments: Vec<Type>,
    },
    /// Indexed parameter of the declaring type (CLI VAR-like signature).
    TypeParameter(u16),
    /// Implementing type of a native interface contract; never a storage type.
    SelfType,
    /// Indexed method parameter (CLI MVAR), independent of its owner.
    MethodTypeParameter(u16),
    Constructed {
        definition: String,
        arguments: Vec<Type>,
    },
    /// Retaining managed slot reference; independent of native layout.
    ByRef(Box<Type>),
    /// Managed reference with a declared readonly access contract.
    ReadOnlyByRef(Box<Type>),
    /// Owned fixed-length array value; allocation mode is separate.
    Array(Box<Type>),
    /// Ordinary managed heap-array reference (CLI SZARRAY), distinct from an owned array.
    ArrayRef(Box<Type>),
    /// Explicit borrowed interface receiver, separate from the interface declaration.
    InterfaceRef(Box<Type>),
    /// Fundamental unmanaged pointer signature; no ownership policy is implied.
    Ptr(Box<Type>),
    /// Ordered structural value-tuple signature, independent of nominal declarations.
    Tuple(TupleSignature),
}

/// Canonical callable shape. Parameter labels and target identity are not type identity.
/// Readonly references use ReadOnlyByRef; output indices are sorted and disjoint.
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct FunctionType {
    pub parameters: Vec<Type>,
    pub returns: Type,
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub no_result: bool,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub out_parameters: Vec<usize>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub out_when_true: Vec<usize>,
}

impl FunctionType {
    pub(crate) fn map_types(
        &self,
        mut map: impl FnMut(&Type) -> Result<Type, crate::Fault>,
    ) -> Result<Self, crate::Fault> {
        Ok(Self {
            parameters: self
                .parameters
                .iter()
                .map(&mut map)
                .collect::<Result<_, _>>()?,
            returns: map(&self.returns)?,
            no_result: self.no_result,
            out_parameters: self.out_parameters.clone(),
            out_when_true: self.out_when_true.clone(),
        })
    }

    pub(crate) fn validate(&self) -> Result<(), crate::Fault> {
        if self.no_result && self.returns != Type::Void {
            return Err(crate::Fault::new("no-result Function must return Void"));
        }
        for indices in [&self.out_parameters, &self.out_when_true] {
            if indices.windows(2).any(|p| p[0] >= p[1])
                || indices
                    .iter()
                    .any(|i| !matches!(self.parameters.get(*i), Some(Type::ByRef(_))))
            {
                return Err(crate::Fault::new("invalid Function output contract"));
            }
        }
        if self
            .out_parameters
            .iter()
            .any(|i| self.out_when_true.contains(i))
            || (!self.out_when_true.is_empty() && self.returns != Type::Boolean)
        {
            return Err(crate::Fault::new(
                "invalid Function conditional output contract",
            ));
        }
        Ok(())
    }
}

impl Type {
    /// Primitive spellings are signature aliases for canonical System type identities.
    pub fn from_name(name: &str) -> Self {
        match name {
            "Self" => Self::SelfType,
            "Void" | "void" | "System.Void" => Self::Void,
            "Single" | "single" | "float32" | "System.Single" => Self::Single,
            "Double" | "double" | "float64" | "System.Double" => Self::Double,
            "Int32" | "int32" | "int" | "System.Int32" => Self::Int32,
            "SByte" | "int8" | "System.SByte" => Self::SByte,
            "Byte" | "uint8" | "System.Byte" => Self::Byte,
            "Int16" | "int16" | "System.Int16" => Self::Int16,
            "UInt16" | "uint16" | "System.UInt16" => Self::UInt16,
            "Char" | "char" | "Character" | "System.Character" => Self::Char,
            "UInt32" | "uint32" | "System.UInt32" => Self::UInt32,
            "Int64" | "int64" | "System.Int64" => Self::Int64,
            "UInt64" | "uint64" | "System.UInt64" => Self::UInt64,
            "IntPtr" | "nint" | "System.IntPtr" => Self::IntPtr,
            "UIntPtr" | "nuint" | "System.UIntPtr" => Self::UIntPtr,
            "Boolean" | "boolean" | "bool" | "System.Boolean" => Self::Boolean,
            "String" | "string" | "System.String" => Self::String,
            "Value" | "System.Value" | "System.Runtime.Value" => Self::Value,
            "RuntimeTypeHandle" | "System.RuntimeTypeHandle" => Self::RuntimeTypeHandle,
            _ => Self::Named(name.into()),
        }
    }

    pub(crate) fn generic_arguments(&self) -> &[Type] {
        match self {
            Self::Constructed { arguments, .. } | Self::Scoped { arguments, .. } => arguments,
            Self::ArrayRef(element) => std::slice::from_ref(element.as_ref()),
            _ => &[],
        }
    }

    pub fn definition_name(&self) -> Option<&str> {
        match self {
            Self::ArrayRef(_) => Some("System.Array"),
            Self::Void => Some("System.Void"),
            Self::Single => Some("System.Single"),
            Self::Double => Some("System.Double"),
            Self::Int32 => Some("System.Int32"),
            Self::SByte => Some("System.SByte"),
            Self::Byte => Some("System.Byte"),
            Self::Int16 => Some("System.Int16"),
            Self::UInt16 => Some("System.UInt16"),
            Self::Char => Some("System.Character"),
            Self::UInt32 => Some("System.UInt32"),
            Self::Int64 => Some("System.Int64"),
            Self::UInt64 => Some("System.UInt64"),
            Self::IntPtr => Some("System.IntPtr"),
            Self::UIntPtr => Some("System.UIntPtr"),
            Self::Boolean => Some("System.Boolean"),
            Self::String => Some("System.String"),
            Self::Value => Some("System.Runtime.Value"),
            Self::RuntimeTypeHandle => Some("System.RuntimeTypeHandle"),
            Self::Named(name)
            | Self::Constructed {
                definition: name, ..
            } => Some(name),
            _ => None,
        }
    }

    pub fn is_primitive(&self) -> bool {
        matches!(
            self,
            Self::Void
                | Self::Single
                | Self::Double
                | Self::Int32
                | Self::SByte
                | Self::Byte
                | Self::Int16
                | Self::UInt16
                | Self::Char
                | Self::UInt32
                | Self::Int64
                | Self::UInt64
                | Self::IntPtr
                | Self::UIntPtr
                | Self::Boolean
                | Self::String
                | Self::Value
                | Self::RuntimeTypeHandle
        )
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Module {
    // Compiler-owned descriptive handles. Never accepted from serialized metadata.
    #[serde(skip)]
    pub(crate) native_descriptors: Vec<crate::type_identity::TypeDescriptor>,
    #[serde(skip)]
    pub(crate) friend_access: crate::friend_access::Cache,
    // Host-selected load context, never authored or trusted from serialized metadata.
    #[serde(skip)]
    pub(crate) object_root: Option<TypeDefId>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub assemblies: Vec<crate::metadata_origin::AssemblyMetadata>,
    pub format: u32,
    pub name: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub revision: Option<String>,
    /// None retains legacy load-set visibility; Some lists direct references.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub references: Option<Vec<ModuleReference>>,
    #[serde(default)]
    pub entry: String,
    #[serde(default)]
    pub types: Vec<TypeDef>,
    pub functions: Vec<Function>,
}

/// Runtime generic argument restrictions and nominal conformance bounds.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum ConstraintKind {
    NotVoid,
    NotReference,
    /// Ordinary managed reference types; independent of nullability annotations.
    ReferenceType,
    /// Non-Void value storage, excluding references and pointer/byref signatures.
    ValueType,
    /// Value initialization or a public parameterless constructor on a concrete class.
    DefaultConstructor,
    /// A structural function signature, independent of nominal delegate ancestry.
    FunctionType,
    TypeBound(Type),
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct GenericConstraint {
    pub parameter: u16,
    pub kind: ConstraintKind,
}

/// Declared generic interface parameter variance. Omitted metadata is invariant.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Variance {
    Invariant,
    Covariant,
    Contravariant,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct TypeDef {
    /// Explicit opaque memory-view contract; never inferred from a type name.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub memory_view: Option<MemoryViewKind>,
    /// Relaxed initialization: first static-field access is the chosen trigger.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub before_field_init: bool,
    // Trusted, in-memory native compiler proof; never accepted from serialized metadata.
    #[serde(skip)]
    pub(crate) native_interface: Option<crate::variance::NativeInterface>,
    // Verified Object identity retained through a private native nominal rename.
    #[serde(skip)]
    pub(crate) native_object_root: bool,
    #[serde(skip)]
    pub(crate) native_array_element: Option<Type>,
    // Exact element identity retained when native specialization erases generic parameters.
    #[cfg(feature = "native-metadata")]
    #[serde(skip)]
    pub(crate) native_memory_view_element: Option<Type>,
    #[serde(skip)]
    pub(crate) native_string_view: bool,
    // Original declaration used only for access checks in private native shapes.
    // Never accepted from persisted metadata and never a runtime type identity.
    #[serde(skip)]
    pub(crate) native_access_definition: Option<TypeDefId>,
    /// Memberless bootstrap storage declaration; not an executable owner.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub primitive_reference: bool,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub origin: Option<crate::metadata_origin::MetadataOrigin>,
    /// Native nominal classification. CLI admission derives it from declared ancestry;
    /// linking validates the supplied Object/ValueType foundations.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub is_reference_type: bool,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub enum_info: Option<EnumInfo>,
    #[serde(default, skip_serializing_if = "Visibility::is_public")]
    pub visibility: Visibility,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub definition: Option<TypeDefId>,
    /// Explicit lexical owner; dotted names alone do not imply nesting.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub declaring_type: Option<TypeDefId>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub custom_attributes: Vec<CustomAttribute>,
    pub name: String,
    pub fields: Vec<Field>,
    /// Per-closed-type storage; never part of an instance's layout.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub static_fields: Vec<StaticField>,
    /// Compile-time Int32 literals; never allocated in static or instance storage.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub literal_fields: Vec<LiteralField>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub implements: Vec<Type>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub base: Option<Type>,
    #[serde(default)]
    pub is_abstract: bool,
    /// A non-inheritable class leaf; verification rejects every derived type in the load set.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub is_sealed: bool,
    /// Declared closed family, independent of a non-inheritable leaf.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub is_closed_hierarchy: bool,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub properties: Vec<Property>,
    #[serde(default)]
    pub representation: Representation,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub generic_parameters: Vec<Option<String>>,
    /// Interface-owned associated member. Its current execution witness is slot zero.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub associated_type: Option<AssociatedTypeDeclaration>,
    /// Ordered witness slots for an interface with multiple associated members.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub associated_types: Vec<AssociatedTypeDeclaration>,
    /// Structural invocation contract of a nominal callable value.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub callable_signature: Option<Type>,
    /// Empty means invariant; otherwise one entry per generic parameter.
    /// Non-invariant entries are admitted only on verified interface declarations.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub generic_variance: Vec<Variance>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub generic_constraints: Vec<GenericConstraint>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub packing: Option<u16>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub minimum_size: Option<u32>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct AssociatedTypeDeclaration {
    pub name: String,
    pub parameter: u32,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum MemoryViewKind {
    // Keep the serialized view tags independent of the public type names.
    #[serde(rename = "slice")]
    Span,
    #[serde(rename = "read_only_slice")]
    ReadOnlySpan,
    Memory,
    ReadOnlyMemory,
}

impl MemoryViewKind {
    pub fn name(self) -> &'static str {
        match self {
            Self::Span => "System.Span",
            Self::ReadOnlySpan => "System.ReadOnlySpan",
            Self::Memory => "System.Memory",
            Self::ReadOnlyMemory => "System.ReadOnlyMemory",
        }
    }

    pub fn is_borrowed(self) -> bool {
        matches!(self, Self::Span | Self::ReadOnlySpan)
    }
}

/// Storage-free scalar constant declared by a nominal type.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct LiteralField {
    pub name: String,
    pub value: LiteralValue,
    pub visibility: Visibility,
}

/// Exact scalar literal. Hex strings preserve floating bits through JSON tooling.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(untagged, deny_unknown_fields)]
pub enum LiteralValue {
    Int32(i32),
    Single { single_bits: String },
    Double { double_bits: String },
}

impl LiteralValue {
    pub fn ty(&self) -> Type {
        match self {
            Self::Int32(_) => Type::Int32,
            Self::Single { .. } => Type::Single,
            Self::Double { .. } => Type::Double,
        }
    }

    pub fn instruction(&self) -> Result<Instruction, crate::Fault> {
        fn bits(text: &str, width: usize) -> Result<u64, crate::Fault> {
            if text.len() != width || !text.bytes().all(|b| b.is_ascii_hexdigit()) {
                return Err(crate::Fault::new("invalid floating literal bits"));
            }
            u64::from_str_radix(text, 16)
                .map_err(|_| crate::Fault::new("invalid floating literal bits"))
        }
        Ok(match self {
            Self::Int32(value) => Instruction::Int(*value),
            Self::Single { single_bits } => Instruction::Float32 {
                bits: bits(single_bits, 8)? as u32,
            },
            Self::Double { double_bits } => Instruction::Float64 {
                bits: bits(double_bits, 16)?,
            },
        })
    }
}

/// Preview Int32-backed enum contract. Named values do not restrict the value domain.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct EnumInfo {
    pub underlying: Type,
    pub flags: bool,
    pub members: Vec<EnumMember>,
}
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct EnumMember {
    pub name: String,
    pub value: i32,
}

impl TypeDef {
    pub(crate) fn open_type(&self) -> Type {
        if self.is_reference_type
            && self.name == "System.Array"
            && self.generic_parameters.len() == 1
            && self.fields.is_empty()
            && self.base.is_none()
        {
            Type::ArrayRef(Box::new(Type::TypeParameter(0)))
        } else if self.generic_parameters.is_empty() {
            Type::from_name(&self.name)
        } else {
            Type::Constructed {
                definition: self.name.clone(),
                arguments: (0..self.generic_parameters.len())
                    .map(|i| Type::TypeParameter(i as u16))
                    .collect(),
            }
        }
    }
}

/// An ordinary property signature and explicit method-semantics associations.
/// Accessors execute through calls; this metadata adds no storage or dispatch.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Property {
    pub name: String,
    pub instance: bool,
    pub parameters: Vec<Type>,
    pub ty: Type,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub getter: Option<FunctionRef>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub setter: Option<FunctionRef>,
    /// Source-language construction restriction; ordinary calls remain executable.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub init_only: bool,
}

impl Property {
    pub(crate) fn map_types(
        &mut self,
        mut map: impl FnMut(&Type) -> Result<Type, crate::Fault>,
    ) -> Result<(), crate::Fault> {
        self.ty = map(&self.ty)?;
        for ty in &mut self.parameters {
            *ty = map(ty)?;
        }
        for target in self.getter.iter_mut().chain(self.setter.iter_mut()) {
            if let Some(import) = &mut target.import {
                import.returns = map(&import.returns)?;
            }
            if let Some(owner) = &mut target.owner {
                *owner = map(owner)?;
            }
            for ty in target
                .parameters
                .iter_mut()
                .chain(&mut target.generic_arguments)
            {
                *ty = map(ty)?;
            }
        }
        Ok(())
    }
}

/// Representation is independent of ownership and reference identity.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum Representation {
    #[default]
    Record,
    Runtime,
    Interface,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Field {
    /// Allow checked uninitialized storage when this class field has no default.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub deferred: bool,
    #[serde(default, skip_serializing_if = "Visibility::is_public")]
    pub visibility: Visibility,
    pub name: String,
    pub ty: Type,
}

/// A static field declaration. Storage belongs to a closed type in one runtime context.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct StaticField {
    pub name: String,
    pub ty: Type,
    #[serde(default, skip_serializing_if = "Visibility::is_public")]
    pub visibility: Visibility,
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub readonly: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Function {
    #[serde(skip)]
    pub(crate) native_interface_slot: Option<MemberId>,
    /// Trusted execution-only fallback slot; never accepted from source metadata.
    #[serde(skip)]
    pub(crate) value_default_slot: Option<String>,
    /// Trusted dynamic-invocation adapter. Only its validated callable payload may be read.
    #[serde(skip)]
    pub(crate) projects_callable_binding: bool,
    // Load-local evidence, derived only from the actual open declaration.
    #[serde(skip)]
    pub(crate) identity_descriptor: bool,
    #[serde(skip)]
    pub(crate) jit_declaration: bool,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub origin: Option<crate::metadata_origin::MetadataOrigin>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub sequence_points: Vec<SequencePoint>,
    #[serde(default, skip_serializing_if = "Visibility::is_public")]
    pub visibility: Visibility,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub definition: Option<MemberId>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub custom_attributes: Vec<CustomAttribute>,
    /// Native namespace of an ownerless function. Empty for legacy global functions.
    /// Calls still carry the producer's fully qualified executable name.
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub namespace: String,
    pub name: String,
    #[serde(default)]
    pub owner: Option<Type>,
    #[serde(default)]
    pub instance: bool,
    /// Authoritative dependent method signature; materialization expands a function shape.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub function_type: Option<Type>,
    /// Object type of the boxed interop implementation, cleared after body expansion.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub boxed_arguments: Option<Type>,
    #[serde(default)]
    pub parameters: Vec<Type>,
    /// Optional names aligned with declared parameters (excluding the receiver).
    #[serde(default)]
    pub parameter_names: Vec<Option<String>>,
    /// Caller-supplied defaults; execution still requires the full declared argument list.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub parameter_defaults: Vec<Option<ParameterDefault>>,
    /// Instance argument zero addresses the caller slot rather than containing a value copy.
    #[serde(default)]
    pub receiver_byref: bool,
    /// Narrow the managed instance receiver to readonly access on entry.
    #[serde(default)]
    pub receiver_readonly: bool,
    #[serde(default)]
    pub is_virtual: bool,
    #[serde(default)]
    pub is_override: bool,
    #[serde(default)]
    pub is_abstract: bool,
    /// Explicit interface declarations implemented by this body (MethodImpl analogue).
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub interface_implementations: Vec<FunctionRef>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub generic_parameters: Vec<Option<String>>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub generic_constraints: Vec<GenericConstraint>,
    /// Instantiation carried by resolved bodies, never serialized on a definition.
    #[serde(skip)]
    pub generic_arguments: Vec<Type>,
    /// Declared parameter indices whose slots must be assigned before normal return.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub out_parameters: Vec<usize>,
    /// Output slots assigned on Boolean true; false provides no initialization guarantee.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub out_when_true: Vec<usize>,
    /// Input parameters narrowed to readonly managed-reference capabilities on entry.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub readonly_parameters: Vec<usize>,
    /// CLI-style absence of a return value, distinct from inhabited Void.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub no_result: bool,
    pub returns: Type,
    #[serde(default)]
    pub locals: Vec<Type>,
    #[serde(default)]
    pub local_names: Vec<Option<String>>,
    /// CLR MethodImplAttributes: NoInlining = 8, AggressiveInlining = 256, InternalCall = 4096.
    #[serde(default)]
    pub impl_flags: u16,
    #[serde(default)]
    pub pinvoke: Option<NativeImport>,
    #[serde(default)]
    pub body: Vec<Instruction>,
}

/// A one-based source location for an IL instruction boundary.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SequencePoint {
    pub instruction: usize,
    pub document: String,
    pub line: usize,
    pub column: usize,
}

/// Initial member access levels, independent of type representation and allocation.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Visibility {
    #[default]
    Public,
    Internal,
    Private,
    /// Declaring family access; currently supported for instance constructors only.
    Protected,
}

impl Visibility {
    fn is_public(&self) -> bool {
        *self == Self::Public
    }
}

/// Prototype equivalent of an ImplMap entry; does not imply managed ownership.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct NativeImport {
    pub library: String,
    pub entry_point: String,
    pub calling_convention: CallingConvention,
    /// Explicit, call-scoped input string encoding; absent means no marshalling.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub string_marshalling: Option<NativeStringMarshalling>,
    /// Zero-based parameter overrides; absent entries use the import's string default.
    #[serde(default, skip_serializing_if = "std::collections::BTreeMap::is_empty")]
    pub parameter_marshalling: std::collections::BTreeMap<String, NativeMarshalling>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub return_marshalling: Option<NativeMarshalling>,
    /// Call-scoped, same-thread callable parameters and their independent native ABI.
    #[serde(default, skip_serializing_if = "std::collections::BTreeMap::is_empty")]
    pub callback_parameters: std::collections::BTreeMap<String, NativeAbi>,
    /// ABI of a returned native function pointer, wrapped as a structural Function.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub function_return: Option<Box<NativeAbi>>,
}

/// ABI and conversion contract shared by named imports and address-bound Functions.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct NativeAbi {
    /// Explicit platform C or system ABI.
    pub calling_convention: CallingConvention,
    /// Input string default; parameter overrides take precedence.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub string_marshalling: Option<NativeStringMarshalling>,
    /// Canonical decimal parameter indices mapped to explicit conversions.
    #[serde(default, skip_serializing_if = "std::collections::BTreeMap::is_empty")]
    pub parameter_marshalling: std::collections::BTreeMap<String, NativeMarshalling>,
    /// Result conversion; strings and ownership conversions remain unsupported.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub return_marshalling: Option<NativeMarshalling>,
    /// Call-scoped, same-thread callable parameters and their independent native ABI.
    #[serde(default, skip_serializing_if = "std::collections::BTreeMap::is_empty")]
    pub callback_parameters: std::collections::BTreeMap<String, NativeAbi>,
    /// ABI of a returned native function pointer, wrapped as a structural Function.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub function_return: Option<Box<NativeAbi>>,
}
impl From<&NativeImport> for NativeAbi {
    fn from(import: &NativeImport) -> Self {
        Self {
            calling_convention: import.calling_convention,
            string_marshalling: import.string_marshalling,
            parameter_marshalling: import.parameter_marshalling.clone(),
            return_marshalling: import.return_marshalling,
            callback_parameters: import.callback_parameters.clone(),
            function_return: import.function_return.clone(),
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum NativeMarshalling {
    Utf8,
    Utf16,
    Bool8,
    Bool32,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum NativeStringMarshalling {
    Utf8,
    Utf16,
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize)]
pub enum CallingConvention {
    Cdecl,
    System,
}

pub const INTERNAL_CALL: u16 = 0x1000;
pub const NO_INLINING: u16 = 0x0008;
pub const AGGRESSIVE_INLINING: u16 = 0x0100;
pub const INLINING_FLAGS: u16 = NO_INLINING | AGGRESSIVE_INLINING;

impl Function {
    /// Experimental closed descriptors share one inspectable open instruction sequence.
    pub fn inspected_instructions(&self) -> &[Instruction] {
        if self.identity_descriptor {
            &[Instruction::Arg(0), Instruction::Return]
        } else {
            &self.body
        }
    }

    /// Trusted in-process linker projection. The original source must pass
    /// load-set verification before its open forwarding recipe is detached.
    #[doc(hidden)]
    pub fn detach_jit_recipe(&mut self) -> Option<Vec<Instruction>> {
        let t = Type::MethodTypeParameter(0);
        if self.owner.is_some() || self.instance || self.is_abstract || self.is_virtual
            || self.is_override || self.receiver_byref || self.receiver_readonly
            || self.function_type.is_some() || self.boxed_arguments.is_some()
            || self.pinvoke.is_some() || self.impl_flags != 0 || self.no_result
            || !self.interface_implementations.is_empty() || !self.generic_constraints.is_empty()
            || !self.generic_arguments.is_empty() || !self.out_parameters.is_empty()
            || !self.out_when_true.is_empty() || !self.readonly_parameters.is_empty()
            || !self.locals.is_empty() || self.generic_parameters.len() != 1
            || self.returns != t || self.parameters.len() > 4
            || self.parameters.iter().any(|p| p != &t && p != &Type::Boolean)
            || self.body.is_empty() || self.body.len() > 64
            || !self.body.iter().all(|op| match op {
                Instruction::Arg(i) => *i < self.parameters.len(),
                Instruction::Bool(_) | Instruction::Return => true,
                Instruction::Branch(i) | Instruction::BranchFalse(i) | Instruction::BranchTrue(i) => *i < self.body.len(),
                Instruction::Call(c) => !c.instance && c.import.is_none() && c.owner.is_none()
                    && c.generic_arguments == [Type::MethodTypeParameter(0)]
                    && c.parameters.iter().all(|p| p == &t || p == &Type::Boolean),
                _ => false,
            })
        {
            return None;
        }
        self.jit_declaration = true;
        Some(std::mem::take(&mut self.body))
    }

    #[doc(hidden)]
    pub fn is_jit_declaration(&self) -> bool { self.jit_declaration }

    #[doc(hidden)]
    pub fn with_jit_body(&self, body: Vec<Instruction>) -> Self {
        assert!(self.jit_declaration && self.body.is_empty() && !body.is_empty());
        let mut f = self.clone();
        f.jit_declaration = false;
        f.body = body;
        f
    }

    pub fn is_identity_descriptor(&self) -> bool {
        self.identity_descriptor
    }

    pub fn try_describe_identity(&mut self) -> bool {
        if self.owner.is_some() || self.instance || self.function_type.is_some()
            || self.boxed_arguments.is_some() || self.pinvoke.is_some()
            || self.impl_flags != 0 || self.no_result || self.is_abstract
            || self.receiver_byref || self.receiver_readonly
            || !self.generic_constraints.is_empty() || !self.generic_arguments.is_empty()
            || !self.out_parameters.is_empty() || !self.out_when_true.is_empty()
            || !self.readonly_parameters.is_empty() || !self.interface_implementations.is_empty()
            || !self.locals.is_empty() || self.generic_parameters.len() != 1
            || self.parameters != [Type::MethodTypeParameter(0)]
            || self.returns != Type::MethodTypeParameter(0)
            || !matches!(self.body.as_slice(), [Instruction::Arg(0), Instruction::Return])
        {
            return false;
        }
        self.body = Vec::new();
        self.identity_descriptor = true;
        true
    }

    pub fn materialize_identity_body(&mut self) {
        if self.identity_descriptor {
            self.body = self.inspected_instructions().to_vec();
            self.identity_descriptor = false;
        }
    }

    fn validate_function_shape(&self) -> Result<(), crate::Fault> {
        match &self.function_type {
            Some(Type::Function(shape)) => shape.validate(),
            Some(Type::TypeParameter(_) | Type::MethodTypeParameter(_)) | None => Ok(()),
            Some(_) => Err(crate::Fault::new(
                "method function type must be a function or function-constrained parameter",
            )),
        }
    }

    /// Resolve a dependent signature after generic substitution, preserving open references.
    pub fn materialize_function_signature(&mut self) -> Result<(), crate::Fault> {
        self.validate_function_shape()?;
        if let Some(Type::Function(shape)) = &self.function_type {
            self.parameters = shape.parameters.clone();
            self.returns = shape.returns.clone();
            self.no_result = shape.no_result;
            self.out_parameters = shape.out_parameters.clone();
            self.out_when_true = shape.out_when_true.clone();
            self.readonly_parameters.clear();
            self.parameter_names.clear();
        }
        Ok(())
    }

    pub fn argument_types(&self) -> Vec<Type> {
        let mut types = Vec::new();
        if let (true, Some(owner)) = (self.instance, &self.owner) {
            types.push(if self.receiver_byref {
                Type::ByRef(Box::new(owner.clone()))
            } else {
                owner.clone()
            });
        }
        types.extend(self.parameters.iter().enumerate().map(|(index, ty)| {
            if self.readonly_parameters.contains(&index) {
                if let Type::ByRef(target) = ty {
                    return Type::ReadOnlyByRef(target.clone());
                }
            }
            ty.clone()
        }));
        if self.receiver_readonly {
            if let Some(Type::ByRef(target)) = types.first() {
                types[0] = Type::ReadOnlyByRef(target.clone());
            }
        }
        types
    }

    pub fn is_internal_call(&self) -> bool {
        self.impl_flags == INTERNAL_CALL
    }
}

/// Exact external nongeneric global or nominal callable scope and expected result signature.
/// Nominal members retain their owner on FunctionRef and use an empty namespace.
/// Assembly identity is required separately by the containing module's references.
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct FunctionImport {
    /// Explicit result shape. Absent only in legacy imports, where Void meant no result.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub no_result: Option<bool>,
    pub module: String,
    pub revision: String,
    pub namespace: String,
    pub returns: Type,
}

/// A call identifies an overload by name and ordered parameter types.
/// Return types remain on definitions and cannot distinguish overloads.
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct FunctionRef {
    /// Symbolic external nongeneric call contract, resolved before native relocation.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub import: Option<FunctionImport>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub definition: Option<MemberId>,
    pub name: String,
    #[serde(default)]
    pub owner: Option<Type>,
    #[serde(default)]
    pub instance: bool,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub generic_arguments: Vec<Type>,
    pub parameters: Vec<Type>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(tag = "op", content = "arg", deny_unknown_fields)]
pub enum Instruction {
    #[serde(rename = "unaligned.")]
    Unaligned(u8),
    #[serde(rename = "ldc.i4")]
    Int(i32),
    #[serde(rename = "ldc.i8")]
    Int64(i64),
    #[serde(rename = "conv.ovf.i1")]
    CheckedInt8,
    #[serde(rename = "conv.ovf.u1")]
    CheckedUInt8,
    #[serde(rename = "conv.ovf.i2")]
    CheckedInt16,
    #[serde(rename = "conv.ovf.u2")]
    CheckedUInt16,
    #[serde(rename = "conv.ovf.i4")]
    CheckedInt32,
    #[serde(rename = "conv.ovf.u4")]
    CheckedUInt32,
    #[serde(rename = "conv.ovf.i8")]
    CheckedInt64,
    #[serde(rename = "conv.ovf.u8")]
    CheckedUInt64,
    #[serde(rename = "conv.ovf.i")]
    CheckedNativeInt,
    #[serde(rename = "conv.ovf.u")]
    CheckedNativeUInt,
    #[serde(rename = "conv.ovf.i1.un")]
    CheckedInt8Unsigned,
    #[serde(rename = "conv.ovf.u1.un")]
    CheckedUInt8Unsigned,
    #[serde(rename = "conv.ovf.i2.un")]
    CheckedInt16Unsigned,
    #[serde(rename = "conv.ovf.u2.un")]
    CheckedUInt16Unsigned,
    #[serde(rename = "conv.ovf.i4.un")]
    CheckedInt32Unsigned,
    #[serde(rename = "conv.ovf.u4.un")]
    CheckedUInt32Unsigned,
    #[serde(rename = "conv.ovf.i8.un")]
    CheckedInt64Unsigned,
    #[serde(rename = "conv.ovf.u8.un")]
    CheckedUInt64Unsigned,
    #[serde(rename = "conv.ovf.i.un")]
    CheckedNativeIntUnsigned,
    #[serde(rename = "conv.ovf.u.un")]
    CheckedNativeUIntUnsigned,
    #[serde(rename = "conv.i1")]
    ConvertInt8,
    #[serde(rename = "conv.u1")]
    ConvertUInt8,
    #[serde(rename = "conv.i2")]
    ConvertInt16,
    #[serde(rename = "conv.u2")]
    ConvertUInt16,
    #[serde(rename = "conv.u4")]
    ConvertUInt32,
    #[serde(rename = "conv.i8")]
    ConvertInt64,
    #[serde(rename = "conv.u8")]
    ConvertUInt64,
    #[serde(rename = "ldind.i1")]
    LoadIndirectInt8,
    #[serde(rename = "ldind.u1")]
    LoadIndirectUInt8,
    #[serde(rename = "ldind.i2")]
    LoadIndirectInt16,
    #[serde(rename = "ldind.u2")]
    LoadIndirectUInt16,
    #[serde(rename = "ldind.u4")]
    LoadIndirectUInt32,
    #[serde(rename = "ldind.i8")]
    LoadIndirectInt64,
    #[serde(rename = "ldind.i")]
    LoadIndirectNative,
    #[serde(rename = "stind.i1")]
    StoreIndirectInt8,
    #[serde(rename = "stind.i2")]
    StoreIndirectInt16,
    #[serde(rename = "stind.i8")]
    StoreIndirectInt64,
    #[serde(rename = "stind.i")]
    StoreIndirectNative,
    #[serde(rename = "ldc.r4")]
    Float32 { bits: u32 },
    #[serde(rename = "ldc.r8")]
    Float64 { bits: u64 },
    #[serde(rename = "conv.r4")]
    ConvertFloat32,
    #[serde(rename = "conv.r8")]
    ConvertFloat64,
    #[serde(rename = "conv.r.un")]
    ConvertFloatUnsigned,
    #[serde(rename = "ckfinite")]
    CheckFinite,
    #[serde(rename = "ldind.r4")]
    LoadIndirectFloat32,
    #[serde(rename = "ldind.r8")]
    LoadIndirectFloat64,
    #[serde(rename = "stind.r4")]
    StoreIndirectFloat32,
    #[serde(rename = "stind.r8")]
    StoreIndirectFloat64,
    #[serde(rename = "ldc.bool")]
    Bool(bool),
    #[serde(rename = "ldstr")]
    String(String),
    #[serde(rename = "ldvoid")]
    Void,
    #[serde(rename = "ldloca")]
    LocalAddress(usize),
    #[serde(rename = "ldarga")]
    ArgumentAddress(usize),
    /// Borrow a value slot or load its existing managed reference, without nesting references.
    #[serde(rename = "ldreceiver")]
    Receiver {
        argument: bool,
        index: usize,
        readonly_value: bool,
    },
    #[serde(rename = "ldarg")]
    Arg(usize),
    #[serde(rename = "starg")]
    StoreArg(usize),
    #[serde(rename = "ldloc")]
    Load(usize),
    #[serde(rename = "stloc")]
    Store(usize),
    #[serde(rename = "local.reset")]
    ResetLocal(usize),
    #[serde(rename = "dup")]
    Dup,
    #[serde(rename = "pop")]
    Pop,
    #[serde(rename = "and")]
    BitAnd,
    #[serde(rename = "or")]
    BitOr,
    #[serde(rename = "xor")]
    BitXor,
    #[serde(rename = "not")]
    BitNot,
    #[serde(rename = "neg")]
    Negate,
    #[serde(rename = "shl")]
    ShiftLeft,
    #[serde(rename = "shr")]
    ShiftRight,
    #[serde(rename = "shr.un")]
    ShiftRightUnsigned,
    #[serde(rename = "rem")]
    Remainder,
    #[serde(rename = "rem.un")]
    RemainderUnsigned,
    #[serde(rename = "add")]
    Add,
    #[serde(rename = "sub")]
    Sub,
    #[serde(rename = "mul")]
    Mul,
    #[serde(rename = "add.ovf")]
    AddChecked,
    #[serde(rename = "sub.ovf")]
    SubChecked,
    #[serde(rename = "mul.ovf")]
    MulChecked,
    #[serde(rename = "div")]
    Divide,
    #[serde(rename = "add.ovf.un")]
    AddCheckedUnsigned,
    #[serde(rename = "sub.ovf.un")]
    SubCheckedUnsigned,
    #[serde(rename = "mul.ovf.un")]
    MulCheckedUnsigned,
    #[serde(rename = "div.un")]
    DivideUnsigned,
    #[serde(rename = "clt.un")]
    LessUnsigned,
    #[serde(rename = "conv.i")]
    ConvertNativeInt,
    #[serde(rename = "conv.u")]
    ConvertNativeUInt,
    #[serde(rename = "conv.i4")]
    ConvertInt32,
    #[serde(rename = "ptr.fromint")]
    PointerFromInt(Type),
    #[serde(rename = "ceq")]
    Equal,
    #[serde(rename = "cgt")]
    Greater,
    #[serde(rename = "cgt.un")]
    GreaterUnsigned,
    #[serde(rename = "clt")]
    Less,
    #[serde(rename = "br")]
    Branch(usize),
    #[serde(rename = "brtrue")]
    BranchTrue(usize),
    #[serde(rename = "brfalse")]
    BranchFalse(usize),
    #[serde(rename = "beq")]
    BranchEqual(usize),
    #[serde(rename = "bne.un")]
    BranchNotEqual(usize),
    #[serde(rename = "bgt")]
    BranchGreater(usize),
    #[serde(rename = "bgt.un")]
    BranchGreaterUnsigned(usize),
    #[serde(rename = "blt")]
    BranchLess(usize),
    #[serde(rename = "blt.un")]
    BranchLessUnsigned(usize),
    #[serde(rename = "bge")]
    BranchGreaterEqual(usize),
    #[serde(rename = "bge.un")]
    BranchGreaterEqualUnsigned(usize),
    #[serde(rename = "ble")]
    BranchLessEqual(usize),
    #[serde(rename = "ble.un")]
    BranchLessEqualUnsigned(usize),
    #[serde(rename = "switch")]
    Switch(Vec<usize>),
    #[serde(rename = "call")]
    Call(FunctionRef),
    #[serde(rename = "function.bind.native")]
    BindNativeFunction { function_type: Type, abi: NativeAbi },
    #[serde(rename = "function.bind")]
    BindFunction {
        #[serde(rename = "function_type")]
        function_type: Type,
        target: FunctionRef,
    },
    #[serde(rename = "newobj.ctor")]
    Construct(FunctionRef),
    #[serde(rename = "value.pack")]
    PackValue(Type),
    /// Fixed-length managed heap array with supported default initialization.
    #[serde(rename = "array.alloc")]
    AllocateArray(Type),
    /// Internal capacity allocation with checked unreadable slots and ordinary array identity.
    #[serde(rename = "array.reserve")]
    ReserveArray(Type),
    #[serde(rename = "newarr")]
    NewArray(Type),
    /// Legacy heap allocation returning a managed byref to an owned array.
    #[serde(rename = "array.new")]
    NewValueArray(Type),
    #[serde(rename = "array.create")]
    CreateArray(Type),
    #[serde(rename = "ldlen")]
    ArrayLength,
    #[serde(rename = "ldelem")]
    ArrayElement(Type),
    #[serde(rename = "stelem")]
    StoreArrayElement(Type),
    #[serde(rename = "ldelema")]
    ArrayAddress(Type),
    /// CLI-shaped type-token acquisition; method and field tokens are not supported.
    #[serde(rename = "ldtoken")]
    LoadTypeToken(Type),
    /// Private compiler IR: indexes an authenticated, nonserialized descriptor table.
    #[serde(rename = "$metadata.token")]
    LoadMetadataToken(u32),
    #[serde(rename = "ref.type")]
    ReferenceType,
    #[serde(rename = "castclass")]
    CastClass(Type),
    /// CLI type test: return a compatible reference (a box for value targets), or null.
    #[serde(rename = "isinst")]
    IsInstance(Type),
    #[serde(rename = "ref.isnull")]
    ReferenceIsNull,
    /// Copy a value into a managed object allocation (CLI box).
    #[serde(rename = "box")]
    BoxValue(Type),
    /// Copy an exact boxed value payload; never expose an interior reference.
    #[serde(rename = "unbox.any")]
    UnboxAny(Type),
    #[serde(rename = "ref.eq")]
    ReferenceEqual,
    #[serde(rename = "interface.borrow")]
    BorrowInterface(Type),
    #[serde(rename = "callvirt")]
    CallVirtual(FunctionRef),
    /// Dispatch an interface contract with an explicit, statically known Self.
    #[serde(rename = "callself")]
    CallSelf {
        /// Adapt a managed receiver slot to the concrete implementation without boxing.
        #[serde(default)]
        borrowed: bool,
        self_type: Type,
        target: FunctionRef,
    },
    #[serde(rename = "value.is")]
    IsValue(Type),
    #[serde(rename = "value.unpack")]
    UnpackValue(Type),
    #[serde(rename = "ret")]
    Return,
    #[serde(rename = "newobj")]
    New(#[serde(with = "construction_type")] Type),
    #[serde(rename = "ldsfld")]
    StaticField { owner: Type, index: usize },
    #[serde(rename = "stsfld")]
    SetStaticField { owner: Type, index: usize },
    #[serde(rename = "ldfld")]
    Field(usize),
    #[serde(rename = "stfld")]
    SetField(usize),
    #[serde(rename = "sizeof")]
    SizeOf(Type),
    #[serde(rename = "alignof")]
    AlignOf(Type),
    #[serde(rename = "heap.alloc")]
    Allocate(Type),
    #[serde(rename = "localloc")]
    AllocateLocal,
    #[serde(rename = "heap.free")]
    Free,
    #[serde(rename = "ptr.null")]
    NullPointer(Type),
    #[serde(rename = "ptr.cast")]
    PointerCast(Type),
    #[serde(rename = "ptr.add")]
    PointerAdd,
    #[serde(rename = "ldflda")]
    FieldAddress(usize),
    #[serde(rename = "ldobj")]
    LoadObject(Type),
    #[serde(rename = "stobj")]
    StoreObject(Type),
    #[serde(rename = "cpobj")]
    CopyObject(Type),
    #[serde(rename = "initobj")]
    InitializeObject(Type),
    #[serde(rename = "cpblk")]
    CopyBlock,
    #[serde(rename = "initblk")]
    InitializeBlock,
    #[serde(rename = "ldind.i4")]
    LoadIndirectInt32,
    #[serde(rename = "stind.i4")]
    StoreIndirectInt32,
    #[serde(rename = "heap.new")]
    HeapNew,
    #[serde(rename = "fault")]
    Fault(String),
}

impl Module {
    /// Run a read-only metadata phase with temporary lookup indexes on this thread.
    /// Successful transitive interface views may also be reused within this scope.
    ///
    /// Lookups retain their usual identity, arity and ordering rules. Nested phases
    /// for this module reuse the index; another module temporarily replaces it.
    /// The index is released when the outer phase returns or unwinds, so mutation
    /// between phases cannot leave stale rows. The operation must not move work to
    /// another thread expecting to share this scope.
    ///
    /// This is a Rust compiler/runtime integration facility, not a managed API.
    pub fn with_metadata_lookups<R>(&self, operation: impl FnOnce(&Self) -> R) -> R {
        crate::runtime_lookup::with_module(self, || operation(self))
    }

    pub fn is_reference_type(&self, ty: &Type) -> bool {
        matches!(ty, Type::ArrayRef(_) | Type::Function(_))
            || self
                .type_definition(ty)
                .is_some_and(|definition| definition.is_reference_type)
    }

    /// Reference storage defaults, including intrinsic String and nominal interface views.
    /// String retains its intrinsic payload and receiver ABI rather than a record layout.
    pub fn is_object_reference_type(&self, ty: &Type) -> bool {
        matches!(ty, Type::String | Type::Union(_) | Type::Intersection(_))
            || self.is_reference_type(ty)
            || self
                .type_definition(ty)
                .is_some_and(|d| d.representation == Representation::Interface)
    }

    /// Implicit ordinary-reference upcast; byrefs and array covariance are excluded.
    pub(crate) fn reference_assignable(&self, source: &Type, target: &Type) -> bool {
        if crate::compositions::is_compound(source) || crate::compositions::is_compound(target) {
            return self.is_object_reference_type(source)
                && crate::compositions::assignable(self, source, target);
        }
        self.is_object_reference_type(source)
            && ((self.array_nominal(source).as_ref() == Some(target))
                || (*target == Type::from_name("System.Object") && self.is_reference_type(target))
                || (self.is_reference_type(source)
                    && self.is_reference_type(target)
                    && crate::inheritance::require_base(self, source, target).is_ok())
                || (self
                    .type_definition(target)
                    .is_some_and(|d| d.representation == Representation::Interface)
                    && crate::interfaces::ensure_reference_implementation(self, source, target)
                        .is_ok()))
    }

    pub(crate) fn array_backing(&self) -> Option<&TypeDef> {
        let id = self
            .assemblies
            .iter()
            .find_map(|a| a.array_backing.as_ref())?;
        if let Some(row) = crate::runtime_lookup::definition_row(self, id) {
            return row.map(|row| &self.types[row]);
        }
        self.types
            .iter()
            .find(|t| t.definition.as_ref() == Some(id))
    }

    pub(crate) fn array_nominal(&self, ty: &Type) -> Option<Type> {
        let Type::ArrayRef(element) = ty else {
            return None;
        };
        Some(Type::Constructed {
            definition: self.array_backing()?.name.clone(),
            arguments: vec![(**element).clone()],
        })
    }

    /// Recognize the native core's bottom type after scoped type names have been linked.
    pub fn is_core_never(&self, ty: &Type) -> bool {
        matches!(ty, Type::Named(_))
            && self
                .type_definition(ty)
                .and_then(|definition| definition.origin.as_ref())
                .is_some_and(|origin| {
                    origin.name == "System.Never"
                        && self.assemblies.iter().any(|assembly| {
                            assembly.full_name == origin.assembly && assembly.name == "System.Runtime"
                        })
                })
    }

    pub fn type_definition(&self, ty: &Type) -> Option<&TypeDef> {
        if matches!(ty, Type::ArrayRef(_)) {
            if let Some(backing) = self.array_backing() {
                return Some(backing);
            }
        }
        let name = ty.definition_name()?;
        let arity = match ty {
            Type::Constructed { arguments, .. } => arguments.len(),
            Type::ArrayRef(_) => 1,
            _ => 0,
        };
        let matches = |def: &&TypeDef| {
            def.name == name
                && def.generic_parameters.len() == arity
                && (!matches!(ty, Type::ArrayRef(_)) || def.is_reference_type)
        };
        if let Some(indexes) = crate::runtime_lookup::types(self, name) {
            indexes
                .iter()
                .map(|&index| &self.types[index])
                .find(matches)
        } else {
            self.types.iter().find(matches)
        }
    }

    /// A property on a validated nongeneric owner can contain a constructed
    /// value record. The adapter boxes/unboxes the complete property type.
    pub fn is_boxable_record_property(&self, ty: &Type) -> bool {
        self.type_definition(ty).is_some_and(|definition| {
            !definition.is_reference_type
                && definition.representation == Representation::Record
                && (definition.generic_parameters.is_empty()
                    || matches!(ty, Type::Constructed { .. }))
        })
    }

    /// Enumerate ordinary nested definitions owned by a type definition.
    /// Ownership is resolved by definition identity, never by name prefixes.
    pub fn nested_type_definitions(&self, owner: &TypeDefId) -> Vec<&TypeDef> {
        self.types
            .iter()
            .filter(|definition| definition.declaring_type.as_ref() == Some(owner))
            .collect()
    }
}

// Textual neoIL/legacy frontend grammar only; native metadata names are descriptive Unicode.
pub(crate) fn valid_source_slot_name(name: &str) -> bool {
    let mut chars = name.chars();
    chars
        .next()
        .is_some_and(|c| c.is_ascii_alphabetic() || c == '_')
        && chars.all(|c| c.is_ascii_alphanumeric() || c == '_')
}

pub(crate) fn validate_slot_names(
    names: &[Option<String>],
    count: usize,
    reserve_this: bool,
) -> Result<(), crate::Fault> {
    if !names.is_empty() && names.len() != count {
        return Err(crate::Fault::new(
            "slot names must align with their type signatures",
        ));
    }
    let mut seen = std::collections::HashSet::new();
    for name in names.iter().flatten() {
        if !crate::metadata_origin::text(name)
            || (reserve_this && name == "this")
            || !seen.insert(name)
        {
            return Err(crate::Fault::new(format!(
                "invalid, duplicate or reserved slot name {name:?}"
            )));
        }
    }
    Ok(())
}

impl Instruction {
    pub(crate) fn accepts_unaligned(&self) -> bool {
        matches!(
            self,
            Self::LoadObject(_)
                | Self::StoreObject(_)
                | Self::LoadIndirectInt8
                | Self::LoadIndirectUInt8
                | Self::LoadIndirectInt16
                | Self::LoadIndirectUInt16
                | Self::LoadIndirectInt32
                | Self::LoadIndirectUInt32
                | Self::LoadIndirectInt64
                | Self::LoadIndirectNative
                | Self::LoadIndirectFloat32
                | Self::LoadIndirectFloat64
                | Self::StoreIndirectInt8
                | Self::StoreIndirectInt16
                | Self::StoreIndirectInt32
                | Self::StoreIndirectInt64
                | Self::StoreIndirectNative
                | Self::StoreIndirectFloat32
                | Self::StoreIndirectFloat64
                | Self::CopyBlock
                | Self::InitializeBlock
        )
    }
}

impl Type {
    /// Resolve a known function result, retaining open operands for later substitution.
    pub fn function_return(function: Type) -> Result<Type, crate::Fault> {
        match function {
            Type::Function(shape) => Ok(shape.returns.clone()),
            operand @ (Type::TypeParameter(_) | Type::MethodTypeParameter(_)) => {
                Ok(Type::FunctionReturn(Box::new(operand)))
            }
            _ => Err(crate::Fault::new(
                "return-type projection requires a function type",
            )),
        }
    }

    pub fn substitute_type_parameters(&self, arguments: &[Type]) -> Result<Type, crate::Fault> {
        self.substitute_parameters(Some(arguments), None)
    }
    pub fn substitute_method_parameters(&self, arguments: &[Type]) -> Result<Type, crate::Fault> {
        self.substitute_parameters(None, Some(arguments))
    }
    pub fn substitute_self(&self, implementing_type: &Type) -> Result<Type, crate::Fault> {
        self.substitute_with_self(None, None, Some(implementing_type))
    }

    pub fn contains_self(&self) -> bool {
        match self {
            Self::SelfType => true,
            Self::Tuple(parts) => parts.iter().any(Self::contains_self),
            Self::Union(parts) | Self::Intersection(parts) => parts.iter().any(Self::contains_self),
            Self::Constructed { arguments, .. } | Self::Scoped { arguments, .. } => {
                arguments.iter().any(Self::contains_self)
            }
            Self::Function(shape) => {
                shape.parameters.iter().any(Self::contains_self) || shape.returns.contains_self()
            }
            Self::FunctionReturn(t)
            | Self::ByRef(t)
            | Self::ReadOnlyByRef(t)
            | Self::Array(t)
            | Self::ArrayRef(t)
            | Self::Ptr(t)
            | Self::InterfaceRef(t) => t.contains_self(),
            _ => false,
        }
    }

    pub(crate) fn substitute_parameters(
        &self,
        types: Option<&[Type]>,
        methods: Option<&[Type]>,
    ) -> Result<Type, crate::Fault> {
        self.substitute_with_self(types, methods, None)
    }

    fn substitute_with_self(
        &self,
        types: Option<&[Type]>,
        methods: Option<&[Type]>,
        implementing_type: Option<&Type>,
    ) -> Result<Type, crate::Fault> {
        fn substitute(
            ty: &Type,
            types: Option<&[Type]>,
            methods: Option<&[Type]>,
            implementing_type: Option<&Type>,
            depth: usize,
        ) -> Result<Type, crate::Fault> {
            if depth > 32 {
                return Err(crate::Fault::new("type substitution nesting exceeds 32"));
            }
            let nested = |ty: &Type| substitute(ty, types, methods, implementing_type, depth + 1);
            Ok(match ty {
                Type::Tuple(parts) => Type::Tuple(parts.map_types(nested)?),
                Type::Union(parts) => {
                    Type::Union(parts.iter().map(nested).collect::<Result<_, _>>()?)
                }
                Type::Intersection(parts) => {
                    Type::Intersection(parts.iter().map(nested).collect::<Result<_, _>>()?)
                }
                Type::SelfType if implementing_type.is_some() => implementing_type.unwrap().clone(),
                Type::Function(shape) => Type::Function(Box::new(shape.map_types(nested)?)),
                Type::FunctionReturn(function) => Type::function_return(nested(function)?)?,
                Type::TypeParameter(index) if types.is_some() => types
                    .unwrap()
                    .get(*index as usize)
                    .cloned()
                    .ok_or_else(|| crate::Fault::new("type parameter index outside arguments"))?,
                Type::MethodTypeParameter(index) if methods.is_some() => methods
                    .unwrap()
                    .get(*index as usize)
                    .cloned()
                    .ok_or_else(|| crate::Fault::new("method parameter index outside arguments"))?,
                Type::Constructed {
                    definition,
                    arguments: types,
                } => Type::Constructed {
                    definition: definition.clone(),
                    arguments: types.iter().map(nested).collect::<Result<_, _>>()?,
                },
                Type::Scoped {
                    module,
                    name,
                    arguments: types,
                } => Type::Scoped {
                    module: module.clone(),
                    name: name.clone(),
                    arguments: types.iter().map(nested).collect::<Result<_, _>>()?,
                },
                Type::ByRef(t) => Type::ByRef(Box::new(nested(t)?)),
                Type::ReadOnlyByRef(t) => Type::ReadOnlyByRef(Box::new(nested(t)?)),
                Type::Array(t) => Type::Array(Box::new(nested(t)?)),
                Type::ArrayRef(t) => Type::ArrayRef(Box::new(nested(t)?)),
                Type::Ptr(t) => Type::Ptr(Box::new(nested(t)?)),
                Type::InterfaceRef(t) => Type::InterfaceRef(Box::new(nested(t)?)),
                other => other.clone(),
            })
        }
        substitute(self, types, methods, implementing_type, 0)
    }
}

impl Module {
    /// Resolve closed record field signatures without allocating a runtime value.
    pub fn instantiated_fields(&self, ty: &Type) -> Result<Vec<Field>, crate::Fault> {
        crate::vm::record_fields(self, ty, 0)
    }
}

// Preserve the prototype's non-generic newobj string operand on disk, while
// constructed operands use the same structural signatures as other instructions.
mod construction_type {
    use super::Type;
    use serde::{Deserialize, Deserializer, Serialize, Serializer};

    pub fn serialize<S: Serializer>(ty: &Type, serializer: S) -> Result<S::Ok, S::Error> {
        match ty {
            Type::Named(name) => name.serialize(serializer),
            _ => ty.serialize(serializer),
        }
    }

    pub fn deserialize<'de, D: Deserializer<'de>>(deserializer: D) -> Result<Type, D::Error> {
        #[derive(Deserialize)]
        #[serde(untagged)]
        enum Operand {
            Signature(Type),
            LegacyName(String),
        }
        Ok(match Operand::deserialize(deserializer)? {
            Operand::Signature(ty) => ty,
            Operand::LegacyName(name) => Type::from_name(&name),
        })
    }
}

// A single ordered inventory for rewriting and visiting. The optional `mut`
// changes only how the operand is borrowed. Both callers propagate the first error.
macro_rules! reference_operands {
    ($target:ident, $operand:ident $(, $mutable:ident)?) => {{
        if let Some(import) = & $($mutable)? $target.import {
            $operand(& $($mutable)? import.returns, false)?;
        }
        if let Some(owner) = & $($mutable)? $target.owner {
            $operand(owner, false)?;
        }
        for ty in & $($mutable)? $target.parameters {
            $operand(ty, false)?;
        }
        for ty in & $($mutable)? $target.generic_arguments {
            $operand(ty, false)?;
        }
    }};
}

macro_rules! function_operands {
    ($f:ident, $operand:ident, $signature:ident $(, $mutable:ident)?) => {{
        if let Some(owner) = & $($mutable)? $f.owner {
            $operand(owner, false)?;
        }
        if let Some(shape) = & $($mutable)? $f.function_type {
            $operand(shape, false)?;
        }
        if let Some(object) = & $($mutable)? $f.boxed_arguments {
            $operand(object, false)?;
        }
        for ty in & $($mutable)? $f.parameters {
            $operand(ty, false)?;
        }
        for ty in & $($mutable)? $f.locals {
            $operand(ty, false)?;
        }
        $operand(& $($mutable)? $f.returns, false)?;
        $f.$signature()?;
        for constraint in & $($mutable)? $f.generic_constraints {
            if let ConstraintKind::TypeBound(ty) = & $($mutable)? constraint.kind {
                $operand(ty, false)?;
            }
        }
        for target in & $($mutable)? $f.interface_implementations {
            reference_operands!(target, $operand $(, $mutable)?);
        }
        for op in & $($mutable)? $f.body {
            match op {
                Instruction::LoadTypeToken(ty) => $operand(ty, true)?,
                Instruction::StaticField { owner, .. } | Instruction::SetStaticField { owner, .. } =>
                    $operand(owner, false)?,
                Instruction::BindNativeFunction { function_type, .. } => $operand(function_type, false)?,
                Instruction::BindFunction { function_type, target } => {
                    $operand(function_type, false)?;
                    reference_operands!(target, $operand $(, $mutable)?);
                }
                Instruction::CallSelf { self_type, target, .. } => {
                    $operand(self_type, false)?;
                    reference_operands!(target, $operand $(, $mutable)?);
                }
                Instruction::Call(target) | Instruction::CallVirtual(target) | Instruction::Construct(target) =>
                    reference_operands!(target, $operand $(, $mutable)?),
                Instruction::New(ty)
                | Instruction::ReserveArray(ty)
                | Instruction::AllocateArray(ty)
                | Instruction::NewArray(ty)
                | Instruction::NewValueArray(ty)
                | Instruction::CreateArray(ty)
                | Instruction::ArrayElement(ty)
                | Instruction::StoreArrayElement(ty)
                | Instruction::ArrayAddress(ty)
                | Instruction::BoxValue(ty)
                | Instruction::UnboxAny(ty)
                | Instruction::CastClass(ty)
                | Instruction::IsInstance(ty)
                | Instruction::BorrowInterface(ty)
                | Instruction::PackValue(ty)
                | Instruction::IsValue(ty)
                | Instruction::UnpackValue(ty)
                | Instruction::SizeOf(ty)
                | Instruction::AlignOf(ty)
                | Instruction::Allocate(ty)
                | Instruction::LoadObject(ty)
                | Instruction::StoreObject(ty)
                | Instruction::CopyObject(ty)
                | Instruction::InitializeObject(ty)
                | Instruction::NullPointer(ty)
                | Instruction::PointerCast(ty)
                | Instruction::PointerFromInt(ty) => $operand(ty, false)?,
                _ => (),
            }
        }
    }};
}

impl Function {
    /// Transform every signature in a method, including instruction operands.
    pub(crate) fn map_types(
        &self,
        mut map: impl FnMut(&Type) -> Result<Type, crate::Fault>,
    ) -> Result<Self, crate::Fault> {
        self.map_type_uses(|ty, _| map(ty))
    }

    /// Transform signatures while distinguishing descriptive ldtoken operands.
    pub(crate) fn map_type_uses(
        &self,
        mut map: impl FnMut(&Type, bool) -> Result<Type, crate::Fault>,
    ) -> Result<Self, crate::Fault> {
        #[cfg(all(feature = "experimental-framework-facts", target_os = "macos"))]
        let mut result = crate::framework_facts::clone_for_mapping(self);
        #[cfg(not(all(feature = "experimental-framework-facts", target_os = "macos")))]
        let mut result = self.clone();
        let mut operand = |ty: &mut Type, token| -> Result<(), crate::Fault> {
            *ty = map(ty, token)?;
            Ok(())
        };
        function_operands!(result, operand, materialize_function_signature, mut);
        Ok(result)
    }

    /// Inspect the same operands in mapping order. The flag identifies an ldtoken operand.
    pub(crate) fn visit_type_uses(
        &self,
        mut operand: impl FnMut(&Type, bool) -> Result<(), crate::Fault>,
    ) -> Result<(), crate::Fault> {
        function_operands!(self, operand, validate_function_shape);
        Ok(())
    }
}

/// Bounded custom attribute data. The constructor is metadata,
/// not an instruction to execute when loading the annotated definition.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct CustomAttribute {
    pub constructor: FunctionRef,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub arguments: Vec<AttributeArgument>,
    /// Named assignments are descriptive metadata and never execute during inspection.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub named_arguments: Vec<CustomAttributeNamedArgument>,
    /// None annotates the enclosing definition; otherwise a source metadata token.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub target_token: Option<u32>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct CustomAttributeNamedArgument {
    pub name: String,
    pub is_field: bool,
    pub value: AttributeArgument,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum AttributeArgument {
    /// A type identity, never a serialized name to load or execute.
    Type(Type),
    String(Option<String>),
    Int32(i32),
    Boolean(bool),
}

/// Module-local function-definition row, not a durable identifier across rebuilds.
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct MemberId {
    pub module: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub revision: Option<String>,
    pub index: u32,
}

/// Module-local type-definition row; separate from the function-definition table.
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct TypeDefId {
    pub module: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub revision: Option<String>,
    pub index: u32,
}

impl Module {
    pub(crate) fn normalize_definition_ids(&mut self) -> Result<(), crate::Fault> {
        self.friend_access = Default::default();
        if self.assemblies.is_empty() {
            let identity = if self.name == "System" {
                "System.Runtime"
            } else {
                &self.name
            };
            self.assemblies
                .push(crate::metadata_origin::AssemblyMetadata {
                    module_custom_attributes: Default::default(),
                    custom_attributes: vec![],
                    declaration_modules: None,
                    value_type_references: vec![],
                    native_module_bindings: vec![],
                    native_type_bindings: vec![],
                    array_backing: None,
                    constants: vec![],
                    name: identity.to_owned(),
                    full_name: identity.to_owned(),
                    modules: vec![self.name.clone()],
                    references: if self.name == "System" {
                        vec![]
                    } else {
                        self.references.as_ref().map_or_else(
                            || vec!["System.Runtime".into()],
                            |refs| {
                                refs.iter()
                                    .map(|r| {
                                        if r.name() == "System" {
                                            "System.Runtime".into()
                                        } else {
                                            r.name().to_owned()
                                        }
                                    })
                                    .collect()
                            },
                        )
                    },
                });
        }

        if self
            .revision
            .as_ref()
            .is_some_and(|revision| !valid_revision(revision))
        {
            return Err(crate::Fault::new("invalid module revision"));
        }
        for (index, definition) in self.types.iter_mut().enumerate() {
            let identity = TypeDefId {
                module: self.name.clone(),
                revision: self.revision.clone(),
                index: u32::try_from(index)
                    .map_err(|_| crate::Fault::new("too many type definitions"))?,
            };
            if definition
                .definition
                .as_ref()
                .is_some_and(|existing| existing != &identity)
            {
                return Err(crate::Fault::new("noncanonical type definition identity"));
            }
            definition.definition = Some(identity);
        }
        for (index, function) in self.functions.iter_mut().enumerate() {
            let identity = MemberId {
                module: self.name.clone(),
                revision: self.revision.clone(),
                index: u32::try_from(index)
                    .map_err(|_| crate::Fault::new("too many function definitions"))?,
            };
            if function
                .definition
                .as_ref()
                .is_some_and(|existing| existing != &identity)
            {
                return Err(crate::Fault::new(
                    "noncanonical function definition identity",
                ));
            }
            function.definition = Some(identity);
        }
        Ok(())
    }
}

/// A name-only dependency, exact revision, or CLI assembly identity requirement.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(untagged, deny_unknown_fields)]
pub enum ModuleReference {
    Name(String),
    Exact { name: String, revision: String },
    /// CLI identity requirement; the supplied module must retain this assembly manifest.
    Assembly {
        name: String,
        revision: String,
        assembly: String,
    },
}

impl ModuleReference {
    pub fn name(&self) -> &str {
        match self {
            Self::Name(name) | Self::Exact { name, .. } | Self::Assembly { name, .. } => name,
        }
    }
    pub fn revision(&self) -> Option<&str> {
        match self {
            Self::Name(_) => None,
            Self::Exact { revision, .. } | Self::Assembly { revision, .. } => Some(revision),
        }
    }
}

impl From<String> for ModuleReference {
    fn from(name: String) -> Self {
        Self::Name(name)
    }
}
impl From<&str> for ModuleReference {
    fn from(name: &str) -> Self {
        Self::Name(name.into())
    }
}

pub(crate) fn valid_revision(revision: &str) -> bool {
    !revision.is_empty()
        && revision
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || matches!(c, '_' | '.' | '-'))
}

#[cfg(test)]
mod function_return_tests {
    use super::{FunctionType, Type};

    fn function(result: Type) -> Type {
        Type::Function(Box::new(FunctionType {
            parameters: vec![Type::Int32],
            returns: result,
            no_result: false,
            out_parameters: vec![],
            out_when_true: vec![],
        }))
    }

    #[test]
    fn result_projection_substitutes_both_generic_scopes() {
        let owner = Type::function_return(Type::TypeParameter(0)).unwrap();
        let method = Type::function_return(Type::MethodTypeParameter(0)).unwrap();
        assert_eq!(
            owner
                .substitute_type_parameters(&[function(Type::Boolean)])
                .unwrap(),
            Type::Boolean
        );
        assert_eq!(
            method
                .substitute_method_parameters(&[function(Type::String)])
                .unwrap(),
            Type::String
        );
        assert_eq!(
            owner
                .substitute_method_parameters(&[function(Type::String)])
                .unwrap(),
            owner
        );
    }

    #[test]
    fn projection_preserves_partially_closed_result() {
        let projection = Type::function_return(Type::TypeParameter(0)).unwrap();
        let partial = projection
            .substitute_type_parameters(&[function(Type::MethodTypeParameter(0))])
            .unwrap();
        assert_eq!(partial, Type::MethodTypeParameter(0));
        assert_eq!(
            partial
                .substitute_method_parameters(&[Type::Int32])
                .unwrap(),
            Type::Int32
        );
    }

    #[test]
    fn projection_works_inside_an_ordinary_signature() {
        let projection = Type::function_return(Type::MethodTypeParameter(0)).unwrap();
        let helper = function(Type::ArrayRef(Box::new(projection)));
        assert_eq!(
            helper
                .substitute_method_parameters(&[function(Type::String)])
                .unwrap(),
            function(Type::ArrayRef(Box::new(Type::String)))
        );
    }

    #[test]
    fn non_function_substitution_is_rejected() {
        let projection = Type::function_return(Type::TypeParameter(0)).unwrap();
        assert!(
            projection
                .substitute_type_parameters(&[Type::Int32])
                .is_err()
        );
        assert!(Type::function_return(Type::String).is_err());
    }
}

/// A bounded scalar parameter constant. Floating values use exact hexadecimal bit strings.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ParameterDefault {
    pub kind: String,
    pub value: String,
}

#[cfg(test)]
mod traversal_regression {
    use super::*;
    #[test]
    fn operand_order_token_flag_and_signature_errors_match() {
        let mut f = crate::assemble(".module M\n.function F(Int32 x) -> Int32\nldarg x\nret\n.end")
            .unwrap()
            .functions
            .remove(0);
        f.owner = Some(Type::Named("Owner".into()));
        f.locals = vec![Type::Array(Box::new(Type::MethodTypeParameter(0)))];
        f.body = vec![
            Instruction::LoadTypeToken(Type::String),
            Instruction::PackValue(Type::Int64),
        ];
        let mut reads = Vec::new();
        f.visit_type_uses(|ty, token| {
            reads.push((ty.clone(), token));
            Ok(())
        })
        .unwrap();
        let mut writes = Vec::new();
        f.map_type_uses(|ty, token| {
            writes.push((ty.clone(), token));
            Ok(ty.clone())
        })
        .unwrap();
        assert_eq!(reads, writes);
        assert_eq!(
            reads,
            vec![
                (f.owner.clone().unwrap(), false),
                (Type::Int32, false),
                (f.locals[0].clone(), false),
                (Type::Int32, false),
                (Type::String, true),
                (Type::Int64, false)
            ]
        );
        f.function_type = Some(Type::Boolean);
        for first in [false, true] {
            let check = |ty: &Type| {
                if first && ty == &Type::Int32 {
                    Err(crate::Fault::new("earlier operand"))
                } else {
                    Ok(())
                }
            };
            let read = f.visit_type_uses(|ty, _| check(ty)).unwrap_err();
            let write = f
                .map_types(|ty| {
                    check(ty)?;
                    Ok(ty.clone())
                })
                .unwrap_err();
            assert_eq!(read.message, write.message);
            assert_eq!(
                read.message,
                if first {
                    "earlier operand"
                } else {
                    "method function type must be a function or function-constrained parameter"
                }
            );
        }
    }
}
