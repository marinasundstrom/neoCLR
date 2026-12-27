using NeoCLR.Metadata.Experimental.Model;

namespace NeoCLR.Metadata.Experimental.Introspection;

/// <summary>A primitive signature category; it does not invent a core-library definition.</summary>
public sealed class PrimitiveTypeInfo : TypeInfo
{
    internal PrimitiveTypeInfo(MetadataLoadContext context, PrimitiveType kind) : base(context) { Kind = kind; }
    /// <summary>Gets the metadata primitive category, including Void for a no-result signature.</summary>
    public PrimitiveType Kind { get; }
    /// <inheritdoc/>
    public override string DisplayName => Kind.ToString();
    /// <inheritdoc/>
    public override bool IsNominalType => false;
}

/// <summary>A read-only native reference union or intersection in one metadata context.</summary>
/// <remarks>Identity is order-independent within the context. Bounds retain nominal identity;
/// no subtype reduction, assignability, member synthesis or runtime loading is performed.</remarks>
public sealed class ReferenceCompositionTypeInfo : TypeInfo
{
    internal ReferenceCompositionTypeInfo(MetadataLoadContext context, ReferenceCompositionKind kind, TypeInfo[] constituents) : base(context)
    {
        Kind = kind;
        Constituents = Array.AsReadOnly((TypeInfo[])constituents.Clone());
    }
    /// <summary>Gets whether the signature requires either or all constituent contracts.</summary>
    public ReferenceCompositionKind Kind { get; }
    /// <summary>Gets immutable canonical bounds in the first projected signature's order.</summary>
    public IReadOnlyList<TypeInfo> Constituents { get; }
    internal override int Depth => 1 + Constituents.Max(t => t.Depth);
    /// <inheritdoc/>
    public override string DisplayName => Kind + "<" + string.Join(", ", Constituents.Select(t => t.DisplayName)) + ">";
    /// <inheritdoc/>
    public override bool IsNominalType => false;
}

/// <summary>A native structural tuple signature with ordered element types and native names.</summary>
/// <remarks>This descriptive view is per signature; differently named views may describe the same structural type. No nominal declaration or member synthesis is introduced.</remarks>
public sealed class TupleTypeInfo : TypeInfo
{
    internal TupleTypeInfo(MetadataLoadContext context, TypeInfo[] elements, IReadOnlyList<string?> names) : base(context)
    {
        ElementTypes = Array.AsReadOnly(elements.ToArray());
        ElementNames = Array.AsReadOnly(Enumerable.Range(0, elements.Length).Select(i => names.Count == 0 ? null : names[i]).ToArray());
    }
    /// <summary>Gets ordered element views, preserving duplicates and nesting.</summary>
    public IReadOnlyList<TypeInfo> ElementTypes { get; }
    /// <summary>Gets one optional native name per element. Names do not define structural identity.</summary>
    public IReadOnlyList<string?> ElementNames { get; }
    internal override int Depth => 1 + ElementTypes.Max(t => t.Depth);
    /// <inheritdoc/>
    public override string DisplayName => "tuple<" + string.Join(", ", ElementTypes.Select(t => t.DisplayName)) + ">";
    /// <inheritdoc/>
    public override bool IsNominalType => false;
}

/// <summary>A single-dimensional metadata vector view.</summary>
public sealed class ArrayTypeInfo : TypeInfo
{
    internal ArrayTypeInfo(MetadataLoadContext context, TypeInfo element) : base(context) { ElementType = element; }
    /// <summary>Gets the canonical element view.</summary>
    public TypeInfo ElementType { get; }
    internal override int Depth => 1 + ElementType.Depth;
    /// <inheritdoc/>
    public override string DisplayName => ElementType.DisplayName + "[]";
    /// <inheritdoc/>
    public override bool IsNominalType => false;
}

/// <summary>A type parameter whose identity includes its declaring definition and context.</summary>
public sealed class GenericParameterTypeInfo : TypeInfo
{
    internal GenericParameterTypeInfo(MetadataLoadContext context, NominalTypeInfo owner, int position) : base(context)
    { DeclaringType = owner; Position = position; }
    /// <summary>Gets metadata-only custom attributes on this generic parameter.</summary>
    public IReadOnlyList<CustomAttributeInfo> GetCustomAttributes() => DeclaringType.Definition.GetGenericParameterCustomAttributes(Position)
        .Select(a => new CustomAttributeInfo(Context, a)).ToArray();
    /// <summary>Gets the canonical declaring definition.</summary>
    public NominalTypeInfo DeclaringType { get; }
    /// <summary>Gets the zero-based declaration ordinal.</summary>
    public int Position { get; }
    /// <summary>Gets the declared generic parameter name from supported native metadata.</summary>
    /// <exception cref="NotSupportedException">The reader has not materialized parameter names for this snapshot format.</exception>
    /// <remarks>The name is descriptive; identity remains the declaring type and ordinal.</remarks>
    public string Name => DeclaringType.Definition.GenericParameterNames is { } names
        ? names[Position] : throw new NotSupportedException("generic parameter names are not materialized for this snapshot");
    /// <summary>Gets the declared native interface variance of this parameter.</summary>
    /// <exception cref="NotSupportedException">Variance is not materialized for this snapshot format.</exception>
    /// <remarks>This is metadata inspection; it does not enable assignment conversions in the host SDK.</remarks>
    public GenericVariance Variance => DeclaringType.Definition.GenericParameterVariance is { } variance
        ? variance[Position] : throw new NotSupportedException("generic variance is not materialized for this snapshot");
    /// <summary>Gets native reference/value/default-constructor requirements for this parameter.</summary>
    /// <exception cref="NotSupportedException">Constraint flags are not materialized for this snapshot format.</exception>
    public TypeParameterConstraints SpecialConstraints => DeclaringType.Definition.SpecialConstraints.GetValueOrDefault(Position);
    /// <summary>Gets declared nominal bounds for this native type parameter, preserving dependency identity.</summary>
    /// <exception cref="NotSupportedException">The snapshot format does not materialize type constraints.</exception>
    public IReadOnlyList<TypeInfo> GetTypeConstraints()
    {
        var definition = DeclaringType.Definition;
        if (definition.NativeTypeConstraints is not { } constraints) throw new NotSupportedException("type constraints are not materialized for this snapshot");
        return Array.AsReadOnly(constraints.Where(c => c.Parameter == Position)
            .Select(c => Context.ResolveSignature(definition.Module.GetNativeSignatureType(c.Interface))).ToArray());
    }
    /// <inheritdoc/>
    public override string DisplayName => "!" + Position;
    /// <inheritdoc/>
    public override bool IsNominalType => false;
}

/// <summary>The implementing type of a particular interface view, retained without a runtime type or generic ordinal.</summary>
public sealed class SelfTypeInfo : TypeInfo
{
    internal SelfTypeInfo(MetadataLoadContext context, TypeInfo contract) : base(context) { DeclaringType = contract; }
    /// <summary>Gets the canonical open or constructed interface view defining this Self scope.</summary>
    public TypeInfo DeclaringType { get; }
    /// <inheritdoc/>
    public override string DisplayName => DeclaringType.DisplayName + ".Self";
    /// <inheritdoc/>
    public override bool IsNominalType => false;
}

/// <summary>A nominal construction retaining its original definition and substituted declared fields.</summary>
public sealed class ConstructedTypeInfo : TypeInfo
{
    private readonly Lazy<IReadOnlyList<FieldInfo>> fields;
    private readonly Lazy<IReadOnlyList<PropertyInfo>> properties;
    private readonly Lazy<IReadOnlyList<TypeInfo>> interfaces;
    private readonly Lazy<IReadOnlyList<TypeInfo>> allInterfaces;
    internal ConstructedTypeInfo(MetadataLoadContext context, NominalTypeInfo definition, TypeInfo[] arguments) : base(context)
    {
        Definition = definition; TypeArguments = Array.AsReadOnly(arguments);
        fields = new(() => context.ProjectFields(definition.Definition, this, TypeArguments));
        properties = new(() => context.ProjectProperties(Definition.Definition, this, TypeArguments));
        interfaces = new(() => context.ProjectInterfaces(Definition.Definition, TypeArguments, this));
        allInterfaces = new(() => context.ProjectInterfaceClosure(this));
    }
    /// <summary>Gets the canonical open declaration.</summary>
    public NominalTypeInfo Definition { get; }
    /// <summary>Gets the native nominal base with this construction's arguments substituted.</summary>
    /// <exception cref="NotSupportedException">CLI base relationships are not materialized.</exception>
    public TypeInfo? BaseType => !Definition.Definition.Module!.Assembly.IsNative
        ? throw new NotSupportedException("CLI base relationships are not materialized")
        : Definition.Definition.BaseTypeSignature is { } parent ? Context.ResolveSignature(parent, TypeArguments) : null;

    /// <summary>The underlying invocation signature after substituting this construction’s arguments.</summary>
    public FunctionTypeInfo? CallableSignature => Definition.Definition.CallableSignature is { } shape ? (FunctionTypeInfo)Context.ResolveSignature(shape, TypeArguments) : null;

    /// <summary>Gets copied arguments, which may retain caller-scoped parameters.</summary>
    public IReadOnlyList<TypeInfo> TypeArguments { get; }
    /// <summary>Gets declared field views with simultaneous owner-argument substitution.</summary>
    /// <exception cref="InvalidDataException">A field signature or dependency is unsupported/unavailable.</exception>
    public IReadOnlyList<FieldInfo> GetFields() => fields.Value;
    /// <summary>Gets declared properties in metadata order, including non-public and indexed properties.</summary>
    /// <exception cref="InvalidDataException">A signature or dependency is unsupported or missing.</exception>
    public IReadOnlyList<PropertyInfo> GetProperties() => properties.Value;
    /// <summary>Gets directly declared interface relationships with owner arguments substituted; no transitive traversal.</summary>
    /// <exception cref="NotSupportedException">The reader cannot materialize interface relationships for this format.</exception>
    /// <exception cref="InvalidDataException">A relationship or dependency cannot be resolved.</exception>
    public IReadOnlyList<TypeInfo> GetDeclaredInterfaces() => interfaces.Value;
    /// <summary>Gets distinct direct and inherited interface views in depth-first metadata order, excluding this type.</summary>
    /// <exception cref="InvalidDataException">An invalid/cyclic relationship, missing dependency or traversal bound is encountered.</exception>
    /// <exception cref="NotSupportedException">The reader cannot materialize interface relationships.</exception>
    public IReadOnlyList<TypeInfo> GetInterfaces() => allInterfaces.Value;
    /// <summary>Gets declared non-constructor methods through this constructed owner.</summary>
    public IReadOnlyList<MethodInfo> GetMethods() => Context.GetMethods(Definition.Definition, this);
    /// <summary>Gets constructor declarations with this owner's arguments substituted.</summary>
    public IReadOnlyList<MethodInfo> GetConstructors() => Context.GetConstructors(Definition.Definition, this);
    internal override int Depth => 1 + TypeArguments.Max(t => t.Depth);
    /// <inheritdoc/>
    public override string DisplayName => Definition.DisplayName + "<" + string.Join(", ", TypeArguments.Select(t => t.DisplayName)) + ">";
    /// <inheritdoc/>
    public override bool IsNominalType => true;
}

/// <summary>A declared field viewed through an open or constructed metadata owner; no object access is available.</summary>
public sealed class FieldInfo
{
    private readonly Lazy<IReadOnlyList<CustomAttributeInfo>> attributes;
    /// <summary>Gets declared attributes without invoking constructors or accessors.</summary>
    public IReadOnlyList<CustomAttributeInfo> GetCustomAttributes() => attributes.Value;

    internal FieldInfo(FieldDefinition definition, TypeInfo declaringType, TypeInfo fieldType)
    {
        attributes = new(() => Array.AsReadOnly(definition.CustomAttributes.Select(a => new CustomAttributeInfo(declaringType.Context, a)).ToArray()));
        IsLiteral = definition.IsLiteral; Constant = definition.Constant; Accessibility = MetadataAccess.Member(definition.Attributes);
        Name = definition.Name; MetadataToken = definition.MetadataToken; DeclaringType = declaringType; FieldType = fieldType;
        IsStatic = (definition.Attributes & 0x10) != 0; IsReadOnly = (definition.Attributes & 0x20) != 0;
    }
    /// <summary>Gets the metadata name.</summary>
    public string Name { get; }
    /// <summary>Gets the original declaration's module-local field token.</summary>
    public uint MetadataToken { get; }
    /// <summary>Gets the view through which this field was selected.</summary>
    public TypeInfo DeclaringType { get; }
    /// <summary>Gets the resolved and simultaneously substituted storage type.</summary>
    public TypeInfo FieldType { get; }
    /// <summary>Gets the metadata static flag.</summary>
    public bool IsStatic { get; }
    /// <summary>Gets declared metadata accessibility.</summary>
    public MetadataAccessibility Accessibility { get; }
    /// <summary>Gets the metadata init-only flag; this facade cannot write values.</summary>
    public bool IsReadOnly { get; }
    /// <summary>Gets whether the field is a static literal.</summary>
    public bool IsLiteral { get; }
    /// <summary>Gets its supported Int32, Single or Double constant, or null when absent or unsupported.</summary>
    public object? Constant { get; }
}

/// <summary>An unmanaged pointer signature view. It conveys no ownership or dereference capability.</summary>
public sealed class PointerTypeInfo : TypeInfo
{
    internal PointerTypeInfo(MetadataLoadContext context, TypeInfo element) : base(context) { ElementType = element; }
    /// <summary>Gets the canonical pointed-to scalar or pointer view.</summary>
    public TypeInfo ElementType { get; }
    internal override int Depth => 1 + ElementType.Depth;
    /// <inheritdoc/>
    public override string DisplayName => ElementType.DisplayName + "*";
    /// <inheritdoc/>
    public override bool IsNominalType => false;
}

public sealed partial class MetadataLoadContext
{
    private readonly Dictionary<TypeInfo, PointerTypeInfo> pointers = [];
    private readonly Dictionary<FunctionKey, FunctionTypeInfo> functions = [];
    private readonly Dictionary<CompositionKey, ReferenceCompositionTypeInfo> compositions = [];
    private readonly Dictionary<TypeInfo, SelfTypeInfo> selfTypes = [];
    private readonly Dictionary<PrimitiveType, PrimitiveTypeInfo> primitives = [];
    private readonly Dictionary<TypeInfo, ArrayTypeInfo> arrays = [];
    private readonly Dictionary<ConstructionKey, ConstructedTypeInfo> constructions = [];

    /// <summary>Projects a loaded signature, including opt-in native reference compositions, using explicit owner arguments.</summary>
    /// <param name="signature">Reader signature; output-builder operands are not accepted.</param>
    /// <param name="typeArguments">Owner arguments or scoped parameter views; copied before traversal.</param>
    /// <returns>A canonical context-owned type view.</returns>
    /// <exception cref="ArgumentNullException">Signature is null.</exception>
    /// <exception cref="ArgumentException">Arguments are foreign, null or excessive.</exception>
    /// <exception cref="InvalidDataException">Missing dependency, invalid parameter scope or unsupported signature (including method parameters).</exception>
    public TypeInfo ResolveSignature(SignatureType signature, IReadOnlyList<TypeInfo>? typeArguments = null)
    {
        return ResolveSignature(signature, typeArguments, null);
    }

    /// <summary>Projects a signature with separate owner and method parameter scopes.</summary>
    /// <exception cref="ArgumentNullException">Signature is null.</exception>
    /// <exception cref="ArgumentException">A supplied scope is excessive or contains null, foreign or Void arguments.</exception>
    /// <exception cref="InvalidDataException">A referenced parameter or signature is unsupported or a dependency is missing.</exception>
    public TypeInfo ResolveSignature(SignatureType signature, IReadOnlyList<TypeInfo>? typeArguments, IReadOnlyList<TypeInfo>? methodArguments)
    {
        ArgumentNullException.ThrowIfNull(signature);
        if (typeArguments?.Count > 32 || methodArguments?.Count > 32) throw new ArgumentException("too many type arguments", nameof(typeArguments));
        var arguments = typeArguments?.ToArray() ?? [];
        var methods = methodArguments?.ToArray() ?? [];
        if (arguments.Concat(methods).Any(t => t is null || !ReferenceEquals(t.Context, this) || t is PrimitiveTypeInfo { Kind: PrimitiveType.Void })) throw new ArgumentException("foreign type argument", nameof(typeArguments));
        lock (gate) return Project(signature, arguments, methods);
    }

    internal TypeInfo ResolveMemberSignature(SignatureType signature, IReadOnlyList<TypeInfo> arguments, IReadOnlyList<TypeInfo> methods, TypeInfo? owner, bool methodSignature = false)
    {
        lock (gate) return Project(signature, arguments, methods, owner, methodSignature);
    }

    private readonly Dictionary<TypeInfo, FunctionReturnTypeInfo> functionReturns = new();

    private TypeInfo Project(SignatureType signature, IReadOnlyList<TypeInfo> arguments, IReadOnlyList<TypeInfo> methods, TypeInfo? selfOwner = null, bool methodSignature = false)
    {
        if (signature.FunctionReturnOperand is { } operand)
        {
            var functionType = Project(operand, arguments, methods, selfOwner);
            if (functionType is FunctionTypeInfo shape) return shape.ReturnType;
            if (functionType is not GenericParameterTypeInfo { SpecialConstraints: TypeParameterConstraints.FunctionType } &&
                functionType is not MethodGenericParameterTypeInfo { SpecialConstraints: TypeParameterConstraints.FunctionType } &&
                functionType is not FunctionReturnTypeInfo)
                throw new InvalidDataException("return-type projection requires a function-constrained operand");
            if (!functionReturns.TryGetValue(functionType, out var view))
                functionReturns.Add(functionType, view = new FunctionReturnTypeInfo(this, functionType));
            return view;
        }
        if (signature.Tuple is { } tuple)
        {
            var elements = tuple.ElementTypes.Select(t => Project(t, arguments, methods, selfOwner)).ToArray();
            if (elements.Any(t => t.Depth >= 16)) throw new InvalidDataException("metadata tuple nesting exceeds limit");
            return new TupleTypeInfo(this, elements, tuple.ElementNames);
        }
        if (signature.Composition is { } composition)
        {
            var bounds = composition.Constituents.Select(t => Project(t, arguments, methods, selfOwner)).Distinct().ToArray();
            if (bounds.Any(t => t.Depth >= 32)) throw new InvalidDataException("metadata composition nesting exceeds limit");
            if (bounds.Length == 1) return bounds[0];
            var key = new CompositionKey(composition.Kind, bounds);
            if (!compositions.TryGetValue(key, out var view))
                compositions.Add(key, view = new ReferenceCompositionTypeInfo(this, composition.Kind, bounds));
            return view;
        }
        if (signature.FunctionSignature is { } function)
        {
            var result = Project(function.ReturnType, arguments, methods, selfOwner);
            var parameters = function.ParameterTypes.Select(t => Project(t.ByReferenceElement ?? t, arguments, methods, selfOwner)).ToArray();
            // A method's synthetic function view is not another persisted component.
            // Keep the full component budget while retaining the nested function limit.
            if (parameters.Append(result).Any(t => t.Depth > (methodSignature ? 16 : 15))) throw new InvalidDataException("metadata type nesting exceeds limit");
            var modes = function.ParameterTypes.Select((t, i) => t.ByReferenceElement is null ? ParameterPassingMode.Value : function.OutParameters.Contains(i) ? ParameterPassingMode.Out : ParameterPassingMode.Ref).ToArray();
            var key = new FunctionKey(result, parameters, function.NoResult, modes);
            if (!functions.TryGetValue(key, out var view)) functions.Add(key, view = new FunctionTypeInfo(this, result, parameters, function.NoResult, modes));
            return view;
        }
        if (signature.IsSelf)
        {
            if (selfOwner is not NominalTypeInfo { IsInterface: true } && selfOwner is not ConstructedTypeInfo { Definition.IsInterface: true })
                throw new InvalidDataException("Self requires an interface view scope");
            if (!selfTypes.TryGetValue(selfOwner, out var view)) selfTypes.Add(selfOwner, view = new SelfTypeInfo(this, selfOwner));
            return view;
        }
        if (signature.MethodParameterIndex is { } methodPosition)
            return methodPosition < methods.Count ? methods[methodPosition] : throw new InvalidDataException("metadata method parameter outside supplied scope");
        if (signature.TypeParameterIndex is { } position)
            return position < arguments.Count ? arguments[position] : throw new InvalidDataException("metadata type parameter outside supplied scope");
        if (signature.Primitive is { } primitive)
        {
            if (!primitives.TryGetValue(primitive, out var view)) primitives.Add(primitive, view = new PrimitiveTypeInfo(this, primitive));
            return view;
        }
        if (signature.PointerElement is { } pointer)
        {
            var type = Project(pointer, arguments, methods, selfOwner);
            if (type.Depth >= 16) throw new InvalidDataException("metadata type nesting exceeds limit");
            if (!pointers.TryGetValue(type, out var view)) pointers.Add(type, view = new PointerTypeInfo(this, type));
            return view;
        }
        if (signature.ArrayElement is { } element)
        {
            var type = Project(element, arguments, methods, selfOwner);
            if (type.Depth >= 16) throw new InvalidDataException("metadata type nesting exceeds limit");
            if (!arrays.TryGetValue(type, out var view)) arrays.Add(type, view = new ArrayTypeInfo(this, type));
            return view;
        }
        if (signature.ReferencedGenericInstance is { } constructed)
            return Construct(Resolve(constructed.Definition), constructed.TypeArguments.Select(t => Project(t, arguments, methods, selfOwner)).ToArray());
        if (signature.ReferencedType is { } reference) return Resolve(reference);
        throw new InvalidDataException("unsupported metadata facade signature");
    }

    internal ConstructedTypeInfo Construct(NominalTypeInfo definition, TypeInfo[] arguments)
    {
        ArgumentNullException.ThrowIfNull(arguments);
        if (definition.GenericArity == 0 || arguments.Length != definition.GenericArity ||
            arguments.Any(t => t is null || !ReferenceEquals(t.Context, this) || t is PrimitiveTypeInfo { Kind: PrimitiveType.Void } || t is NominalTypeInfo { GenericArity: > 0 } || t.Depth >= 16))
            throw new ArgumentException("invalid metadata type construction", nameof(arguments));
        var key = new ConstructionKey(definition, (TypeInfo[])arguments.Clone());
        lock (gate)
        {
            if (!constructions.TryGetValue(key, out var view)) constructions.Add(key, view = new ConstructedTypeInfo(this, definition, key.Arguments));
            return view;
        }
    }

    internal IReadOnlyList<FieldInfo> ProjectFields(TypeDefinition definition, TypeInfo owner, IReadOnlyList<TypeInfo> arguments)
        => Array.AsReadOnly(definition.Fields.Select(field =>
        {
            if (!field.TryGetSignature(out var signature)) throw new InvalidDataException("unsupported field metadata signature: " + field.Name);
            return new FieldInfo(field, owner, ResolveSignature(signature!, arguments));
        }).ToArray());

    private sealed record CompositionKey(ReferenceCompositionKind Kind, TypeInfo[] Bounds)
    {
        public bool Equals(CompositionKey? other) => other is not null && Kind == other.Kind &&
            Bounds.Length == other.Bounds.Length && Bounds.All(other.Bounds.Contains);
        public override int GetHashCode()
        {
            var sum = 0;
            foreach (var bound in Bounds) sum = unchecked(sum + bound.GetHashCode());
            return HashCode.Combine(Kind, Bounds.Length, sum);
        }
    }

    private sealed record FunctionKey(TypeInfo Result, TypeInfo[] Parameters, bool NoResult, ParameterPassingMode[] Modes)
    {
        public bool Equals(FunctionKey? other) => other is not null && ReferenceEquals(Result, other.Result) && NoResult == other.NoResult && Parameters.SequenceEqual(other.Parameters) && Modes.SequenceEqual(other.Modes);
        public override int GetHashCode() { var hash = new HashCode(); hash.Add(Result); hash.Add(NoResult); foreach (var p in Parameters) hash.Add(p); foreach (var mode in Modes) hash.Add(mode); return hash.ToHashCode(); }
    }

    private sealed class ConstructionKey(NominalTypeInfo definition, TypeInfo[] arguments) : IEquatable<ConstructionKey>
    {
        internal TypeInfo[] Arguments { get; } = arguments;
        private NominalTypeInfo Definition { get; } = definition;
        public bool Equals(ConstructionKey? other) => other is not null && ReferenceEquals(Definition, other.Definition) && Arguments.SequenceEqual(other.Arguments);
        public override bool Equals(object? obj) => obj is ConstructionKey other && Equals(other);
        public override int GetHashCode() { var hash = new HashCode(); hash.Add(Definition); foreach (var argument in Arguments) hash.Add(argument); return hash.ToHashCode(); }
    }
}

/// <summary>An unresolved result-type projection in an open metadata signature.</summary>
public sealed class FunctionReturnTypeInfo : TypeInfo
{
    internal FunctionReturnTypeInfo(MetadataLoadContext context, TypeInfo operand) : base(context) { FunctionType = operand; }
    /// <summary>Gets the function type expression whose result is projected.</summary>
    public TypeInfo FunctionType { get; }
    internal override int Depth => 1 + FunctionType.Depth;
    /// <inheritdoc/>
    public override string DisplayName => "ReturnType<" + FunctionType.DisplayName + ">";
    /// <inheritdoc/>
    public override bool IsNominalType => false;
}
