using NeoCLR.Metadata.Experimental.Model;

namespace NeoCLR.Metadata.Experimental.Introspection;

/// <summary>A metadata-only assembly facade, shaped after System.Introspection.AssemblyInfo.</summary>
public sealed class AssemblyInfo
{
    private readonly MetadataLoadContext context;
    private readonly Lazy<IReadOnlyList<ModuleInfo>> modules;
    private readonly Lazy<IReadOnlyList<CustomAttributeInfo>> attributes;
    private readonly Lazy<IReadOnlyList<AssemblyInfo>> references;
    internal AssemblyInfo(MetadataLoadContext context, AssemblyDefinition definition)
    {
        this.context = context;
        Definition = definition;
        attributes = new(() => Array.AsReadOnly(definition.CustomAttributes.Select(a => new CustomAttributeInfo(context, a)).ToArray()));
        modules = new(() => Array.AsReadOnly(definition.GetModules().Select(context.Resolve).ToArray()));
        references = new(() => Array.AsReadOnly(definition.MainModule.AssemblyReferences.Select(context.Resolve).ToArray()));
    }
    /// <summary>Gets assembly-level type, function and constant views with qualified names and ownership.</summary>
    /// <remarks>Matches AssemblyDefinition.GetMembers ordering and exclusions. Returned lists are read-only;
    /// the initial reader supports a single manifest module.</remarks>
    public IReadOnlyList<AssemblyMemberInfo> GetMembers() => Array.AsReadOnly(Definition.GetMembers()
        .Select(member => new AssemblyMemberInfo(context, this, member)).ToArray());
    /// <summary>Gets cached declared assembly annotations without executing constructors or named assignments.</summary>
    /// <remarks>The returned list is read-only; attribute type resolution uses this context's explicit dependency catalog.</remarks>
    public IReadOnlyList<CustomAttributeInfo> GetCustomAttributes() => attributes.Value;
    /// <summary>Gets annotations on the single physical CLI manifest module, without executing constructors.</summary>
    /// <remarks>This read-only collection is separate from assembly and logical declaration-module annotations.
    /// Attribute type resolution uses this context's explicit dependency catalog.</remarks>
    public IReadOnlyList<CustomAttributeInfo> GetPhysicalModuleCustomAttributes() => Array.AsReadOnly(
        Definition.MainModule.CustomAttributes.Select(a => new CustomAttributeInfo(context, a)).ToArray());
    internal AssemblyDefinition Definition { get; }
    /// <summary>Gets the simple metadata name.</summary>
    public string Name => Definition.Name;
    /// <summary>Gets the exact identity, including version, culture, key token and flags.</summary>
    public AssemblyIdentity Identity => Definition.Identity;
    /// <summary>Gets resolved direct dependencies; missing catalog entries throw InvalidDataException on access.</summary>
    /// <remarks>Traversal is one edge at a time. Legal dependency cycles return the existing assembly views.</remarks>
    public IReadOnlyList<AssemblyInfo> ReferencedAssemblies => references.Value;
    /// <summary>Gets logical modules in ordinal name order, including explicit empty modules.</summary>
    /// <remarks>Each module is a namespace of members within this assembly, not a physical metadata image.</remarks>
    public IReadOnlyList<ModuleInfo> GetModules() => modules.Value;
    /// <summary>Gets all nominal definitions including nested types, excluding the CLI module pseudo-type.</summary>
    public IReadOnlyList<NominalTypeInfo> GetTypes() => Array.AsReadOnly(Definition.MainModule.Types
        .Where(type => type.Name != "<Module>").Select(context.GetType).ToArray());
}

/// <summary>The initial metadata-only type facade; additional type families will extend this model.</summary>
/// <remarks>This prototype deliberately exposes a subset of runtime System.Introspection.TypeInfo.
/// Missing capabilities are not fabricated as empty collections or runtime handles.</remarks>
public abstract class TypeInfo
{
    private protected TypeInfo(MetadataLoadContext context) { Context = context; }
    internal MetadataLoadContext Context { get; }
    internal virtual int Depth => 0;
    /// <summary>Gets a display label, not a binding identity.</summary>
    public abstract string DisplayName { get; }
    /// <summary>Gets whether this represents a nominal declaration.</summary>
    public abstract bool IsNominalType { get; }
}

/// <summary>A canonical nominal definition view within one metadata load context.</summary>
/// <remarks>Reference equality expresses identity within a context. Equal names in other scopes or contexts remain distinct.</remarks>
public sealed class NominalTypeInfo : TypeInfo
{
    private readonly MetadataLoadContext context;
    private readonly TypeDefinition definition;
    internal NominalTypeInfo(MetadataLoadContext context, TypeDefinition definition) : base(context)
    {
        this.context = context; this.definition = definition;
        parameters = Array.AsReadOnly(Enumerable.Range(0, definition.GenericArity).Select(i => (TypeInfo)new GenericParameterTypeInfo(context, this, i)).ToArray());
        fields = new(() => context.ProjectFields(definition, this, parameters));
        properties = new(() => context.ProjectProperties(definition, this, parameters));
        interfaces = new(() => context.ProjectInterfaces(definition, parameters, this));
        allInterfaces = new(() => context.ProjectInterfaceClosure(this));
        attributes = new(() => Array.AsReadOnly(definition.CustomAttributes.Select(a => new CustomAttributeInfo(context, a)).ToArray()));
    }
    private readonly IReadOnlyList<TypeInfo> parameters;
    private readonly Lazy<IReadOnlyList<FieldInfo>> fields;
    private readonly Lazy<IReadOnlyList<PropertyInfo>> properties;
    private readonly Lazy<IReadOnlyList<TypeInfo>> interfaces;
    private readonly Lazy<IReadOnlyList<TypeInfo>> allInterfaces;
    private readonly Lazy<IReadOnlyList<CustomAttributeInfo>> attributes;
    internal TypeDefinition Definition => definition;
    /// <summary>Gets the recorded nominal base through this explicit metadata context, or null when absent.</summary>
    /// <remarks>Native local generic base signatures are substituted in declaration scope; supported external bases retain exact assembly scope. External bases require their exact dependency in this context. This does not perform inherited member lookup.</remarks>
    /// <exception cref="NotSupportedException">Base relationships have not been materialized for a CLI snapshot.</exception>
    public TypeInfo? BaseType => !definition.Module.Assembly.IsNative
        ? throw new NotSupportedException("CLI base relationships are not materialized")
        : definition.BaseTypeSignature is { } parent ? context.ResolveSignature(parent, parameters) : null;
    /// <summary>Gets declared metadata-only attribute records without loading dependencies or executing constructors.</summary>
    /// <remarks>Fixed-argument decoding is bounded; raw CLI blobs preserve other loaded categories.</remarks>
    public IReadOnlyList<CustomAttributeInfo> GetCustomAttributes() => attributes.Value;
    /// <summary>Gets stable owner-scoped generic parameter views in declaration order.</summary>
    public IReadOnlyList<TypeInfo> GetGenericArguments() => parameters;
    /// <summary>Constructs this generic definition using copied, same-context arguments.</summary>
    /// <exception cref="ArgumentException">Wrong arity, foreign/Void arguments or excessive nesting.</exception>
    /// <exception cref="ArgumentNullException">Arguments are null.</exception>
    public ConstructedTypeInfo MakeGenericType(params TypeInfo[] arguments) => context.Construct(this, arguments);
    /// <summary>Gets all declared fields in metadata order, without inherited-member or visibility filtering.</summary>
    /// <exception cref="InvalidDataException">A field signature is unsupported or its dependency is missing.</exception>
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
    /// <summary>Gets declared non-constructor methods without inherited lookup or visibility filtering.</summary>
    public IReadOnlyList<MethodInfo> GetMethods() => context.GetMethods(definition, this);
    /// <summary>Gets declared instance constructors and type initializers, including non-public declarations.</summary>
    public IReadOnlyList<MethodInfo> GetConstructors() => context.GetConstructors(definition, this);
    /// <summary>Gets declared metadata accessibility.</summary>
    public MetadataAccessibility Accessibility => MetadataAccess.Type(definition.Attributes);
    /// <summary>Gets the explicit native closed direct-family classification.</summary>
    /// <exception cref="NotSupportedException">CLI closed-family attributes are not materialized.</exception>
    public bool IsClosedHierarchy => definition.IsClosedHierarchy;
    /// <summary>Gets the native or core-attribute flags-enum classification without loading dependencies.</summary>
    public bool IsFlagsEnum => definition.IsFlagsEnum;
    /// <summary>Gets the canonical direct children recorded in this closed family's defining assembly.</summary>
    /// <returns>Direct children in metadata order, or an empty list for an ordinary class.</returns>
    /// <exception cref="NotSupportedException">CLI closed-family attributes are not materialized.</exception>
    public IReadOnlyList<NominalTypeInfo> GetPermittedDirectSubtypes() => IsClosedHierarchy
        ? Array.AsReadOnly(Module.Assembly.GetTypes().Where(type => ReferenceEquals(type.BaseType, this) || type.GetDeclaredInterfaces().Any(contract => ReferenceEquals(contract, this))).ToArray())
        : Array.Empty<NominalTypeInfo>();
    /// <summary>Gets the CLI Abstract declaration flag.</summary>
    public bool IsAbstract => (definition.Attributes & 0x80) != 0;
    /// <summary>Gets the metadata sealed flag.</summary>
    public bool IsSealed => (definition.Attributes & 0x100) != 0;
    /// <summary>Gets whether the declaration is an abstract sealed static container.</summary>
    public bool IsStatic => IsAbstract && IsSealed;
    /// <summary>Gets the metadata name, including generic arity suffix.</summary>
    public string Name => definition.Name;
    /// <summary>Gets the declared namespace.</summary>
    public string Namespace => definition.Namespace;
    /// <summary>Gets the nested qualified name; assembly scope is provided separately by Module.Assembly.</summary>
    public string FullName => DeclaringType is { } parent ? parent.FullName + "+" + Name : Namespace.Length == 0 ? Name : Namespace + "." + Name;
    /// <inheritdoc/>
    public override string DisplayName => FullName;
    /// <inheritdoc/>
    public override bool IsNominalType => true;
    /// <summary>Gets the reader's module-local definition token, including native-origin tokens.</summary>
    public uint MetadataToken => definition.MetadataToken;
    /// <summary>Gets the canonical declaring module.</summary>
    public ModuleInfo Module => context.GetModule(definition);
    /// <summary>Gets the physical metadata scope name for interpreting MetadataToken; not a logical module identity.</summary>
    public string MetadataScopeName => definition.Module.Name;
    /// <summary>Gets the enclosing declaration, or null for top-level types.</summary>
    public NominalTypeInfo? DeclaringType => definition.DeclaringType is { } parent ? context.GetType(parent) : null;
    /// <summary>Gets the declaration's generic parameter count, not constructed argument count.</summary>
    public int GenericArity => definition.GenericArity;
    /// <summary>Gets the metadata interface classification.</summary>
    public bool IsInterface => (definition.Attributes & 0x20) != 0;
    /// <summary>Gets the reader's nominal value-type classification.</summary>
    public bool IsValueType => definition.IsValueType;
    /// <summary>Gets the native runtime scalar implemented by this declaration, without resolving a runtime type.</summary>
    public PrimitiveType? NativePrimitive => definition.NativePrimitive;
    /// <summary>Whether this declaration owns native Unicode grapheme storage.</summary>
    public bool NativeGrapheme => definition.NativeGrapheme;
    /// <summary>Gets the explicit opaque memory-view contract.</summary>
    public MemoryViewKind? MemoryView => definition.MemoryView;
    /// <summary>The invocation signature in the scope of this nominal definition.</summary>
    public FunctionTypeInfo? CallableSignature => definition.CallableSignature is { } shape ? (FunctionTypeInfo)context.ResolveSignature(shape, parameters) : null;
    /// <summary>Gets this interface’s associated type declaration, if present.</summary>
    public AssociatedTypeDeclaration? AssociatedType => definition.AssociatedType;
    /// <summary>Gets the associated members in declaration order.</summary>
    public IReadOnlyList<AssociatedTypeDeclaration> AssociatedTypes => definition.AssociatedTypes;
    /// <summary>Gets whether the declaration is a nominal enum.</summary>
    public bool IsEnum => definition.IsEnum;
}
