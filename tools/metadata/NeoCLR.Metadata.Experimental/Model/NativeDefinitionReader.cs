namespace NeoCLR.Metadata.Experimental.Model;

public sealed partial class AssemblyDefinition
{
    /// <summary>Reads authoritative native assembly-level-function and bounded class/value/interface declarations directly from PE/#Neo or standalone NEOX.</summary>
    /// <param name="image">Complete schema-1/2/3 PE runtime container or schema-2/3 standalone NEOX with an assembly manifest.</param>
    /// <param name="resolver">Explicit dependency snapshots for external structural bounds; no implicit loading.</param>
    /// <returns>An owned immutable declaration snapshot, without generating or importing a CLI projection.</returns>
    /// <exception cref="InvalidDataException">Invalid container or unsupported declarations, including unsupported generic static owners, unsupported field types and signatures beyond the bounded native profile.</exception>
    /// <remarks>This materialization profile admits nongeneric methods and generic instance/static methods/functions with supported nongeneric interface bounds and scoped method/type parameters, primitive, nominal value/reference, local or external generic construction, vector or bounded function signatures, interface-scoped Self member signatures, and classes, values and interfaces with supported special constraint flags and owned nongeneric nominal class bounds (including supported nested declarations under generic or nongeneric owners) with primitive, nominal value/reference or vector fields/properties and exact dependency identities.
    /// Admits supported union, intersection and named tuple signatures without opt-in. External intersection operands require exact resolver snapshots.
    /// Public value-type ToString overrides retain their inherited CLI slot flags and native call name.
    /// Writable ref/out parameters retain their element signature and output indices; readonly modes and byref constructors remain unsupported.
    /// Bodies remain opaque. Write copies the original image; editing remains pending. Supported method definitions can be imported for native calls.
    /// Mvid is empty because the native manifest declares none. Tokens retain module-local native origin identifiers.</remarks>
    public static AssemblyDefinition ReadNativeAssembly(ReadOnlySpan<byte> image, IAssemblyResolver? resolver = null)
    {
        if (ExtendedCliContainer.Recognizes(image)) return ReadExtendedCliAssembly(image);
        if (image.Length > RuntimeAssemblyContainer.MaxLibraryImageSize) throw new InvalidDataException("image exceeds limit");
        var owned = image.ToArray();
        var native = NativeAssemblyDefinition.ReadLibraryAssembly(owned.AsSpan().StartsWith("NEOX"u8)
            ? NativeModuleContainer.Read(owned) : RuntimeAssemblyContainer.Read(owned), resolver);
        return native.MaterializeDeclarations(owned);
    }

    internal static AssemblyDefinition NativeDeclarations(AssemblyIdentity identity, TypeRow[] types, FieldRow[] fields, MethodRow[] methods, PropertyRow[] properties,
        ReferenceRow[] references, TypeReferenceRow[] typeReferences, byte[] image, uint entryPoint)
        => new(identity, identity.Name + ".dll", Guid.Empty, types, fields, properties, methods, [], references, typeReferences, null, image, entryPoint) { IsNative = true };
}

public sealed partial class NativeAssemblyDefinition
{
    internal AssemblyDefinition MaterializeDeclarations(byte[] image)
    {
        static bool SupportedArgument(SignatureType type) => type.MethodParameterIndex is not null ||
            (type.ArrayElement is { } element ? SupportedArgument(element) : SupportedScalar(type));
        static bool SupportedScalar(SignatureType type) => type.FunctionReturnOperand is { } operand && SupportedArgument(operand) || type.Tuple is { } tuple && tuple.ElementTypes.All(SupportedScalar) || type.PointerElement is not null || type.FunctionSignature is { } function && SupportedArgument(function.ReturnType) && function.ParameterTypes.All(SupportedArgument) || type.IsSelf || type.GenericInstance is { } instance && instance.TypeArguments.All(SupportedArgument) || type.Primitive is not null || type.TypeParameterIndex is not null ||
            type.ClassType is { IsStatic: false } ||
            type.ImportedType is { } imported &&
            imported.GenericArity == imported.TypeArguments.Count && imported.TypeArguments.All(SupportedArgument);
        static bool SupportedMethod(SignatureType type) => type.FunctionReturnOperand is { } operand && SupportedArgument(operand) || type.Composition is not null ||
            type.FunctionSignature is { } function && SupportedMethod(function.ReturnType) && function.ParameterTypes.All(SupportedMethod) ||
            type.ImportedType is { } external && external.TypeArguments.All(SupportedMethod) ||
            type.GenericInstance is { } wrapper && wrapper.TypeArguments.All(SupportedMethod) || type.MethodParameterIndex is not null ||
            type.ArrayElement is { } element && SupportedMethod(element) || Supported(type);
        static bool Supported(SignatureType type) => SupportedScalar(type) || type.ArrayElement is { } element && Supported(element);
        // Fail closed rather than returning a partial assembly with silently missing types.
        if (properties.Any(p => p.Parameters.Any(parameter => !Supported(parameter)) || !Supported(p.Type)) || types.Any(t => t.Fields.Concat(t.StaticFields).Any(f => !SupportedMethod(f.Signature!)) || t.InterfaceSignatures.Any(i => !Supported(i))) ||
            methods.Any(m => (m.Owner < 0 && m.Visibility is not (MethodVisibility.Public or MethodVisibility.Internal)) ||
            (m.Name == ".ctor" && m.Signature.TransportSignature.ParameterTypes.Any(p => p.ByReferenceElement is not null)) ||
            !SupportedMethod(m.Signature.TransportSignature.ReturnType) ||
            m.Signature.TransportSignature.ParameterTypes.Any(p => !SupportedMethod(p.ByReferenceElement ?? p))))
            throw new InvalidDataException("native definition materialization requires bounded generic or nongeneric signatures and class/value/interface declarations with bounded constraints");
        var nominalTokens = types.Select((type, index) => (type, token: 0x02000002u + (uint)index))
            .ToDictionary(item => (item.type.DeclaringType < 0 ? 0u : 0x02000002u + (uint)item.type.DeclaringType, item.type.Namespace, item.type.Name), item => item.token);
        uint LocalToken(TypeBuilder type) => nominalTokens[(type.Definition.DeclaringType is { } parent ? LocalToken(parent.Producer!) : 0u, type.Namespace, type.Name)];
        var referenceTokens = References.Select((identity, index) => (identity, token: 0x23000001u + (uint)index)).ToDictionary(item => item.identity, item => item.token);
        var externalRows = new List<AssemblyDefinition.TypeReferenceRow>();
        var externalTokens = new Dictionary<(AssemblyIdentity, string, string, uint), uint>();
        AssemblyDefinition.NativeSignatureTypeRow Copy(SignatureType type)
        {
            if (type.Tuple is { } tuple) return new(null, 0, TupleElements: tuple.ElementTypes.Select(Copy).ToArray(), TupleNames: tuple.ElementNames.ToArray());
            if (type.Composition is { } composition) return new(null, 0, CompositionKind: composition.Kind, Constituents: composition.Constituents.Select(Copy).ToArray());
            if (type.FunctionReturnOperand is { } operand) return new(null, 0, FunctionReturn: Copy(operand));
            if (type.FunctionSignature is { } function) return new(null, 0, Function: new(Copy(function.ReturnType), function.ParameterTypes.Select(Copy).ToArray()));
            if (type.PointerElement is { } pointer) return new(null, 0, Copy(pointer), IsPointer: true);
            if (type.ByReferenceElement is { } target) return new(null, 0, Copy(target), IsByReference: true);
            if (type.IsSelf) return new(null, 0, IsSelf: true);
            if (type.GenericInstance is { } instance) return new(null, LocalToken(instance.Definition), Arguments: instance.TypeArguments.Select(Copy).ToArray());
            if (type.TypeParameterIndex is { } typeParameter) return new(null, 0, TypeParameter: typeParameter);
            if (type.MethodParameterIndex is { } parameter) return new(null, 0, MethodParameter: parameter);
            if (type.ArrayElement is { } element) return new(null, 0, Copy(element));
            if (type.Primitive is { } primitive) return new(primitive, 0);
            if (type.ClassType is { } local) return new(null, LocalToken(local));
            var imported = type.ImportedType!;
            return new(null, ExternalToken(imported), Arguments: imported.TypeArguments.Count == 0 ? null : imported.TypeArguments.Select(Copy).ToArray());
        }
        uint ExternalToken(ImportedTypeReference imported)
        {
            var parent = imported.DeclaringType is { } declaring ? ExternalToken(declaring) : 0u;
            var key = (imported.AssemblyIdentity, imported.Namespace, imported.Name, parent);
            if (externalTokens.TryGetValue(key, out var token)) return token;
            if (!referenceTokens.TryGetValue(imported.AssemblyIdentity, out var scope)) throw new InvalidDataException("native signature dependency is not declared");
            token = 0x01000001u + (uint)externalRows.Count;
            externalTokens.Add(key, token);
            externalRows.Add(new(token, imported.Namespace, imported.Name, parent == 0 ? scope : parent));
            return token;
        }
        var typeRows = types.Select((type, index) => new AssemblyDefinition.TypeRow(
            0x02000002u + (uint)index, type.Namespace, type.Name, type.GenericNames.Length, type.DeclaringType < 0 ? 0u : 0x02000002u + (uint)type.DeclaringType,
            (uint)((type.BeforeFieldInit ? 0x100000 : 0) | (type.IsInterface ? 0xa0 : type.IsStatic ? 0x180 : type.IsAbstractClass ? 0x80 : type.EnumMembers is not null ? 0x100 : type.IsValueType ? 0x108 : type.IsSealedClass ? 0x100 : 0) | (type.DeclaringType < 0 ? type.Visibility == TypeVisibility.Public ? 1 : 0 : type.Visibility == TypeVisibility.Public ? 2 : 5)), !type.IsStatic && (type.SpecialConstraints.Count == 0 && type.Constraints.Length == 0 || !type.IsInterface && type.DeclaringType < 0), type.IsValueType, null, type.InterfaceSignatures.Select(Copy).ToArray(), type.GenericNames, IsEnum: type.EnumMembers is not null, NativePrimitive: type.NativePrimitive, NativeGrapheme: type.NativeGrapheme, CallableSignature: type.CallableSignature is { } callable ? Copy(callable) : null, AssociatedTypes: type.AssociatedTypes, MemoryView: type.MemoryView, BaseTypeToken: type.ExternalBase is { } externalBase ? ExternalToken(externalBase) : type.BaseIndex < 0 ? 0u : 0x02000002u + (uint)type.BaseIndex, IsClosedHierarchy: type.IsClosedHierarchy, IsFlagsEnum: type.IsFlagsEnum, PrimitiveReference: type.PrimitiveReference, NativeVariance: type.Variance, NativeBase: type.BaseSignature is { } parent ? Copy(parent) : null, NativeSpecialConstraints: type.SpecialConstraints, NativeTypeConstraints: type.Constraints.Select(c => new AssemblyDefinition.MethodConstraintRow(c.Parameter, 0x02000002u + (uint)System.Array.FindIndex(types, t => t.NativeName == c.Bound))).ToArray())).ToArray();
        var fieldRows = new List<AssemblyDefinition.FieldRow>();
        for (int owner = 0; owner < types.Length; owner++)
        {
            foreach (var field in types[owner].Fields)
                fieldRows.Add(new(0x04000001u + (uint)fieldRows.Count, 0x02000002u + (uint)owner, field.Name,
                    (ushort)((types[owner].EnumMembers is not null ? 0x600 : 0) | (field.IsReadOnly ? 0x20 : 0) | (field.Visibility == FieldVisibility.Public ? 6 : field.Visibility == FieldVisibility.Internal ? 3 : 1)),
                    [], Copy(field.Signature!)));
            foreach (var field in types[owner].StaticFields)
                fieldRows.Add(new(0x04000001u + (uint)fieldRows.Count, 0x02000002u + (uint)owner, field.Name,
                    (ushort)(0x10 | (field.IsReadOnly ? 0x20 : 0) | (field.Visibility == FieldVisibility.Public ? 6 : field.Visibility == FieldVisibility.Internal ? 3 : 1)), [], Copy(field.Signature!)));
            foreach (var field in types[owner].LiteralFields)
                fieldRows.Add(new(0x04000001u + (uint)fieldRows.Count, 0x02000002u + (uint)owner, field.Name,
                    field.Attributes, [], new(LiteralConstant.Type(field.Value), 0), field.Value));
            if (types[owner].EnumMembers is { } members)
                foreach (var member in members)
                    fieldRows.Add(new(0x04000001u + (uint)fieldRows.Count, 0x02000002u + (uint)owner, member.Name,
                        0x8056, [], new(null, 0x02000002u + (uint)owner), member.Value));
        }
        var accessors = properties.SelectMany(p => new[] { p.Getter, p.Setter }).Where(index => index >= 0).ToHashSet();
        var rows = methods.Select((method, index) => new AssemblyDefinition.MethodRow(
            0x06000001u + (uint)index, method.Owner < 0 ? 0 : 0x02000002u + (uint)method.Owner, method.Name,
            (ushort)((method.ExplicitInterfaces.Length != 0 ? 0x160 : 0) | (method.Override ? (method.Abstract ? 0x4c0 : 0xc0) : method.Abstract ? 0x5c0 : method.Virtual ? 0x1c0 : 0) | (accessors.Contains(index) ? 0x800 : 0) | (method.Instance ? 0 : 0x10) | (method.Name is ".ctor" or ".cctor" ? 0x1800 : 0) | (method.Visibility == MethodVisibility.Public ? 6 : method.Visibility == MethodVisibility.Internal ? 3 : method.Visibility == MethodVisibility.Protected ? 4 : 1)), method.ImplementationAttributes, method.Signature.GenericParameterNames.Count, [], false, [],
            new AssemblyDefinition.NativeMethodSignatureRow(Copy(method.Signature.TransportSignature.ReturnType), method.Signature.TransportSignature.ParameterTypes.Select(Copy).ToArray(), method.Signature.GenericParameterNames.ToArray(), method.Signature.TransportSignature.OutParameters.ToArray(), method.Signature.IsDependent ? Copy(method.Signature.FunctionType) : null, method.Signature.InteropObjectType is { } boxed ? Copy(boxed) : null), method.Namespace, NativeImport: method.NativeImport, ParameterNames: method.ParameterNames, ParameterDefaults: method.ParameterDefaults, NullableAnnotations: method.NullableAnnotations, ParameterArrayIndex: method.ParameterArrayIndex, InterfaceConstraints: method.TypeConstraints.Where(c => !c.SignatureBound).Select(c => new AssemblyDefinition.MethodConstraintRow(c.Parameter, Copy(c.Type).TypeToken)).ToArray(), SpecialConstraints: method.SpecialConstraints, StructuralConstraints: method.TypeConstraints.Where(c => c.SignatureBound).Select(c => new AssemblyDefinition.StructuralMethodConstraintRow(c.Parameter, Copy(c.Type))).ToArray())).ToArray();
        var propertyRows = properties.Select((property, index) => new AssemblyDefinition.PropertyRow(
            0x17000001u + (uint)index, 0x02000002u + (uint)property.Owner, property.Name, 0, [],
            property.Getter < 0 ? 0 : 0x06000001u + (uint)property.Getter,
            property.Setter < 0 ? 0 : 0x06000001u + (uint)property.Setter, [], Copy(property.Type), property.Parameters.Select(Copy).ToArray(), property.IsInitOnly)).ToArray();
        var references = References.Select((identity, index) => new AssemblyDefinition.ReferenceRow(0x23000001u + (uint)index, identity)).ToArray();
        object? CopyAttributeValue(object? value) => value is CustomAttributeTypeValue typeValue ? Copy(typeValue.Type) : value;
        var attributes = types.Select(type => type.Attributes.Select(a => (Owner: Copy(a.Owner), Arguments: a.Arguments.Select(argument => (Type: Copy(argument.Type), Value: CopyAttributeValue(argument.Value))).ToArray(), a.Named)).ToArray()).ToArray();
        var returnAttributes = methods.Select(method => method.ReturnAttributes.Select(a => (Owner: Copy(a.Owner), Arguments: a.Arguments.Select(argument => (Type: Copy(argument.Type), Value: CopyAttributeValue(argument.Value))).ToArray(), a.Named)).ToArray()).ToArray();
        var methodAttributes = methods.Select(method => method.Attributes.Select(a => (Owner: Copy(a.Owner), Arguments: a.Arguments.Select(argument => (Type: Copy(argument.Type), Value: CopyAttributeValue(argument.Value))).ToArray(), a.Named)).ToArray()).ToArray();
        var memberAttributes = types.SelectMany(type => type.MemberAttributes)
            .ToDictionary(pair => pair.Key, pair => pair.Value.Select(a => (Owner: Copy(a.Owner), Arguments: a.Arguments.Select(argument => (Type: Copy(argument.Type), Value: CopyAttributeValue(argument.Value))).ToArray(), a.Named)).ToArray());
        var typeGenericAttributes = types.Select(type => type.GenericAttributes.ToDictionary(p => p.Key,
            p => p.Value.Select(a => (Owner: Copy(a.Owner), Arguments: a.Arguments.Select(argument => (Type: Copy(argument.Type), Value: CopyAttributeValue(argument.Value))).ToArray(), a.Named)).ToArray())).ToArray();
        var methodGenericAttributes = methods.Select(method => method.GenericAttributes.ToDictionary(p => p.Key,
            p => p.Value.Select(a => (Owner: Copy(a.Owner), Arguments: a.Arguments.Select(argument => (Type: Copy(argument.Type), Value: CopyAttributeValue(argument.Value))).ToArray(), a.Named)).ToArray())).ToArray();
        var parameterAttributes = methods.Select(method => method.ParameterAttributes.ToDictionary(p => p.Key,
            p => p.Value.Select(a => (Owner: Copy(a.Owner), Arguments: a.Arguments.Select(argument => (Type: Copy(argument.Type), Value: CopyAttributeValue(argument.Value))).ToArray(), a.Named)).ToArray())).ToArray();
        var manifestAttributes = assemblyAttributes.Select(a => (Owner: Copy(a.Owner), Arguments: a.Arguments.Select(argument => (Type: Copy(argument.Type), Value: CopyAttributeValue(argument.Value))).ToArray(), a.Named)).ToArray();
        var explicitRows = methods.Select(m => m.ExplicitInterfaces.Select(e => (Owner: Copy(e.Owner), e.Name)).ToArray()).ToArray();
        var result = AssemblyDefinition.NativeDeclarations(Identity, typeRows, fieldRows.ToArray(), rows, propertyRows, references, externalRows.ToArray(), image, entryPointToken);
        object? RestoreAttributeValue(object? value) => value is AssemblyDefinition.NativeSignatureTypeRow row
            ? new CustomAttributeTypeValue(row.Materialize(result.MainModule)) : value;
        result.SetLoadedAttributes(manifestAttributes.Select(a =>
            new CustomAttributeDefinition(a.Owner.Materialize(result.MainModule).ReferencedType!, a.Arguments.Select(argument => new CustomAttributeArgument(argument.Type.Materialize(result.MainModule), RestoreAttributeValue(argument.Value))), a.Named)));
        for (int i = 0; i < types.Length; i++)
            result.MainModule.GetTypeDefinition(0x02000002u + (uint)i)!.SetLoadedAttributes(attributes[i].Select(a =>
                new CustomAttributeDefinition(a.Owner.Materialize(result.MainModule).ReferencedType!, a.Arguments.Select(argument => new CustomAttributeArgument(argument.Type.Materialize(result.MainModule), RestoreAttributeValue(argument.Value))), a.Named)));
        for (int i = 0; i < methods.Length; i++)
            result.MainModule.GetMethodDefinition(0x06000001u + (uint)i)!.SetLoadedExplicitInterfaces(explicitRows[i].Select(mapping =>
            {
                var owner = mapping.Owner.Materialize(result.MainModule);
                var relationship = owner.ReferencedGenericInstance is { } constructed
                    ? new InterfaceImplementation(constructed.Definition, constructed.TypeArguments)
                    : new InterfaceImplementation(owner.ReferencedType!);
                return new ExplicitInterfaceImplementation(relationship, mapping.Name);
            }));
        for (int i = 0; i < methods.Length; i++)
            result.MainModule.GetMethodDefinition(0x06000001u + (uint)i)!.SetLoadedAttributes(methodAttributes[i].Select(a =>
                new CustomAttributeDefinition(a.Owner.Materialize(result.MainModule).ReferencedType!, a.Arguments.Select(argument => new CustomAttributeArgument(argument.Type.Materialize(result.MainModule), RestoreAttributeValue(argument.Value))), a.Named)));
        for (int i = 0; i < methods.Length; i++)
            result.MainModule.GetMethodDefinition(0x06000001u + (uint)i)!.SetLoadedReturnAttributes(returnAttributes[i].Select(a =>
                new CustomAttributeDefinition(a.Owner.Materialize(result.MainModule).ReferencedType!, a.Arguments.Select(argument => new CustomAttributeArgument(argument.Type.Materialize(result.MainModule), RestoreAttributeValue(argument.Value))), a.Named)));
        foreach (var (token, attributesForMember) in memberAttributes)
        {
            var values = attributesForMember.Select(a => new CustomAttributeDefinition(a.Owner.Materialize(result.MainModule).ReferencedType!, a.Arguments.Select(argument => new CustomAttributeArgument(argument.Type.Materialize(result.MainModule), RestoreAttributeValue(argument.Value))), a.Named));
            if (token >> 24 == 4) result.MainModule.GetFieldDefinition(token)!.SetLoadedAttributes(values);
            else result.MainModule.GetPropertyDefinition(token)!.SetLoadedAttributes(values);
        }
        for (int i = 0; i < methods.Length; i++)
            foreach (var (position, attributesForParameter) in parameterAttributes[i])
                result.MainModule.GetMethodDefinition(0x06000001u + (uint)i)!.SetLoadedParameterAttributes(position,
                    attributesForParameter.Select(a => new CustomAttributeDefinition(a.Owner.Materialize(result.MainModule).ReferencedType!, a.Arguments.Select(argument => new CustomAttributeArgument(argument.Type.Materialize(result.MainModule), RestoreAttributeValue(argument.Value))), a.Named)));
        for (int i = 0; i < types.Length; i++)
            foreach (var (position, values) in typeGenericAttributes[i])
                result.MainModule.GetTypeDefinition(0x02000002u + (uint)i)!.SetLoadedGenericParameterAttributes(position,
                    values.Select(a => new CustomAttributeDefinition(a.Owner.Materialize(result.MainModule).ReferencedType!, a.Arguments.Select(argument => new CustomAttributeArgument(argument.Type.Materialize(result.MainModule), RestoreAttributeValue(argument.Value))), a.Named)));
        for (int i = 0; i < methods.Length; i++)
            foreach (var (position, values) in methodGenericAttributes[i])
                result.MainModule.GetMethodDefinition(0x06000001u + (uint)i)!.SetLoadedGenericParameterAttributes(position,
                    values.Select(a => new CustomAttributeDefinition(a.Owner.Materialize(result.MainModule).ReferencedType!, a.Arguments.Select(argument => new CustomAttributeArgument(argument.Type.Materialize(result.MainModule), RestoreAttributeValue(argument.Value))), a.Named)));
        result.MainModule.SetConstants(assemblyConstants);
        result.DeclaredModuleNames = declarationModuleNames;
        return result;
    }
}

public sealed partial class MethodDefinition
{
    private readonly MethodSignature? nativeSignature;
    private readonly string? nativeNamespace;

    /// <summary>Reads the supported logical signature without serializing a CLI blob or resolving dependencies.</summary>
    /// <param name="decoded">The immutable signature on success; otherwise null.</param>
    /// <returns>True for authored/native signatures, bounded nongeneric CLI instance/static signatures (including nominal types), and bounded static CLI generic value signatures.</returns>
    /// <remarks>False does not mean an absent signature: other loaded CLI signatures require contextual decoding.
    /// Native signatures retain native no-result semantics. This operation never materializes a method body.</remarks>
    public bool TryGetSignature(out MethodSignature? decoded)
    {
        if (unsupportedParameterModes) { decoded = null; return false; }
        decoded = nativeSignature ?? AuthoredSignature;
        if (decoded is not null) return true;
        return GenericArity == 0
            ? TryDecodeValueSignature(signature, out decoded, nominalModule: Module, instance: !IsStatic) && ApplyOutputs(ref decoded)
            : TryGetStaticGenericValueSignature(out decoded);
    }
}
