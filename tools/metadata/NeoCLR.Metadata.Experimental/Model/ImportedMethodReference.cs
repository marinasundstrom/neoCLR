namespace NeoCLR.Metadata.Experimental.Model;

/// <summary>An immutable callable reference imported into one output assembly.</summary>
/// <remarks>Supports static calls, public reference/value-instance calls and interface dispatch with bounded generic owners and signatures. Import does not load code or verify access or native dependency availability.</remarks>
public sealed partial class ImportedMethodReference
{
    internal ImportedMethodReference(AssemblyBuilder owner, MethodBuilder target) { Owner = owner; Target = target; }
    internal MethodBuilder Target { get; }
    internal bool ExtendedCli { get; init; }
    internal ImportedTypeReference? DeclaringReference { get; init; }
    /// <summary>Gets whether this reference allocates through Newobj rather than an ordinary call.</summary>
    public bool IsConstructor => Target.IsConstructor;
    /// <summary>Gets whether this member has no receiver.</summary>
    public bool IsStatic => Target.IsStatic;
    /// <summary>Gets whether this member requires interface dispatch.</summary>
    public bool IsInterfaceMethod => Target.DeclaringType?.IsInterface == true;
    /// <summary>Gets whether the imported contract requires a null-checking virtual call.</summary>
    public bool RequiresVirtualDispatch { get; internal init; }
    internal bool IsFinalImplementation { get; init; }
    /// <summary>Gets whether this value member's implicit receiver is a managed address; Newobj supplies the constructor receiver.</summary>
    public bool RequiresManagedReceiver => !IsStatic && Target.DeclaringType!.IsValueType;
    /// <summary>Gets the consuming assembly builder.</summary>
    public AssemblyBuilder Owner { get; }
    /// <summary>Gets the exact dependency identity.</summary>
    public AssemblyIdentity AssemblyIdentity => Target.Assembly.Identity;
    /// <summary>Gets the declaring/function namespace, or null for a global-namespace function.</summary>
    public string? Namespace => Target.DeclaringType?.Namespace ?? (Target.Namespace.Length == 0 ? null : Target.Namespace);
    /// <summary>Gets the declaring type metadata name, or null for a global function.</summary>
    public string? DeclaringTypeName => Target.DeclaringType?.Name;
    /// <summary>Gets the method name.</summary>
    public string Name => Target.Name;
    /// <summary>Gets the number of parameters.</summary>
    public int ParameterCount => Target.ParameterCount;
    /// <summary>Gets whether a result is present.</summary>
    public bool ReturnsValue => Target.ReturnsValue;
    /// <summary>Gets the immutable imported value signature.</summary>
    public MethodSignature Signature => Target.Signature;
}

public sealed partial class AssemblyBuilder
{
    private readonly Dictionary<(AssemblyIdentity Identity, uint Token), ImportedMethodReference> importedReferences = [];
    private readonly Dictionary<AssemblyIdentity, (string Snapshot, AssemblyBuilder Graph)> importedGraphs = [];

    /// <summary>Imports an immutable callable contract from a read-only definition.</summary>
    /// <param name="definition">External static method/global function, public nonvirtual/final class member or concrete value member, or public abstract interface member/nongeneric abstract class slot (including generic declaring classes) with bounded nominal signatures.</param>
    /// <param name="dependencyCoreLibrary">Host-asserted dependency core contract; must equal this output's explicit core identity.</param>
    /// <returns>A reference owned by this output builder, independent of the producer's mutable graph.</returns>
    /// <exception cref="ArgumentNullException">An argument is null.</exception>
    /// <exception cref="InvalidDataException">Unsupported signature/owner, conflicting identity or module snapshot, incompatible core contract, or resource limit.</exception>
    /// <remarks>With an explicit native System binding, core String, Int32 and Int64 methods use validated intrinsic receiver signatures. Core Object.GetHashCode requires its exact virtual Int32 slot.
    /// No core identity is inferred from the host or from primitive signature bytes. Nested public owners are supported; signed dependencies are unsupported. Generic nominal owners must be invariant and unconstrained; generic instance methods support reference and value owners; value receivers require managed addresses and existing visibility/virtual-slot restrictions still apply.
    /// Nominal signature types must be public top-level unconstrained class/interface/value definitions in the same dependency; native cross-dependency signatures require the explicit-resolver overload; CLI cross-dependency decoding remains unsupported.
    /// Native primitive/nominal-reference/vector assembly-level functions, unconstrained static generic calls with method parameters, and bounded class methods/constructors are imported directly; native snapshots use an image fingerprint instead of a CLI MVID. Global references support native and extended CLI emission. The native dependency must use the same format-5 naming contract as this writer.</remarks>
    public ImportedMethodReference ImportReference(MethodDefinition definition, AssemblyIdentity dependencyCoreLibrary)
        => ImportReference(definition, dependencyCoreLibrary, null);

    /// <summary>Imports a contract with explicitly resolved cross-assembly nominal signature types.
    /// The explicit CLI core Object.ToString and Object.GetHashCode slots support virtual dispatch; native output requires
    /// a matching validated System binding. Other nonfinal virtual reference-class methods remain unsupported.</summary>
    /// <param name="definition">Immutable method or field definition.</param>
    /// <param name="dependencyCoreLibrary">Matching explicit core contract for all resolved dependencies.</param>
    /// <param name="resolver">Exact identity resolver; null permits local signature types only.</param>
    /// <returns>An output-owned immutable reference.</returns>
    /// <exception cref="InvalidDataException">A dependency/type is missing, mismatched, unsupported or conflicts with an imported snapshot.</exception>
    public ImportedMethodReference ImportReference(MethodDefinition definition, AssemblyIdentity dependencyCoreLibrary, IAssemblyResolver? resolver)
        => ImportReferenceCore(definition, dependencyCoreLibrary, resolver, false);

    /// <summary>Imports a native static callable contract while preserving experimental reference compositions.</summary>
    /// <param name="definition">A static method or free function from an opt-in immutable native snapshot; ordinary generic method parameters are supported.</param>
    /// <param name="dependencyCoreLibrary">The explicit matching core identity.</param>
    /// <param name="resolver">Optional exact dependency resolver for nominal bounds.</param>
    /// <returns>An output-owned callable reference retaining the native compound descriptor.</returns>
    /// <exception cref="ArgumentNullException">The definition or core identity is null.</exception>
    /// <exception cref="InvalidDataException">The declaration is not a native static callable, or normal import validation fails.</exception>
    /// <remarks>Native emission only. This does not enable authored compound storage or CLI projection.
    /// Runtime execution uses native structural signatures and runtime verification.</remarks>
    public ImportedMethodReference ImportExperimentalCompositionReference(MethodDefinition definition, AssemblyIdentity dependencyCoreLibrary, IAssemblyResolver? resolver = null)
    {
        ArgumentNullException.ThrowIfNull(definition);
        if (!definition.Module.Assembly.IsNative || !definition.IsStatic ||
            definition.ImplementationAttributes != 0 || definition.NativeImport is not null)
            throw new InvalidDataException($"experimental composition import requires a native static callable: {definition.Name}, owner {definition.DeclaringType?.Name ?? "<global>"}");
        return ImportReferenceCore(definition, dependencyCoreLibrary, resolver, true);
    }

    /// <summary>Imports a native generic free function with closed structural type bounds and an ordinary executable signature.</summary>
    /// <remarks>Explicit experimental contract; CLI projection and open structural bound operands remain unsupported. Forwarded method parameters require sufficient caller bounds. Dependencies must resolve to exact registered snapshots.</remarks>
    /// <exception cref="InvalidDataException">Not a supported native generic function or its metadata/dependencies are invalid.</exception>
    /// <exception cref="ArgumentNullException">Definition or core identity is null.</exception>
    public ImportedMethodReference ImportExperimentalConstrainedReference(MethodDefinition definition, AssemblyIdentity dependencyCoreLibrary, IAssemblyResolver? resolver = null)
    {
        ArgumentNullException.ThrowIfNull(definition);
        if (!definition.Module.Assembly.IsNative || definition.DeclaringType is not null || !definition.IsStatic ||
            definition.GenericArity == 0 || definition.ImplementationAttributes != 0 || definition.NativeImport is not null ||
            !definition.TypeConstraints.Any(c => c.Bound.Composition is not null) ||
            !definition.TryGetSignature(out var signature) || signature!.ParameterTypes.Append(signature.ReturnType).Any(t => t.ContainsComposition))
            throw new InvalidDataException("experimental constrained import requires a native generic free function with closed structural bounds and an ordinary signature");
        return ImportReferenceCore(definition, dependencyCoreLibrary, resolver, true, allowStructuralConstraints: true);
    }

    /// <summary>Imports a native free function while preserving closed structural tuple signatures.</summary>
    /// <param name="definition">A free function from an opt-in native snapshot; ordinary method generic parameters are supported.</param>
    /// <param name="dependencyCoreLibrary">The matching explicit core identity.</param>
    /// <param name="resolver">Optional resolver required for external nominal element definitions.</param>
    /// <returns>An output-owned native callable reference with admitted tuple storage.</returns>
    /// <exception cref="ArgumentNullException">Definition or core identity is null.</exception>
    /// <remarks>Explicit native-only admission. Elements retain exact resolved nominal identities; dependencies require a matching resolver.</remarks>
    /// <exception cref="InvalidDataException">Not a supported native free function or its signature/dependencies are invalid.</exception>
    public ImportedMethodReference ImportExperimentalTupleReference(MethodDefinition definition, AssemblyIdentity dependencyCoreLibrary, IAssemblyResolver? resolver = null)
    {
        ArgumentNullException.ThrowIfNull(definition);
        if (!definition.Module.Assembly.IsNative || definition.DeclaringType is not null || !definition.IsStatic || definition.ImplementationAttributes != 0 || definition.NativeImport is not null)
            throw new InvalidDataException("tuple import requires a native free function");
        return ImportReferenceCore(definition, dependencyCoreLibrary, resolver, false, allowTuples: true);
    }

    private ImportedMethodReference ImportReferenceCore(MethodDefinition definition, AssemblyIdentity dependencyCoreLibrary, IAssemblyResolver? resolver, bool allowCompositions, bool allowStructuralConstraints = false, bool allowTuples = false)
    {
        ArgumentNullException.ThrowIfNull(definition);
        if (!allowStructuralConstraints && definition.TypeConstraints.Any(c => c.Bound.Composition is not null)) throw new NotSupportedException("imported method interface bounds require an explicit supported contract");
        ArgumentNullException.ThrowIfNull(dependencyCoreLibrary);
        var identity = definition.Module.Assembly.Identity;
        var type = definition.DeclaringType;
        var function = type is not null
            ? (Namespace: type.Namespace, Name: definition.Name)
            : definition.Module.Assembly.IsNative
                ? (Namespace: definition.Namespace ?? throw new InvalidDataException("native function namespace missing"), Name: definition.Name)
                : FunctionNamespaceEncoding.Decode(definition.Name);
        if (!CoreLibrary.Equals(dependencyCoreLibrary)) throw new InvalidDataException("cross-target call requires compatible core identity");
        if (identity.Equals(Identity) || identity.PublicKeyToken.Length != 0 || identity.Flags != 0)
            throw new InvalidDataException("unsupported external assembly identity");
        if (definition.Name == ".cctor") throw new InvalidDataException("type initializer import unsupported");
        bool isInterface = type is not null && (type.Attributes & 0x20) != 0;
        bool isVirtual = (definition.Attributes & 0x40) != 0;
        bool isAbstract = (definition.Attributes & 0x400) != 0;
        bool isFinal = (definition.Attributes & 0x20) != 0;
        bool isObjectToString = !definition.Module.Assembly.IsNative && definition.AuthoredSignature is null && identity.Equals(CoreLibrary) && type is { Namespace: "System", Name: "Object", GenericArity: 0, IsValueType: false, DeclaringType: null } &&
            (type.Attributes & 0x27) == 1 && definition.Name == "ToString" && !definition.IsStatic && definition.GenericArity == 0 &&
            isVirtual && !isAbstract && (definition.Attributes & 7) == 6 &&
            definition.GetSignature().AsSpan().SequenceEqual(new byte[] { 0x20, 0, 0x0e });
        bool isObjectHash = !definition.Module.Assembly.IsNative && definition.AuthoredSignature is null && identity.Equals(CoreLibrary) && type is { Namespace: "System", Name: "Object", GenericArity: 0, IsValueType: false, DeclaringType: null } &&
            (type.Attributes & 0x27) == 1 && definition.Name == "GetHashCode" && !definition.IsStatic && definition.GenericArity == 0 &&
            isVirtual && !isAbstract && (definition.Attributes & 7) == 6 &&
            definition.GetSignature().AsSpan().SequenceEqual(new byte[] { 0x20, 0, 0x08 });
        bool isObjectEquals = !definition.Module.Assembly.IsNative && definition.AuthoredSignature is null && identity.Equals(CoreLibrary) && type is { Namespace: "System", Name: "Object", GenericArity: 0, IsValueType: false, DeclaringType: null } &&
            (type.Attributes & 0x27) == 1 && definition.Name == "Equals" && !definition.IsStatic && definition.GenericArity == 0 &&
            isVirtual && !isAbstract && (definition.Attributes & 7) == 6 &&
            definition.GetSignature().AsSpan().SequenceEqual(new byte[] { 0x20, 1, 0x02, 0x1c });
        bool nativeOverride = definition.Module.Assembly.IsNative && isVirtual && !isAbstract && (definition.Attributes & 0x100) == 0;
        bool intrinsicPrimitiveOwner = type?.NativePrimitive is not null || NativeBindingFor(identity) is not null && identity.Equals(CoreLibrary) &&
            type is { Namespace: "System", Name: "String" or "Int32" or "Int64", GenericArity: 0, DeclaringType: null } &&
            type.IsValueType == (type.Name is "Int32" or "Int64");
        if (type is { GenericArity: > 0, CanImportReference: false })
            throw new InvalidDataException("unsupported imported method owner");
        bool abstractClassMember = !isInterface && isAbstract && isVirtual && !isFinal &&
            !definition.IsStatic && definition.GenericArity == 0 &&
            type is { IsValueType: false } && (type.Attributes & 0x80) != 0;
        if (!definition.IsStatic && (type is null ||
            definition.Name == ".cctor" || (definition.Attributes & 7) != 6 && !(definition.Name == ".ctor" && (definition.Attributes & 7) == 4 && definition.Module.Assembly.IsNative) ||
            (isInterface ? !isAbstract || !isVirtual : !abstractClassMember && (isAbstract || isVirtual && !isFinal && !type.IsValueType && !isObjectToString && !isObjectHash && !isObjectEquals && !nativeOverride))))
            throw new InvalidDataException("unsupported imported instance method contract");
        if (definition.Name == ".ctor" && (definition.IsStatic || isInterface || isVirtual || isAbstract || (definition.Attributes & 0x1800) != 0x1800))
            throw new InvalidDataException("invalid imported constructor contract");
        var declaringReference = !intrinsicPrimitiveOwner && type is not null && (!definition.IsStatic || type.GenericArity > 0 || type.DeclaringType is not null)
            ? ImportReference(type, dependencyCoreLibrary) : null;
        var signature = definition.DecodeImportedSignature(this, dependencyCoreLibrary, resolver, allowCompositions, allowTuples);
        if (nativeOverride && (!type!.IsValueType && type.GenericArity != 0 || !MethodDefinition.IsObjectOverride(definition.Name, signature, CoreLibrary, NativeObjectRoot, ExternalObjectRoot))) throw new InvalidDataException("unsupported native Object override");
        if (definition.Name == ".ctor" && (signature!.ReturnType != PrimitiveType.Void || signature.GenericParameterNames.Count != 0 || signature.ParameterTypes.Any(p => p.ByReferenceElement is not null)))
            throw new InvalidDataException("constructor requires a nongeneric void signature without byref parameters");
        if (!importedGraphs.TryGetValue(identity, out var imported))
        {
            if (importedGraphs.Count >= 256) throw new InvalidDataException("too many imported assemblies");
            imported = (definition.Module.Assembly.ImportSnapshotIdentity, new AssemblyBuilder(identity, dependencyCoreLibrary));
            importedGraphs.Add(identity, imported);
        }
        else if (imported.Snapshot != definition.Module.Assembly.ImportSnapshotIdentity) throw new InvalidDataException("conflicting dependency module snapshots");
        var key = (identity, definition.MetadataToken);
        if (importedReferences.TryGetValue(key, out var existing))
        {
            if (existing.Name != function.Name || existing.Namespace != (type?.Namespace ?? (function.Namespace.Length == 0 ? null : function.Namespace)) || existing.DeclaringTypeName != type?.Name ||
                !existing.Signature.Matches(signature!))
                throw new InvalidDataException("conflicting imported method contract");
            return existing;
        }
        if (importedReferences.Count + authoredCallableReferences.Count >= 4096) throw new InvalidDataException("too many imported methods");
        // Private reference-only nodes reuse both backends' existing exact-identity call encoding.
        // No producer bodies or mutable definition graph are retained or exposed.
        TypeBuilder? MakeOwner(TypeDefinition? declaration)
        {
            if (declaration is null) return null;
            var result = new TypeBuilder(imported.Graph, declaration.Namespace, declaration.Name, isStatic: false,
                genericNames: Enumerable.Range(0, declaration.GenericArity).Select(i => "T" + i).ToArray(),
                isInterface: (declaration.Attributes & 0x20) != 0, isValueType: declaration.IsValueType);
            if (!result.IsInterface && (declaration.Attributes & 0x80) != 0) result.SetAbstractClass();
            result.Definition.AuthoredDeclaringType = MakeOwner(declaration.DeclaringType)?.Definition;
            if (declaration.NativePrimitive is { } primitive) result.SetNativePrimitive(primitive);
            if (declaration.NativeGrapheme) result.SetNativeGrapheme();
            if (declaration.MemoryView is { } view) result.SetMemoryView(view);
            return result;
        }
        var owner = MakeOwner(type);
        var reference = new ImportedMethodReference(this, isAbstract
            ? new MethodBuilder(imported.Graph, new MethodDefinition(function.Name, (ushort)(0x546 | (definition.IsStatic ? 0x10 : 0)), signature!), owner)
            : new MethodBuilder(imported.Graph, owner, function.Name, signature!, visibility: (definition.Attributes & 7) == 4 ? MethodVisibility.Protected : MethodVisibility.Public, @namespace: function.Namespace, isStatic: definition.IsStatic))
        { ExtendedCli = definition.Module.Assembly.IsExtendedCli, DeclaringReference = declaringReference, RequiresVirtualDispatch = !definition.IsStatic && !type!.IsValueType && isVirtual };
        if (type is null && definition.ImplementationAttributes == 0x1000)
        {
            reference.Target.SetInternalCall();
        }
        else reference.Target.SetImplementationFlags((System.Reflection.MethodImplAttributes)(definition.ImplementationAttributes & 0x108));
        foreach (var constraint in definition.SpecialConstraints)
            reference.Target.SetSpecialConstraints(constraint.Key, constraint.Value);
        if (definition.TypeConstraints.Count != 0)
        {
            reference.Target.ConstraintOwner = this;
            foreach (var constraint in definition.TypeConstraints)
            {
                var bound = ImportNativeSignatureType(constraint.Bound, dependencyCoreLibrary, resolver, true);
                RegisterCompositionStorage(bound);
                reference.Target.Definition.AuthoredTypeConstraints.Add(new(constraint.ParameterIndex, bound));
            }
        }
        reference.Target.IsInitOnlySetter = type?.Properties.Any(p => p.IsInitOnly && ReferenceEquals(p.SetMethod, definition)) == true;
        reference.Target.NativeImportPrimitiveOwner = type?.NativePrimitive;
        reference.Target.NativeImportCharOwner = type?.NativeGrapheme == true;
        reference.Target.IsCoreObjectToString = isObjectToString;
        reference.Target.IsCoreObjectHash = isObjectHash;
        reference.Target.IsCoreObjectEquals = isObjectEquals;
        if (isObjectEquals) NativeBindingFor(identity)?.ValidateObjectOverride("Equals");
        if (isObjectHash) NativeBindingFor(identity)?.ValidateObjectHashSlot();
        if (isObjectToString) NativeBindingFor(identity)?.ValidateObjectToStringSlot();
        reference.Target.NativeValueOverride = nativeOverride;
        NativeBindingFor(identity)?.ValidateMethod(definition, reference.Target);
        importedReferences.Add(key, reference);
        return reference;
    }
}
