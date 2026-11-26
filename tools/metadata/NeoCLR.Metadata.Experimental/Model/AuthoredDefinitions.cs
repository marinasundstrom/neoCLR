using System.Collections.ObjectModel;

namespace NeoCLR.Metadata.Experimental.Model;

// Append-only ownership collections for the first definition migration slice.
// Replacement/removal needs reference invalidation rules before it can be admitted.
internal sealed class DefinitionCollection<T>(IEnumerable<T> initial, Action<T> attach) : Collection<T>(initial.ToList())
{
    protected override void InsertItem(int index, T item)
    {
        ArgumentNullException.ThrowIfNull(item);
        if (index != Count) throw new NotSupportedException("only append is supported during definition migration");
        attach(item); base.InsertItem(index, item);
    }
    protected override void SetItem(int index, T item) => throw new NotSupportedException("definition replacement is not yet supported");
    protected override void RemoveItem(int index) => throw new NotSupportedException("definition removal is not yet supported");
    protected override void ClearItems() => throw new NotSupportedException("definition removal is not yet supported");
}

public sealed partial class AssemblyDefinition
{
    internal AssemblyBuilder? Producer { get; private set; }
    internal static AssemblyDefinition ForProducer(AssemblyBuilder builder, Guid mvid)
        => new(builder.Identity, builder.Identity.Name + ".dll", mvid, [], [], [], [], [], [], [], null, [], 0) { Producer = builder };
    /// <summary>Creates an authored assembly with explicit target core identity.</summary>
    /// <remarks>Types and fields support direct construction. Loaded editing and definition-owned method bodies remain pending.</remarks>
    public static AssemblyDefinition CreateAssembly(AssemblyIdentity identity, AssemblyIdentity coreLibrary)
        => new AssemblyBuilder(identity, coreLibrary).Definition;
    /// <summary>Writes the authored assembly using the existing native encoding.</summary>
    /// <exception cref="InvalidOperationException">This is a loaded snapshot.</exception>
    public byte[] WriteNativeAssembly() => (Producer ?? throw new InvalidOperationException("loaded snapshot native rewriting is not supported")).WriteNativeAssembly();
}

public sealed partial class ModuleDefinition
{
    /// <summary>Creates an explicit assembly-scoped reference without loading the dependency or consulting the host runtime.</summary>
    public TypeReference ImportReference(AssemblyIdentity scope, string @namespace, string name)
    {
        ArgumentNullException.ThrowIfNull(scope);
        if (@namespace is null || string.IsNullOrWhiteSpace(name)) throw new ArgumentException("invalid type reference name");
        return new TypeReference(this, scope, @namespace, name);
    }
}

public sealed partial class TypeReference
{
    internal AssemblyIdentity? ExplicitScope { get; }
    internal TypeReference(ModuleDefinition module, AssemblyIdentity scope, string ns, string name)
    { Module = module; ExplicitScope = scope; Namespace = ns; Name = name; }
}

public sealed partial class TypeDefinition
{
    internal TypeBuilder? Producer { get; set; }
    internal void ClassifyCoreEnumBase(AssemblyBuilder owner)
    {
        if (owner.Identity.Equals(owner.CoreLibrary) && DeclaringType is null &&
            Namespace == "System" && Name == "Enum" &&
            BaseType is { ExplicitScope: null, Namespace: "System", Name: "ValueType" } parent &&
            ReferenceEquals(parent.Module, owner.Definition.MainModule))
            IsValueType = false;
    }

    private readonly IList<FieldDefinition>? authoredFields;
    private readonly IList<MethodDefinition>? authoredMethods;
    private readonly IList<PropertyDefinition>? authoredProperties;
    /// <summary>Creates a detached type declaration with CLI attributes and an explicit base reference.</summary>
    /// <remarks>Attach to an authored module's Types collection. This slice admits nongeneric interfaces, static/root classes, ordinary local derived classes and sealed sequential value types.</remarks>
    public TypeDefinition(string @namespace, string name, uint attributes, TypeReference? baseType)
        : this(@namespace, name, attributes, baseType, false) { }

    /// <summary>Creates a detached declaration, optionally marking a native closed class or interface family.</summary>
    /// <param name="namespace">Metadata namespace.</param>
    /// <param name="name">Nonempty metadata name.</param>
    /// <param name="attributes">CLI attributes; closed class families require Abstract without Sealed.</param>
    /// <param name="baseType">Explicit core Object or an attached local ordinary base.</param>
    /// <param name="isClosedHierarchy">Whether direct children are limited to this output assembly.</param>
    /// <remarks>Closed families require nongeneric top-level abstract classes or interfaces. CLI executable output rejects this native extension; the PE reference projection retains Abstract and the authoritative native payload retains closure.</remarks>
    public TypeDefinition(string @namespace, string name, uint attributes, TypeReference? baseType, bool isClosedHierarchy)
    {
        closedHierarchy = isClosedHierarchy;
        if (@namespace is null || string.IsNullOrEmpty(name) || name == "<Module>" || @namespace.Length + name.Length > 1024 || (name + @namespace).Any(char.IsControl))
            throw new ArgumentException("invalid type name");
        Namespace = @namespace; Name = name; Attributes = attributes; authoredBaseType = baseType; GenericParameterNames = Array.Empty<string>();
        IsValueType = baseType is { Namespace: "System", Name: "ValueType" or "Enum" } &&
            !(@namespace == "System" && name == "Enum" && baseType is { Namespace: "System", Name: "ValueType" });
        IsEnum = baseType is { Namespace: "System", Name: "Enum" };
        authoredProperties = new DefinitionCollection<PropertyDefinition>([], property =>
        {
            if (Producer is null) throw new InvalidOperationException("attach the owner before adding properties");
            Producer.AttachProperty(property);
        });
        authoredInterfaces = new DefinitionCollection<InterfaceImplementation>([], relationship =>
        {
            if (Producer is null) throw new InvalidOperationException("attach the owner before adding interface relationships");
            if (relationship.DeclaringType is not null) throw new ArgumentException("interface relationship already attached");
            if (relationship.InterfaceType.ExplicitScope is not null)
            {
                var reference = Producer.Assembly.FindAuthoredInterface(relationship.InterfaceType);
                Producer.AttachExternalInterface(relationship.TypeArguments.Count == 0 ? reference : reference.MakeGenericInstance(relationship.TypeArguments.ToArray()));
                relationship.DeclaringType = this;
                return;
            }
            TypeDefinition target;
            try { target = relationship.InterfaceType.Resolve(); }
            catch (InvalidDataException error) { throw new ArgumentException("interface relationship requires an owned definition reference", error); }
            if (target.Producer is not { } targetBuilder) throw new ArgumentException("interface relationship requires an attached authored target");
            if (relationship.TypeArguments.Count > 0) Producer.AttachConstructedInterface(targetBuilder.MakeGenericInstance(relationship.TypeArguments.ToArray()));
            else if (Producer.IsInterface) Producer.AttachBaseInterface(targetBuilder);
            else Producer.AttachInterfaceImplementation(targetBuilder);
            relationship.DeclaringType = this;
        });
        authoredMethods = new DefinitionCollection<MethodDefinition>([], method =>
        {
            if (Producer is null) throw new InvalidOperationException("attach the declaring type before adding methods");
            Producer.AttachMethod(method);
        });
        authoredFields = new DefinitionCollection<FieldDefinition>([], field =>
        {
            if (field.FieldType is null || field.AuthoredOwner is not null) throw new ArgumentException("field must be an unattached authored definition");
            if (Fields.Any(f => f.Name == field.Name)) throw new ArgumentException("duplicate field name");
            Producer?.AttachField(field);
            field.AuthoredOwner = this; field.Module = Module;
        });
    }
    private readonly bool closedHierarchy;
    /// <summary>Gets the explicit native closed-family classification, distinct from CLI Sealed.</summary>
    /// <exception cref="NotSupportedException">A CLI snapshot has no materialized closed-family contract.</exception>
    public bool IsClosedHierarchy => Producer is null && Module is not null && !Module.Assembly.IsNative
        ? throw new NotSupportedException("CLI closed-family attributes are not materialized") : closedHierarchy;
    private TypeReference? authoredBaseType;
    internal SignatureType? AuthoredBaseSignature { get; set; }
    internal void BindConstructedBase(GenericTypeInstance baseType)
    {
        authoredBaseType = baseType.Definition.Definition.ToReference();
        AuthoredBaseSignature = baseType;
    }
    /// <summary>Gets the nominal base signature, preserving native generic arguments in declaration scope.</summary>
    /// <remarks>Native local and explicitly bound external constructed bases retain exact signature identity.
    /// CLI bases are not yet materialized. Null means no recorded native/authored base.</remarks>
    /// <exception cref="NotSupportedException">CLI base signatures have not been materialized.</exception>
    public SignatureType? BaseTypeSignature => Producer is null && Module?.Assembly.IsNative == false
        ? throw new NotSupportedException("CLI base signatures are not materialized")
        : AuthoredBaseSignature ?? (AuthoredExternalBase is { } external ? (SignatureType)external : null) ?? nativeBaseSignature?.Value ??
        (BaseType is { } parent ? SignatureType.FromReference(parent) : null);

    /// <summary>Gets the authored or materialized nominal base reference without resolving dependencies.</summary>
    /// <remarks>Native snapshots support local bases and explicitly scoped external top-level class bases. This property returns the definition; BaseTypeSignature preserves construction arguments. External references require an explicit resolver; dependency legality is verified separately. Null means no recorded base.</remarks>
    public TypeReference? BaseType => authoredBaseType ?? (loadedBaseTypeToken == 0 ? null :
        Module!.GetTypeDefinition(loadedBaseTypeToken)?.ToReference()
            ?? Module.TypeReferences.SingleOrDefault(reference => reference.MetadataToken == loadedBaseTypeToken)
            ?? throw new InvalidDataException("missing base class definition"));
}

public sealed partial class FieldDefinition
{
    internal FieldBuilder? Producer { get; set; }
    internal TypeDefinition? AuthoredOwner { get; set; }
    /// <summary>Gets the authored signature; null for an opaque loaded field signature.</summary>
    public SignatureType? FieldType { get; }
    /// <summary>Creates a detached instance field using CLI access and optional InitOnly flags.</summary>
    public FieldDefinition(string name, ushort attributes, SignatureType fieldType) : this(name, attributes, fieldType, null) { }
    /// <summary>Creates a detached field, including an Int32, Single, Double constant or enum literal with Static, Literal and HasDefault flags.</summary>
    /// <exception cref="ArgumentException">The flags, signature or constant combination is unsupported.</exception>
    public FieldDefinition(string name, ushort attributes, SignatureType fieldType, object? constant)
    {
        ArgumentNullException.ThrowIfNull(fieldType); CheckName(name);
        if ((attributes & ~0x37) != 0 && attributes is not (0x606 or 0x8051 or 0x8053 or 0x8056) || (attributes & 7) is not (1 or 3 or 6) || fieldType.Primitive == PrimitiveType.Void ||
            ((attributes & 0x40) != 0) != (constant is not null))
            throw new ArgumentException("unsupported field attributes or signature");
        if (constant is not null && (constant is not (int or float or double) ||
            constant is float && fieldType.Primitive != PrimitiveType.Single ||
            constant is double && fieldType.Primitive != PrimitiveType.Double ||
            constant is int && fieldType.Primitive is not (null or PrimitiveType.Int32)))
            throw new ArgumentException("constant does not match its field type");
        this.name = name; Attributes = attributes; FieldType = fieldType; Constant = constant; signature = [];
    }
    private static void CheckName(string value)
    {
        if (string.IsNullOrWhiteSpace(value) || value.Length > 1024 || value.Any(char.IsControl)) throw new ArgumentException("invalid field name");
        try { _ = new System.Text.UTF8Encoding(false, true).GetByteCount(value); }
        catch (System.Text.EncoderFallbackException error) { throw new ArgumentException("invalid field Unicode", error); }
    }
}

public sealed partial class AssemblyBuilder
{
    /// <summary>Gets the existing facade over an authored definition without copying its graph.</summary>
    /// <exception cref="ArgumentNullException">Definition is null.</exception>
    /// <exception cref="InvalidOperationException">Definition is a loaded snapshot.</exception>
    public static AssemblyBuilder ForDefinition(AssemblyDefinition definition)
    {
        ArgumentNullException.ThrowIfNull(definition);
        return definition.Producer ?? throw new InvalidOperationException("loaded definition editing remains unsupported");
    }
    private static bool IsOrdinaryDerived(TypeBuilder type) => !type.IsStatic && !type.IsInterface && !type.IsValueType && type.NativePrimitive is null && !type.NativeGrapheme && (type.Definition.DeclaringType is null || type.LocalBase is { IsClosedHierarchy: true } parent && ReferenceEquals(type.Definition.DeclaringType, parent.Definition));
    private static bool IsOrdinaryBase(TypeBuilder type) => !type.IsStatic && !type.IsInterface && !type.IsValueType && type.NativePrimitive is null && !type.NativeGrapheme && type.GenericParameterNames.Count == 0 && type.Definition.DeclaringType is null;
    internal TypeDefinition AttachType(TypeDefinition definition)
    {
        definition.ClassifyCoreEnumBase(this);
        if (definition.IsNativeObjectRoot)
        {
            if (ExternalObjectRoot is not null) throw new InvalidOperationException("conflicting native Object ownership");
            definition.ValidateNativeObjectRoot();
        }
        if (types.Count >= DefinitionLimits.AuthoredTypes || types.Any(t => t.Namespace == definition.Namespace && t.Name == definition.Name && ReferenceEquals(t.Definition.DeclaringType, definition.DeclaringType)) ||
            definition.MetadataToken != 0 || definition.Producer is { } existing && !ReferenceEquals(existing.Assembly, this))
            throw new ArgumentException("foreign, duplicate or excessive type definition");
        if (definition.Producer is null)
        {
            var attributes = definition.Attributes;
            if (definition.DeclaringType is null ? (attributes & 7) is not (0 or 1) : (attributes & 7) is not (2 or 5))
                throw new ArgumentException("visibility does not match lexical ownership");
            var category = attributes & ~0x100007u;
            if (definition.GenericArity == 0 && definition.Name.Contains('`') || definition.GenericArity > 0 && category == 0x180 || category is not (0 or 0x80 or 0x180 or 0x108 or 0xa0 or 0x100)) throw new ArgumentException("unsupported manual type shape");
            if (category == 0x80 && (definition.GenericArity != 0 || definition.DeclaringType is not null) || definition.IsClosedHierarchy && (category is not (0x80 or 0xa0) || definition.GenericArity != 0 || definition.DeclaringType is not null))
                throw new ArgumentException("abstract classes and closed families require supported nongeneric top-level owners");
            if (category == 0xa0)
            {
                if (definition.BaseType is not null) throw new ArgumentException("interfaces have no class base");
            }
            else if (!definition.IsNativeObjectRoot && !(definition.AuthoredExternalBase is { } externalBase &&
                HasClassBaseContract(externalBase) && definition.DeclaringType is null && category is 0 or 0x80 or 0x100) && !(category is 0 or 0x80 or 0x100 && definition.BaseType is { ExplicitScope: null } localBase && ReferenceEquals(localBase.Module, Definition.MainModule) && localBase.Resolve().Producer is { } parent && (IsOrdinaryBase(parent) || IsOrdinaryDerived(parent) && definition.AuthoredBaseSignature?.GenericInstance is { } construction && ReferenceEquals(construction.Definition, parent)) && (definition.DeclaringType is null || parent.IsNativeObjectRoot || parent.IsClosedHierarchy && ReferenceEquals(definition.DeclaringType, parent.Definition))) && (definition.BaseType is not { } baseType || !ReferenceEquals(baseType.Module, Definition.MainModule) || !Equals(baseType.ExplicitScope, CoreLibrary) || baseType.Namespace != "System" ||
                baseType.Name != (definition.IsEnum ? "Enum" : definition.IsValueType ? "ValueType" : "Object") || definition.IsValueType != (category == 0x108 || category == 0x100 && definition.IsEnum)))
                throw new ArgumentException("type base/category does not match the explicit core contract");
            if (definition.AuthoredExternalBase is { } externalSignature) ((SignatureType)externalSignature).ValidateOwner(this, typeArity: definition.GenericArity);
            definition.AuthoredBaseSignature?.ValidateOwner(this, typeArity: definition.GenericArity);
            // Validate pending fields before attaching any ownership or writer handles.
            foreach (var field in definition.Fields)
            {
                field.FieldType!.ValidateOwner(this, typeArity: definition.GenericArity);
                if (category is 0x180 or 0xa0 || definition.IsValueType && field.FieldType.Primitive is null && field.FieldType.TypeParameterIndex is null)
                    throw new ArgumentException("unsupported field storage on manual type");
            }
            if (definition.Fields.Count > 256) throw new ArgumentException("field limit exceeded");
            definition.Module = Definition.MainModule;
            var builder = new TypeBuilder(this, definition);
            foreach (var field in definition.Fields) { field.Module = Definition.MainModule; builder.AttachField(field); }
        }
        types.Add(definition.Producer!);
        return definition;
    }
}

public sealed partial class TypeBuilder
{
    internal TypeBuilder? LocalBase => Definition.BaseType is { ExplicitScope: null } reference ? reference.Resolve().Producer : null;
    internal SignatureType? LocalBaseSignature => Definition.AuthoredBaseSignature ?? LocalBase?.OpenSignature;
    internal int InheritedFieldCount => LocalBase is { } parent ? parent.InheritedFieldCount + parent.Fields.Count : ExternalBase is { } external ? Assembly.ExternalClassFieldCount(external) : 0;
    internal bool DerivesFrom(TypeBuilder target)
    {
        for (var parent = LocalBase; parent is not null; parent = parent.LocalBase)
            if (ReferenceEquals(parent, target)) return true;
        return false;
    }
}
