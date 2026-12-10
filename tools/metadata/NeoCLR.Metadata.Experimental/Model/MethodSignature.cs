namespace NeoCLR.Metadata.Experimental.Model;

/// <summary>An immutable primitive, owned nominal/imported reference type, scoped generic parameter, vector, interface Self, unmanaged pointer or managed-reference parameter signature type, with opt-in native reference compositions and ordered structural tuples.</summary>
public sealed partial record SignatureType
{
    private SignatureType(PrimitiveType? primitive, TypeBuilder? classType, SignatureType? arrayElement = null, int? methodParameter = null, int? typeParameter = null, GenericTypeInstance? genericInstance = null, ImportedTypeReference? importedType = null, SignatureType? byReferenceElement = null, FunctionSignature? functionSignature = null, TypeReference? referencedType = null, ReferencedGenericType? referencedGenericType = null, bool isSelf = false, SignatureType? pointerElement = null, ReferenceCompositionSignature? composition = null, TupleSignature? tuple = null, SignatureType? functionReturn = null) { FunctionReturnOperand = functionReturn; Tuple = tuple; Composition = composition; PointerElement = pointerElement; IsSelf = isSelf; ReferencedGenericInstance = referencedGenericType; ReferencedType = referencedType; FunctionSignature = functionSignature; ByReferenceElement = byReferenceElement; ImportedType = importedType; GenericInstance = genericInstance; Primitive = primitive; ClassType = classType; ArrayElement = arrayElement; MethodParameterIndex = methodParameter; TypeParameterIndex = typeParameter; }
    /// <summary>Gets the unmanaged pointer target, or null for other signatures.</summary>
    public SignatureType? PointerElement { get; }
    /// <summary>Creates an unmanaged pointer to a supported scalar, Void, scoped generic parameter, value type, or another unmanaged pointer.</summary>
    /// <remarks>Reference types and structural targets remain unsupported. Native value layout is validated separately at the execution boundary. Generic parameters must be in scope and their substituted targets must be supported. No ownership or allocation is implied.</remarks>
    /// <exception cref="ArgumentException">Target is unsupported or exceeds the nesting bound.</exception>
    /// <exception cref="ArgumentNullException">Target is null.</exception>
    /// <remarks>Extended CLI persists admitted pointer signatures with standard PTR encoding. Pointer operations and native execution targets retain separate admission limits.</remarks>
    public static SignatureType PointerTo(SignatureType elementType)
    {
        ArgumentNullException.ThrowIfNull(elementType);
        if (!IsPointerTarget(elementType) || elementType.NestingDepth >= 16)
            throw new ArgumentException("unsupported unmanaged pointer target", nameof(elementType));
        return new(null, null, pointerElement: elementType);
    }
    internal static bool IsPointerTarget(SignatureType type) => type.PointerElement is not null || type.TypeParameterIndex is not null || type.MethodParameterIndex is not null ||
        type.ClassType is { IsValueType: true } || type.GenericInstance?.Definition.IsValueType == true ||
        type.ImportedType is { IsValueType: true } ||
        type.ReferencedType?.Resolve().IsValueType == true || type.ReferencedGenericInstance?.Definition.Resolve().IsValueType == true ||
        type.Primitive is { } primitive && primitive is not (PrimitiveType.String or PrimitiveType.RuntimeTypeHandle);
    /// <summary>Gets the interface-scoped implementing-type signature. It does not consume a generic parameter ordinal.</summary>
    /// <remarks>Valid in bodyless interface member contracts. Native encoding uses SelfType; executable CLI emission rejects it.</remarks>
    public static SignatureType Self { get; } = new(null, null, isSelf: true);
    /// <summary>Gets whether this is the unresolved implementing type of an interface contract.</summary>
    public bool IsSelf { get; }
    /// <summary>Gets the target of a writable managed-reference parameter, or null.</summary>
    public SignatureType? ByReferenceElement { get; }
    /// <summary>Creates a writable managed-reference parameter type. Ref arguments must be initialized before calls.</summary>
    /// <param name="elementType">Non-Void, non-byref type; scoped parameters are supported.</param>
    /// <exception cref="ArgumentNullException">Element is null.</exception>
    /// <exception cref="ArgumentException">Void, nested byref or nesting limit exceeded.</exception>
    public static SignatureType ByReference(SignatureType elementType)
    {
        ArgumentNullException.ThrowIfNull(elementType);
        if (elementType.Primitive == PrimitiveType.Void || elementType.ByReferenceElement is not null || elementType.NestingDepth >= 16)
            throw new ArgumentException("invalid managed-reference target", nameof(elementType));
        return new(null, null, byReferenceElement: elementType);
    }
    /// <summary>Gets the primitive kind, or null for a class or vector reference.</summary>
    public PrimitiveType? Primitive { get; }
    /// <summary>Gets the exact owned nominal identity (class, interface or value type), or null for other signatures.</summary>
    public TypeBuilder? ClassType { get; }
    /// <summary>Gets the element type for a zero-based vector, or null for a scalar.</summary>
    public SignatureType? ArrayElement { get; }
    /// <summary>Creates a one-dimensional zero-based vector, including vectors of vectors.</summary>
    /// <param name="elementType">Supported non-Void element signature, including another vector; multidimensional arrays are not admitted.</param>
    /// <exception cref="ArgumentNullException">Element is null.</exception>
    /// <exception cref="ArgumentException">Element is Void, an unmanaged pointer, by-reference, or exceeds the 16-level nesting bound.</exception>
    public static SignatureType ArrayOf(SignatureType elementType)
    {
        ArgumentNullException.ThrowIfNull(elementType);
        if (elementType.PointerElement is not null || elementType.Primitive == PrimitiveType.Void || elementType.ByReferenceElement is not null || elementType.NestingDepth >= 16)
            throw new ArgumentException("array element must be a supported value type", nameof(elementType));
        return new(null, null, elementType);
    }
    /// <summary>Gets the positional method generic parameter, or null for other types.</summary>
    public int? MethodParameterIndex { get; }
    /// <summary>Creates an MVAR reference, scoped by the containing method signature.</summary>
    /// <param name="index">Zero-based index, from 0 through 31; checked against the declaring arity on use.</param>
    /// <exception cref="ArgumentOutOfRangeException">Index is outside the supported range.</exception>
    public static SignatureType MethodParameter(int index)
        => index is >= 0 and < 32 ? new(null, null, methodParameter: index) : throw new ArgumentOutOfRangeException(nameof(index));
    /// <summary>Gets the positional declaring-type parameter, or null.</summary>
    public int? TypeParameterIndex { get; }
    /// <summary>Creates a VAR reference scoped to a generic declaring type.</summary>
    /// <param name="index">Zero-based index, 0 through 31.</param>
    /// <exception cref="ArgumentOutOfRangeException">Index outside the supported range.</exception>
    public static SignatureType TypeParameter(int index)
        => index is >= 0 and < 32 ? new(null, null, typeParameter: index) : throw new ArgumentOutOfRangeException(nameof(index));
    /// <summary>Gets an owned constructed nominal type; imported constructions use ImportedType.</summary>
    public GenericTypeInstance? GenericInstance { get; }
    /// <summary>Creates a signature for an owned constructed generic type.</summary>
    public static implicit operator SignatureType(GenericTypeInstance type)
        => new(null, null, genericInstance: type ?? throw new ArgumentNullException(nameof(type)));
    /// <summary>Gets an external reference type or construction, or null for other signatures.</summary>
    public ImportedTypeReference? ImportedType { get; }
    /// <summary>Creates a signature for a nongeneric imported reference or a complete construction.</summary>
    /// <exception cref="ArgumentNullException">Reference is null.</exception>
    /// <exception cref="ArgumentException">An open generic definition requires construction.</exception>
    public static implicit operator SignatureType(ImportedTypeReference type)
    {
        ArgumentNullException.ThrowIfNull(type);
        if (type.GenericArity != type.TypeArguments.Count) throw new ArgumentException("imported generic definition requires construction", nameof(type));
        return new(null, null, importedType: type);
    }
    /// <summary>Gets a nominal reference in a loaded definition snapshot, or null for another signature category.</summary>
    /// <remarks>Resolve returns the snapshot-owned definition. Import the containing method into an output builder before emission; loaded references are not builder operands.</remarks>
    public TypeReference? ReferencedType { get; }
    /// <summary>Gets a constructed nominal signature in a loaded snapshot, or null.</summary>
    public ReferencedGenericType? ReferencedGenericInstance { get; }
    internal static SignatureType FromConstruction(TypeReference definition, IEnumerable<SignatureType> arguments) => new(null, null, referencedGenericType: new(definition, arguments));
    internal SignatureType DefinitionToken()
    {
        if (GenericInstance is { } instance) return new(null, instance.Definition);
        if (ClassType is { } owned && owned.GenericParameterNames.Count > 0) return new(null, owned);
        if (ImportedType is { GenericArity: > 0 } imported)
            return new(null, null, importedType: new ImportedTypeReference(imported.Owner, imported.AssemblyIdentity,
                imported.Namespace, imported.Name, imported.GenericArity, [], imported.IsValueType, imported.DeclaringType));
        throw new ArgumentException("definition token requires a generic nominal declaration");
    }
    internal static SignatureType FromReference(TypeReference reference) => new(null, null, referencedType: reference);
    internal static SignatureType FromTuple(TupleSignature tuple) => new(null, null, tuple: tuple);
    internal int NestingDepth => FunctionReturnOperand is { } operand ? 1 + operand.NestingDepth : Tuple is { } tuple ? 1 + tuple.ElementTypes.Max(t => t.NestingDepth) : Composition is { } composition ? 1 + composition.Constituents.Max(t => t.NestingDepth) : PointerElement is { } pointer ? 1 + pointer.NestingDepth : ReferencedGenericInstance is { } loaded ? 1 + loaded.TypeArguments.Max(t => t.NestingDepth) : FunctionSignature is { } shape ? 1 + shape.ParameterTypes.Append(shape.ReturnType).Max(t => t.NestingDepth) : ByReferenceElement is { } target ? 1 + target.NestingDepth : ImportedType is { TypeArguments.Count: > 0 } imported ? 1 + imported.TypeArguments.Max(t => t.NestingDepth) : GenericInstance is { } instance ? 1 + instance.TypeArguments.Max(t => t.NestingDepth) : ArrayElement is { } element ? 1 + element.NestingDepth : 0;
    internal void ValidateOwner(AssemblyBuilder assembly, int genericArity = 0, int typeArity = 0, bool complete = false, bool allowByReference = false, bool allowSelf = false)
    {
        FunctionReturnOperand?.ValidateOwner(assembly, genericArity, typeArity, complete, allowSelf: allowSelf);
        if (Tuple is { } tuple)
        {
            if (!assembly.AdmitsTuple(tuple)) throw new ArgumentException("tuple signatures require explicit native admission");
            foreach (var element in tuple.ElementTypes) element.ValidateOwner(assembly, genericArity, typeArity, complete);
        }
        if (Composition is { } composition)
        {
            if (!assembly.AdmitsCompositionStorage(composition)) throw new ArgumentException("experimental composition signatures require explicit storage admission");
            foreach (var bound in composition.Constituents) bound.ValidateOwner(assembly, genericArity, typeArity, complete);
        }
        PointerElement?.ValidateOwner(assembly, genericArity, typeArity, complete);
        if (IsSelf && !allowSelf) throw new ArgumentException("Self requires an interface contract signature");
        if (ReferencedType is not null || ReferencedGenericInstance is not null) throw new ArgumentException("loaded nominal signatures must be imported before emission");
        if (FunctionSignature is { } function) foreach (var type in function.ParameterTypes.Append(function.ReturnType)) type.ValidateOwner(assembly, genericArity, typeArity, complete);
        if (ByReferenceElement is { } target)
        {
            if (!allowByReference || target.ContainsComposition && target.Composition is null) throw new ArgumentException("managed references require supported method parameter or local storage");
            target.ValidateOwner(assembly, genericArity, typeArity, complete, allowSelf: allowSelf);
        }
        if (ImportedType is { } imported)
        {
            if (!ReferenceEquals(imported.Owner, assembly)) throw new ArgumentException("imported type belongs to another output");
            imported.ValidateTypeArguments(complete);
            foreach (var argument in imported.TypeArguments) argument.ValidateOwner(assembly, genericArity, typeArity, complete, allowSelf: allowSelf);
        }
        if (MethodParameterIndex is { } index && index >= genericArity) throw new ArgumentException("method type parameter outside declared scope");
        if (TypeParameterIndex is { } ordinal && ordinal >= typeArity) throw new ArgumentException("type parameter outside declared scope");
        ArrayElement?.ValidateOwner(assembly, genericArity, typeArity, complete, allowSelf: allowSelf);
        if (GenericInstance is { } instance)
        {
            if (!ReferenceEquals(instance.Definition.Assembly, assembly)) throw new ArgumentException("foreign constructed class");
            instance.Definition.ValidateTypeArguments(instance.TypeArguments, complete);
            foreach (var argument in instance.TypeArguments) argument.ValidateOwner(assembly, genericArity, typeArity, complete, allowSelf: allowSelf);
        }
        if ((ArrayElement?.ClassType ?? ClassType) is { } owner && !ReferenceEquals(owner.Assembly, assembly))
            throw new ArgumentException("signature requires a class owned by the output assembly");
    }
    /// <summary>Creates a primitive signature type, including Void for results only. Value requires an explicitly owned nominal signature instead.</summary>
    /// <exception cref="ArgumentOutOfRangeException">Undefined primitive or the Value storage designation.</exception>
    public static implicit operator SignatureType(PrimitiveType type)
        => Enum.IsDefined(type) && type != PrimitiveType.Value ? new(type, null) : throw new ArgumentOutOfRangeException(nameof(type));
    /// <summary>Creates a signature for an owned nongeneric class, interface or value type; generic definitions require construction.</summary>
    public static implicit operator SignatureType(TypeBuilder type)
    {
        ArgumentNullException.ThrowIfNull(type);
        if (type.IsStatic || type.GenericParameterNames.Count > 0) throw new ArgumentException("signature requires a nonstatic class or interface", nameof(type));
        return type.NativePrimitive is { } primitive && primitive is not (PrimitiveType.Value or PrimitiveType.Void) ? (SignatureType)primitive : new(null, type);
    }
    /// <summary>Returns a diagnostic name; it is not a serialized type identity.</summary>
    public override string ToString() => FunctionReturnOperand is { } operand ? "ReturnType<" + operand + ">" : Tuple is { } tuple ? tuple.ToString() : Composition is { } composition ? composition.ToString() : PointerElement is { } pointer ? pointer + "*" : IsSelf ? "Self" : ReferencedGenericInstance is { } loaded ? loaded.ToString() : ReferencedType is { } reference ? reference.Namespace + "." + reference.Name : FunctionSignature is { } function ? function.ToString() : ByReferenceElement is { } target ? target + "&" : ImportedType is { } imported ? imported.ToString() : GenericInstance is { } instance ? instance.ToString() : ArrayElement is { } element ? element + "[]" : MethodParameterIndex is { } index ? "!!" + index : TypeParameterIndex is { } ordinal ? "!" + ordinal : Primitive?.ToString() ?? ClassType!.Namespace + "." + ClassType.Name;
}

/// <summary>An immutable signature with supported value types and optional unconstrained method parameters.</summary>
public class MethodSignature
{
    private readonly SignatureType? projectedFunctionType;

    /// <summary>Gets the structural function type or scoped function-constrained parameter defining this method.</summary>
    /// <remarks>A generic parameter is validated against its declaring scope when the method is attached or loaded.</remarks>
    public SignatureType FunctionType => projectedFunctionType ?? SignatureType.MethodFunction(this);

    /// <summary>Gets whether the parameter count and result depend on a bare generic parameter.</summary>
    public bool IsDependent => projectedFunctionType is { FunctionSignature: null };

    /// <summary>Creates a method signature from a structural function type or scoped generic parameter.</summary>
    /// <remarks>The declaring type or method must constrain a referenced bare parameter as FunctionType.</remarks>
    public static MethodSignature FromFunctionType(SignatureType functionType, IEnumerable<string>? genericParameterNames = null)
    {
        ArgumentNullException.ThrowIfNull(functionType);
        if (functionType.FunctionSignature is not null)
        {
            var shape = functionType.FunctionSignature;
            return new MethodSignature(shape.ReturnType, shape.ParameterTypes, genericParameterNames, shape.OutParameters, shape.NoResult);
        }
        if (functionType.TypeParameterIndex is null && functionType.MethodParameterIndex is null)
            throw new ArgumentException("method function type must be a function or a function-constrained parameter", nameof(functionType));
        return new MethodSignature(functionType, genericParameterNames);
    }

    /// <summary>Creates a dependent method implemented through a boxed argument array and boxed result.</summary>
    /// <param name="functionType">An in-scope function-constrained generic parameter.</param>
    /// <param name="objectType">The target runtime Object reference type.</param>
    /// <param name="genericParameterNames">Method generic parameters, if any.</param>
    public static MethodSignature InteropFunction(SignatureType functionType, SignatureType objectType, IEnumerable<string>? genericParameterNames = null)
    {
        ArgumentNullException.ThrowIfNull(objectType);
        var result = FromFunctionType(functionType, genericParameterNames);
        if (!result.IsDependent) throw new ArgumentException("interop declaration requires a dependent function signature", nameof(functionType));
        result.interopObjectType = objectType;
        return result;
    }

    private SignatureType? interopObjectType;
    /// <summary>Gets the Object type used by the boxed implementation, or null for an ordinary declaration.</summary>
    public SignatureType? InteropObjectType => interopObjectType;

    private MethodSignature(SignatureType functionType, IEnumerable<string>? genericParameterNames)
        : this(PrimitiveType.Void, Array.Empty<SignatureType>(), genericParameterNames)
    {
        projectedFunctionType = functionType;
    }

    internal MethodSignature Substitute(Func<SignatureType, SignatureType> substitute, bool retainMethodParameters = false)
        => IsDependent
            ? FromFunctionType(substitute(FunctionType), retainMethodParameters ? GenericParameterNames : null)
            : new MethodSignature(substitute(ReturnType), ParameterTypes.Select(substitute),
                retainMethodParameters ? GenericParameterNames : null, OutParameters, NoResult);

    // Only legacy transport/row construction may access these placeholders. Public
    // signature queries require materialization and never interpret them as arity zero.
    internal MethodSignature TransportSignature => interopObjectType is { } objectType
        ? new MethodSignature(objectType, [SignatureType.ArrayOf(objectType)], GenericParameterNames)
        : IsDependent ? new MethodSignature(PrimitiveType.Void, Array.Empty<SignatureType>(), GenericParameterNames) : this;

    private void RequireShape()
    {
        if (IsDependent) throw new InvalidOperationException("method signature depends on an unresolved function type parameter");
    }

    /// <summary>Copies up to 256 non-Void parameters. Ownership is checked when defining a method.</summary>
    /// <param name="returnType">Supported primitive, Void, owned nominal or imported reference type.</param>
    /// <param name="parameterTypes">Copied non-Void parameter sequence.</param>
    /// <exception cref="ArgumentNullException">Result or parameters are null.</exception>
    /// <exception cref="ArgumentException">Null/Void parameter, byref result, invalid out index, or more than 256 parameters.</exception>
    /// <param name="genericParameterNames">Copied unique method parameter names, at most 32; omitted for nongeneric signatures.</param>
    /// <param name="outParameters">Copied distinct zero-based byref parameter indices assigned before normal return; omitted for ordinary ref parameters.</param>
    /// <param name="noResult">Whether the method returns no value. Defaults to true for primitive Void; false preserves an inhabited unit result.</param>
    public MethodSignature(SignatureType returnType, IEnumerable<SignatureType> parameterTypes, IEnumerable<string>? genericParameterNames = null, IEnumerable<int>? outParameters = null, bool? noResult = null)
    {
        ArgumentNullException.ThrowIfNull(returnType);
        ArgumentNullException.ThrowIfNull(parameterTypes);
        var names = (genericParameterNames ?? []).Take(33).ToArray();
        if (names.Length > 32 || names.Any(n => string.IsNullOrWhiteSpace(n) || n.Length > 256 || n.Any(char.IsControl)) || names.Distinct().Count() != names.Length)
            throw new ArgumentException("invalid generic parameter names", nameof(genericParameterNames));
        foreach (var name in names)
            try { _ = new System.Text.UTF8Encoding(false, true).GetByteCount(name); }
            catch (System.Text.EncoderFallbackException error) { throw new ArgumentException("invalid generic parameter Unicode", nameof(genericParameterNames), error); }
        GenericParameterNames = Array.AsReadOnly(names);
        var parameters = parameterTypes.Take(257).ToArray();
        if (parameters.Length > 256 || parameters.Any(p => p is null || p.Primitive == PrimitiveType.Void))
            throw new ArgumentException("invalid parameter signature", nameof(parameterTypes));
        if (returnType.ByReferenceElement is not null) throw new ArgumentException("byref returns are unsupported", nameof(returnType));
        var outputs = (outParameters ?? []).Take(257).ToArray();
        if (outputs.Length > 256 || outputs.Distinct().Count() != outputs.Length || outputs.Any(i => i < 0 || i >= parameters.Length || parameters[i].ByReferenceElement is null))
            throw new ArgumentException("out parameters must be distinct byref parameter indices", nameof(outParameters));
        outParametersValue = Array.AsReadOnly(outputs.Order().ToArray());
        NoResult = noResult ?? returnType.Primitive == PrimitiveType.Void;
        if (NoResult && returnType.Primitive != PrimitiveType.Void) throw new ArgumentException("no-result signature must use Void", nameof(noResult));
        returnTypeValue = returnType; parameterTypesValue = Array.AsReadOnly(parameters);
    }
    /// <summary>Creates a primitive-only signature.</summary>
    public MethodSignature(PrimitiveType returnType, IEnumerable<PrimitiveType> parameterTypes)
        : this((SignatureType)returnType, (parameterTypes ?? throw new ArgumentNullException(nameof(parameterTypes))).Select(p => (SignatureType)p)) { }
    /// <summary>Gets whether invocation leaves no value on the evaluation stack.</summary>
    public bool NoResult { get; }
    /// <summary>Gets copied names of unconstrained method generic parameters, in ordinal order.</summary>
    public IReadOnlyList<string> GenericParameterNames { get; }
    private readonly SignatureType returnTypeValue;
    /// <summary>Gets the result type after whole-signature materialization.</summary>
    public SignatureType ReturnType { get { RequireShape(); return returnTypeValue; } }
    private readonly IReadOnlyList<int> outParametersValue;
    /// <summary>Gets zero-based declared parameter indices that must be assigned before every normal return.</summary>
    public IReadOnlyList<int> OutParameters { get { RequireShape(); return outParametersValue; } }
    private readonly IReadOnlyList<SignatureType> parameterTypesValue;
    /// <summary>Gets declared parameters, excluding the receiver, after whole-signature materialization.</summary>
    public IReadOnlyList<SignatureType> ParameterTypes { get { RequireShape(); return parameterTypesValue; } }
    internal void ValidateOwner(AssemblyBuilder assembly, int typeArity = 0, bool complete = false, bool allowSelf = false)
    {
        if (IsDependent)
        {
            FunctionType.ValidateOwner(assembly, GenericParameterNames.Count, typeArity, complete);
            return;
        }
        ReturnType.ValidateOwner(assembly, GenericParameterNames.Count, typeArity, complete, allowSelf: allowSelf);
        foreach (var type in ParameterTypes) type.ValidateOwner(assembly, GenericParameterNames.Count, typeArity, complete, allowByReference: true, allowSelf: allowSelf);
    }
    internal bool Matches(MethodSignature other) => GenericParameterNames.Count == other.GenericParameterNames.Count && FunctionType == other.FunctionType;
}
