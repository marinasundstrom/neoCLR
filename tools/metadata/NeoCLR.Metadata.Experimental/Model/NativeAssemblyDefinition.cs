using System.Globalization;
using System.Security.Cryptography;
using System.Text;
using System.Text.Json;

namespace NeoCLR.Metadata.Experimental.Model;

/// <summary>Read-only declaration snapshot of the bounded metadata writer's native format-5 output.</summary>
/// <remarks>Reads metadata only. Native bodies are opaque and must still be verified by neoCLR. Structural signatures use the native admission rules; unsupported shapes reject.</remarks>
public sealed partial class NativeAssemblyDefinition
{
    private sealed record TypeRow(string Namespace, string Name, string NativeName, TypeVisibility Visibility, bool IsStatic, bool IsInterface, bool IsValueType, JsonElement[] BaseInterfaces, FieldRow[] Fields, string[] GenericNames, (int Parameter, string Bound)[] Constraints, Dictionary<int, TypeParameterConstraints> SpecialConstraints, int DeclaringType)
    {
        internal AssociatedTypeDeclaration[] AssociatedTypes { get; init; } = [];
        internal MemoryViewKind? MemoryView { get; init; }
        internal bool BeforeFieldInit { get; init; }
        internal GenericVariance[] Variance { get; init; } = [];
        internal FieldRow[] StaticFields { get; init; } = [];
        internal (string Name, object Value, ushort Attributes)[] LiteralFields { get; init; } = [];
        internal (string Name, int Value)[]? EnumMembers { get; init; }
        internal bool IsClosedHierarchy { get; init; }
        internal bool IsObjectRoot { get; init; }
        internal bool IsSealedClass { get; init; }
        internal bool IsAbstractClass { get; init; }
        internal bool IsFlagsEnum { get; init; }
        internal string? BaseName { get; init; }
        internal JsonElement? RawCallable { get; init; }
        internal SignatureType? CallableSignature { get; set; }
        internal JsonElement? RawBase { get; init; }
        internal SignatureType? BaseSignature { get; set; }
        internal int BaseIndex { get; set; } = -1;
        internal ImportedTypeReference? ExternalBase { get; set; }
        internal PrimitiveType? NativePrimitive { get; init; }
        internal bool PrimitiveReference { get; init; }
        internal bool NativeGrapheme { get; init; }
        internal Dictionary<uint, AttributeRow[]> MemberAttributes { get; } = []; internal uint[] GenericTokens { get; init; } = []; internal Dictionary<int, AttributeRow[]> GenericAttributes { get; } = []; internal uint[] AttributeTargets { get; init; } = [];
        internal List<SignatureType> InterfaceSignatures { get; } = []; internal JsonElement[] RawAttributes { get; init; } = []; internal List<AttributeRow> Attributes { get; } = [];
    }
    private sealed record AttributeRow(SignatureType Owner, CustomAttributeArgument[] Arguments) { internal CustomAttributeNamedArgument[] Named { get; init; } = []; }
    private sealed record FieldRow(string Name, JsonElement Type, FieldVisibility Visibility, bool IsReadOnly = false, SignatureType? Signature = null);
    private sealed record MethodRow(string Namespace, string Name, int Owner, MethodSignature Signature, MethodVisibility Visibility, bool Instance, bool Override) { internal Dictionary<int, AttributeRow[]> ParameterAttributes { get; init; } = []; internal Dictionary<int, AttributeRow[]> GenericAttributes { get; init; } = []; internal AttributeRow[] Attributes { get; init; } = []; internal AttributeRow[] ReturnAttributes { get; init; } = []; internal bool ObjectSlot { get; init; } internal bool Virtual { get; init; } internal bool Abstract { get; init; } internal ushort ImplementationAttributes { get; init; } internal NativeImportDefinition? NativeImport { get; init; } internal int? ParameterArrayIndex { get; init; } internal Dictionary<int, NullableAnnotation> NullableAnnotations { get; init; } = []; internal (SignatureType Owner, string Name)[] ExplicitInterfaces { get; init; } = []; internal Dictionary<int, string> ParameterNames { get; init; } = []; internal Dictionary<int, ParameterDefaultValue> ParameterDefaults { get; init; } = []; internal Dictionary<int, TypeParameterConstraints> SpecialConstraints { get; init; } = []; internal (int Parameter, SignatureType Type, int Owner, bool SignatureBound)[] TypeConstraints { get; init; } = []; }
    private sealed record PropertyRow(int Owner, string Name, SignatureType Type, int Getter, int Setter, SignatureType[] Parameters, bool IsInitOnly);
    private sealed record NativeTypeAlias(string NativeName, AssemblyIdentity Assembly, string Namespace, string Name, int Arity, bool ValueType, string? Declaring, int DeclaringArity);
    private readonly Dictionary<(string Name, int Arity), NativeTypeAlias> nativeTypeAliases;
    private readonly HashSet<string> valueTypeReferences;
    private readonly PropertyRow[] properties;
    private readonly TypeRow[] types;
    private readonly MethodRow[] methods;
    private AssemblyConstantDefinition[] assemblyConstants = [];
    private AttributeRow[] assemblyAttributes = [];
    private string[]? declarationModuleNames;
    private readonly uint entryPointToken;
    private NativeAssemblyDefinition(AssemblyIdentity identity, TypeRow[] types, MethodRow[] methods, PropertyRow[] properties, AssemblyIdentity[] references, HashSet<string> valueTypeReferences, Dictionary<(string Name, int Arity), NativeTypeAlias> nativeTypeAliases, uint entryPointToken)
    { this.entryPointToken = entryPointToken; this.nativeTypeAliases = nativeTypeAliases; this.valueTypeReferences = valueTypeReferences; Identity = identity; this.types = types; this.methods = methods; this.properties = properties; References = System.Array.AsReadOnly(references); }
    /// <summary>Gets the exact unsigned assembly identity retained from the native metadata manifest.</summary>
    public AssemblyIdentity Identity { get; }
    /// <summary>Gets owned exact identities of direct native dependencies in manifest order.</summary>
    /// <remarks>Includes implementation dependencies; PE projections retain dependencies used in signatures. No dependencies are resolved or loaded.</remarks>
    public IReadOnlyList<AssemblyIdentity> References { get; }

    /// <summary>Copies the supported declarations from native UTF-8 JSON without executing code.</summary>
    /// <param name="image">At most 4 MiB of API-produced format-5 JSON.</param>
    /// <returns>An owned snapshot independent of the input buffer and JSON document.</returns>
    /// <exception cref="InvalidDataException">Malformed/ambiguous JSON, unsupported declarations, inconsistent names/identity, or exceeded bounds.</exception>
    /// <remarks>Rejects unknown declaration fields, duplicate JSON properties and unsupported signatures. Instruction bodies are not interpreted or translated.</remarks>
    public static NativeAssemblyDefinition ReadAssembly(ReadOnlySpan<byte> image)
        => ReadCore(image, MetadataArtifactReader.MaxImageSize);

    internal static NativeAssemblyDefinition ReadLibraryAssembly(ReadOnlySpan<byte> image, IAssemblyResolver? resolver = null)
        => ReadCore(image, 32 * 1024 * 1024, resolver);

    private static NativeAssemblyDefinition ReadCore(ReadOnlySpan<byte> image, int maxSize, IAssemblyResolver? resolver = null)
    {
        var resolvedIntersections = new Dictionary<AssemblyIdentity, AssemblyDefinition>();
        bool ExtendableExternal(ImportedTypeReference external)
        {
            if (!resolvedIntersections.TryGetValue(external.AssemblyIdentity, out var dependency))
            {
                dependency = resolver?.Resolve(external.AssemblyIdentity);
                if (dependency is null || !dependency.Identity.Equals(external.AssemblyIdentity))
                    throw new InvalidDataException("external intersection requires an exact dependency snapshot: " + external.AssemblyIdentity.Name);
                resolvedIntersections.Add(external.AssemblyIdentity, dependency);
            }
            static bool Matches(TypeDefinition type, ImportedTypeReference reference) =>
                type.Namespace == reference.Namespace && type.Name == reference.Name && type.GenericArity == reference.GenericArity &&
                (reference.DeclaringType is null ? type.DeclaringType is null
                    : type.DeclaringType is { } parent && Matches(parent, reference.DeclaringType));
            var matches = dependency.MainModule.Types.Where(t => Matches(t, external)).ToArray();
            return matches.Length == 1 && !matches[0].IsValueType && (matches[0].Attributes & 0x100) == 0;
        }
        if (image.Length > maxSize) throw new InvalidDataException("native image exceeds limit");
        try
        {
            using var document = JsonDocument.Parse(image.ToArray(), new JsonDocumentOptions { MaxDepth = 64 });
            var root = document.RootElement;
            CheckDuplicates(root);
            Shape(root, "format", "name", "revision", "references", "entry", "assemblies", "types", "functions");
            Require(root.GetProperty("format").GetInt32() is 5 or 6, "unsupported native format");
            var manifests = Array(root, "assemblies", 1); Require(manifests.Length == 1, "one assembly manifest required");
            var manifest = manifests[0];
            var manifestFields = new List<string> { "name", "full_name", "modules", "references" };
            string[]? declarationModuleNames = null;
            if (manifest.TryGetProperty("declaration_modules", out var moduleTable))
            {
                manifestFields.Add("declaration_modules");
                Shape(moduleTable, "version", "names");
                Require(moduleTable.GetProperty("version").GetInt32() == 1, "unsupported declaration module version");
                declarationModuleNames = Array(moduleTable, "names", 4096).Select(row => row.GetString()!).ToArray();
                foreach (var name in declarationModuleNames) FunctionNamespaceEncoding.Validate(name);
                Require(declarationModuleNames.Distinct(StringComparer.Ordinal).Count() == declarationModuleNames.Length, "duplicate declaration module");
            }
            var valueTypeReferences = new HashSet<string>(StringComparer.Ordinal);
            if (manifest.TryGetProperty("value_type_references", out _))
            {
                manifestFields.Add("value_type_references");
                foreach (var valueReference in Array(manifest, "value_type_references", 4096))
                    Require(valueReference.ValueKind == JsonValueKind.String && valueTypeReferences.Add(valueReference.GetString()!), "invalid or duplicate value type reference");
            }
            var nativeTypeAliases = new Dictionary<(string Name, int Arity), NativeTypeAlias>();
            var nativeModuleAliases = new Dictionary<AssemblyIdentity, (string Module, string? Revision)>();
            if (manifest.TryGetProperty("native_module_bindings", out _))
            {
                manifestFields.Add("native_module_bindings");
                foreach (var binding in Array(manifest, "native_module_bindings", 256))
                {
                    Shape(binding, "assembly", "module", "revision");
                    var assemblyIdentity = ReadIdentity(Text(binding, "assembly"));
                    var module = Text(binding, "module"); CheckName(module);
                    Require(nativeModuleAliases.TryAdd(assemblyIdentity, (module, binding.GetProperty("revision").GetString())), "duplicate native module binding");
                }
            }
            if (manifest.TryGetProperty("native_type_bindings", out _))
            {
                manifestFields.Add("native_type_bindings");
                foreach (var binding in Array(manifest, "native_type_bindings", 4096))
                {
                    var bindingFields = new List<string> { "native_name", "assembly", "namespace", "name", "arity", "value_type", "declaring" };
                    if (binding.TryGetProperty("declaring_arity", out _)) bindingFields.Add("declaring_arity");
                    Shape(binding, bindingFields.ToArray());
                    var alias = new NativeTypeAlias(Text(binding, "native_name"), ReadIdentity(Text(binding, "assembly")), binding.GetProperty("namespace").GetString()!, Text(binding, "name"), binding.GetProperty("arity").GetInt32(), binding.GetProperty("value_type").GetBoolean(), binding.GetProperty("declaring").GetString(), binding.TryGetProperty("declaring_arity", out var declaringArity) ? declaringArity.GetInt32() : 0);
                    CheckName(alias.NativeName);
                    Require(alias.Arity is >= 0 and <= 32 && alias.DeclaringArity is >= 0 and <= 32 && (alias.Declaring is not null || alias.DeclaringArity == 0) && alias.Namespace is not null && nativeTypeAliases.TryAdd((alias.NativeName, alias.Arity), alias), "invalid native type binding");
                }
            }
            if (manifest.TryGetProperty("array_backing", out _)) manifestFields.Add("array_backing");
            var constants = new List<AssemblyConstantDefinition>();
            if (manifest.TryGetProperty("constants", out _))
            {
                manifestFields.Add("constants");
                var names = new HashSet<(string, string)>();
                foreach (var row in Array(manifest, "constants", 4096))
                {
                    Shape(row, "namespace", "name", "type", "bits", "visibility");
                    var ns = row.GetProperty("namespace").GetString(); var name = Text(row, "name"); var bits = Text(row, "bits");
                    Require(ns is not null && AssemblyConstantDefinition.ValidNamespace(ns) && AssemblyConstantDefinition.ValidName(name) && names.Add((ns, name)), "invalid or duplicate assembly-level constant");
                    Require(Text(row, "type") == "Double" && bits.Length == 16 && bits.All(c => c is >= '0' and <= '9' or >= 'a' and <= 'f'), "unsupported assembly-level constant encoding");
                    var value = BitConverter.Int64BitsToDouble(unchecked((long)ulong.Parse(bits, NumberStyles.HexNumber, CultureInfo.InvariantCulture)));
                    Require(double.IsFinite(value), "nonfinite assembly-level constant");
                    var visibility = Text(row, "visibility") switch { "public" => MethodVisibility.Public, "internal" => MethodVisibility.Internal, _ => throw new InvalidDataException("invalid assembly-level constant visibility") };
                    constants.Add(new(ns!, name, value, visibility));
                }
            }
            if (manifest.TryGetProperty("custom_attributes", out _)) manifestFields.Add("custom_attributes");
            Shape(manifest, manifestFields.ToArray());
            var identityText = Text(manifest, "full_name");
            var identity = ReadIdentity(identityText);
            CheckName(identity.Name);
            Require(identity.PublicKeyToken.Length == 0 && identity.Flags == 0, "unsupported native assembly identity");
            var moduleName = ModuleName(identityText);
            Require(Text(root, "name") == moduleName && Text(root, "revision") == identity.Version.ToString() && Text(manifest, "name") == identity.Name, "native identity mismatch");
            var modules = Array(manifest, "modules", 1);
            Require(modules.Length == 1 && modules[0].GetString() == identity.Name + ".dll", "unsupported native module");
            var referenceNames = Array(manifest, "references", 256).Select(e => e.GetString() ?? throw new InvalidDataException("null reference identity")).ToArray();
            var references = Array(root, "references", 256);
            Require(referenceNames.Length == references.Length, "native reference count mismatch");
            var seenReferences = new HashSet<AssemblyIdentity>();
            var referenceIdentities = new List<AssemblyIdentity>();
            for (int i = 0; i < references.Length; i++)
            {
                var reference = ReadIdentity(referenceNames[i]);
                if (references[i].ValueKind != JsonValueKind.String) Shape(references[i], "name", "revision");
                Require(!reference.Equals(identity) && seenReferences.Add(reference), "duplicate or self native reference");
                var expected = nativeModuleAliases.TryGetValue(reference, out var nativeModule) ? nativeModule : (ModuleName(referenceNames[i]), reference.Version.ToString());
                Require(references[i].ValueKind == JsonValueKind.String ? references[i].GetString() == expected.Item1 && expected.Item2 is null : Text(references[i], "name") == expected.Item1 && references[i].GetProperty("revision").GetString() == expected.Item2, "native reference identity mismatch");
                referenceIdentities.Add(reference);
            }
            Require(nativeModuleAliases.Keys.All(seenReferences.Contains) && nativeTypeAliases.Values.All(a => nativeModuleAliases.ContainsKey(a.Assembly)), "unscoped native binding");
            var typeElements = Array(root, "types", DefinitionLimits.AuthoredTypes);
            if (manifest.TryGetProperty("array_backing", out var arrayBacking))
            {
                Shape(arrayBacking, "module", "revision", "index");
                Require(Text(arrayBacking, "module") == moduleName && Text(arrayBacking, "revision") == identity.Version.ToString() &&
                    arrayBacking.GetProperty("index").GetInt32() is var backingIndex && backingIndex >= 0 && backingIndex < typeElements.Length,
                    "invalid native array backing identity");
                var backing = typeElements[arrayBacking.GetProperty("index").GetInt32()];
                var backingFields = Array(backing, "fields", 256);
                Require(backing.TryGetProperty("is_reference_type", out var referenceBacking) && referenceBacking.GetBoolean() &&
                    (!backing.TryGetProperty("is_abstract", out var abstractBacking) || !abstractBacking.GetBoolean()) &&
                    (!backing.TryGetProperty("base", out var backingBase) ||
                        ReadBaseName(backingBase) == "System.Object" && typeElements.Any(t => Text(t, "name") == "System.Object")) &&
                    !backing.TryGetProperty("declaring_type", out _) &&
                    Array(backing, "generic_parameters", 32).Length == 1 &&
                    (!backing.TryGetProperty("generic_constraints", out var bounds) || bounds.GetArrayLength() == 0) &&
                    backingFields.Length == 1 && Text(backingFields[0], "visibility") == "private" &&
                    backingFields[0].GetProperty("ty").TryGetProperty("ArrayRef", out var vector) &&
                    vector.ValueKind == JsonValueKind.Object && vector.TryGetProperty("TypeParameter", out var element) && element.GetInt32() == 0,
                    "invalid native array backing storage contract");
            }
            var genericTokensSeen = new HashSet<uint>();
            uint[] ReadGenericTokens(JsonElement origin, int arity)
            {
                if (!origin.TryGetProperty("generic_parameter_tokens", out _)) return [];
                var tokens = Array(origin, "generic_parameter_tokens", 32).Select(t => t.GetUInt32()).ToArray();
                Require(tokens.Length == arity && tokens.All(t => t >> 24 == 0x2a && (t & 0xffffff) != 0 && genericTokensSeen.Add(t)), "invalid generic parameter origins");
                return tokens;
            }
            var types = new List<TypeRow>();
            int nextPropertyToken = 0x17000001;
            int nextFieldToken = 0x04000001;
            foreach (var type in typeElements)
            {
                var typeFields = new List<string> { "name", "fields", "is_reference_type", "is_abstract", "is_sealed", "origin" };
                if (type.TryGetProperty("before_field_init", out _)) typeFields.Add("before_field_init");
                bool beforeFieldInit = type.TryGetProperty("before_field_init", out var timing) && timing.GetBoolean();
                bool closedHierarchy = type.TryGetProperty("is_closed_hierarchy", out var closedFlag) && closedFlag.GetBoolean();
                if (type.TryGetProperty("static_fields", out _)) typeFields.Add("static_fields");
                if (type.TryGetProperty("literal_fields", out _)) typeFields.Add("literal_fields");
                if (type.TryGetProperty("is_closed_hierarchy", out _)) typeFields.Add("is_closed_hierarchy");
                if (type.TryGetProperty("base", out _)) typeFields.Add("base");
                var typeNames = type.TryGetProperty("generic_parameters", out _) ? Array(type, "generic_parameters", 32).Select(p => p.GetString() ?? throw new InvalidDataException("null type parameter name")).ToArray() : [];
                if (type.TryGetProperty("generic_parameters", out _)) typeFields.Add("generic_parameters");
                var variance = type.TryGetProperty("generic_variance", out _)
                    ? Array(type, "generic_variance", 32).Select(value => value.GetString() switch
                    {
                        "invariant" => GenericVariance.Invariant,
                        "covariant" => GenericVariance.Covariant,
                        "contravariant" => GenericVariance.Contravariant,
                        _ => throw new InvalidDataException("unknown generic variance")
                    }).ToArray() : [];
                if (type.TryGetProperty("generic_variance", out _)) typeFields.Add("generic_variance");
                Require(variance.Length == 0 || variance.Length == typeNames.Length, "variance must align with generic parameters");
                if (variance.Length == 0) variance = new GenericVariance[typeNames.Length];
                var constraints = new List<(int Parameter, string Bound)>();
                var specialConstraints = new Dictionary<int, TypeParameterConstraints>();
                if (type.TryGetProperty("generic_constraints", out _))
                {
                    typeFields.Add("generic_constraints");
                    foreach (var constraint in Array(type, "generic_constraints", 128))
                    {
                        Shape(constraint, "parameter", "kind");
                        int parameter = constraint.GetProperty("parameter").GetInt32();
                        Require(parameter >= 0 && parameter < typeNames.Length, "invalid type bound parameter");
                        var kind = constraint.GetProperty("kind");
                        if (kind.ValueKind == JsonValueKind.String)
                        {
                            var flag = kind.GetString() switch { "ReferenceType" => TypeParameterConstraints.ReferenceType, "ValueType" => TypeParameterConstraints.ValueType, "DefaultConstructor" => TypeParameterConstraints.DefaultConstructor, "FunctionType" => TypeParameterConstraints.FunctionType, _ => throw new InvalidDataException("unsupported special constraint") };
                            var existing = specialConstraints.GetValueOrDefault(parameter);
                            Require(!existing.HasFlag(flag), "duplicate special constraint"); specialConstraints[parameter] = existing | flag;
                            continue;
                        }
                        Require(constraints.All(c => c.Parameter != parameter), "duplicate type bound parameter");
                        Shape(kind, "TypeBound");
                        var bound = kind.GetProperty("TypeBound"); Shape(bound, "Named");
                        constraints.Add((parameter, Text(bound, "Named")));
                    }
                }
                if (type.TryGetProperty("custom_attributes", out _)) typeFields.Add("custom_attributes");
                if (type.TryGetProperty("properties", out _)) typeFields.Add("properties");
                var propertyElements = type.TryGetProperty("properties", out _) ? Array(type, "properties", 256) : [];
                var visibility = TypeVisibility.Public;
                if (type.TryGetProperty("visibility", out var access))
                {
                    typeFields.Add("visibility");
                    visibility = access.GetString() switch
                    {
                        "public" => TypeVisibility.Public,
                        "internal" => TypeVisibility.Internal,
                        _ => throw new InvalidDataException("unsupported native type visibility")
                    };
                }
                bool primitiveReference = type.TryGetProperty("primitive_reference", out var referenceFlag) && referenceFlag.GetBoolean();
                if (type.TryGetProperty("primitive_reference", out _)) typeFields.Add("primitive_reference");
                bool hasRepresentation = type.TryGetProperty("representation", out var representation);
                bool isInterface = hasRepresentation && representation.GetString() == "Interface";
                Require(isInterface || variance.All(v => v == GenericVariance.Invariant), "variance requires an interface declaration");
                bool isPrimitive = hasRepresentation && representation.GetString() == "Runtime";
                if (hasRepresentation) { typeFields.Add("representation"); Require(isInterface || isPrimitive, "unsupported native representation"); }
                Require(!primitiveReference || isPrimitive, "primitive reference requires runtime representation");
                var baseInterfaces = type.TryGetProperty("implements", out _) ? Array(type, "implements", 256).Select(b => b.Clone()).ToArray() : [];
                if (type.TryGetProperty("implements", out _)) typeFields.Add("implements");

                int declaringType = -1;
                if (type.TryGetProperty("declaring_type", out var declaring))
                {
                    typeFields.Add("declaring_type"); Shape(declaring, "module", "revision", "index");
                    declaringType = declaring.GetProperty("index").GetInt32();
                    Require(Text(declaring, "module") == moduleName && Text(declaring, "revision") == identity.Version.ToString() &&
                        declaringType >= 0 && declaringType < types.Count,
                        "invalid or unsupported nested owner");
                }
                (string Name, int Value)[]? enumMembers = null;
                bool enumFlags = false;
                if (type.TryGetProperty("enum_info", out var enumInfo))
                {
                    typeFields.Add("enum_info"); Shape(enumInfo, "underlying", "flags", "members");
                    Require(enumInfo.GetProperty("underlying").GetString() == "Int32", "only Int32 enums are supported");
                    enumFlags = enumInfo.GetProperty("flags").GetBoolean();
                    enumMembers = Array(enumInfo, "members", 256).Select(member =>
                    {
                        Shape(member, "name", "value"); var memberName = Text(member, "name"); CheckName(memberName);
                        Require(memberName != "value__" && memberName.Length <= 1024, "invalid enum member");
                        return (memberName, member.GetProperty("value").GetInt32());
                    }).ToArray();
                    Require(enumMembers.Select(m => m.Name).Distinct().Count() == enumMembers.Length && typeNames.Length == 0 && declaringType < 0 && baseInterfaces.Length == 0, "unsupported enum relationships or duplicate members");
                }
                var callable = type.TryGetProperty("callable_signature", out var signatureNode) ? (JsonElement?)signatureNode.Clone() : null;
                if (callable is not null) typeFields.Add("callable_signature");
                var associatedTypes = new List<AssociatedTypeDeclaration>();
                if (type.TryGetProperty("associated_type", out var single) || type.TryGetProperty("associated_types", out _))
                {
                    bool unary = single.ValueKind != JsonValueKind.Undefined;
                    var field = unary ? "associated_type" : "associated_types";
                    typeFields.Add(field);
                    JsonElement[] members = unary ? [single] : Array(type, field, 2).ToArray();
                    Require(isInterface && members.Length == (unary ? 1 : 2) && typeNames.Length == members.Length,
                        "invalid associated type declaration");
                    foreach (var member in members)
                    {
                        Shape(member, "name", "parameter");
                        var memberName = Text(member, "name");
                        CheckName(memberName);
                        int slot = associatedTypes.Count;
                        Require(variance[slot] == GenericVariance.Invariant && member.GetProperty("parameter").GetInt32() == slot
                            && associatedTypes.All(m => m.Name != memberName) && Encoding.UTF8.GetByteCount(memberName) <= 1024,
                            "invalid associated type declaration");
                        associatedTypes.Add(new(memberName, slot));
                    }
                }
                MemoryViewKind? memoryView = null;
                if (type.TryGetProperty("memory_view", out var memoryViewNode))
                {
                    typeFields.Add("memory_view");
                    memoryView = memoryViewNode.GetString() switch
                    {
                        "slice" => MemoryViewKind.Span,
                        "read_only_slice" => MemoryViewKind.ReadOnlySpan,
                        "memory" => MemoryViewKind.Memory,
                        "read_only_memory" => MemoryViewKind.ReadOnlyMemory,
                        _ => throw new InvalidDataException("invalid memory-view kind")
                    };
                    Require(Text(type, "name") == "System." + memoryView.ToString() && typeNames.Length == 1 &&
                        !type.GetProperty("is_reference_type").GetBoolean() && !type.GetProperty("is_abstract").GetBoolean() &&
                        !isInterface && !isPrimitive && Array(type, "fields", 256).Length == 0 &&
                        constraints.Count == 0 && specialConstraints.Count == 0 && baseInterfaces.Length == 0 && declaringType < 0 &&
                        !type.TryGetProperty("base", out _) && variance.All(v => v == GenericVariance.Invariant) &&
                        (!type.TryGetProperty("static_fields", out _) || Array(type, "static_fields", 256).Length == 0) &&
                        (!type.TryGetProperty("literal_fields", out _) || Array(type, "literal_fields", 256).Length == 0),
                        "invalid memory-view declaration");
                }
                Shape(type, typeFields.ToArray());
                var isObjectRoot = Text(type, "name") == "System.Object";
                Require(!isObjectRoot || !isInterface && !isPrimitive && !closedHierarchy && visibility == TypeVisibility.Public &&
                    typeNames.Length == 0 && declaringType < 0 && type.GetProperty("is_reference_type").GetBoolean() &&
                    type.GetProperty("is_abstract").GetBoolean() && !type.GetProperty("is_sealed").GetBoolean() &&
                    Array(type, "fields", 256).Length == 0 && !type.TryGetProperty("base", out _), "invalid native Object root declaration");
                var isStatic = !isInterface && type.GetProperty("is_abstract").GetBoolean() && type.GetProperty("is_sealed").GetBoolean();
                var isAbstractClass = !isInterface && !isStatic && type.GetProperty("is_abstract").GetBoolean();
                Require(!isAbstractClass || !isPrimitive && declaringType < 0, "unsupported abstract class shape");
                Require(!closedHierarchy || !isPrimitive && typeNames.Length == 0 && declaringType < 0 &&
                    (isInterface || type.GetProperty("is_reference_type").GetBoolean() && type.GetProperty("is_abstract").GetBoolean()) && !type.GetProperty("is_sealed").GetBoolean(), "unsupported closed family");
                var isRuntimeString = isPrimitive && Text(type, "name") == "System.String";
                var isValueType = !isInterface && !isRuntimeString && !type.GetProperty("is_reference_type").GetBoolean();
                Require((!isValueType || !isStatic) &&
                    type.GetProperty("is_reference_type").GetBoolean() == (!isInterface && !isValueType && !isRuntimeString) && (type.GetProperty("is_sealed").GetBoolean() == (isStatic || isValueType) || !isStatic && !isValueType && !isInterface && !closedHierarchy) &&
                    (!isInterface || !type.GetProperty("is_abstract").GetBoolean() && Array(type, "fields", 256).Length == 0), "unsupported native type shape");
                var fieldRows = new List<FieldRow>();
                foreach (var field in Array(type, "fields", 256))
                {
                    Shape(field, "name", "ty", "visibility");
                    var fieldName = Text(field, "name"); CheckName(fieldName);
                    Require(fieldName.Length <= 1024 && fieldRows.All(f => f.Name != fieldName), "invalid or duplicate field");
                    var fieldVisibility = Text(field, "visibility") switch
                    {
                        "public" => FieldVisibility.Public,
                        "internal" => FieldVisibility.Internal,
                        "private" => FieldVisibility.Private,
                        _ => throw new InvalidDataException("unsupported field visibility")
                    };
                    fieldRows.Add(new(fieldName, field.GetProperty("ty").Clone(), fieldVisibility));
                }
                var staticRows = type.TryGetProperty("static_fields", out _) ? Array(type, "static_fields", 256).Select(field =>
                {
                    Shape(field, "name", "ty", "visibility", "readonly");
                    var fieldName = Text(field, "name"); CheckName(fieldName);
                    var access = Text(field, "visibility") switch { "public" => FieldVisibility.Public, "internal" => FieldVisibility.Internal, "private" => FieldVisibility.Private, _ => throw new InvalidDataException("unsupported static field visibility") };
                    return new FieldRow(fieldName, field.GetProperty("ty").Clone(), access, field.GetProperty("readonly").GetBoolean());
                }).ToArray() : [];
                var literalRows = type.TryGetProperty("literal_fields", out _) ? Array(type, "literal_fields", 256).Select(field =>
                {
                    Shape(field, "name", "value", "visibility");
                    var access = Text(field, "visibility") switch { "public" => 6, "internal" => 3, "private" => 1, _ => throw new InvalidDataException("invalid literal visibility") };
                    return (Name: Text(field, "name"), Value: LiteralConstant.Decode(field.GetProperty("value")), Attributes: (ushort)(0x8050 | access));
                }).ToArray() : [];
                Require(literalRows.Length == 0 || !isInterface && !primitiveReference && (!isPrimitive || Text(type, "name") is "System.Single" or "System.Double") && enumMembers is null, "unsupported literal field owner");
                Require(fieldRows.Select(f => f.Name).Concat(staticRows.Select(f => f.Name)).Concat(literalRows.Select(f => f.Name)).Distinct().Count() == fieldRows.Count + staticRows.Length + literalRows.Length, "duplicate literal field name");
                Require(staticRows.Length == 0 || !isInterface && !isPrimitive && enumMembers is null, "unsupported static field owner");
                Require(fieldRows.Select(f => f.Name).Concat(staticRows.Select(f => f.Name)).Distinct().Count() == fieldRows.Count + staticRows.Length, "duplicate field name");
                if (enumMembers is not null)
                {
                    Require(isValueType && !isStatic && fieldRows.Count == 1 && fieldRows[0].Name == "value__" && fieldRows[0].Visibility == FieldVisibility.Private && fieldRows[0].Type.GetString() == "Int32", "invalid enum storage");
                    fieldRows[0] = fieldRows[0] with { Visibility = FieldVisibility.Public };
                }
                Require(!isStatic || fieldRows.Count == 0, "static type cannot have instance fields");
                Require(nextFieldToken + fieldRows.Count + staticRows.Length + literalRows.Length + (enumMembers?.Length ?? 0) <= 0x04001001, "too many fields");
                var nativeName = Text(type, "name"); var prefix = moduleName + ".T_";
                Require(memoryView is not null || isObjectRoot || isPrimitive || nativeName.StartsWith(prefix, StringComparison.Ordinal), "native type scope mismatch");
                string ns, name;
                PrimitiveType? primitive = null;
                if (memoryView is { } viewKind) { ns = "System"; name = viewKind.ToString() + "`1"; }
                else if (isObjectRoot) { ns = "System"; name = "Object"; }
                else if (isPrimitive)
                {
                    Require(nativeName.StartsWith("System.", StringComparison.Ordinal), "primitive requires canonical identity");
                    primitive = nativeName == "System.Character" ? null : ReadPrimitive(nativeName == "System.Runtime.Value" ? "Value" : nativeName[7..], nativeName == "System.Void");
                    Require((nativeName == "System.Character" || primitive is { } scalar && TypeDefinition.IsSupportedNativePrimitive(scalar)) && isValueType == (primitive != PrimitiveType.String) && !isStatic &&
                        declaringType < 0 && typeNames.Length == 0 && fieldRows.Count == 0 && enumMembers is null,
                        "invalid runtime primitive declaration");
                    Require(!primitiveReference || primitive is not null && baseInterfaces.Length == 0 && propertyElements.Length == 0, "invalid primitive reference contract");
                    ns = primitive == PrimitiveType.Value ? "System.Runtime" : "System"; name = primitive == PrimitiveType.Value ? "Value" : nativeName[7..];
                }
                else if (declaringType >= 0)
                {
                    var nestedPrefix = types[declaringType].NativeName + ".N_";
                    Require(nativeName.StartsWith(nestedPrefix, StringComparison.Ordinal) && !isStatic && !isInterface, "invalid nested native type identity");
                    ns = ""; name = Decode(nativeName[nestedPrefix.Length..]);
                }
                else
                {
                    var parts = nativeName[prefix.Length..].Split('_'); Require(parts.Length == 2, "invalid native type name");
                    ns = Decode(parts[0]); name = Decode(parts[1]);
                }
                Require(name.Length > 0 && name != "<Module>" && ns.Length + name.Length <= 1024 && types.All(t => t.NativeName != nativeName), "invalid or duplicate native type");
                Require(typeNames.Length == 0 || name.EndsWith("`" + typeNames.Length, StringComparison.Ordinal), "generic owner arity name mismatch");
                CheckName(ns.Length == 0 ? name : ns + "." + name);
                var origin = type.GetProperty("origin");
                var originFields = new List<string> { "assembly", "module", "name", "token", "publicly_visible" };
                if (origin.TryGetProperty("generic_parameter_tokens", out _)) originFields.Add("generic_parameter_tokens");
                var genericTokens = ReadGenericTokens(origin, typeNames.Length);
                if (declaringType >= 0)
                {
                    originFields.Add("declaring_type_token");
                    Require(origin.GetProperty("declaring_type_token").GetInt32() == 0x02000002 + declaringType, "nested origin mismatch");
                }
                if (origin.TryGetProperty("property_tokens", out _))
                {
                    originFields.Add("property_tokens");
                    var tokens = Array(origin, "property_tokens", 256);
                    Require(tokens.Length == propertyElements.Length && tokens.Select((t, i) => t.GetInt32() == nextPropertyToken + i).All(v => v), "property origin mismatch");
                }
                else Require(propertyElements.Length == 0, "missing property origins");
                nextPropertyToken += propertyElements.Length;
                Require(nextPropertyToken <= 0x17001001, "too many properties");
                if (fieldRows.Count == 0 && !origin.TryGetProperty("field_tokens", out _)) Shape(origin, originFields.ToArray());
                else
                {
                    originFields.AddRange(["field_tokens", "field_access", "field_readonly"]);
                    Shape(origin, originFields.ToArray());
                    var tokens = Array(origin, "field_tokens", 768); var fieldAccess = Array(origin, "field_access", 256); var readOnly = Array(origin, "field_readonly", 256);
                    Require((tokens.Length == fieldRows.Count || tokens.Length == fieldRows.Count + staticRows.Length + literalRows.Length + (enumMembers?.Length ?? 0)) && tokens.Select((t, i) => t.GetInt32() == nextFieldToken + i).All(v => v) && fieldAccess.Length == fieldRows.Count && readOnly.Length == fieldRows.Count, "field origin count mismatch");
                    for (int f = 0; f < fieldRows.Count; f++)
                    {
                        Require(tokens[f].GetInt32() == nextFieldToken + f && fieldAccess[f].GetString() ==
                            (fieldRows[f].Visibility == FieldVisibility.Internal ? "Assembly" : fieldRows[f].Visibility.ToString()), "field origin mismatch");
                        fieldRows[f] = fieldRows[f] with { IsReadOnly = readOnly[f].GetBoolean() };
                    }
                }
                Require(enumMembers is null || fieldRows.All(f => !f.IsReadOnly) && propertyElements.Length == 0, "unsupported enum storage flags or properties");
                nextFieldToken += fieldRows.Count + staticRows.Length + literalRows.Length + (enumMembers?.Length ?? 0);
                Origin(origin, identityText, identity, ns.Length == 0 ? name : ns + "." + name, 0x02000002 + types.Count);
                Require(origin.GetProperty("publicly_visible").GetBoolean() == (visibility == TypeVisibility.Public), "native type visibility mismatch");
                types.Add(new(ns, name, nativeName, visibility, isStatic, isInterface, isValueType, baseInterfaces, fieldRows.ToArray(), typeNames, constraints.ToArray(), specialConstraints, declaringType) { RawCallable = callable, AssociatedTypes = associatedTypes.ToArray(), GenericTokens = genericTokens, MemoryView = memoryView, BeforeFieldInit = beforeFieldInit, Variance = variance, StaticFields = staticRows, LiteralFields = literalRows, IsAbstractClass = isAbstractClass, IsObjectRoot = isObjectRoot, IsSealedClass = !isStatic && !isValueType && !isInterface && type.GetProperty("is_sealed").GetBoolean(), IsClosedHierarchy = closedHierarchy, BaseName = type.TryGetProperty("base", out var baseNode) ? ReadBaseName(baseNode) : null, RawBase = type.TryGetProperty("base", out var baseSignatureNode) ? baseSignatureNode.Clone() : null, NativePrimitive = primitive, PrimitiveReference = primitiveReference, NativeGrapheme = isPrimitive && name == "Character", EnumMembers = enumMembers, IsFlagsEnum = enumFlags, AttributeTargets = new[] { "field_tokens", "property_tokens" }.SelectMany(key => origin.TryGetProperty(key, out _) ? Array(origin, key, key == "field_tokens" ? 768 : 256).Select(token => token.GetUInt32()) : []).ToArray(), RawAttributes = type.TryGetProperty("custom_attributes", out _) ? Array(type, "custom_attributes", 4096).Select(a => a.Clone()).ToArray() : [] });
            }
            for (int i = 0; i < types.Count; i++)
            {
                var type = types[i];
                if (type.BaseName is null) continue;
                type.BaseIndex = types.FindIndex(candidate => candidate.NativeName == type.BaseName);
                if (type.BaseIndex < 0)
                {
                    int baseArity = type.RawBase!.Value.TryGetProperty("Constructed", out var baseConstruction)
                        ? Array(baseConstruction, "arguments", 32).Length : 0;
                    Require(nativeTypeAliases.TryGetValue((type.BaseName, baseArity), out var alias) &&
                        !alias.ValueType && alias.Declaring is null &&
                        (IsOrdinaryClass(type) && (!type.IsClosedHierarchy || baseArity == 0 && alias.Namespace == "System" && alias.Name == "Object") ||
                         type.IsValueType && type.EnumMembers is null && type.NativePrimitive is null && !type.NativeGrapheme &&
                         baseArity == 0 && alias.Namespace == "System" && alias.Name == "ValueType" ||
                         type.EnumMembers is not null && baseArity == 0 && alias.Namespace == "System" && alias.Name == "Enum"),
                        "external base requires an explicit arity-matched top-level reference binding and an ordinary class or ValueType-based value record");
                    continue;
                }
                var parent = types[type.BaseIndex];
                Require((IsOrdinaryClass(type) || type.DeclaringType == type.BaseIndex && parent.IsClosedHierarchy && !type.IsStatic && !type.IsInterface && !type.IsValueType && type.GenericNames.Length == 0 || type.IsValueType && (type.NativePrimitive is not null || type.NativeGrapheme) && parent.Namespace == "System" && parent.Name == "ValueType" && parent.IsAbstractClass && parent.Fields.Length == 0 || type.EnumMembers is not null && parent.Namespace == "System" && parent.Name == "Enum" && parent.IsAbstractClass && parent.Fields.Length == 0 || parent.IsObjectRoot && !type.IsStatic && !type.IsInterface && !type.IsValueType && type.NativePrimitive is null or PrimitiveType.String && !type.NativeGrapheme) && IsOrdinaryClass(parent) && !parent.IsSealedClass, $"unsupported base class category: {type.Namespace}.{type.Name} -> {parent.Namespace}.{parent.Name}");
                var seen = new HashSet<int>();
                for (var current = i; current >= 0; current = types[current].BaseName is { } name ? types.FindIndex(candidate => candidate.NativeName == name) : -1)
                    Require(seen.Add(current), "cyclic class inheritance");
            }
            // Private identity graph for immutable declaration signatures, remapped into each projection.
            var signatureGraph = new AssemblyBuilder(identity, identity);
            foreach (var reference in valueTypeReferences)
            {
                var nativeMatches = nativeTypeAliases.Values.Where(a => a.NativeName == reference && a.ValueType).ToArray();
                Require(nativeMatches.Length <= 1, "ambiguous native value binding");
                var simpleName = nativeMatches.Length == 1 ? nativeMatches[0].Name : Decode(reference[(reference.LastIndexOf('_') + 1)..]);
                int marker = simpleName.LastIndexOf('`');
                int importedArity = 0;
                if (marker >= 0) Require(int.TryParse(simpleName[(marker + 1)..], out importedArity) && importedArity > 0, "invalid imported value arity");
                _ = ImportExternalType(signatureGraph, reference, importedArity, referenceIdentities, valueTypeReferences, nativeTypeAliases);
            }
            foreach (var alias in nativeTypeAliases.Values)
                _ = ImportExternalType(signatureGraph, alias.NativeName, alias.Arity, referenceIdentities, valueTypeReferences, nativeTypeAliases);
            int genericArity = 0; int typeArity = 0;
            var signatureOwners = DefineTypes(signatureGraph, types);
            for (int i = 0; i < types.Count; i++)
            {
                if (types[i].RawCallable is { } rawCallable)
                {
                    typeArity = types[i].GenericNames.Length;
                    var signature = ReadType(rawCallable, false);
                    Require(types[i].IsValueType && types[i].EnumMembers is null && types[i].NativePrimitive is null &&
                        types[i].MemoryView is null && signature.FunctionSignature is not null &&
                        types[i].Fields is [{ Visibility: FieldVisibility.Private } field] &&
                        JsonElement.DeepEquals(field.Type, rawCallable), "invalid nominal callable declaration");
                    types[i].CallableSignature = signature;
                    typeArity = 0;
                }
                if (types[i].RawBase is not { } rawBase) continue;
                typeArity = types[i].GenericNames.Length;
                types[i].BaseSignature = ReadType(rawBase, false);
                if (types[i].BaseIndex < 0) types[i].ExternalBase = types[i].BaseSignature!.ImportedType;
                typeArity = 0;
            }

            for (int i = 0; i < types.Count; i++)
                foreach (var inherited in types[i].BaseInterfaces)
                {
                    bool constructed = inherited.TryGetProperty("Constructed", out var instance);
                    Shape(inherited, constructed ? "Constructed" : "Named");
                    if (constructed) Shape(instance, "definition", "arguments");
                    int parent = types.FindIndex(t => t.NativeName == (constructed ? Text(instance, "definition") : Text(inherited, "Named")));
                    if (parent < 0)
                    {
                        typeArity = types[i].GenericNames.Length;
                        var external = ReadType(inherited, false, allowSelf: types[i].IsInterface);
                        Require(external.ImportedType is { IsValueType: false }, "invalid external interface relationship");
                        types[i].InterfaceSignatures.Add(external);
                        typeArity = 0;
                        continue;
                    }
                    if (constructed)
                    {
                        typeArity = types[i].GenericNames.Length;
                        var inheritedType = signatureOwners[parent].MakeGenericInstance(Array(instance, "arguments", 32).Select(a => ReadType(a, false, allowSelf: types[i].IsInterface)).ToArray());
                        types[i].InterfaceSignatures.Add(inheritedType);
                        if (types[i].IsInterface) signatureOwners[i].AddBaseInterface(inheritedType);
                        else signatureOwners[i].AddInterfaceImplementation(inheritedType);
                        typeArity = 0;
                    }
                    else
                    {
                        types[i].InterfaceSignatures.Add(signatureOwners[parent]);
                        if (types[i].IsInterface) signatureOwners[i].AddBaseInterface(signatureOwners[parent]);
                        else signatureOwners[i].AddInterfaceImplementation(signatureOwners[parent]);
                    }
                }
            for (int i = 0; i < types.Count; i++)
                foreach (var constraint in types[i].Constraints)
                {
                    int bound = types.FindIndex(t => t.NativeName == constraint.Bound && !t.IsStatic && !t.IsValueType && t.GenericNames.Length == 0);
                    Require(bound >= 0, "type bound requires owned nongeneric class or interface");
                    signatureOwners[i].AddBaseTypeConstraint(constraint.Parameter, signatureOwners[bound]);
                }
            for (int i = 0; i < types.Count; i++)
                foreach (var (parameter, flags) in types[i].SpecialConstraints) signatureOwners[i].SetSpecialConstraints(parameter, flags);
            SignatureType ReadType(JsonElement element, bool allowVoid, bool allowArray = true, bool allowByReference = false, bool allowSelf = false, bool allowComposition = false)
            {
                if (element.ValueKind == JsonValueKind.String)
                {
                    if (!allowVoid && element.GetString() == "Void" && signatureOwners.SingleOrDefault(t => t.NativePrimitive == PrimitiveType.Void) is { } localUnit)
                        return localUnit;
                    if (!allowVoid && element.GetString() == "Void" && nativeTypeAliases.TryGetValue(("System.Void", 0), out var unit) && unit.ValueType && unit.Namespace == "System" && unit.Name == "Void")
                        return ImportExternalType(signatureGraph, "System.Void", 0, referenceIdentities, valueTypeReferences, nativeTypeAliases);
                    if (element.GetString() == "Value")
                    {
                        var localValue = signatureOwners.SingleOrDefault(t => t.NativePrimitive == PrimitiveType.Value);
                        if (localValue is not null) return localValue;
                        Require(nativeTypeAliases.TryGetValue(("System.Runtime.Value", 0), out var erased) && erased.ValueType && erased.Namespace == "System.Runtime" && erased.Name == "Value" && erased.Declaring is null, "Value requires an explicit core value alias");
                        return ImportExternalType(signatureGraph, "System.Runtime.Value", 0, referenceIdentities, valueTypeReferences, nativeTypeAliases);
                    }
                    if (element.GetString() == "Char")
                    {
                        var localCharacter = signatureOwners.SingleOrDefault(t => t.NativeGrapheme);
                        if (localCharacter is not null) return localCharacter;
                        Require(nativeTypeAliases.TryGetValue(("System.Character", 0), out var character) && character.ValueType && character.Namespace == "System" && character.Name == "Character" && character.Declaring is null, "Char requires an explicit core value alias");
                        return ImportExternalType(signatureGraph, "System.Character", 0, referenceIdentities, valueTypeReferences, nativeTypeAliases);
                    }
                    if (element.GetString() == "SelfType")
                    {
                        Require(allowSelf, "Self requires an interface contract signature");
                        return SignatureType.Self;
                    }
                    return ReadPrimitive(element.GetString(), allowVoid);
                }
                if (element.TryGetProperty("Tuple", out var tupleShape))
                {
                    Require(element.EnumerateObject().Count() == 1, "malformed structural tuple");
                    if (tupleShape.ValueKind == JsonValueKind.Array)
                        return signatureGraph.CreateExperimentalTuple(Array(element, "Tuple", 256).Select(t => ReadType(t, false)).ToArray());
                    Require(tupleShape.ValueKind == JsonValueKind.Object && tupleShape.EnumerateObject().Count() == 2 && tupleShape.TryGetProperty("elements", out _) && tupleShape.TryGetProperty("names", out _), "malformed named tuple");
                    var tupleNames = Array(tupleShape, "names", 256).Select(n =>
                    {
                        Require(n.ValueKind is JsonValueKind.String or JsonValueKind.Null, "invalid tuple name");
                        return n.ValueKind == JsonValueKind.Null ? null : n.GetString();
                    }).ToArray();
                    return signatureGraph.CreateExperimentalTuple(Array(tupleShape, "elements", 256).Select(t => ReadType(t, false)).ToArray(), tupleNames);
                }
                if (element.TryGetProperty("Union", out _) || element.TryGetProperty("Intersection", out _))
                {
                    Require(allowComposition, "unsupported structural composition in this position");
                    var nodes = 0;
                    return ReadComposition(element, 0, false);
                    SignatureType ReadComposition(JsonElement value, int depth, bool intersectionBound)
                    {
                        Require(++nodes <= 4096 && depth <= 32, "composition exceeds signature budget");
                        if (value.ValueKind == JsonValueKind.Object && (value.TryGetProperty("Union", out _) || value.TryGetProperty("Intersection", out _)))
                        {
                            var key = value.TryGetProperty("Union", out _) ? "Union" : "Intersection";
                            Shape(value, key);
                            var operands = Array(value, key, 256);
                            Require(operands.Length >= 2, "composition requires at least two operands");
                            return SignatureType.FromComposition(key == "Union" ? ReferenceCompositionKind.Union : ReferenceCompositionKind.Intersection,
                                operands.Select(child => ReadComposition(child, depth + 1, intersectionBound || key == "Intersection")).ToArray());
                        }
                        var leaf = ReadType(value, false, allowComposition: true);
                        bool SupportedCompositionArgument(SignatureType argument) => argument.MethodParameterIndex is not null || argument.TypeParameterIndex is not null || (argument.Composition is { } nestedComposition ? nestedComposition.Constituents.All(SupportedCompositionArgument)
                            : argument.FunctionSignature is { } function ? function.ParameterTypes.All(SupportedCompositionArgument)
                                && (function.ReturnType.Primitive == PrimitiveType.Void || SupportedCompositionArgument(function.ReturnType))
                            : argument.Primitive is { } primitive ? primitive != PrimitiveType.Void
                            : argument.ArrayElement is { } element ? SupportedCompositionArgument(element)
                            : argument.GenericInstance is { } generic ? generic.TypeArguments.All(SupportedCompositionArgument)
                            : argument.ClassType is { GenericParameterNames.Count: 0 }
                            || argument.ImportedType is { } imported && imported.TypeArguments.Count == imported.GenericArity && imported.TypeArguments.All(SupportedCompositionArgument));
                        var localBound = leaf.ClassType ?? leaf.GenericInstance?.Definition;
                        var scalar = leaf.Primitive is { } primitive && primitive is not (PrimitiveType.Void or PrimitiveType.Value or PrimitiveType.RuntimeTypeHandle or PrimitiveType.String);
                        Require(SupportedCompositionArgument(leaf) && (intersectionBound
                            ? localBound is { IsStatic: false, IsValueType: false } || leaf.ImportedType is { IsValueType: false }
                            : scalar || leaf.Primitive == PrimitiveType.String || leaf.FunctionSignature is not null || localBound is { IsStatic: false } || leaf.ImportedType is not null),
                            "unsupported composition alternative; intersections require nominal references");
                        if (intersectionBound)
                            Require(localBound is { } bound ? !types[System.Array.IndexOf(signatureOwners, bound)].IsSealedClass
                                : leaf.ImportedType is { } external && ExtendableExternal(external),
                                "intersection bounds require resolved interfaces or non-sealed reference classes");
                        return leaf;
                    }
                }
                if (element.TryGetProperty("FunctionReturn", out var operand))
                {
                    Shape(element, "FunctionReturn");
                    return SignatureType.FunctionReturn(ReadType(operand, false, allowSelf: allowSelf, allowComposition: allowComposition));
                }
                if (element.TryGetProperty("Function", out var function))
                {
                    Shape(element, "Function"); Shape(function, "parameters", "returns", "no_result");
                    bool noResult = function.GetProperty("no_result").GetBoolean();
                    var returns = ReadType(function.GetProperty("returns"), noResult, allowComposition: allowComposition);
                    Require(noResult == (returns.Primitive == PrimitiveType.Void), "function result convention mismatch");
                    return SignatureType.Function(new MethodSignature(returns, Array(function, "parameters", 16).Select(p => ReadType(p, false, allowComposition: allowComposition))));
                }
                if (element.TryGetProperty("Ptr", out var pointer))
                {
                    Shape(element, "Ptr");
                    return SignatureType.PointerTo(ReadType(pointer, true));
                }
                if (element.TryGetProperty("ByRef", out var target))
                {
                    Require(allowByReference, "byref only supported in method parameters or locals");
                    Shape(element, "ByRef");
                    return SignatureType.ByReference(ReadType(target, false, allowSelf: allowSelf, allowComposition: allowComposition));
                }
                if (element.TryGetProperty("TypeParameter", out var typeParameter))
                {
                    Shape(element, "TypeParameter");
                    int ordinal = typeParameter.GetInt32(); Require(ordinal >= 0 && ordinal < typeArity, "type parameter outside scope");
                    return SignatureType.TypeParameter(ordinal);
                }
                if (element.TryGetProperty("MethodTypeParameter", out var parameter))
                {
                    Shape(element, "MethodTypeParameter");
                    int ordinal = parameter.GetInt32(); Require(ordinal >= 0 && ordinal < genericArity, "method parameter outside scope");
                    return SignatureType.MethodParameter(ordinal);
                }
                if (element.TryGetProperty("ArrayRef", out var arrayElement))
                {
                    Require(allowArray, "array signature unsupported here"); Shape(element, "ArrayRef");
                    return SignatureType.ArrayOf(ReadType(arrayElement, false, allowSelf: allowSelf));
                }
                if (element.TryGetProperty("Constructed", out var construction))
                {
                    Shape(element, "Constructed"); Shape(construction, "definition", "arguments");
                    var definition = types.FindIndex(t => t.NativeName == Text(construction, "definition") && !t.IsStatic && t.GenericNames.Length > 0);
                    var arguments = Array(construction, "arguments", 32).Select(a => ReadType(a, false, allowSelf: allowSelf, allowComposition: allowComposition)).ToArray();
                    if (arguments.Any(a => a.ContainsComposition))
                    {
                        // Read-only snapshot construction; ordinary builder construction
                        // deliberately continues to reject composition storage.
                        Require(allowComposition,
                            "composition wrapper is unsupported in this signature position");
                        if (definition < 0)
                        {
                            var external = ImportExternalType(signatureGraph, Text(construction, "definition"), arguments.Length,
                                referenceIdentities, valueTypeReferences, nativeTypeAliases);
                            Require(arguments.All(a => a.NestingDepth < 16),
                                "composition wrapper nesting exceeds limit");
                            // Declaration kind and constraints are checked against the exact resolved
                            // dependency before callable import. The reader retains its identity only.
                            return new ImportedTypeReference(signatureGraph, external.AssemblyIdentity, external.Namespace,
                                external.Name, external.GenericArity, arguments, external.IsValueType, external.DeclaringType);
                        }
                        var wrapper = signatureOwners[definition];
                        Require(!wrapper.IsInterface && !wrapper.IsStatic &&
                            wrapper.GenericParameterNames.Count == arguments.Length &&
                            wrapper.GenericConstraints.Count == 0 && wrapper.SpecialConstraints.Count == 0 &&
                            arguments.All(a => a.NestingDepth < 16), "unsupported composition wrapper construction");
                        return new GenericTypeInstance(wrapper, arguments);
                    }
                    return definition >= 0 ? signatureOwners[definition].MakeGenericInstance(arguments)
                        : ImportExternalType(signatureGraph, Text(construction, "definition"), arguments.Length, referenceIdentities, valueTypeReferences, nativeTypeAliases).MakeGenericInstance(arguments);
                }
                Shape(element, "Named");
                var index = types.FindIndex(t => t.NativeName == Text(element, "Named") && !t.IsStatic);
                return index >= 0 ? (SignatureType)signatureOwners[index]
                    : ImportExternalType(signatureGraph, Text(element, "Named"), 0, referenceIdentities, valueTypeReferences, nativeTypeAliases);
            }
            AttributeRow ReadAttribute(JsonElement attribute)
            {
                var fields = new List<string> { "constructor", "arguments" };
                if (attribute.TryGetProperty("target_token", out _)) fields.Add("target_token");
                if (attribute.TryGetProperty("named_arguments", out _)) fields.Add("named_arguments");
                Shape(attribute, fields.ToArray());
                var constructor = attribute.GetProperty("constructor"); Shape(constructor, "name", "owner", "instance", "parameters");
                var ownerValue = constructor.GetProperty("owner"); Shape(ownerValue, "Named");
                Require(constructor.GetProperty("instance").GetBoolean() && Text(constructor, "name") == Text(ownerValue, "Named") + "..ctor", "invalid attribute constructor");
                var owner = ReadType(ownerValue, false);
                Require(owner.ClassType is { IsValueType: false, IsStatic: false, GenericParameterNames.Count: 0 } || owner.ImportedType is { IsValueType: false, GenericArity: 0 }, "invalid attribute type");
                var parameters = Array(constructor, "parameters", 256);
                var arguments = Array(attribute, "arguments", 256);
                Require(parameters.Length == arguments.Length, "attribute argument count mismatch");
                CustomAttributeArgument DecodeValue(SignatureType type, JsonElement argument)
                {
                    if (CustomAttributeArgument.IsTypeDescriptor(type))
                    {
                        Shape(argument, "Type");
                        return new(type, new CustomAttributeTypeValue(ReadType(argument.GetProperty("Type"), false)));
                    }
                    string key = type.Primitive?.ToString() ?? "Int32";
                    Require(key is "String" or "Int32" or "Boolean", "unsupported attribute parameter");
                    Require(type.Primitive is not null || type.ClassType is { IsEnum: true } || type.ImportedType is { IsValueType: true, GenericArity: 0 }, "attribute nominal parameter must be an Int32 enum");
                    Shape(argument, key);
                    var value = argument.GetProperty(key);
                    return new(type, key switch
                    {
                        "String" => value.ValueKind == JsonValueKind.Null ? null : value.GetString(),
                        "Int32" => value.GetInt32(),
                        _ => value.GetBoolean()
                    });
                }
                var decoded = parameters.Select((parameter, i) => DecodeValue(ReadType(parameter, false), arguments[i])).ToArray();
                var named = new List<CustomAttributeNamedArgument>();
                var names = new HashSet<string>(StringComparer.Ordinal);
                if (attribute.TryGetProperty("named_arguments", out _))
                    foreach (var argument in Array(attribute, "named_arguments", 256))
                    {
                        Shape(argument, "name", "is_field", "value");
                        string name = Text(argument, "name");
                        Require(names.Add(name), "duplicate named attribute argument");
                        var value = argument.GetProperty("value");
                        Require(value.ValueKind == JsonValueKind.Object && value.EnumerateObject().Count() == 1, "invalid named attribute value");
                        var key = value.EnumerateObject().Single().Name;
                        var type = key switch { "String" => PrimitiveType.String, "Int32" => PrimitiveType.Int32, "Boolean" => PrimitiveType.Boolean, _ => throw new InvalidDataException("unsupported named attribute type") };
                        named.Add(new(name, argument.GetProperty("is_field").GetBoolean(), DecodeValue(type, value)));
                    }
                return new(owner, decoded) { Named = named.ToArray() };
            }
            var assemblyAttributes = manifest.TryGetProperty("custom_attributes", out _)
                ? Array(manifest, "custom_attributes", 256).Select(attribute =>
                {
                    Require(!attribute.TryGetProperty("target_token", out _), "assembly attribute cannot target a member token");
                    return ReadAttribute(attribute);
                }).ToArray() : [];
            foreach (var type in types)
                foreach (var group in type.RawAttributes.GroupBy(a => a.TryGetProperty("target_token", out var token) ? token.GetUInt32() : 0u))
                {
                    Require(group.Count() <= 256, "too many attributes on a declaration");
                    if (group.Key == 0)
                    {
                        Require(group.All(a => !a.TryGetProperty("target_token", out _)), "invalid attribute target");
                        type.Attributes.AddRange(group.Select(ReadAttribute));
                    }
                    else if (System.Array.IndexOf(type.GenericTokens, group.Key) is var genericPosition && genericPosition >= 0)
                        type.GenericAttributes.Add(genericPosition, group.Select(ReadAttribute).ToArray());
                    else
                    {
                        Require(type.AttributeTargets.Contains(group.Key), "attribute target does not belong to declaring type");
                        type.MemberAttributes.Add(group.Key, group.Select(ReadAttribute).ToArray());
                    }
                }
            for (int typeIndex = 0; typeIndex < types.Count; typeIndex++)
            {
                var type = types[typeIndex];
                typeArity = type.GenericNames.Length;
                for (int fieldIndex = 0; fieldIndex < type.Fields.Length; fieldIndex++)
                {
                    var field = type.Fields[fieldIndex];
                    var storage = ReadType(field.Type, false, allowComposition: !type.IsInterface);
                    if (storage.ContainsComposition) signatureGraph.RegisterCompositionStorage(storage);
                    type.Fields[fieldIndex] = field with { Signature = storage };
                    if (type.EnumMembers is null) signatureOwners[typeIndex].AddField(field.Name, storage, field.Visibility, field.IsReadOnly);
                }
            }
            for (int typeIndex = 0; typeIndex < types.Count; typeIndex++)
            {
                var type = types[typeIndex]; typeArity = type.GenericNames.Length;
                for (int f = 0; f < type.StaticFields.Length; f++)
                {
                    var field = type.StaticFields[f]; var storage = ReadType(field.Type, false);
                    type.StaticFields[f] = field with { Signature = storage };
                    signatureOwners[typeIndex].AddField(field.Name, storage, field.Visibility, field.IsReadOnly, isStatic: true);
                }
            }
            for (int i = 0; i < types.Count; i++)
                foreach (var field in types[i].LiteralFields)
                    signatureOwners[i].Definition.Fields.Add(new FieldDefinition(field.Name, field.Attributes, LiteralConstant.Type(field.Value), field.Value));
            signatureGraph.ValidateValueLayouts();
            typeArity = 0;
            string TypeKey(SignatureType type) => type.FunctionReturnOperand is { } operand ? "return:" + TypeKey(operand) : type.PointerElement is { } pointer ? "pointer:" + TypeKey(pointer) : type.Tuple is { } tuple ? "tuple:" + JsonSerializer.Serialize(tuple.ElementTypes.Select(TypeKey)) : type.Composition is { } composition ? composition.Kind + JsonSerializer.Serialize(composition.Constituents.Select(TypeKey).Order(StringComparer.Ordinal)) : type.IsSelf ? "self" : type.FunctionSignature is { } function ? "function:" + TypeKey(function.ReturnType) + "(" + string.Join(",", function.ParameterTypes.Select(TypeKey)) + ")" : type.ByReferenceElement is { } target ? "byref:" + TypeKey(target) : type.ImportedType is { } imported ? "external:" + JsonSerializer.Serialize(new { imported.AssemblyIdentity, imported.Namespace, imported.Name, Arguments = imported.TypeArguments.Select(TypeKey).ToArray() }) : type.GenericInstance is { } instance ? "constructed:" + System.Array.IndexOf(signatureOwners, instance.Definition) + "<" + string.Join(",", instance.TypeArguments.Select(TypeKey)) + ">" : type.TypeParameterIndex is { } ordinal ? "type:" + ordinal : type.MethodParameterIndex is { } index ? "method:" + index : type.ArrayElement is { } element ? "array:" + TypeKey(element)
                : type.ClassType is { } c ? "class:" + System.Array.IndexOf(signatureOwners, c) : "primitive:" + type.Primitive;
            var methods = new List<MethodRow>();
            var methodNames = new List<string>();
            var parameterTokens = new HashSet<int>();
            var counts = new Dictionary<int, int>();
            var seenMethods = new HashSet<(int Owner, string Namespace, string Name, string Parameters)>();
            foreach (var method in Array(root, "functions", DefinitionLimits.NativeMethodRows))
            {
                var fields = new List<string> { "name", "owner", "parameters", "returns", "no_result", "origin", "body" };
                if (method.TryGetProperty("function_type", out _)) fields.Add("function_type");
                if (method.TryGetProperty("boxed_arguments", out _)) fields.Add("boxed_arguments");
                if (method.TryGetProperty("parameter_names", out _)) fields.Add("parameter_names");
                if (method.TryGetProperty("parameter_defaults", out _)) fields.Add("parameter_defaults");
                if (method.TryGetProperty("custom_attributes", out _)) fields.Add("custom_attributes");
                if (method.TryGetProperty("out_parameters", out _)) fields.Add("out_parameters");
                var genericNames = method.TryGetProperty("generic_parameters", out _) ? Array(method, "generic_parameters", 32).Select(p => p.GetString() ?? throw new InvalidDataException("null generic name")).ToArray() : [];
                genericArity = genericNames.Length;
                if (method.TryGetProperty("generic_parameters", out _)) fields.Add("generic_parameters");
                if (method.TryGetProperty("generic_constraints", out _)) fields.Add("generic_constraints");
                if (method.TryGetProperty("locals", out _)) fields.Add("locals");
                var ns = "";
                if (method.TryGetProperty("namespace", out var scope))
                {
                    fields.Add("namespace"); ns = scope.GetString() ?? throw new InvalidDataException("null function namespace");
                    FunctionNamespaceEncoding.Validate(ns);
                }
                var instance = false;
                if (method.TryGetProperty("instance", out var instanceValue)) { fields.Add("instance"); instance = instanceValue.GetBoolean(); }
                bool receiverByRef = false;
                if (method.TryGetProperty("receiver_byref", out var byRefReceiver)) { fields.Add("receiver_byref"); receiverByRef = byRefReceiver.GetBoolean(); }
                var visibility = MethodVisibility.Public;
                if (method.TryGetProperty("visibility", out var access))
                {
                    fields.Add("visibility");
                    visibility = access.GetString() switch
                    {
                        "public" => MethodVisibility.Public,
                        "internal" => MethodVisibility.Internal,
                        "private" => MethodVisibility.Private,
                        "protected" => MethodVisibility.Protected,
                        _ => throw new InvalidDataException("unsupported native method visibility")
                    };
                }
                bool isAbstract = method.TryGetProperty("is_abstract", out var abstractFlag);
                bool isVirtual = method.TryGetProperty("is_virtual", out var virtualFlag);
                bool isOverride = method.TryGetProperty("is_override", out var overrideFlag);
                if (isOverride) { fields.Add("is_override"); Require(overrideFlag.GetBoolean(), "override flag must be true"); }
                if (isAbstract) { fields.Add("is_abstract"); Require(abstractFlag.GetBoolean(), "abstract flag must be true"); }
                if (isVirtual) { fields.Add("is_virtual"); Require(virtualFlag.GetBoolean(), "virtual flag must be true"); }
                if (method.TryGetProperty("interface_implementations", out _)) fields.Add("interface_implementations");
                ushort implementationAttributes = 0;
                if (method.TryGetProperty("impl_flags", out var implementation))
                {
                    fields.Add("impl_flags");
                    implementationAttributes = implementation.GetUInt16();
                    Require(implementationAttributes == 0x1000 || (implementationAttributes & ~0x108) == 0, "unsupported method implementation flags");
                }
                NativeImportDefinition? nativeImport = null;
                if (method.TryGetProperty("pinvoke", out var importMetadata))
                {
                    fields.Add("pinvoke");
                    nativeImport = NativeImportDefinition.Read(importMetadata);
                }
                Shape(method, fields.ToArray());
                var origin = method.GetProperty("origin");
                var originFields = new List<string> { "assembly", "module", "name", "token", "member_access", "parameter_tokens" };
                if (origin.TryGetProperty("generic_parameter_tokens", out _)) originFields.Add("generic_parameter_tokens");
                var genericTokens = ReadGenericTokens(origin, genericNames.Length);
                if (origin.TryGetProperty("nullable_annotations", out _)) originFields.Add("nullable_annotations");
                if (origin.TryGetProperty("return_token", out _)) originFields.Add("return_token");
                Shape(origin, originFields.ToArray());
                var name = Text(origin, "name"); Require(name.Length is > 0 and <= 1024, "invalid native method name"); CheckName(name);
                var owner = method.GetProperty("owner"); int ownerIndex = -1;
                if (owner.ValueKind != JsonValueKind.Null)
                {
                    var primitiveOwner = owner.ValueKind == JsonValueKind.String;
                    var construction = default(JsonElement);
                    var constructed = !primitiveOwner && owner.TryGetProperty("Constructed", out construction);
                    if (!primitiveOwner) Shape(owner, constructed ? "Constructed" : "Named");
                    if (constructed) Shape(construction, "definition", "arguments");
                    var ownerName = primitiveOwner ? (owner.GetString() == "Value" ? "System.Runtime.Value" : "System." + (owner.GetString() == "Char" ? "Character" : ReadPrimitive(owner.GetString(), false).ToString())) : constructed ? Text(construction, "definition") : Text(owner, "Named");
                    ownerIndex = types.FindIndex(t => t.NativeName == ownerName); Require(ownerIndex >= 0, "missing native method owner");
                    Require(!types[ownerIndex].PrimitiveReference, "primitive reference cannot declare members");
                    Require(types[ownerIndex].EnumMembers is null && primitiveOwner == (types[ownerIndex].NativePrimitive is not null || types[ownerIndex].NativeGrapheme), "invalid native owner representation");
                    Require(!primitiveOwner || name is not (".ctor" or ".cctor") || name == ".ctor" && types[ownerIndex].NativePrimitive == PrimitiveType.String, "runtime primitive constructor is unsupported");
                    var arity = types[ownerIndex].GenericNames.Length;
                    Require(constructed == (arity > 0), "open owner construction required");
                    if (constructed)
                    {
                        var arguments = Array(construction, "arguments", 32);
                        Require(arguments.Length == arity, "owner argument count mismatch");
                        for (int i = 0; i < arguments.Length; i++) { Shape(arguments[i], "TypeParameter"); Require(arguments[i].GetProperty("TypeParameter").GetInt32() == i, "method owner must be open definition"); }
                    }
                }
                else Require(methods.All(m => m.Owner < 0), "global functions must precede type methods");
                Require(methods.Count == 0 || methods[^1].Owner <= ownerIndex, "native owner declaration order mismatch");
                typeArity = ownerIndex < 0 ? 0 : types[ownerIndex].GenericNames.Length;
                // Declaration reads preserve structural signatures independently of execution support.
                var allowComposition = implementationAttributes == 0 && nativeImport is null;
                if (method.TryGetProperty("locals", out _))
                    foreach (var local in Array(method, "locals", 1024)) _ = ReadType(local, false, allowByReference: true, allowComposition: allowComposition);
                var parameters = Array(method, "parameters", 256);
                var parameterTypes = parameters.Select(p => ReadType(p, false, allowByReference: true, allowSelf: ownerIndex >= 0 && types[ownerIndex].IsInterface, allowComposition: allowComposition)).ToArray();
                var methodConstraints = new List<(int Parameter, SignatureType Type, int Owner, bool SignatureBound)>();
                var methodSpecialConstraints = new Dictionary<int, TypeParameterConstraints>();
                if (method.TryGetProperty("generic_constraints", out _))
                    foreach (var constraint in Array(method, "generic_constraints", 128))
                    {
                        Shape(constraint, "parameter", "kind");
                        var parameter = constraint.GetProperty("parameter").GetInt32();
                        var kind = constraint.GetProperty("kind");
                        Require(parameter >= 0 && parameter < genericArity, "invalid method constraint ordinal");
                        if (kind.ValueKind == JsonValueKind.String)
                        {
                            var flag = kind.GetString() switch
                            {
                                "ReferenceType" => TypeParameterConstraints.ReferenceType,
                                "ValueType" => TypeParameterConstraints.ValueType,
                                "DefaultConstructor" => TypeParameterConstraints.DefaultConstructor,
                                "FunctionType" => TypeParameterConstraints.FunctionType,
                                _ => throw new InvalidDataException("unsupported method category constraint")
                            };
                            var existing = methodSpecialConstraints.GetValueOrDefault(parameter);
                            Require(!existing.HasFlag(flag) && TypeBuilder.ValidSpecialConstraintFlags(existing | flag) &&
                                (flag != TypeParameterConstraints.FunctionType || !methodConstraints.Any(c => c.Parameter == parameter)), "invalid or duplicate method category constraint");
                            methodSpecialConstraints[parameter] = existing | flag;
                            continue;
                        }
                        Require(methodSpecialConstraints.GetValueOrDefault(parameter) != TypeParameterConstraints.FunctionType, "function constraint cannot have type bounds");
                        Shape(kind, "TypeBound");
                        var rawBound = kind.GetProperty("TypeBound");
                        var structural = rawBound.ValueKind == JsonValueKind.Object &&
                            (rawBound.TryGetProperty("Union", out _) || rawBound.TryGetProperty("Intersection", out _));
                        var bound = ReadType(rawBound, false, allowComposition: structural);
                        var constructed = MethodBuilder.SupportsConstructedInterfaceBound(bound, genericArity);
                        var boundOwner = System.Array.IndexOf(signatureOwners, bound.ClassType);
                        Require(parameter >= 0 && parameter < genericArity &&
                            (constructed || structural || boundOwner >= 0 && !types[boundOwner].IsValueType && !types[boundOwner].IsStatic && types[boundOwner].GenericNames.Length == 0 ||
                             bound.ImportedType is { GenericArity: 0, IsValueType: false, DeclaringType: null }) &&
                            !methodConstraints.Any(c => c.Parameter == parameter && Equals(c.Type, bound)), "unsupported or duplicate method type bound");
                        methodConstraints.Add((parameter, bound, boundOwner, structural || constructed));
                    }
                Require(!methodConstraints.Where(c => !c.SignatureBound && c.Owner >= 0 && !types[c.Owner].IsInterface)
                    .GroupBy(c => c.Parameter).Any(group => group.Count() > 1), "multiple method class bounds");
                var noResult = method.GetProperty("no_result").GetBoolean();
                var resultType = ReadType(method.GetProperty("returns"), noResult, allowSelf: ownerIndex >= 0 && types[ownerIndex].IsInterface, allowComposition: allowComposition);
                Require(noResult == (resultType == PrimitiveType.Void), "inconsistent native result");
                Require(ownerIndex < 0 || ns.Length == 0, "type method cannot declare a function namespace");
                Require(!instance || ownerIndex >= 0 && !types[ownerIndex].IsStatic, "instance method requires a nonstatic owner");
                Require(receiverByRef == (instance && types[ownerIndex].IsValueType), "value instance receiver must be byref");
                var interfaceOwner = ownerIndex >= 0 && types[ownerIndex].IsInterface;
                bool objectSlot = ownerIndex >= 0 && types[ownerIndex].IsObjectRoot && isVirtual && !isOverride;
                Require(!objectSlot || instance && !isAbstract && visibility == MethodVisibility.Public &&
                    MethodDefinition.IsNativeObjectSlot(name, new(resultType, parameterTypes, genericNames), signatureGraph.Types[ownerIndex]), "invalid native Object slot");
                Require(!interfaceOwner || name == ".cctor" || isAbstract && isVirtual == instance || !instance && !isAbstract && !isVirtual && !isOverride, "interface method flags mismatch");
                Require(!isAbstract || interfaceOwner || instance && types[ownerIndex].IsAbstractClass && isVirtual, "abstract method requires an abstract owner");
                Require(!isAbstract || visibility == MethodVisibility.Public && name != ".ctor" && (genericArity == 0 || interfaceOwner && instance) &&
                    method.GetProperty("body").GetArrayLength() == 0 && (!method.TryGetProperty("locals", out var interfaceLocals) || interfaceLocals.GetArrayLength() == 0), "invalid abstract method");
                Require(!isVirtual || instance && visibility == MethodVisibility.Public && (genericArity == 0 || interfaceOwner) && name != ".ctor" &&
                    (interfaceOwner || !types[ownerIndex].IsValueType || isOverride && types[ownerIndex].IsValueType), "unsupported virtual method");
                Require(!isOverride || isVirtual && !interfaceOwner && !types[ownerIndex].IsObjectRoot, "invalid override flags");
                var initializer = name == ".cctor";
                Require(!initializer || ownerIndex >= 0 && !instance && !isVirtual && !isAbstract && !isOverride &&
                    visibility == MethodVisibility.Private && resultType == PrimitiveType.Void && parameters.Length == 0 &&
                    genericArity == 0 && implementationAttributes == 0 && nativeImport is null, "invalid type initializer");
                var constructor = instance && name == ".ctor";
                Require(!constructor || resultType == PrimitiveType.Void && genericArity == 0, "constructor must be nongeneric with no result");
                var expectedName = implementationAttributes == 0x1000 ? (ns.Length == 0 ? name : ns + "." + name) : isVirtual && !interfaceOwner ? types[ownerIndex].NativeName + "." + name : constructor || initializer ? types[ownerIndex].NativeName + "." + name : (ownerIndex < 0 ? moduleName + ".F_" : types[ownerIndex].NativeName + ".M_") + Convert.ToHexString(Encoding.UTF8.GetBytes(ownerIndex < 0 ? FunctionNamespaceEncoding.Encode(ns, name) : name));
                Require(Text(method, "name") == expectedName || ownerIndex >= 0 && (types[ownerIndex].IsObjectRoot || types[ownerIndex].NativePrimitive is not null || types[ownerIndex].NativeGrapheme) &&
                    Text(method, "name") == types[ownerIndex].NativeName + "." + name, "native callable name mismatch");
                Origin(origin, identityText, identity, name, 0x06000001 + methods.Count);
                Require(Text(origin, "member_access") == (visibility == MethodVisibility.Internal ? "Assembly" : visibility == MethodVisibility.Protected ? "Family" : visibility.ToString()), "native method visibility mismatch");
                Require(visibility != MethodVisibility.Protected || ownerIndex >= 0 && instance && name == ".ctor", "protected native member must be an instance constructor");
                Require(ownerIndex >= 0 || visibility != MethodVisibility.Private, "private native global function unsupported");
                uint? returnToken = origin.TryGetProperty("return_token", out var returnTokenNode) ? returnTokenNode.GetUInt32() : null;
                if (returnToken is uint rt) Require(rt >> 24 == 8 && (rt & 0xffffff) > 0 && parameterTokens.Add((int)rt), "invalid or duplicate native return token");
                var tokens = Array(origin, "parameter_tokens", 256);
                Require(tokens.Length == parameters.Length && tokens.All(t => t.GetInt32() == 0 ||
                    (t.GetInt32() >> 24 == 8 && (t.GetInt32() & 0xffffff) > 0 && parameterTokens.Add(t.GetInt32()))), "invalid or duplicate native parameter token");
                var nullableAnnotations = new Dictionary<int, NullableAnnotation>();
                if (origin.TryGetProperty("nullable_annotations", out _))
                    foreach (var annotation in Array(origin, "nullable_annotations", 257))
                    {
                        Shape(annotation, "position", "flags", "uniform");
                        int position = annotation.GetProperty("position").GetInt32();
                        var flags = Array(annotation, "flags", 4096).Select(f => f.GetInt32()).ToArray();
                        bool uniform = annotation.GetProperty("uniform").GetBoolean();
                        Require(position >= -1 && position < parameters.Length && flags.Length > 0 && flags.All(f => f is >= 0 and <= 2) && (!uniform || flags.Length == 1), "invalid native nullable annotation");
                        Require(nullableAnnotations.TryAdd(position, new NullableAnnotation(flags.Select(f => (byte)f), uniform)), "duplicate native nullable annotation");
                    }
                int? parameterArray = null;
                var methodAttributes = new List<AttributeRow>();
                var returnAttributes = new List<AttributeRow>();
                var genericAttributes = new Dictionary<int, List<AttributeRow>>();
                var parameterAttributes = new Dictionary<int, List<AttributeRow>>();
                if (method.TryGetProperty("custom_attributes", out _))
                {
                    var attributes = Array(method, "custom_attributes", 4096);
                    foreach (var attribute in attributes)
                    {
                        if (!attribute.TryGetProperty("target_token", out _))
                        {
                            Require(methodAttributes.Count < 256, "too many method attributes");
                            methodAttributes.Add(ReadAttribute(attribute));
                            continue;
                        }
                        var genericPosition = System.Array.IndexOf(genericTokens, attribute.GetProperty("target_token").GetUInt32());
                        if (genericPosition >= 0)
                        {
                            if (!genericAttributes.TryGetValue(genericPosition, out var values)) genericAttributes.Add(genericPosition, values = []);
                            Require(values.Count < 256, "too many generic parameter attributes");
                            values.Add(ReadAttribute(attribute));
                            continue;
                        }
                        if (returnToken is uint returnAttributeToken && attribute.GetProperty("target_token").GetUInt32() == returnAttributeToken)
                        {
                            Require(returnAttributes.Count < 256, "too many return attributes");
                            returnAttributes.Add(ReadAttribute(attribute));
                            continue;
                        }
                        var markerName = Text(attribute.GetProperty("constructor"), "name");
                        if (markerName != "System.ParamArrayAttribute..ctor")
                        {
                            int parameter = System.Array.FindIndex(tokens, t => t.GetUInt32() == attribute.GetProperty("target_token").GetUInt32());
                            Require(parameter >= 0 && tokens[parameter].GetUInt32() != 0, "attribute target does not belong to parameter");
                            if (!parameterAttributes.TryGetValue(parameter, out var values)) parameterAttributes.Add(parameter, values = []);
                            Require(values.Count < 256, "too many parameter attributes");
                            var decodedAttribute = ReadAttribute(attribute);
                            if (decodedAttribute.Owner.ClassType is { Namespace: "System", Name: "ParamArrayAttribute" } ||
                                decodedAttribute.Owner.ImportedType is { Namespace: "System", Name: "ParamArrayAttribute", DeclaringType: null })
                            {
                                Require(parameterArray is null && decodedAttribute.Arguments.Length == 0 && decodedAttribute.Named.Length == 0,
                                    "invalid or duplicate native parameter-array marker");
                                Require(parameter == parameterTypes.Length - 1 && parameterTypes[parameter].ArrayElement is not null,
                                    "parameter-array marker requires the final by-value vector parameter token");
                                parameterArray = parameter;
                            }
                            values.Add(decodedAttribute);
                            continue;
                        }
                        Require(parameterArray is null, "duplicate parameter-array marker");
                        Shape(attribute, "constructor", "arguments", "target_token");
                        var markerConstructor = attribute.GetProperty("constructor"); Shape(markerConstructor, "name", "owner", "instance", "parameters");
                        var marker = markerConstructor.GetProperty("owner"); Shape(marker, "Named");
                        Require(Text(markerConstructor, "name") == "System.ParamArrayAttribute..ctor" && Text(marker, "Named") == "System.ParamArrayAttribute" &&
                            markerConstructor.GetProperty("instance").GetBoolean() && Array(markerConstructor, "parameters", 0).Length == 0 && Array(attribute, "arguments", 0).Length == 0 &&
                            nativeTypeAliases.TryGetValue(("System.ParamArrayAttribute", 0), out var markerAlias) && markerAlias.Namespace == "System" && markerAlias.Name == "ParamArrayAttribute" && !markerAlias.ValueType &&
                            nativeModuleAliases[markerAlias.Assembly].Module == "System", "unsupported parameter-array marker identity");
                        int position = System.Array.FindIndex(tokens, t => t.GetInt32() == attribute.GetProperty("target_token").GetInt32());
                        Require(position >= 0 && position == parameterTypes.Length - 1 && tokens[position].GetInt32() != 0 && parameterTypes[position].ArrayElement is not null,
                            "parameter-array marker requires the final by-value vector parameter token");
                        parameterArray = position;
                        if (!parameterAttributes.TryGetValue(position, out var parameterValues)) parameterAttributes.Add(position, parameterValues = []);
                        Require(parameterValues.Count < 256, "too many parameter attributes");
                        parameterValues.Add(ReadAttribute(attribute));
                    }
                }
                Require(method.GetProperty("body").ValueKind == JsonValueKind.Array, "native body array required");
                Require(seenMethods.Add((ownerIndex, ns, name, genericArity + ":" + string.Join(",", parameterTypes.Select(TypeKey)))), "duplicate native signature");
                counts.TryGetValue(ownerIndex, out int count); Require(count < (ownerIndex < 0 ? 4096 : 256), "too many methods per owner"); counts[ownerIndex] = count + 1;
                var parameterDefaults = new Dictionary<int, ParameterDefaultValue>();
                if (method.TryGetProperty("parameter_defaults", out _))
                {
                    var defaults = Array(method, "parameter_defaults", 256);
                    Require(defaults.Length == 0 || defaults.Length == parameterTypes.Length, "parameter defaults must align with signature");
                    for (int i = 0; i < defaults.Length; i++)
                    {
                        if (defaults[i].ValueKind == JsonValueKind.Null) continue;
                        var value = ParameterDefaultValue.Decode(defaults[i]);
                        value.Validate(parameterTypes[i]);
                        parameterDefaults.Add(i, value);
                    }
                }
                var parameterNames = new Dictionary<int, string>();
                if (method.TryGetProperty("parameter_names", out _))
                {
                    var names = Array(method, "parameter_names", 256);
                    Require(names.Length == parameterTypes.Length, "parameter names must align with signature");
                    for (int i = 0; i < names.Length; i++)
                    {
                        if (names[i].ValueKind == JsonValueKind.Null) continue;
                        var parameterName = names[i].GetString();
                        Require(parameterName is { Length: > 0 and <= 1024 } && !parameterName.Any(char.IsControl), "invalid parameter name");
                        parameterNames.Add(i, parameterName!);
                    }
                }
                var explicitMappings = new List<(SignatureType Owner, string Name)>();
                if (method.TryGetProperty("interface_implementations", out _))
                {
                    Require(instance && !interfaceOwner && !isOverride && !constructor && genericArity == 0 && visibility == MethodVisibility.Private,
                        "explicit mapping requires a private nongeneric concrete instance body");
                    foreach (var mapping in Array(method, "interface_implementations", 128))
                    {
                        Shape(mapping, "name", "owner", "instance", "parameters");
                        Require(mapping.GetProperty("instance").GetBoolean(), "explicit target must be instance");
                        var targetOwner = ReadType(mapping.GetProperty("owner"), false);
                        Require(targetOwner.ImportedType is not null || (targetOwner.GenericInstance?.Definition ?? targetOwner.ClassType)?.IsInterface == true,
                            "explicit target must be nominal interface");
                        var ownerJson = mapping.GetProperty("owner");
                        var ownerName = ownerJson.TryGetProperty("Constructed", out var constructedOwner)
                            ? Text(constructedOwner, "definition") : Text(ownerJson, "Named");
                        var targetName = Text(mapping, "name");
                        var prefix = ownerName + ".M_";
                        Require(targetName.StartsWith(prefix, StringComparison.Ordinal), "invalid explicit target name");
                        var memberName = Decode(targetName[prefix.Length..]);
                        Require(memberName.Length > 0 && Array(mapping, "parameters", 256).Select(p => ReadType(p, false, allowByReference: true)).SequenceEqual(parameterTypes), "explicit parameter mismatch");
                        Require(!explicitMappings.Any(m => Equals(m.Owner, targetOwner) && m.Name == memberName), "duplicate explicit mapping");
                        explicitMappings.Add((targetOwner, memberName));
                    }
                    Require(explicitMappings.Count != 0, "empty explicit mapping list");
                }
                if (implementationAttributes == 0x1000)
                    Require(ownerIndex < 0 && !instance && !isAbstract && !isVirtual && !isOverride &&
                        method.GetProperty("body").GetArrayLength() == 0 && (!method.TryGetProperty("locals", out var internalLocals) || internalLocals.GetArrayLength() == 0),
                        "internal calls require bodyless assembly functions");
                if (nativeImport is not null)
                {
                    Require(!instance && !isAbstract && !isVirtual && !isOverride && genericNames.Length == 0 &&
                        (ownerIndex < 0 || types[ownerIndex].GenericNames.Length == 0) && implementationAttributes == 0 && !constructor &&
                        method.GetProperty("body").GetArrayLength() == 0 && (!method.TryGetProperty("locals", out var nativeLocals) || nativeLocals.GetArrayLength() == 0),
                        "native imports require bodyless nongeneric static declarations");
                    Require(!method.TryGetProperty("out_parameters", out var nativeOutputs) || nativeOutputs.GetArrayLength() == 0, "native imports do not infer output marshalling");
                    nativeImport.Validate(new(resultType, parameterTypes));
                }
                var signature = new MethodSignature(resultType, parameterTypes, genericNames, method.TryGetProperty("out_parameters", out _) ? Array(method, "out_parameters", 256).Select(p => p.GetInt32()) : []);
                Require(!method.TryGetProperty("boxed_arguments", out _) || method.TryGetProperty("function_type", out _), "boxed arguments require a dependent function signature");
                if (method.TryGetProperty("function_type", out var projected))
                {
                    Require(root.GetProperty("format").GetInt32() == 6, "dependent signatures require native format 6");
                    var functionType = ReadType(projected, false);
                    var constrained = functionType.TypeParameterIndex is { } ti && ownerIndex >= 0 &&
                        types[ownerIndex].SpecialConstraints.GetValueOrDefault(ti) == TypeParameterConstraints.FunctionType ||
                        functionType.MethodParameterIndex is { } mi && methodSpecialConstraints.GetValueOrDefault(mi) == TypeParameterConstraints.FunctionType;
                    Require(constrained, "method signature requires a function-constrained parameter");
                    var boxed = method.TryGetProperty("boxed_arguments", out var boxedValue) ? ReadType(boxedValue, false) : null;
                    Require(boxed is null ? parameterTypes.Length == 0 && noResult :
                        parameterTypes.Length == 1 && parameterTypes[0].ArrayElement == boxed && resultType == boxed && !noResult,
                        "dependent method body signature disagrees with its argument representation");
                    Require(signature.OutParameters.Count == 0 && parameterNames.Count == 0 && parameterDefaults.Count == 0 && parameterArray is null && nullableAnnotations.Count == 0 && returnAttributes.Count == 0 && parameterAttributes.Count == 0,
                        "dependent signature cannot contain explicit parameter/result metadata");
                    signature = boxed is null ? MethodSignature.FromFunctionType(functionType, genericNames) : MethodSignature.InteropFunction(functionType, boxed, genericNames);
                }
                methods.Add(new(ns, name, ownerIndex, signature, visibility, instance, isOverride) { GenericAttributes = genericAttributes.ToDictionary(p => p.Key, p => p.Value.ToArray()), ReturnAttributes = returnAttributes.ToArray(), ParameterAttributes = parameterAttributes.ToDictionary(p => p.Key, p => p.Value.ToArray()), Attributes = methodAttributes.ToArray(), Virtual = isVirtual, Abstract = isAbstract, ObjectSlot = objectSlot, ImplementationAttributes = implementationAttributes, NativeImport = nativeImport, ParameterArrayIndex = parameterArray, NullableAnnotations = nullableAnnotations, ParameterNames = parameterNames, ParameterDefaults = parameterDefaults, SpecialConstraints = methodSpecialConstraints, TypeConstraints = methodConstraints.ToArray(), ExplicitInterfaces = explicitMappings.ToArray() }); methodNames.Add(Text(method, "name"));
            }
            nativeTypeAliases.TryGetValue(("System.Object", 0), out var externalRootAlias);
            if (externalRootAlias is not null)
                Require(externalRootAlias.Namespace == "System" && externalRootAlias.Name == "Object" &&
                    !externalRootAlias.ValueType && externalRootAlias.Declaring is null && signatureGraph.NativeObjectRoot is null,
                    "invalid external Object root alias");
            foreach (var method in methods.Where(m => m.Override))
            {
                MethodRow? inherited = null;
                MethodSignature? inheritedSignature = null;
                SignatureType current = signatureOwners[method.Owner].OpenSignature;
                int child = method.Owner;
                bool hasExternalBase = types[child].ExternalBase is not null;
                for (int parent = types[method.Owner].BaseIndex; parent >= 0; parent = types[parent].BaseIndex)
                {
                    var edge = types[child].BaseSignature!;
                    current = current.GenericInstance is { } instance ? instance.Substitute(edge) : edge;
                    SignatureType Project(SignatureType type) => current.GenericInstance?.Substitute(type) ?? type;
                    hasExternalBase |= types[parent].ExternalBase is not null;
                    inherited = methods.SingleOrDefault(m => m.Owner == parent && m.Instance && m.Name == method.Name &&
                        m.Signature.ParameterTypes.Select(Project).SequenceEqual(method.Signature.ParameterTypes));
                    if (inherited is not null)
                    {
                        inheritedSignature = new MethodSignature(Project(inherited.Signature.ReturnType),
                            inherited.Signature.ParameterTypes.Select(Project), inherited.Signature.GenericParameterNames, inherited.Signature.OutParameters);
                        break;
                    }
                    child = parent;
                }
                // External slots are checked against exact dependency definitions by the native linker.
                Require(inherited is not null ? inherited.Virtual && inheritedSignature!.Matches(method.Signature) : hasExternalBase ||
                    MethodDefinition.IsObjectOverride(method.Name, method.Signature, signatureGraph.NativeObjectRoot is null ? externalRootAlias?.Assembly : identity, signatureGraph.NativeObjectRoot) &&
                    (signatureGraph.NativeObjectRoot is not null || externalRootAlias is not null || nativeModuleAliases.Values.Count(m => m.Module == "System") == 1), "unsupported or incompatible native override");
            }
            genericArity = 0; typeArity = 0;
            var properties = new List<PropertyRow>();
            var usedAccessors = new HashSet<int>();
            for (int owner = 0; owner < typeElements.Length; owner++)
            {
                typeArity = types[owner].GenericNames.Length;
                var names = new HashSet<string>();
                foreach (var property in typeElements[owner].TryGetProperty("properties", out _) ? Array(typeElements[owner], "properties", 256) : [])
                {
                    Shape(property, property.TryGetProperty("init_only", out var initOnlyValue)
                        ? ["name", "instance", "parameters", "ty", "getter", "setter", "init_only"]
                        : ["name", "instance", "parameters", "ty", "getter", "setter"]);
                    var initOnly = initOnlyValue.ValueKind != JsonValueKind.Undefined && initOnlyValue.GetBoolean();
                    var name = Text(property, "name"); CheckName(name);
                    var indices = Array(property, "parameters", 256).Select(p => ReadType(p, false, allowSelf: types[owner].IsInterface)).ToArray();
                    Require(name.Length <= 1024 && names.Add(name + "(" + string.Join(",", indices.Select(TypeKey)) + ")"), "invalid or duplicate property");
                    var valueType = ReadType(property.GetProperty("ty"), false, allowSelf: types[owner].IsInterface);
                    var instance = property.GetProperty("instance").GetBoolean();
                    int Accessor(string key, bool setter)
                    {
                        var reference = property.GetProperty(key);
                        if (reference.ValueKind == JsonValueKind.Null) return -1;
                        Shape(reference, "name", "owner", "instance", "parameters");
                        var referenceOwner = reference.GetProperty("owner");
                        var primitiveOwner = referenceOwner.ValueKind == JsonValueKind.String;
                        var construction = default(JsonElement);
                        var constructed = !primitiveOwner && referenceOwner.TryGetProperty("Constructed", out construction);
                        if (!primitiveOwner) Shape(referenceOwner, constructed ? "Constructed" : "Named");
                        Require(primitiveOwner == (types[owner].NativePrimitive is not null || types[owner].NativeGrapheme), "invalid accessor owner representation");
                        Require(constructed == (typeArity > 0), "property accessor requires open owner construction");
                        if (constructed)
                        {
                            Shape(construction, "definition", "arguments");
                            var arguments = Array(construction, "arguments", 32);
                            Require(arguments.Length == typeArity, "property accessor owner arity mismatch");
                            for (int i = 0; i < arguments.Length; i++)
                            {
                                Shape(arguments[i], "TypeParameter");
                                Require(arguments[i].GetProperty("TypeParameter").GetInt32() == i, "property accessor requires canonical open owner");
                            }
                        }
                        var ownerName = primitiveOwner ? (referenceOwner.GetString() == "Value" ? "System.Runtime.Value" : "System." + (referenceOwner.GetString() == "Char" ? "Character" : ReadPrimitive(referenceOwner.GetString(), false).ToString())) : constructed ? Text(construction, "definition") : Text(referenceOwner, "Named");
                        Require(ownerName == types[owner].NativeName && reference.GetProperty("instance").GetBoolean() == instance, "property accessor owner/instance mismatch");
                        var parameters = Array(reference, "parameters", 256).Select(p => ReadType(p, false, allowByReference: true, allowSelf: types[owner].IsInterface)).ToArray();
                        Require(parameters.SequenceEqual(setter ? indices.Append(valueType) : indices), "property accessor parameters mismatch");
                        var candidates = methods.Select((m, i) => (m, i)).Where(p => p.m.Owner == owner && methodNames[p.i] == Text(reference, "name") && p.m.Signature.ParameterTypes.SequenceEqual(parameters)).ToArray();
                        Require(candidates.Length == 1, "missing or ambiguous property accessor");
                        var (method, index) = candidates[0];
                        Require(method.Instance == instance && method.Signature.GenericParameterNames.Count == 0 && method.Name != ".ctor" && method.Signature.ReturnType == (setter ? PrimitiveType.Void : valueType) && usedAccessors.Add(index), "incompatible or reused property accessor");
                        return index;
                    }
                    var getter = Accessor("getter", false); var setter = Accessor("setter", true);
                    Require(getter >= 0 || setter >= 0, "property needs an accessor");
                    Require(!initOnly || instance && setter >= 0, "init requires an instance setter");
                    properties.Add(new(owner, name, valueType, getter, setter, indices, initOnly));
                }
            }
            var entry = Text(root, "entry");
            uint entryPointToken = 0;
            if (entry.Length != 0)
            {
                var candidates = methodNames.Select((name, index) => (name, index)).Where(p => p.name == entry && methods[p.index].Name != ".cctor" && (methods[p.index].ImplementationAttributes & ~0x108) == 0 && methods[p.index].NativeImport is null && !methods[p.index].Instance && (methods[p.index].Owner < 0 || types[methods[p.index].Owner].GenericNames.Length == 0) && methods[p.index].Signature.GenericParameterNames.Count == 0 && (methods[p.index].Signature.ParameterTypes.Count == 0 || methods[p.index].Signature.ParameterTypes is [{ ArrayElement.Primitive: PrimitiveType.String }]) && methods[p.index].Signature.ReturnType.Primitive is PrimitiveType.Int32 or PrimitiveType.Void).ToArray();
                Require(candidates.Length == 1, "invalid native entry point");
                entryPointToken = 0x06000001u + (uint)candidates[0].index;
            }
            if (declarationModuleNames is not null)
            {
                var owners = types.Where(type => type.DeclaringType < 0).Select(type => type.Namespace)
                    .Concat(methods.Where(method => method.Owner < 0).Select(method => method.Namespace))
                    .Concat(constants.Select(constant => constant.Namespace));
                Require(owners.All(name => declarationModuleNames.Contains(name, StringComparer.Ordinal)), "missing declaration module owner");
            }
            return new(identity, types.ToArray(), methods.ToArray(), properties.ToArray(), referenceIdentities.ToArray(), valueTypeReferences, nativeTypeAliases, entryPointToken) { assemblyConstants = constants.ToArray(), assemblyAttributes = assemblyAttributes, declarationModuleNames = declarationModuleNames };
        }
        catch (Exception error) when (error is JsonException or InvalidOperationException or KeyNotFoundException or FormatException or ArgumentException or OverflowException)
        { throw new InvalidDataException("invalid native metadata", error); }
    }

    /// <summary>Creates a reference-only PE snapshot for the temporary .NET semantic-loader bridge.</summary>
    /// <param name="coreLibrary">Explicit core identity supplying System.Object and ReferenceAssemblyAttribute.</param>
    /// <returns>Owned PE bytes containing declarations, a ReferenceAssemblyAttribute and throwing placeholder bodies for concrete methods; abstract interface methods remain bodyless.</returns>
    /// <exception cref="ArgumentNullException">Core identity is null.</exception>
    /// <exception cref="InvalidDataException">Projection exceeds writer limits.</exception>
    /// <exception cref="NotSupportedException">The assembly includes variance or other declarations the CLI projection cannot preserve.</exception>
    /// <remarks>No native body is translated. Entry points and body-only dependencies are not projected. External signature references retain their exact assembly scope.
    /// This is compiler reference metadata, never an executable replacement for the native artifact. Per-call MVIDs may differ.</remarks>
    public byte[] CreateReferenceAssembly(AssemblyIdentity coreLibrary)
    {
        if (types.Any(type => type.CallableSignature is not null))
            throw new NotSupportedException("Callable declarations require native metadata.");
        if (types.Any(type => type.AssociatedTypes.Length != 0))
            throw new NotSupportedException("Associated types require direct native metadata import.");
        if (types.Any(type => type.MemoryView is not null))
            throw new NotSupportedException("memory views require direct native metadata import");
        if (assemblyConstants.Length != 0)
            throw new NotSupportedException("standalone CLI projection of assembly-level constants is not implemented");
        if (types.Any(type => type.BaseName is not null))
            throw new NotSupportedException("class inheritance reference projection is not implemented");

        ArgumentNullException.ThrowIfNull(coreLibrary);
        if (nativeTypeAliases.TryGetValue(("System.Void", 0), out var unitAlias) && !unitAlias.Assembly.Equals(coreLibrary))
            throw new InvalidDataException("inhabited Void projection requires the explicit core scope");
        if (nativeTypeAliases.TryGetValue(("System.Character", 0), out var charAlias) && !charAlias.Assembly.Equals(coreLibrary))
            throw new InvalidDataException("Char projection requires the explicit core scope");
        if (nativeTypeAliases.TryGetValue(("System.Runtime.Value", 0), out var erasedAlias) && !erasedAlias.Assembly.Equals(coreLibrary))
            throw new InvalidDataException("Value projection requires the explicit core scope");
        if (methods.Any(m => m.ExplicitInterfaces.Length != 0)) throw new NotSupportedException("explicit mappings require direct native import");
        var graph = new AssemblyBuilder(Identity, coreLibrary);
        if (nativeTypeAliases.TryGetValue(("System.Object", 0), out _))
            graph.SetNativeObjectRoot(ImportExternalType(graph, "System.Object", 0, References, valueTypeReferences, nativeTypeAliases));
        var owners = DefineTypes(graph, types);
        for (int i = 0; i < types.Length; i++)
            foreach (var constraint in types[i].Constraints)
                owners[i].AddBaseTypeConstraint(constraint.Parameter, owners[System.Array.FindIndex(types, t => t.NativeName == constraint.Bound)]);
        for (int i = 0; i < types.Length; i++)
            foreach (var (parameter, flags) in types[i].SpecialConstraints) owners[i].SetSpecialConstraints(parameter, flags);
        SignatureType ProjectType(JsonElement type) => type.ValueKind == JsonValueKind.String ? type.GetString() == "Value" ? ProjectNamed("System.Runtime.Value") : type.GetString() == "Char" ? ProjectNamed("System.Character") : type.GetString() == "Void" && (nativeTypeAliases.ContainsKey(("System.Void", 0)) || types.Any(t => t.NativePrimitive == PrimitiveType.Void)) ? ProjectNamed("System.Void") : (SignatureType)ReadPrimitive(type.GetString(), false)
            : type.TryGetProperty("Function", out var function) ? SignatureType.Function(new MethodSignature(function.GetProperty("no_result").GetBoolean() ? PrimitiveType.Void : ProjectType(function.GetProperty("returns")), Array(function, "parameters", 16).Select(ProjectType)))
            : type.TryGetProperty("TypeParameter", out var parameter) ? SignatureType.TypeParameter(parameter.GetInt32())
            : type.TryGetProperty("Constructed", out var instance) ? ProjectConstruction(Text(instance, "definition"), Array(instance, "arguments", 32).Select(ProjectType).ToArray())
            : type.TryGetProperty("Ptr", out var pointer) ? SignatureType.PointerTo(ProjectType(pointer))
            : type.TryGetProperty("ArrayRef", out var element) ? SignatureType.ArrayOf(ProjectType(element))
            : ProjectNamed(Text(type, "Named"));
        SignatureType ProjectNamed(string name)
        {
            int index = System.Array.FindIndex(types, row => row.NativeName == name);
            return index >= 0 ? (SignatureType)owners[index] : ImportExternalType(graph, name, 0, References, valueTypeReferences, nativeTypeAliases);
        }
        SignatureType ProjectConstruction(string name, SignatureType[] arguments)
        {
            int index = System.Array.FindIndex(types, row => row.NativeName == name);
            return index >= 0 ? owners[index].MakeGenericInstance(arguments) : ImportExternalType(graph, name, arguments.Length, References, valueTypeReferences, nativeTypeAliases).MakeGenericInstance(arguments);
        }
        for (int i = 0; i < types.Length; i++)
            foreach (var inherited in types[i].BaseInterfaces)
            {
                var contract = ProjectType(inherited);
                if (contract.ImportedType is not null) throw new NotSupportedException("CLI projection of external interface declarations requires resolved contracts; use native metadata import");
                if (contract.GenericInstance is { } constructed) { if (types[i].IsInterface) owners[i].AddBaseInterface(constructed); else owners[i].AddInterfaceImplementation(constructed); }
                else if (types[i].IsInterface) owners[i].AddBaseInterface(contract.ClassType!);
                else owners[i].AddInterfaceImplementation(contract.ClassType!);
            }
        for (int t = 0; t < types.Length; t++)
        {
            if (types[t].EnumMembers is null) foreach (var field in types[t].Fields) owners[t].AddField(field.Name, ProjectType(field.Type), field.Visibility, field.IsReadOnly);
            foreach (var field in types[t].StaticFields) owners[t].AddField(field.Name, ProjectType(field.Type), field.Visibility, field.IsReadOnly, isStatic: true);
            foreach (var field in types[t].LiteralFields) owners[t].Definition.Fields.Add(new FieldDefinition(field.Name, field.Attributes, LiteralConstant.Type(field.Value), field.Value));
        }
        var mappedOwners = new Dictionary<TypeBuilder, TypeBuilder>();
        TypeBuilder RemapOwner(TypeBuilder original)
        {
            if (mappedOwners.Count == 0)
                foreach (var (owner, index) in original.Assembly.Types.Select((owner, index) => (owner, index))) mappedOwners.Add(owner, owners[index]);
            return mappedOwners[original];
        }
        SignatureType Remap(SignatureType type) => type.FunctionReturnOperand is { } operand ? SignatureType.FunctionReturn(Remap(operand)) : type.PointerElement is { } pointer ? SignatureType.PointerTo(Remap(pointer)) : type.FunctionSignature is { } function ? function.Substitute(Remap) : type.ByReferenceElement is { } target ? SignatureType.ByReference(Remap(target)) : type.ImportedType is { } imported ? RemapImported(imported) : type.GenericInstance is { } instance ? RemapOwner(instance.Definition).MakeGenericInstance(instance.TypeArguments.Select(Remap).ToArray()) : type.ArrayElement is { } element ? SignatureType.ArrayOf(Remap(element))
            : type.ClassType is { } c ? RemapOwner(c) : type;
        SignatureType RemapImported(ImportedTypeReference type)
        {
            var definition = graph.ImportTypeIdentity(type.AssemblyIdentity, type.Namespace, type.Name, type.GenericArity, type.IsValueType, type.DeclaringType is null ? null : RemapImported(type.DeclaringType).ImportedType);
            return type.TypeArguments.Count == 0 ? definition : definition.MakeGenericInstance(type.TypeArguments.Select(Remap).ToArray());
        }
        var projectedMethods = new List<MethodBuilder>();
        foreach (var method in methods)
        {
            var signature = new MethodSignature(Remap(method.Signature.ReturnType), method.Signature.ParameterTypes.Select(Remap), method.Signature.GenericParameterNames, method.Signature.OutParameters);
            var output = method.Owner < 0 ? graph.AddFunction(method.Namespace, method.Name, signature, method.Visibility)
                : method.Name == ".cctor" ? owners[method.Owner].AddTypeInitializer()
                : owners[method.Owner].IsInterface && method.Abstract ? owners[method.Owner].AddInterfaceMethod(method.Name, signature, !method.Instance)
                : !method.Instance ? owners[method.Owner].AddMethod(method.Name, signature, method.Visibility)
                : method.ObjectSlot ? owners[method.Owner].AddNativeObjectSlot(method.Name, signature)
                : method.Override ? owners[method.Owner].AddOverride(method.Name, signature)
                : method.Abstract ? owners[method.Owner].AddAbstractMethod(method.Name, signature)
                : method.Virtual ? owners[method.Owner].AddVirtualMethod(method.Name, signature)
                : method.Name == ".ctor" ? owners[method.Owner].AddConstructor(signature, method.Visibility)
                : owners[method.Owner].AddInstanceMethod(method.Name, signature, method.Visibility);
            foreach (var (position, attributes) in method.GenericAttributes)
                foreach (var attribute in attributes)
                {
                    var attributeOwner = Remap(attribute.Owner);
                    var reference = attributeOwner.ClassType is { } local ? local.Definition.ToReference()
                        : graph.Definition.MainModule.ImportReference(attributeOwner.ImportedType!.AssemblyIdentity, attributeOwner.ImportedType.Namespace, attributeOwner.ImportedType.Name);
                    output.Definition.GetGenericParameterCustomAttributes(position).Add(new(reference, attribute.Arguments.Select(a => new CustomAttributeArgument(Remap(a.Type), a.Value is CustomAttributeTypeValue typeValue ? new CustomAttributeTypeValue(Remap(typeValue.Type)) : a.Value)), attribute.Named));
                }
            foreach (var attribute in method.ReturnAttributes)
            {
                var attributeOwner = Remap(attribute.Owner);
                var reference = attributeOwner.ClassType is { } local ? local.Definition.ToReference()
                    : graph.Definition.MainModule.ImportReference(attributeOwner.ImportedType!.AssemblyIdentity, attributeOwner.ImportedType.Namespace, attributeOwner.ImportedType.Name);
                output.Definition.ReturnCustomAttributes.Add(new(reference, attribute.Arguments.Select(a => new CustomAttributeArgument(Remap(a.Type), a.Value is CustomAttributeTypeValue typeValue ? new CustomAttributeTypeValue(Remap(typeValue.Type)) : a.Value)), attribute.Named));
            }
            foreach (var (position, attributes) in method.ParameterAttributes)
                foreach (var attribute in attributes)
                {
                    var attributeOwner = Remap(attribute.Owner);
                    var reference = attributeOwner.ClassType is { } local ? local.Definition.ToReference()
                        : graph.Definition.MainModule.ImportReference(attributeOwner.ImportedType!.AssemblyIdentity, attributeOwner.ImportedType.Namespace, attributeOwner.ImportedType.Name);
                    output.Definition.GetParameterCustomAttributes(position).Add(new(reference, attribute.Arguments.Select(a => new CustomAttributeArgument(Remap(a.Type), a.Value is CustomAttributeTypeValue typeValue ? new CustomAttributeTypeValue(Remap(typeValue.Type)) : a.Value)), attribute.Named));
                }
            if (method.ImplementationAttributes == 0x1000) output.SetInternalCall();
            else output.SetImplementationFlags((System.Reflection.MethodImplAttributes)method.ImplementationAttributes);
            if (method.NativeImport is not null) output.SetNativeImport(method.NativeImport);
            foreach (var pair in method.NullableAnnotations) output.SetNullableAnnotation(pair.Key, pair.Value);
            foreach (var pair in method.ParameterNames) output.SetParameterName(pair.Key, pair.Value);
            foreach (var pair in method.ParameterDefaults) output.SetParameterDefault(pair.Key, pair.Value);
            // Reference emission supplies throwing bodies; do not invent executable native behavior.
            if (method.SpecialConstraints.Values.Contains(TypeParameterConstraints.FunctionType)) throw new NotSupportedException("function-kind method constraints have no CLI projection");
            foreach (var (parameter, flags) in method.SpecialConstraints) output.SetSpecialConstraints(parameter, flags);
            foreach (var bound in method.TypeConstraints)
            {
                if (bound.SignatureBound) throw new NotSupportedException("signature-based method bounds have no CLI projection");
                if (bound.Owner < 0) throw new NotSupportedException("external method bounds require direct native import");
                if (owners[bound.Owner].IsInterface) output.AddInterfaceConstraint(bound.Parameter, owners[bound.Owner]);
                else output.AddBaseTypeConstraint(bound.Parameter, owners[bound.Owner]);
            }
            if (method.ParameterArrayIndex is { } parameterArray) output.SetParameterArray(parameterArray);
            projectedMethods.Add(output);
        }
        foreach (var property in properties)
            owners[property.Owner].AddProperty(property.Name, Remap(property.Type), property.Getter < 0 ? null : projectedMethods[property.Getter], property.Setter < 0 ? null : projectedMethods[property.Setter], property.IsInitOnly);
        foreach (var attribute in assemblyAttributes)
        {
            var owner = Remap(attribute.Owner);
            var reference = owner.ClassType is { } local ? local.Definition.ToReference()
                : graph.Definition.MainModule.ImportReference(owner.ImportedType!.AssemblyIdentity, owner.ImportedType.Namespace, owner.ImportedType.Name);
            graph.AddCustomAttribute(new(reference, attribute.Arguments.Select(a => new CustomAttributeArgument(Remap(a.Type), a.Value is CustomAttributeTypeValue typeValue ? new CustomAttributeTypeValue(Remap(typeValue.Type)) : a.Value)), attribute.Named));
        }
        for (int i = 0; i < types.Length; i++)
            foreach (var attribute in types[i].Attributes)
            {
                var owner = Remap(attribute.Owner);
                var reference = owner.ClassType is { } local ? local.Definition.ToReference()
                    : graph.Definition.MainModule.ImportReference(owner.ImportedType!.AssemblyIdentity, owner.ImportedType.Namespace, owner.ImportedType.Name);
                owners[i].AddCustomAttribute(new(reference, attribute.Arguments.Select(a => new CustomAttributeArgument(Remap(a.Type), a.Value is CustomAttributeTypeValue typeValue ? new CustomAttributeTypeValue(Remap(typeValue.Type)) : a.Value)), attribute.Named));
            }
        for (int i = 0; i < methods.Length; i++)
            foreach (var attribute in methods[i].Attributes)
            {
                var owner = Remap(attribute.Owner);
                var reference = owner.ClassType is { } local ? local.Definition.ToReference()
                    : graph.Definition.MainModule.ImportReference(owner.ImportedType!.AssemblyIdentity, owner.ImportedType.Namespace, owner.ImportedType.Name);
                projectedMethods[i].AddCustomAttribute(new(reference, attribute.Arguments.Select(a => new CustomAttributeArgument(Remap(a.Type), a.Value is CustomAttributeTypeValue typeValue ? new CustomAttributeTypeValue(Remap(typeValue.Type)) : a.Value)), attribute.Named));
            }
        for (int i = 0; i < types.Length; i++)
            foreach (var (position, attributes) in types[i].GenericAttributes)
                foreach (var attribute in attributes)
                {
                    var owner = Remap(attribute.Owner);
                    var reference = owner.ClassType is { } local ? local.Definition.ToReference()
                        : graph.Definition.MainModule.ImportReference(owner.ImportedType!.AssemblyIdentity, owner.ImportedType.Namespace, owner.ImportedType.Name);
                    owners[i].Definition.GetGenericParameterCustomAttributes(position).Add(new(reference, attribute.Arguments.Select(a => new CustomAttributeArgument(Remap(a.Type), a.Value is CustomAttributeTypeValue typeValue ? new CustomAttributeTypeValue(Remap(typeValue.Type)) : a.Value)), attribute.Named));
                }
        var projectedFields = owners.SelectMany(owner => owner.MetadataFields).ToArray();
        var projectedProperties = owners.SelectMany(owner => owner.Properties).ToArray();
        foreach (var type in types)
            foreach (var (token, attributes) in type.MemberAttributes)
                foreach (var attribute in attributes)
                {
                    var owner = Remap(attribute.Owner);
                    var reference = owner.ClassType is { } local ? local.Definition.ToReference()
                        : graph.Definition.MainModule.ImportReference(owner.ImportedType!.AssemblyIdentity, owner.ImportedType.Namespace, owner.ImportedType.Name);
                    var destination = token >> 24 == 4 ? projectedFields[(int)(token & 0xffffff) - 1].Definition.CustomAttributes
                        : projectedProperties[(int)(token & 0xffffff) - 1].Definition.CustomAttributes;
                    destination.Add(new(reference, attribute.Arguments.Select(a => new CustomAttributeArgument(Remap(a.Type), a.Value is CustomAttributeTypeValue typeValue ? new CustomAttributeTypeValue(Remap(typeValue.Type)) : a.Value)), attribute.Named));
                }
        return graph.WriteReferenceImage();
    }
    private static TypeBuilder[] DefineTypes(AssemblyBuilder graph, IReadOnlyList<TypeRow> rows)
    {
        var result = new TypeBuilder[rows.Count];
        for (int i = 0; i < rows.Count; i++)
        {
            var type = rows[i];
            result[i] = type.DeclaringType < 0 ? DefineType(graph, type) : type.IsValueType
                ? type.GenericNames.Length == 0 ? result[type.DeclaringType].AddNestedValueType(type.Name, type.Visibility) : result[type.DeclaringType].AddNestedGenericValueType(type.Name[..type.Name.LastIndexOf('`')], type.GenericNames, type.Visibility)
                : type.GenericNames.Length == 0 ? result[type.DeclaringType].AddNestedClass(type.Name, type.Visibility) : result[type.DeclaringType].AddNestedGenericClass(type.Name[..type.Name.LastIndexOf('`')], type.GenericNames, type.Visibility);
            for (int parameter = 0; parameter < type.Variance.Length; parameter++)
                result[i].SetVariance(parameter, type.Variance[parameter]);
            result[i].SetBeforeFieldInit(type.BeforeFieldInit);
            if (type.IsSealedClass) result[i].SetSealedClass();
            if (type.IsAbstractClass && !type.IsObjectRoot && !type.IsClosedHierarchy) result[i].SetAbstractClass();
        }
        return result;
    }
    private static TypeBuilder DefineType(AssemblyBuilder graph, TypeRow type)
    {
        if (type.IsObjectRoot) return graph.AddNativeObjectRoot();
        if (type.IsClosedHierarchy) return type.IsInterface ? graph.AddClosedInterface(type.Namespace, type.Name, type.Visibility) : graph.AddClosedClass(type.Namespace, type.Name, type.Visibility);
        if (type.NativeGrapheme)
        {
            var grapheme = graph.AddValueType(type.Namespace, type.Name, type.Visibility);
            grapheme.SetNativeGrapheme();
            return grapheme;
        }
        if (type.NativePrimitive is { } primitive)
        {
            var definition = type.IsValueType ? graph.AddValueType(type.Namespace, type.Name, type.Visibility)
                : graph.AddClass(type.Namespace, type.Name, type.Visibility);
            if (type.PrimitiveReference) definition.SetNativePrimitiveReference(primitive); else definition.SetNativePrimitive(primitive);
            return definition;
        }
        if (type.EnumMembers is { } members)
        {
            var definition = graph.AddEnum(type.Namespace, type.Name, type.Visibility);
            if (type.IsFlagsEnum) definition.SetEnumFlags();
            foreach (var member in members) definition.AddEnumMember(member.Name, member.Value);
            return definition;
        }
        if (type.GenericNames.Length == 0)
            return type.IsValueType ? graph.AddValueType(type.Namespace, type.Name, type.Visibility)
                : type.IsInterface ? graph.AddInterface(type.Namespace, type.Name, type.Visibility)
                : type.IsStatic ? graph.AddType(type.Namespace, type.Name, type.Visibility)
                : graph.AddClass(type.Namespace, type.Name, type.Visibility);
        var name = type.Name[..type.Name.LastIndexOf('`')];
        return type.IsValueType ? graph.AddGenericValueType(type.Namespace, name, type.GenericNames, type.Visibility)
            : type.IsInterface ? graph.AddGenericInterface(type.Namespace, name, type.GenericNames, type.Visibility)
            : type.IsStatic ? graph.AddGenericType(type.Namespace, name, type.GenericNames, type.Visibility)
            : graph.AddGenericClass(type.Namespace, name, type.GenericNames, type.Visibility);
    }

    private static ImportedTypeReference ImportExternalType(AssemblyBuilder graph, string name, int arity, IEnumerable<AssemblyIdentity> references, HashSet<string> valueTypeReferences, Dictionary<(string Name, int Arity), NativeTypeAlias> nativeTypeAliases)
    {
        if (nativeTypeAliases.TryGetValue((name, arity), out var alias)) return ImportAlias(alias, 0);
        ImportedTypeReference ImportAlias(NativeTypeAlias item, int depth)
        {
            Require(depth < 16 && references.Contains(item.Assembly) && (!item.ValueType || valueTypeReferences.Contains(item.NativeName)), "invalid native type alias scope/category");
            ImportedTypeReference? parent = null;
            if (item.Declaring is { } declaring)
            {
                Require(nativeTypeAliases.TryGetValue((declaring, item.DeclaringArity), out var enclosing) && enclosing.Assembly.Equals(item.Assembly), "invalid native declaring binding");
                parent = ImportAlias(enclosing!, depth + 1);
            }
            return graph.ImportTypeIdentity(item.Assembly, item.Namespace, item.Name, item.Arity, item.ValueType, parent);
        }
        foreach (var identity in references)
        {
            var text = JsonSerializer.Serialize(new[] { identity.Name, identity.Version.ToString(), identity.Culture, identity.PublicKeyToken, identity.Flags.ToString(CultureInfo.InvariantCulture) });
            var prefix = ModuleName(text) + ".T_";
            if (!name.StartsWith(prefix, StringComparison.Ordinal)) continue;
            var path = name[prefix.Length..].Split(".N_", StringSplitOptions.None);
            Require(path.Length <= 16, "nested imported depth exceeded");
            var parts = path[0].Split('_'); Require(parts.Length == 2, "invalid imported native type name");
            var top = prefix + path[0];
            var reference = graph.ImportTypeIdentity(identity, Decode(parts[0]), Decode(parts[1]), path.Length == 1 ? arity : EncodedArity(Decode(parts[1])), valueTypeReferences.Contains(top));
            for (int i = 1; i < path.Length; i++)
            {
                top += ".N_" + path[i];
                reference = graph.ImportTypeIdentity(identity, "", Decode(path[i]), i == path.Length - 1 ? arity : EncodedArity(Decode(path[i])), valueTypeReferences.Contains(top), reference);
            }
            return reference;
        }
        throw new InvalidDataException("signature type must be owned or scoped to a declared dependency");
        static int EncodedArity(string name) => name.LastIndexOf('`') is var index && index >= 0 &&
            int.TryParse(name[(index + 1)..], out var count) ? count : 0;
    }
    private static PrimitiveType ReadPrimitive(string? name, bool allowVoid) => name switch
    {
        "String" => PrimitiveType.String,
        "Byte" => PrimitiveType.Byte,
        "SByte" => PrimitiveType.SByte,
        "Int16" => PrimitiveType.Int16,
        "UInt16" => PrimitiveType.UInt16,
        "UInt32" => PrimitiveType.UInt32,
        "UInt64" => PrimitiveType.UInt64,
        "IntPtr" => PrimitiveType.IntPtr,
        "UIntPtr" => PrimitiveType.UIntPtr,
        "RuntimeTypeHandle" => PrimitiveType.RuntimeTypeHandle,
        "Value" => PrimitiveType.Value,

        "Single" => PrimitiveType.Single,
        "Double" => PrimitiveType.Double,
        "Int64" => PrimitiveType.Int64,
        "Int32" => PrimitiveType.Int32,
        "Boolean" => PrimitiveType.Boolean,
        "Void" when allowVoid => PrimitiveType.Void,
        _ => throw new InvalidDataException("unsupported native signature type")
    };
    private static void CheckName(string name)
    {
        Require(!string.IsNullOrWhiteSpace(name) && !name.Any(char.IsControl), "invalid native descriptive name");
        _ = new UTF8Encoding(false, true).GetByteCount(name);
    }
    private static void Require(bool condition, string message) { if (!condition) throw new InvalidDataException(message); }
    private static JsonElement[] Array(JsonElement element, string name, int limit)
    {
        var value = element.GetProperty(name); Require(value.ValueKind == JsonValueKind.Array && value.GetArrayLength() <= limit, "invalid or excessive " + name);
        return value.EnumerateArray().ToArray();
    }
    private static string Text(JsonElement element, string name) => element.GetProperty(name).GetString() ?? throw new InvalidDataException("null " + name);
    private static void Shape(JsonElement element, params string[] names)
    {
        Require(element.ValueKind == JsonValueKind.Object && element.EnumerateObject().Count() == names.Length && names.All(n => element.TryGetProperty(n, out _)), "unsupported native metadata fields");
    }
    private static void CheckDuplicates(JsonElement value)
    {
        if (value.ValueKind == JsonValueKind.Object)
        {
            var seen = new HashSet<string>();
            foreach (var property in value.EnumerateObject()) { Require(seen.Add(property.Name), "duplicate JSON property"); CheckDuplicates(property.Value); }
        }
        else if (value.ValueKind == JsonValueKind.Array) foreach (var item in value.EnumerateArray()) CheckDuplicates(item);
    }
    private static string Decode(string hex)
    {
        var bytes = Convert.FromHexString(hex); Require(Convert.ToHexString(bytes) == hex, "noncanonical native name");
        return new UTF8Encoding(false, true).GetString(bytes);
    }
    private static AssemblyIdentity ReadIdentity(string text)
    {
        var values = JsonSerializer.Deserialize<string[]>(text) ?? throw new InvalidDataException("missing native identity");
        Require(values.Length == 5 && values.All(v => v is not null), "invalid native identity tuple");
        var identity = new AssemblyIdentity(values[0], Version.Parse(values[1]), values[2], values[3], uint.Parse(values[4], CultureInfo.InvariantCulture));
        var canonical = JsonSerializer.Serialize(new[] { identity.Name, identity.Version.ToString(), identity.Culture, identity.PublicKeyToken, identity.Flags.ToString(CultureInfo.InvariantCulture) });
        Require(text == canonical, "noncanonical native identity"); return identity;
    }
    private static bool IsOrdinaryClass(TypeRow type) => !type.IsStatic && !type.IsInterface && !type.IsValueType &&
        type.NativePrimitive is null && !type.NativeGrapheme && type.DeclaringType < 0;
    private static string ReadBaseName(JsonElement node)
    {
        if (node.TryGetProperty("Constructed", out var construction))
        {
            Shape(node, "Constructed");
            Shape(construction, "definition", "arguments");
            return Text(construction, "definition");
        }
        Shape(node, "Named");
        return Text(node, "Named");
    }

    private static string ModuleName(string identity) => "NeoMetadata_" + Convert.ToHexString(SHA256.HashData(Encoding.UTF8.GetBytes(identity)));
    private static void Origin(JsonElement origin, string identityText, AssemblyIdentity identity, string name, int token)
    {
        Require(Text(origin, "assembly") == identityText && Text(origin, "module") == identity.Name + ".dll" && Text(origin, "name") == name && origin.GetProperty("token").GetInt32() == token, "native origin mismatch");
    }
}
