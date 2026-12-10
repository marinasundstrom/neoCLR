using System.Buffers.Binary;
using System.Reflection.Metadata;
using System.Reflection.Metadata.Ecma335;
using System.Reflection.PortableExecutable;
using System.Text;

namespace NeoCLR.Metadata.Experimental.Model;

public sealed partial class AssemblyDefinition
{
    internal static readonly IReadOnlyDictionary<byte, PrimitiveType> PrimitiveStorageKinds =
        new Dictionary<byte, PrimitiveType>
        {
            [2] = PrimitiveType.Boolean, [4] = PrimitiveType.SByte, [5] = PrimitiveType.Byte,
            [6] = PrimitiveType.Int16, [7] = PrimitiveType.UInt16, [8] = PrimitiveType.Int32,
            [9] = PrimitiveType.UInt32, [10] = PrimitiveType.Int64, [11] = PrimitiveType.UInt64, [12] = PrimitiveType.Single, [13] = PrimitiveType.Double, [14] = PrimitiveType.String, [0x81] = PrimitiveType.Value, [0x82] = PrimitiveType.Void, [0x83] = PrimitiveType.RuntimeTypeHandle, [0x18] = PrimitiveType.IntPtr, [0x19] = PrimitiveType.UIntPtr
        };

    /// <summary>Writes the authored graph as extended CLI, or copies an already extended immutable snapshot.</summary>
    /// <returns>Owned version-1 extended CLI bytes.</returns>
    /// <exception cref="InvalidDataException">The graph is outside the bounded profile or the loaded snapshot uses another format.</exception>
    public byte[] WriteExtendedCliAssembly()
    {
        if (Producer is not null) return Producer.WriteExtendedCliAssembly();
        _ = ReadExtendedCliAssembly(image);
        return (byte[])image.Clone();
    }

    /// <summary>Reads the version-1 extended CLI namespace-function/structural-signature profile.</summary>
    /// <param name="image">Complete PE with neoCLR.CLI.1 marker and required #Nex stream.</param>
    /// <returns>Immutable declarations using existing tuple, composition, namespace and owner-bound Self APIs; Write preserves original bytes.</returns>
    /// <remarks>No dependency loading or executable body verification. Signature and relationship metadata are checked.
    /// Property owners, getter/setter associations and supported indexed signatures are validated and exposed through existing property views.
    /// TypeDef and MethodDef custom attributes retain supported fixed/named arguments in immutable existing definition views.
    /// Existing parameter defaults retain scalar kinds, floating bits and explicit nulls from standard Param/Constant rows.
    /// Imports remain assembly-scoped. Required IsExternalInit return modifiers are retained on nongeneric and constructed imported setters;
    /// agreement with the provider is checked by runtime load-set validation, not this standalone reader.
    /// Raven can import the returned definitions through its existing explicit import API.</remarks>
    /// <exception cref="InvalidDataException">Unsupported version, feature, table, signature or malformed relationship.</exception>
    public static AssemblyDefinition ReadExtendedCliAssembly(ReadOnlySpan<byte> image)
    {
        try { return ReadExtendedCore(image); }
        catch (Exception error) when (error is BadImageFormatException or ArgumentException or IndexOutOfRangeException or OverflowException or NotSupportedException)
        { throw new InvalidDataException("invalid extended CLI metadata", error); }
    }

    private static AssemblyDefinition ReadExtendedCore(ReadOnlySpan<byte> image)
    {
        static void Require(bool condition, string message)
        { if (!condition) throw new InvalidDataException(message); }
        Require(image.Length <= 16 * 1024 * 1024, "extended CLI image exceeds limit");
        var owned = image.ToArray();
        using var pe = new PEReader(new MemoryStream(owned));
        var metadata = pe.GetMetadata().GetContent().ToArray();
        uint U32(int offset) => BinaryPrimitives.ReadUInt32LittleEndian(metadata.AsSpan(offset, 4));
        ushort U16(int offset) => BinaryPrimitives.ReadUInt16LittleEndian(metadata.AsSpan(offset, 2));
        int versionLength = checked((int)U32(12));
        Require(versionLength == 16 && metadata.AsSpan(16, 16).SequenceEqual("neoCLR.CLI.1\0\0\0\0"u8), "extended CLI marker required");
        Require(U16(32) == 0 && U16(34) is >= 1 and <= 16, "invalid stream flags/count");
        var streams = new Dictionary<string, (int Start, int Length)>();
        int cursor = 36;
        for (int i = 0; i < U16(34); i++)
        {
            int start = checked((int)U32(cursor)), length = checked((int)U32(cursor + 4));
            int nameStart = cursor + 8, end = Array.IndexOf(metadata, (byte)0, nameStart);
            Require(end >= nameStart && end - nameStart is > 0 and < 32, "invalid stream name");
            string name = Encoding.ASCII.GetString(metadata, nameStart, end - nameStart);
            cursor = nameStart + ((end - nameStart + 4) & ~3);
            Require(name is "#~" or "#Strings" or "#Blob" or "#GUID" or "#US" or "#Nex", "unknown required stream");
            Require(start % 4 == 0 && start >= 0 && length >= 0 && (long)start + length <= metadata.Length && streams.TryAdd(name, (start, length)), "invalid stream range");
        }
        int previous = cursor;
        foreach (var range in streams.Values.OrderBy(r => r.Start))
        { Require(range.Start >= previous, "overlapping streams"); previous = checked(range.Start + range.Length); }
        Require(streams.ContainsKey("#Nex") && streams.ContainsKey("#~"), "missing required stream");
        var reader = pe.GetMetadataReader();
        for (int i = 0; i < 64; i++)
        {
            if (i is 0 or 1 or 2 or 4 or 6 or 8 or 9 or 10 or 11 or 12 or 17 or 21 or 23 or 24 or 25 or 27 or 32 or 35 or 41 or 42 or 43 or 44) continue;
            Require(reader.GetTableRowCount((TableIndex)i) == 0, "table outside extended function profile");
        }
        Require(reader.GetTableRowCount(TableIndex.Module) == 1 && reader.GetTableRowCount(TableIndex.TypeDef) is >= 1 and <= 1024 &&
            reader.GetTableRowCount(TableIndex.Assembly) == 1 && reader.MethodDefinitions.Count <= 4096 && (reader.MethodDefinitions.Count > 0 || reader.GetTableRowCount(TableIndex.Constant) > 0 || reader.TypeDefinitions.Count > 1) &&
            reader.GetTableRowCount(TableIndex.StandAloneSig) <= 4096 && reader.GetTableRowCount(TableIndex.Param) <= 4096 && reader.GetTableRowCount(TableIndex.TypeSpec) <= 4096 && reader.MemberReferences.Count <= 4096 && reader.AssemblyReferences.Count <= 4096, "invalid table cardinality");
        Require(reader.GetTableRowCount(TableIndex.Property) <= 4096 && reader.GetTableRowCount(TableIndex.PropertyMap) <= 1023 &&
            reader.GetTableRowCount(TableIndex.MethodSemantics) <= 4096, "property table limit");
        var pseudo = reader.GetTypeDefinition(MetadataTokens.TypeDefinitionHandle(1));
        Require(reader.GetString(pseudo.Name) == "<Module>" && pseudo.Namespace.IsNil && pseudo.Attributes == 0 && pseudo.BaseType.IsNil, "invalid global ownership");
        string Text(StringHandle handle)
        {
            var value = reader.GetString(handle);
            Require(Encoding.UTF8.GetByteCount(value) <= 1024, "metadata name exceeds limit");
            return value;
        }
        var ext = streams["#Nex"];
        int position = ext.Start;
        Require(ext.Length >= 16 && metadata.AsSpan(position, 4).SequenceEqual("NXMD"u8) && U16(position + 4) == 1 &&
            U16(position + 6) == 0 && (U32(position + 8) & 3) == 3 && (U32(position + 8) & ~131071u) == 0, "unsupported extension version/features");
        uint features = U32(position + 8);
        int count = checked((int)U32(position + 12)); position += 16;
        Require(count <= 8192 && ext.Length >= 16 + count * 8, "invalid extension length");
        var namespaces = new Dictionary<uint, string>();
        for (int i = 0; i < count; i++, position += 8)
        {
            uint token = U32(position), row = token & 0xffffff;
            int table = (int)(token >> 24);
            Require((table is 6 or 10 || table == 4 && (features & 128) != 0) && row > 0 && row <= reader.GetTableRowCount((TableIndex)table), "invalid namespace target");
            var ns = Text(MetadataTokens.StringHandle(checked((int)U32(position + 4))));
            FunctionNamespaceEncoding.Validate(ns);
            Require(ns.Length != 0 && namespaces.TryAdd(token, ns), "duplicate/empty namespace relationship");
        }
        string[]? declarationModules = null;
        if ((features & 16) != 0)
        {
            Require(position + 4 <= ext.Start + ext.Length, "missing declaration module count");
            int moduleCount = checked((int)U32(position)); position += 4;
            Require(moduleCount <= 4096 && position + moduleCount * 4 <= ext.Start + ext.Length, "invalid declaration module length");
            declarationModules = new string[moduleCount];
            var seen = new HashSet<string>(StringComparer.Ordinal);
            for (int i = 0; i < moduleCount; i++, position += 4)
            {
                var name = Text(MetadataTokens.StringHandle(checked((int)U32(position))));
                FunctionNamespaceEncoding.Validate(name);
                Require(seen.Add(name), "duplicate declaration module");
                declarationModules[i] = name;
            }
        }
        var primitiveBindings = new Dictionary<uint, (PrimitiveType? Kind, bool Reference, bool Grapheme)>();
        if ((features & 256) != 0)
        {
            Require(position + 4 <= ext.Start + ext.Length, "missing primitive binding count");
            int bindingCount = checked((int)U32(position)); position += 4;
            Require(bindingCount > 0 && bindingCount <= PrimitiveStorageKinds.Count + 1 && position + bindingCount * 8 <= ext.Start + ext.Length, "invalid primitive binding length");
            var kinds = new HashSet<byte>();
            for (int i = 0; i < bindingCount; i++, position += 8)
            {
                uint token = U32(position);
                Require(token >> 24 == 2 && (token & 0xffffff) >= 2 && (token & 0xffffff) <= reader.TypeDefinitions.Count, "invalid primitive binding token");
                bool grapheme = metadata[position + 4] == 0x80;
                Require((grapheme || PrimitiveStorageKinds.ContainsKey(metadata[position + 4])) && metadata[position + 5] <= (grapheme || metadata[position + 4] == 14 ? 0 : 1) && U16(position + 6) == 0, "unknown primitive kind/flags/reserved bytes");
                PrimitiveType? kind = grapheme ? null : PrimitiveStorageKinds[metadata[position + 4]];
                Require(kinds.Add(metadata[position + 4]) && primitiveBindings.TryAdd(token, (kind, metadata[position + 5] == 1, grapheme)), "duplicate primitive binding");
            }
        }
        var memoryViews = new Dictionary<uint, MemoryViewKind>();
        if ((features & 512) != 0)
        {
            Require(position + 4 <= ext.Start + ext.Length, "missing memory-view count");
            int viewCount = checked((int)U32(position)); position += 4;
            Require(viewCount is >= 1 and <= 4 && position + viewCount * 8 <= ext.Start + ext.Length, "invalid memory-view length");
            var kinds = new HashSet<MemoryViewKind>();
            for (int i = 0; i < viewCount; i++, position += 8)
            {
                uint token = U32(position);
                var kind = (MemoryViewKind)metadata[position + 4];
                Require(token >> 24 == 2 && (token & 0xffffff) >= 2 && (token & 0xffffff) <= reader.TypeDefinitions.Count &&
                    Enum.IsDefined(kind) && metadata[position + 5] == 0 && U16(position + 6) == 0 &&
                    !primitiveBindings.ContainsKey(token) && kinds.Add(kind) && memoryViews.TryAdd(token, kind), "invalid/duplicate memory-view binding");
            }
        }
        var closedHierarchies = new HashSet<uint>();
        if ((features & 1024) != 0)
        {
            Require(position + 4 <= ext.Start + ext.Length, "missing closed-hierarchy count");
            uint closedCount = U32(position); position += 4;
            Require(closedCount is >= 1 and <= 4096 && position + closedCount * 4 <= ext.Start + ext.Length, "invalid closed-hierarchy length");
            for (int i = 0; i < closedCount; i++, position += 4)
            {
                uint token = U32(position);
                Require(token >> 24 == 2 && (token & 0xffffff) >= 2 && (token & 0xffffff) <= reader.TypeDefinitions.Count &&
                    !primitiveBindings.ContainsKey(token) && !memoryViews.ContainsKey(token) && closedHierarchies.Add(token), "invalid/duplicate closed-hierarchy token");
            }
        }
        var functionConstraints = new HashSet<uint>();
        if ((features & 4096) != 0)
        {
            Require(position + 4 <= ext.Start + ext.Length, "missing function constraint count");
            uint functionCount = U32(position); position += 4;
            Require(functionCount is >= 1 and <= 4096 && position + functionCount * 4 <= ext.Start + ext.Length, "invalid function constraint length");
            for (int i = 0; i < functionCount; i++, position += 4)
            {
                uint token = U32(position);
                Require(token >> 24 == 0x2a && (token & 0xffffff) > 0 && (token & 0xffffff) <= reader.GetTableRowCount(TableIndex.GenericParam) && functionConstraints.Add(token), "invalid/duplicate function constraint token");
            }
        }
        uint arrayBackingToken = 0;
        if ((features & 16384) != 0)
        {
            Require(position + 4 <= ext.Start + ext.Length, "missing array backing token");
            arrayBackingToken = U32(position); position += 4;
            Require(arrayBackingToken >> 24 == 2 && (arrayBackingToken & 0xffffff) >= 2 &&
                (arrayBackingToken & 0xffffff) <= reader.TypeDefinitions.Count &&
                !primitiveBindings.ContainsKey(arrayBackingToken) && !memoryViews.ContainsKey(arrayBackingToken),
                "invalid array backing token");
        }
        var dependentSignatures = new Dictionary<uint, (uint Type, uint Boxed)>();
        if ((features & 65536) != 0)
        {
            Require(position + 4 <= ext.Start + ext.Length, "missing dependent signature count");
            uint dependentCount = U32(position); position += 4;
            Require(dependentCount is > 0 and <= 4096 && position + dependentCount * 12 <= ext.Start + ext.Length, "invalid dependent signature count");
            for (uint i = 0; i < dependentCount; i++, position += 12)
            {
                uint method = U32(position), type = U32(position + 4), boxed = U32(position + 8);
                Require(method >> 24 == 6 && (method & 0xffffff) > 0 && (method & 0xffffff) <= reader.MethodDefinitions.Count &&
                    type >> 24 == 0x1b && (type & 0xffffff) > 0 && (type & 0xffffff) <= reader.GetTableRowCount(TableIndex.TypeSpec) &&
                    boxed <= 1 && dependentSignatures.TryAdd(method, (type, boxed)), "invalid/duplicate dependent signature relationship");
            }
        }
        Require(position == ext.Start + ext.Length, "trailing extension bytes");
        Require(reader.TypeReferences.Count <= 4096 && reader.FieldDefinitions.Count <= 4096, "nominal table limit");
        var attributeConstructors = new HashSet<MemberReferenceHandle>();
        Require(reader.CustomAttributes.Count <= 512, "too many custom attributes");
        var parameterArrays = new HashSet<ParameterHandle>();
        var nullableParameters = new Dictionary<ParameterHandle, NullableAnnotation>();
        var ordinaryParameterAttributes = new HashSet<CustomAttributeHandle>();
        foreach (var handle in reader.CustomAttributes)
        {
            var attribute = reader.GetCustomAttribute(handle);
            Require((attribute.Parent.Kind is HandleKind.AssemblyDefinition or HandleKind.ModuleDefinition && MetadataTokens.GetRowNumber(attribute.Parent) == 1 ||
                attribute.Parent.Kind == HandleKind.TypeDefinition && MetadataTokens.GetRowNumber(attribute.Parent) > 1 && MetadataTokens.GetRowNumber(attribute.Parent) <= reader.TypeDefinitions.Count ||
                attribute.Parent.Kind == HandleKind.MethodDefinition && MetadataTokens.GetRowNumber(attribute.Parent) > 0 && MetadataTokens.GetRowNumber(attribute.Parent) <= reader.MethodDefinitions.Count ||
                attribute.Parent.Kind == HandleKind.GenericParameter && MetadataTokens.GetRowNumber(attribute.Parent) > 0 && MetadataTokens.GetRowNumber(attribute.Parent) <= reader.GetTableRowCount(TableIndex.GenericParam) ||
                attribute.Parent.Kind == HandleKind.PropertyDefinition && MetadataTokens.GetRowNumber(attribute.Parent) > 0 && MetadataTokens.GetRowNumber(attribute.Parent) <= reader.GetTableRowCount(TableIndex.Property) ||
                attribute.Parent.Kind == HandleKind.FieldDefinition && MetadataTokens.GetRowNumber(attribute.Parent) > 0 && MetadataTokens.GetRowNumber(attribute.Parent) <= reader.FieldDefinitions.Count &&
                    MetadataTokens.GetRowNumber(reader.GetFieldDefinition((FieldDefinitionHandle)attribute.Parent).GetDeclaringType()) > 1 &&
                    !reader.GetFieldDefinition((FieldDefinitionHandle)attribute.Parent).Attributes.HasFlag(System.Reflection.FieldAttributes.Literal) ||
                attribute.Parent.Kind == HandleKind.Parameter && MetadataTokens.GetRowNumber(attribute.Parent) > 0 && MetadataTokens.GetRowNumber(attribute.Parent) <= reader.GetTableRowCount(TableIndex.Param)) &&
                attribute.Constructor.Kind is HandleKind.MemberReference or HandleKind.MethodDefinition, "requires assembly/module/type/method attribute constructor");
            string markerNamespace;
            string markerName;
            byte[] signature;
            if (attribute.Constructor.Kind == HandleKind.MethodDefinition)
            {
                var local = reader.GetMethodDefinition((MethodDefinitionHandle)attribute.Constructor);
                Require(Text(local.Name) == ".ctor" && !local.GetDeclaringType().IsNil && MetadataTokens.GetRowNumber(local.GetDeclaringType()) > 1 &&
                    ((uint)local.Attributes & 0x17) == 6, "requires public instance attribute constructor");
                if (attribute.Parent.Kind != HandleKind.Parameter) continue;
                var marker = reader.GetTypeDefinition(local.GetDeclaringType());
                markerNamespace = Text(marker.Namespace);
                markerName = Text(marker.Name);
                signature = reader.GetBlobBytes(local.Signature);
            }
            else
            {
                var constructor = reader.GetMemberReference((MemberReferenceHandle)attribute.Constructor);
                Require(constructor.Parent.Kind == HandleKind.TypeReference && Text(constructor.Name) == ".ctor", "requires external attribute constructor");
                attributeConstructors.Add((MemberReferenceHandle)attribute.Constructor);
                var marker = reader.GetTypeReference((TypeReferenceHandle)constructor.Parent);
                markerNamespace = Text(marker.Namespace);
                markerName = Text(marker.Name);
                signature = reader.GetBlobBytes(constructor.Signature);
            }
            if (attribute.Parent.Kind == HandleKind.Parameter)
            {
                if (markerNamespace == "System" && markerName == "ParamArrayAttribute")
                {
                    Require(signature.AsSpan().SequenceEqual(new byte[] { 0x20, 0, 1 }) &&
                        reader.GetBlobBytes(attribute.Value).AsSpan().SequenceEqual(new byte[] { 1, 0, 0, 0 }) &&
                        parameterArrays.Add((ParameterHandle)attribute.Parent), "invalid/duplicate parameter-array marker");
                    continue;
                }
                if (markerNamespace != "System.Runtime.CompilerServices" || markerName != "NullableAttribute")
                {
                    ordinaryParameterAttributes.Add(handle);
                    continue;
                }
                bool uniform = signature.AsSpan().SequenceEqual(new byte[] { 0x20, 1, 1, 5 });
                Require(uniform || signature.AsSpan().SequenceEqual(new byte[] { 0x20, 1, 1, 0x1d, 5 }), "invalid nullable constructor");
                var payload = reader.GetBlobReader(attribute.Value);
                Require(payload.RemainingBytes >= (uniform ? 5 : 8) && payload.ReadUInt16() == 1, "invalid nullable payload");
                int flagCount = uniform ? 1 : payload.ReadInt32();
                Require(flagCount is >= 1 and <= 4096 && flagCount <= payload.RemainingBytes - 2, "invalid nullable flag count");
                var flags = payload.ReadBytes(flagCount);
                Require(flags.All(f => f <= 2) && payload.ReadUInt16() == 0 && payload.RemainingBytes == 0, "invalid nullable flags/trailer");
                Require(nullableParameters.TryAdd((ParameterHandle)attribute.Parent, new NullableAnnotation(flags, uniform)), "duplicate nullable annotation");
            }

        }
        int ReferenceArity(string name)
        {
            var parts = name.Split('`');
            Require(parts.Length <= 2 && parts[0].Length != 0 && !parts[0].Any(c => c is '.' or '+'), "invalid TypeRef name");
            if (parts.Length == 1) return 0;
            Require(int.TryParse(parts[1], out int arity) && arity is > 0 and <= 32 && parts[1] == arity.ToString(), "invalid TypeRef arity");
            return arity;
        }
        var typeReferences = reader.TypeReferences.Select(h =>
        {
            var r = reader.GetTypeReference(h);
            _ = ReferenceArity(Text(r.Name));
            Require(!Text(r.Namespace).Any(char.IsControl), "invalid TypeRef namespace");
            var scope = r.ResolutionScope;
            var seen = new HashSet<EntityHandle> { h };
            while (scope.Kind == HandleKind.TypeReference)
            {
                Require(Text(r.Namespace).Length == 0 && seen.Add(scope) && seen.Count <= 16 &&
                    MetadataTokens.GetRowNumber(scope) > 0 && MetadataTokens.GetRowNumber(scope) <= reader.TypeReferences.Count,
                    "invalid/cyclic/deep nested TypeRef scope");
                r = reader.GetTypeReference((TypeReferenceHandle)scope);
                scope = r.ResolutionScope;
            }
            Require(scope.Kind == HandleKind.AssemblyReference && MetadataTokens.GetRowNumber(scope) > 0 &&
                MetadataTokens.GetRowNumber(scope) <= reader.AssemblyReferences.Count, "requires AssemblyRef-rooted TypeRef");
            r = reader.GetTypeReference(h);
            return new TypeReferenceRow((uint)MetadataTokens.GetToken(h), Text(r.Namespace), Text(r.Name), (uint)MetadataTokens.GetToken(r.ResolutionScope));
        }).ToArray();
        var methodCategories = new Dictionary<MethodDefinitionHandle, Dictionary<int, TypeParameterConstraints>>();
        var methodGenericNames = new Dictionary<MethodDefinitionHandle, List<string>>();
        var genericNames = new Dictionary<TypeDefinitionHandle, List<string>>();
        var genericVariance = new Dictionary<TypeDefinitionHandle, List<GenericVariance>>();
        var genericCategories = new Dictionary<TypeDefinitionHandle, Dictionary<int, TypeParameterConstraints>>();
        Require(reader.GetTableRowCount(TableIndex.GenericParam) <= 4096, "generic parameter table limit");
        int previousGenericOwner = 0;
        for (int row = 1; row <= reader.GetTableRowCount(TableIndex.GenericParam); row++)
        {
            var parameter = reader.GetGenericParameter(MetadataTokens.GenericParameterHandle(row));
            bool functionConstraint = functionConstraints.Contains(0x2a000000u + (uint)row);
            Require(!functionConstraint || ((int)parameter.Attributes & ~3) == 0 && parameter.GetConstraints().Count == 0, "function constraint cannot combine with CLI category or nominal bounds");
            int codedOwner = (MetadataTokens.GetRowNumber(parameter.Parent) << 1) | (parameter.Parent.Kind == HandleKind.MethodDefinition ? 1 : 0);
            Require(codedOwner >= previousGenericOwner, "invalid generic owner order");
            previousGenericOwner = codedOwner;
            if (parameter.Parent.Kind == HandleKind.MethodDefinition)
            {
                var methodOwner = (MethodDefinitionHandle)parameter.Parent;
                Require(MetadataTokens.GetRowNumber(methodOwner) > 0 && MetadataTokens.GetRowNumber(methodOwner) <= reader.MethodDefinitions.Count && ((int)parameter.Attributes & ~28) == 0 && ((int)parameter.Attributes & 12) != 12,
                    "requires supported method generic category constraints");
                if (!methodGenericNames.TryGetValue(methodOwner, out var methodNames)) methodGenericNames.Add(methodOwner, methodNames = []);
                string methodName = Text(parameter.Name);
                Require(methodNames.Count < 32 && parameter.Index == methodNames.Count && methodName.Length != 0 && !methodName.Any(char.IsControl) && !methodNames.Contains(methodName), "invalid method generic parameter");
                methodNames.Add(methodName);
                if (parameter.Attributes != 0 || functionConstraint)
                {
                    if (!methodCategories.TryGetValue(methodOwner, out var categories)) methodCategories.Add(methodOwner, categories = []);
                    categories.Add(parameter.Index, functionConstraint ? TypeParameterConstraints.FunctionType : (TypeParameterConstraints)(int)parameter.Attributes);
                }
                continue;
            }
            Require(parameter.Parent.Kind == HandleKind.TypeDefinition && ((int)parameter.Attributes & ~31) == 0 && ((int)parameter.Attributes & 3) != 3 &&
                ((int)parameter.Attributes & 12) != 12,
                "requires supported type parameter variance and category constraints");
            var owner = (TypeDefinitionHandle)parameter.Parent;
            int ownerRow = MetadataTokens.GetRowNumber(owner);
            Require(ownerRow >= 2 && ownerRow <= reader.TypeDefinitions.Count, "invalid generic owner/order");
            Require(((int)parameter.Attributes & 3) == 0 || (reader.GetTypeDefinition(owner).Attributes & System.Reflection.TypeAttributes.Interface) != 0, "variance requires interface owner");
            if (!genericVariance.TryGetValue(owner, out var variance)) genericVariance.Add(owner, variance = []);
            variance.Add((GenericVariance)((int)parameter.Attributes & 3));
            if (!genericNames.TryGetValue(owner, out var names)) genericNames.Add(owner, names = []);
            string name = Text(parameter.Name);
            Require(names.Count < 32 && parameter.Index == names.Count && name.Length != 0 && !name.Any(char.IsControl) && !names.Contains(name), "invalid generic parameter name/number");
            names.Add(name);
            if (((int)parameter.Attributes & 28) != 0 || functionConstraint)
            {
                if (!genericCategories.TryGetValue(owner, out var categories)) genericCategories.Add(owner, categories = []);
                categories.Add(parameter.Index, functionConstraint ? TypeParameterConstraints.FunctionType : (TypeParameterConstraints)((int)parameter.Attributes & 28));
            }
        }
        var types = reader.TypeDefinitions.Skip(1).Select(h =>
        {
            var d = reader.GetTypeDefinition(h);
            var parameters = genericNames.GetValueOrDefault(h) ?? [];
            string typeName = Text(d.Name);
            bool arityName = parameters.Count == 0 ? !typeName.Contains('`') :
                typeName.EndsWith("`" + parameters.Count, StringComparison.Ordinal) &&
                typeName.Count(c => c == '`') == 1 && typeName.Length > parameters.Count.ToString().Length + 1;
            bool contract = ((uint)d.Attributes & 0x20) != 0;
            bool root = Text(d.Namespace) == "System" && Text(d.Name) == "Object" && d.BaseType.IsNil &&
                ((uint)d.Attributes & ~0x100000u) == 0x81 && d.GetFields().Count == 0;
            TypeReferenceRow? parent = d.BaseType.Kind == HandleKind.TypeReference
                ? typeReferences.SingleOrDefault(r => r.Token == (uint)MetadataTokens.GetToken(d.BaseType)) : null;
            uint token = (uint)MetadataTokens.GetToken(h);
            var declaring = d.GetDeclaringType();
            Require(declaring.IsNil ? ((uint)d.Attributes & 7) is 0 or 1 :
                ((uint)d.Attributes & 7) is 2 or 5 && d.Namespace.IsNil &&
                MetadataTokens.GetRowNumber(declaring) >= 2 && MetadataTokens.GetRowNumber(declaring) <= reader.TypeDefinitions.Count,
                "invalid nested visibility/owner/namespace");
            bool primitive = primitiveBindings.TryGetValue(token, out var binding);
            bool memoryView = memoryViews.TryGetValue(token, out var view);
            bool foundation = Text(d.Namespace) == "System" && Text(d.Name) == "ValueType" &&
                ((uint)d.Attributes & ~0x100000u) == 0x81 && d.GetFields().Count == 0 &&
                d.BaseType.Kind == HandleKind.TypeDefinition && !d.BaseType.IsNil &&
                reader.GetTypeDefinition((TypeDefinitionHandle)d.BaseType) is var rootDefinition &&
                Text(rootDefinition.Namespace) == "System" && Text(rootDefinition.Name) == "Object";
            bool localValue = d.BaseType.Kind == HandleKind.TypeDefinition && !d.BaseType.IsNil &&
                reader.GetTypeDefinition((TypeDefinitionHandle)d.BaseType) is var localParent &&
                Text(localParent.Namespace) == "System" && Text(localParent.Name) == "ValueType";
            bool enumFoundation = Text(d.Namespace) == "System" && typeName == "Enum" && localValue &&
                ((uint)d.Attributes & ~0x100000u) == 0x81 && d.GetFields().Count == 0 &&
                parameters.Count == 0 && declaring.IsNil;
            Require(Text(d.Namespace) != "System" || typeName != "Enum" || enumFoundation,
                "invalid local Enum foundation");
            bool localEnum = d.BaseType.Kind == HandleKind.TypeDefinition && !d.BaseType.IsNil &&
                reader.GetTypeDefinition((TypeDefinitionHandle)d.BaseType) is var enumParent &&
                Text(enumParent.Namespace) == "System" && Text(enumParent.Name) == "Enum";
            bool enumType = parent is { Namespace: "System", Name: "Enum" } || localEnum;
            bool value = !enumFoundation && (parent is { Namespace: "System", Name: "ValueType" } || localValue || enumType);
            Require(!memoryView || Text(d.Namespace) == "System" && typeName == view + "`1" &&
                parameters.Count == 1 && value && !enumType && !contract && declaring.IsNil &&
                ((uint)d.Attributes & 0x1b8) == 0x108 && d.GetFields().Count == 0 && d.GetInterfaceImplementations().Count == 0 &&
                !d.GetMethods().Any(m => Text(reader.GetMethodDefinition(m).Name) is ".ctor" or ".cctor"), "invalid memory-view declaration");
            Require(!enumType || ((uint)d.Attributes & ~0x100000u) is 0x100 or 0x101 && d.GetMethods().Count == 0 && d.GetInterfaceImplementations().Count == 0 && d.GetProperties().Count == 0,
                "invalid enum declaration");
            bool stringBase = parent is { Namespace: "System", Name: "Object" } ||
                d.BaseType.Kind == HandleKind.TypeDefinition && !d.BaseType.IsNil &&
                reader.GetTypeDefinition((TypeDefinitionHandle)d.BaseType) is var stringParent &&
                Text(stringParent.Namespace) == "System" && Text(stringParent.Name) == "Object";
            Require(!primitive || Text(d.Namespace) == (binding.Kind == PrimitiveType.Value ? "System.Runtime" : "System") && Text(d.Name) == (binding.Grapheme ? "Character" : binding.Kind.ToString()) && (binding.Kind == PrimitiveType.String ? stringBase && !value && ((uint)d.Attributes & 0xa0) == 0 : value && ((uint)d.Attributes & 0x1b8) == 0x108) && d.GetFields().All(f => !binding.Reference && binding.Kind is PrimitiveType.Single or PrimitiveType.Double && (reader.GetFieldDefinition(f).Attributes & System.Reflection.FieldAttributes.Literal) != 0) &&
                !d.GetMethods().Any(m => Text(reader.GetMethodDefinition(m).Name) == ".cctor" || Text(reader.GetMethodDefinition(m).Name) == ".ctor" && binding.Kind != PrimitiveType.String) &&
                (!binding.Reference || d.GetMethods().Count == 0 && d.GetProperties().Count == 0 && d.GetInterfaceImplementations().Count == 0), "invalid primitive declaration");
            Require(contract ? (features & 8) != 0 && (uint)d.Attributes is 0xa0 or 0xa1 && d.BaseType.IsNil &&
                d.GetFields().Count == 0 && (d.GetMethods().Count == 0 || (features & 64) != 0)
                : (root || parent is not null && !parent.Name.Contains('`') || d.BaseType.Kind == HandleKind.TypeSpecification && !d.BaseType.IsNil || d.BaseType.Kind == HandleKind.TypeDefinition && !d.BaseType.IsNil) && ((uint)d.Attributes & ~0x10018fu) == 0 && (!value || ((uint)d.Attributes & 0x180) == 0x100), $"requires bounded interface or class/struct: {Text(d.Namespace)}.{typeName} (flags 0x{(uint)d.Attributes:x}, base {d.BaseType.Kind})");
            string simpleName = typeName.Split('`')[0];
            bool reservedStorageName = Text(d.Namespace) == "System" &&
                (PrimitiveStorageKinds.Values.Any(k => k.ToString() == simpleName) ||
                 simpleName is "Object" or "ValueType" or "Character" || Enum.GetNames<MemoryViewKind>().Contains(simpleName)) ||
                Text(d.Namespace) == "System.Runtime" && simpleName == "Value";
            Require(Text(d.Name).Length != 0 && !Text(d.Name).Contains('.') && arityName &&
                !Text(d.Name).Contains('+') && !Text(d.Namespace).Any(char.IsControl) &&
                (root || foundation || primitive || memoryView || !reservedStorageName), "invalid interface name");
            Require(!closedHierarchies.Contains(token) || parameters.Count == 0 && declaring.IsNil && !root && !foundation && !value &&
                ((uint)d.Attributes & 0x180) == 0x80, "invalid closed-hierarchy declaration");
            Require(parameters.Count == 0 || !enumType && !primitive && !root && !foundation, "unsupported generic declaration category");
            return new TypeRow((uint)MetadataTokens.GetToken(h), Text(d.Namespace), Text(d.Name), parameters.Count, declaring.IsNil ? 0u : (uint)MetadataTokens.GetToken(declaring), (uint)d.Attributes, true, value, null, BaseTypeToken: d.BaseType.IsNil ? 0 : (uint)MetadataTokens.GetToken(d.BaseType), NativePrimitive: primitive ? binding.Kind : null, NativeGrapheme: primitive && binding.Grapheme, PrimitiveReference: primitive && binding.Reference, IsEnum: enumType, IsClosedHierarchy: closedHierarchies.Contains(token), NativeGenericNames: parameters.ToArray(), NativeSpecialConstraints: genericCategories.GetValueOrDefault(h), NativeVariance: genericVariance.GetValueOrDefault(h)?.ToArray(), MemoryView: memoryView ? view : null, NativeTypeConstraints: []);
        }).ToArray();
        Require(reader.GetTableRowCount(TableIndex.NestedClass) == types.Count(t => t.DeclaringToken != 0), "invalid nested relationship count");
        var runtimeNames = new HashSet<(string, int)>();
        foreach (var type in types)
        {
            var seen = new HashSet<uint>();
            var current = type;
            var names = new List<string> { type.Arity == 0 ? type.Name : type.Name[..type.Name.LastIndexOf('`')] };
            while (current.DeclaringToken != 0)
            {
                Require(seen.Add(current.Token) && seen.Count < 16, "cyclic/deep nested ownership");
                current = types[(int)(current.DeclaringToken & 0xffffff) - 2];
                names.Add(current.Name);
            }
            names.Reverse();
            Require(runtimeNames.Add(((current.Namespace.Length == 0 ? "" : current.Namespace + ".") + string.Join(".", names), type.Arity)), "colliding runtime qualified names");
        }
        Require(types.Select(t => (t.DeclaringToken, t.Namespace, t.Name)).Distinct().Count() == types.Length, "duplicate nominal name");
        Require(reader.GetTableRowCount(TableIndex.GenericParamConstraint) <= 4096, "generic constraint table limit");
        var methodBounds = new Dictionary<MethodDefinitionHandle, List<MethodConstraintRow>>();
        var structuralBounds = new List<(MethodDefinitionHandle Owner, int Parameter, int Specification)>();
        var methodStructuralBounds = new Dictionary<MethodDefinitionHandle, List<StructuralMethodConstraintRow>>();
        int previousConstraintOwner = 0;
        var constraintTargets = new HashSet<(int Parameter, uint Target)>();
        var classBoundParameters = new HashSet<int>();
        for (int row = 1; row <= reader.GetTableRowCount(TableIndex.GenericParamConstraint); row++)
        {
            var bound = reader.GetGenericParameterConstraint(MetadataTokens.GenericParameterConstraintHandle(row));
            int parameterRow = MetadataTokens.GetRowNumber(bound.Parameter);
            Require(parameterRow > 0 && parameterRow <= reader.GetTableRowCount(TableIndex.GenericParam) &&
                parameterRow >= previousConstraintOwner && constraintTargets.Add((parameterRow, (uint)MetadataTokens.GetToken(bound.Type))), "invalid/duplicate constraint");
            previousConstraintOwner = parameterRow;
            var parameter = reader.GetGenericParameter(bound.Parameter);
            Require(parameter.Parent.Kind is HandleKind.TypeDefinition or HandleKind.MethodDefinition, "invalid constraint parent");
            int owner = MetadataTokens.GetRowNumber(parameter.Parent) - 2;
            uint boundToken = (uint)MetadataTokens.GetToken(bound.Type);
            if (bound.Type.Kind == HandleKind.TypeSpecification)
            {
                int specification = MetadataTokens.GetRowNumber(bound.Type);
                Require(parameter.Parent.Kind == HandleKind.MethodDefinition && specification > 0 &&
                    specification <= reader.GetTableRowCount(TableIndex.TypeSpec) && ((int)parameter.Attributes & 0x1c) == 0 &&
                    !functionConstraints.Contains(0x2a000000u + (uint)parameterRow),
                    "structural constraint requires method parameter without special constraints");
                structuralBounds.Add(((MethodDefinitionHandle)parameter.Parent, parameter.Index, specification));
                continue;
            }
            if (bound.Type.Kind == HandleKind.TypeDefinition)
            {
                int target = MetadataTokens.GetRowNumber(bound.Type) - 2;
                Require(target >= 0 && target < types.Length &&
                    !types[target].IsValueType && types[target].Arity == 0 && (types[target].Attributes & 0x180) != 0x180 &&
                    (((int)parameter.Attributes & 8) == 0 || (types[target].Attributes & 0x20) != 0), "requires nongeneric class/interface bound");
                Require((types[target].Attributes & 0x20) != 0 || classBoundParameters.Add(parameterRow), "multiple class bounds");
            }
            else
            {
                var reference = typeReferences.SingleOrDefault(t => t.Token == boundToken);
                Require(bound.Type.Kind == HandleKind.TypeReference && reference is not null &&
                    !reference.Name.Contains('`') && reference.ExpectedValueType != true,
                    "requires nongeneric nominal constraint reference");
                typeReferences[System.Array.IndexOf(typeReferences, reference!)] = reference! with { ExpectedValueType = false };
            }
            if (parameter.Parent.Kind == HandleKind.MethodDefinition)
            {
                var methodOwner = (MethodDefinitionHandle)parameter.Parent;
                if (!methodBounds.TryGetValue(methodOwner, out var bounds)) methodBounds.Add(methodOwner, bounds = []);
                bounds.Add(new MethodConstraintRow(parameter.Index, boundToken));
            }
            else
                types[owner] = types[owner] with { NativeTypeConstraints = [.. types[owner].NativeTypeConstraints ?? [], new MethodConstraintRow(parameter.Index, boundToken)] };
        }
        bool ClosedShape(NativeSignatureTypeRow type) => type.MethodParameter is null && type.TypeParameter is null && !type.IsSelf
            && (type.Element is null || ClosedShape(type.Element))
            && (type.FunctionReturn is null || ClosedShape(type.FunctionReturn))
            && (type.Arguments is null || type.Arguments.All(ClosedShape))
            && (type.TupleElements is null || type.TupleElements.All(ClosedShape))
            && (type.Constituents is null || type.Constituents.All(ClosedShape))
            && (type.Function is null || type.Function.Parameters.Append(type.Function.Result).All(ClosedShape));

        bool NominalAlternative(NativeSignatureTypeRow part, bool intersection = false, bool allowValue = false, bool allowOpen = false)
        {
            if (!allowOpen && !ClosedShape(part)) return false;
            int arity = part.Arguments?.Length ?? 0;
            if (part.TypeToken >> 24 == 1)
            {
                var reference = typeReferences[(int)(part.TypeToken & 0xffffff) - 1];
                // CLASS/VALUETYPE decoding records the category. Provider resolution and
                // executable validation check the imported definition, including sealing.
                return (reference.ExpectedValueType == false || allowValue && reference.ExpectedValueType == true) && ReferenceArity(reference.Name) == arity;
            }
            if (part.TypeToken >> 24 != 2) return false;
            var local = types[(int)(part.TypeToken & 0xffffff) - 2];
            return (allowValue || !local.IsValueType) && local.Arity == arity && (local.Attributes & 0x180) != 0x180
                && (!intersection || (local.Attributes & 0x100) == 0);
        }

        int Compressed(ref BlobReader blob)
        {
            int before = blob.Offset;
            int value = blob.ReadCompressedInteger();
            Require(value >= 0 && blob.Offset - before == (value < 128 ? 1 : value < 16384 ? 2 : 4), "nonminimal compressed integer");
            return value;
        }
        int Nesting(NativeSignatureTypeRow type) => type.Function is { } f
            ? 1 + f.Parameters.Append(f.Result).Max(Nesting)
            : type.FunctionReturn is { } projection ? 1 + Nesting(projection)
            : type.Element is { } e ? 1 + Nesting(e)
            : type.TupleElements is { } tuple ? 1 + tuple.Max(Nesting)
            : type.Constituents is { } parts ? 1 + parts.Max(Nesting) : 0;
        NativeSignatureTypeRow Type(ref BlobReader blob, bool allowVoid, int depth = 0, bool allowSelf = false, int typeArity = 0, int methodArity = 0, bool allowByReference = false)
        {
            Require(depth <= 32, "signature depth exceeds 32");
            int tag = blob.ReadByte();
            if (tag == 0x10)
            {
                Require(allowByReference, "byref is supported only in method parameters or locals");
                return new(null, 0, Element: Type(ref blob, false, depth + 1, allowSelf, typeArity, methodArity), IsByReference: true);
            }
            if (tag == 0x1e)
            {
                int ordinal = Compressed(ref blob);
                Require(ordinal < methodArity, "MVAR outside method scope");
                return new(null, 0, MethodParameter: ordinal);
            }
            if (tag == 0x13)
            {
                int ordinal = Compressed(ref blob);
                Require(ordinal < typeArity, "VAR outside declaring type scope");
                return new(null, 0, TypeParameter: ordinal);
            }
            if (tag == 0x15)
            {
                int category = blob.ReadByte();
                int coded = Compressed(ref blob);
                Require(category is 0x11 or 0x12, "invalid GENERICINST category");
                int definitionArity;
                uint token;
                if ((coded & 3) == 1)
                {
                    int row = (coded >> 2) - 1;
                    Require(row >= 0 && row < typeReferences.Length, "invalid imported GENERICINST token");
                    var reference = typeReferences[row];
                    Require(reference.ExpectedValueType is null || reference.ExpectedValueType == (category == 0x11), "conflicting imported nominal categories");
                    typeReferences[row] = reference with { ExpectedValueType = category == 0x11 };
                    definitionArity = ReferenceArity(reference.Name);
                    token = reference.Token;
                }
                else
                {
                    Require((coded & 3) == 0 && (coded >> 2) >= 2 && (coded >> 2) <= types.Length + 1, "invalid local GENERICINST token");
                    var definition = types[(coded >> 2) - 2];
                    Require(definition.IsValueType == (category == 0x11), "GENERICINST category mismatch");
                    definitionArity = definition.Arity;
                    token = 0x02000000u + (uint)(coded >> 2);
                }
                int count = Compressed(ref blob);
                Require(count > 0 && count == definitionArity, "GENERICINST arity mismatch");
                var arguments = new NativeSignatureTypeRow[count];
                for (int i = 0; i < count; i++) arguments[i] = Type(ref blob, false, depth + 1, allowSelf, typeArity, methodArity);
                return new(null, token, Arguments: arguments);
            }
            if (tag == 0x1c)
            {
                var roots = typeReferences.Where(t => t.Namespace == "System" && t.Name == "Object").ToArray();
                Require(roots.Length == 1, "OBJECT requires one explicit core Object reference");
                return new(null, roots[0].Token);
            }
            if (tag == 0x0f)
            {
                var target = Type(ref blob, true, depth + 1, false, typeArity);
                bool valueTarget = target.TypeToken >> 24 == 2
                    ? types[(int)(target.TypeToken & 0xffffff) - 2].IsValueType
                    : target.TypeToken >> 24 == 1 && typeReferences[(int)(target.TypeToken & 0xffffff) - 1].ExpectedValueType == true;
                Require(Nesting(target) < 16 && (target.IsPointer || target.TypeParameter is not null || valueTarget ||
                    target.Primitive is { } primitive && primitive is not (PrimitiveType.String or PrimitiveType.RuntimeTypeHandle)), "unsupported unmanaged pointer target");
                return new(null, 0, Element: target, IsPointer: true);
            }
            if (tag == 0x1d) return new(null, 0, Element: Type(ref blob, false, depth + 1, allowSelf, typeArity, methodArity));
            if (tag is 0x11 or 0x12)
            {
                int coded = Compressed(ref blob);
                if ((coded & 3) == 1)
                {
                    int row = (coded >> 2) - 1;
                    Require(row >= 0 && row < typeReferences.Length, "invalid imported nominal token");
                    var reference = typeReferences[row];
                    Require(ReferenceArity(reference.Name) == 0, "generic signature requires GENERICINST");
                    Require(reference.ExpectedValueType is null || reference.ExpectedValueType == (tag == 0x11), "conflicting imported nominal categories");
                    typeReferences[row] = reference with { ExpectedValueType = tag == 0x11 };
                    return new(null, reference.Token);
                }
                Require((coded & 3) == 0 && (coded >> 2) >= 2 && (coded >> 2) <= types.Length + 1, "requires local nominal token");
                Require(types[(coded >> 2) - 2].Arity == 0 && types[(coded >> 2) - 2].IsValueType == (tag == 0x11), "CLASS/VALUETYPE disagrees with ancestry");
                return new(null, 0x02000000u + (uint)(coded >> 2));
            }
            if (tag == 0x55)
            {
                Require((features & 8192) != 0, "function result projection requires feature");
                var operand = Type(ref blob, false, depth + 1, allowSelf, typeArity, methodArity);
                Require(operand.TypeParameter is not null || operand.MethodParameter is not null, "open function result projection requires VAR/MVAR");
                return new(null, 0, FunctionReturn: operand);
            }
            if (tag == 0x54)
            {
                Require(allowSelf && (features & 64) != 0, "Self requires interface ownership and feature");
                return new(null, 0, IsSelf: true);
            }
            if (tag == 0x53)
            {
                Require((features & 32) != 0, "function requires feature bit");
                Require(blob.ReadByte() == 0, "unsupported function calling convention");
                int count = Compressed(ref blob); Require(count <= 16, "function arity exceeds 16");
                var result = Type(ref blob, true, depth + 1, allowSelf, typeArity, methodArity);
                var parameters = new NativeSignatureTypeRow[count];
                for (int i = 0; i < count; i++) parameters[i] = Type(ref blob, false, depth + 1, allowSelf, typeArity, methodArity);
                Require(parameters.Append(result).All(t => Nesting(t) < 16), "function component nesting exceeds limit");
                return new(null, 0, Function: new(result, parameters));
            }
            if (tag == 0x52)
            {
                Require((features & 8) != 0, "intersection requires feature bit");
                int count = Compressed(ref blob); Require(count is >= 2 and <= 256, "invalid intersection arity");
                var parts = new NativeSignatureTypeRow[count];
                for (int i = 0; i < count; i++) parts[i] = Type(ref blob, false, depth + 1, allowSelf, typeArity, methodArity);
                bool Valid(NativeSignatureTypeRow part) => NominalAlternative(part, intersection: true, allowOpen: true) ||
                    part.CompositionKind is not null && part.Constituents!.All(Valid);
                Require(parts.All(Valid), "requires extensible reference intersection alternatives");
                return new(null, 0, CompositionKind: ReferenceCompositionKind.Intersection, Constituents: parts);
            }
            if (tag == 2) return new(PrimitiveType.Boolean, 0);
            if (tag == 0x51)
            {
                Require((features & 4) != 0, "union requires feature bit");
                int count = Compressed(ref blob); Require(count is >= 2 and <= 256, "invalid union arity");
                var parts = new NativeSignatureTypeRow[count];
                for (int i = 0; i < count; i++) parts[i] = Type(ref blob, false, depth + 1, allowSelf, typeArity, methodArity);
                bool Valid(NativeSignatureTypeRow part) => part.Primitive is PrimitiveType.Boolean or PrimitiveType.SByte or PrimitiveType.Byte or
                    PrimitiveType.Int16 or PrimitiveType.UInt16 or PrimitiveType.Int32 or PrimitiveType.UInt32 or
                    PrimitiveType.Int64 or PrimitiveType.UInt64 or PrimitiveType.IntPtr or PrimitiveType.UIntPtr or
                    PrimitiveType.Single or PrimitiveType.Double or PrimitiveType.String ||
                    part.Function is not null || NominalAlternative(part, allowValue: true, allowOpen: true) ||
                    part.CompositionKind is not null && part.Constituents!.All(Valid);
                Require(parts.All(Valid), "unsupported union alternative");
                return new(null, 0, CompositionKind: ReferenceCompositionKind.Union, Constituents: parts);
            }
            if (tag is >= 4 and <= 7) return new(tag switch
            {
                4 => PrimitiveType.SByte,
                5 => PrimitiveType.Byte,
                6 => PrimitiveType.Int16,
                _ => PrimitiveType.UInt16
            }, 0);
            if (tag == 14) return new(PrimitiveType.String, 0);
            if (tag == 8) return new(PrimitiveType.Int32, 0);
            if (tag == 12) return new(PrimitiveType.Single, 0);
            if (tag == 13) return new(PrimitiveType.Double, 0);
            if (tag == 10) return new(PrimitiveType.Int64, 0);
            if (tag == 11) return new(PrimitiveType.UInt64, 0);
            if (tag == 9) return new(PrimitiveType.UInt32, 0);
            if (tag == 0x18) return new(PrimitiveType.IntPtr, 0);
            if (tag == 0x19) return new(PrimitiveType.UIntPtr, 0);
            if (tag == 1 && allowVoid) return new(PrimitiveType.Void, 0);
            Require(tag == 0x50, "unsupported extended signature");
            int arity = Compressed(ref blob);
            Require(arity is >= 1 and <= 256, "invalid tuple arity");
            var elements = new NativeSignatureTypeRow[arity]; var names = new string?[arity];
            for (int i = 0; i < arity; i++)
            {
                int length = Compressed(ref blob);
                Require(length <= 1024, "tuple name exceeds limit");
                var name = new UTF8Encoding(false, true).GetString(blob.ReadBytes(length));
                names[i] = name.Length == 0 ? null : name;
                elements[i] = Type(ref blob, false, depth + 1, allowSelf, typeArity, methodArity);
            }
            // Reuse the existing tuple-name contract without changing tuple identity.
            _ = new TupleSignature(Enumerable.Repeat((SignatureType)PrimitiveType.Int32, arity).ToArray(), names);
            return new(null, 0, TupleElements: elements, TupleNames: names);
        }
        var initSignatures = new HashSet<BlobHandle>();
        string[] ImportedMethodNames(BlobHandle handle, bool allowInstance = false)
        {
            var signature = reader.GetBlobReader(handle);
            int convention = signature.ReadByte();
            Require(convention is 0 or 0x10 || allowInstance && convention is 0x20 or 0x30, "invalid imported method calling convention");
            if ((convention & 0x10) == 0) return [];
            int arity = Compressed(ref signature);
            Require(arity is > 0 and <= 32, "invalid imported method arity");
            return Enumerable.Range(0, arity).Select(i => "T" + i).ToArray();
        }
        NativeMethodSignatureRow Signature(BlobHandle handle, bool instance = false, bool allowSelf = false, int typeArity = 0, bool allowInit = false, string[]? methodNames = null)
        {
            var blob = reader.GetBlobReader(handle);
            int methodArity = methodNames?.Length ?? 0;
            Require(blob.ReadByte() == ((instance ? 0x20 : 0) | (methodArity == 0 ? 0 : 0x10)), "requires matching default/generic signature");
            if (methodArity != 0) Require(Compressed(ref blob) == methodArity, "method generic arity mismatch");
            int count = Compressed(ref blob); Require(count <= 256, "parameter limit");
            int returnOffset = blob.Offset;
            if (blob.ReadByte() == 0x1f)
            {
                int coded = Compressed(ref blob);
                bool marker = (coded & 3) == 1
                    ? typeReferences.Any(r => r.Token == 0x01000000u + (uint)(coded >> 2) && r.Namespace == "System.Runtime.CompilerServices" && r.Name == "IsExternalInit")
                    : (coded & 3) == 0 && types.Any(t => t.Token == 0x02000000u + (uint)(coded >> 2) && t.Namespace == "System.Runtime.CompilerServices" && t.Name == "IsExternalInit");
                Require(allowInit && instance && marker, "unsupported required return modifier");
                Require(blob.ReadByte() == 1, "init-only setter must return void");
                blob.Offset--;
                initSignatures.Add(handle);
            }
            else blob.Offset = returnOffset;
            var result = Type(ref blob, true, allowSelf: allowSelf, typeArity: typeArity, methodArity: methodArity);
            var parameters = new NativeSignatureTypeRow[count];
            for (int i = 0; i < count; i++) parameters[i] = Type(ref blob, false, allowSelf: allowSelf, typeArity: typeArity, methodArity: methodArity, allowByReference: true);
            Require(blob.RemainingBytes == 0, "trailing signature bytes");
            return new(result, parameters, methodNames);
        }
        for (int i = 1; i <= reader.GetTableRowCount(TableIndex.StandAloneSig); i++)
        {
            var local = reader.GetBlobReader(reader.GetStandaloneSignature(MetadataTokens.StandaloneSignatureHandle(i)).Signature);
            Require(local.ReadByte() == 7, "requires LOCAL_SIG");
            int localCount = Compressed(ref local);
            Require(localCount <= 256, "local limit");
            for (int j = 0; j < localCount; j++) _ = Type(ref local, false, typeArity: 32, methodArity: 32, allowByReference: true);
            Require(local.RemainingBytes == 0, "trailing local signature bytes");
        }
        var specifications = new List<NativeSignatureTypeRow>();
        var specificationBlobs = new HashSet<string>();
        for (int i = 1; i <= reader.GetTableRowCount(TableIndex.TypeSpec); i++)
        {
            var handle = reader.GetTypeSpecification(MetadataTokens.TypeSpecificationHandle(i)).Signature;
            var bytes = reader.GetBlobBytes(handle);
            Require(bytes.Length > 0 && (bytes[0] is 2 or >= 4 and <= 14 or 0x0f or 0x13 or 0x15 or 0x18 or 0x19 or 0x1d or 0x1e or >= 0x50 and <= 0x53 or 0x55) && specificationBlobs.Add(Convert.ToHexString(bytes)),
                "TypeSpec requires a unique supported scalar, structural, VAR/MVAR or GENERICINST signature");
            var blob = reader.GetBlobReader(handle);
            specifications.Add(Type(ref blob, false, allowSelf: bytes[0] == 0x15, typeArity: bytes[0] is 0x0f or 0x13 or 0x15 or 0x51 or 0x52 or 0x53 or 0x55 ? 32 : 0, methodArity: bytes[0] is 0x15 or 0x1e or 0x51 or 0x52 or 0x53 or 0x55 ? 32 : 0));
            Require(blob.RemainingBytes == 0, "trailing TypeSpec bytes");
        }
        foreach (var pending in structuralBounds)
        {
            var shape = specifications[pending.Specification - 1];
            Require(shape.CompositionKind is not null, "structural constraint requires union/intersection TypeSpec");
            bool ReferencePart(NativeSignatureTypeRow part) => part.CompositionKind is not null
                ? part.Constituents!.All(ReferencePart)
                : NominalAlternative(part);
            Require(ReferencePart(shape), "structural method constraint requires closed reference constituents");
            if (!methodStructuralBounds.TryGetValue(pending.Owner, out var bounds))
                methodStructuralBounds.Add(pending.Owner, bounds = []);
            bounds.Add(new(pending.Parameter, shape));
        }
        for (int i = 0; i < types.Length; i++)
        {
            var seen = new HashSet<uint>();
            var current = types[i];
            while (current.BaseTypeToken != 0)
            {
                uint token = current.BaseTypeToken;
                bool constructed = token >> 24 == 0x1b;
                if (constructed)
                {
                    var handle = MetadataTokens.TypeSpecificationHandle((int)(token & 0xffffff));
                    Require((token & 0xffffff) > 0 && (token & 0xffffff) <= specifications.Count, "invalid class base TypeSpec");
                    var blob = reader.GetBlobReader(reader.GetTypeSpecification(handle).Signature);
                    var signature = Type(ref blob, false, typeArity: current.Arity);
                    Require(blob.RemainingBytes == 0 && signature.Arguments is not null && (signature.TypeToken >> 24) is 1 or 2,
                        "class base TypeSpec requires a nominal construction");
                    token = signature.TypeToken;
                    if (token >> 24 == 1)
                    {
                        Require(typeReferences[(int)(token & 0xffffff) - 1].ExpectedValueType == false,
                            "imported class base requires reference storage");
                        break;
                    }
                }
                else if (token >> 24 != 2) break;
                int parentIndex = (int)(token & 0xffffff) - 2;
                Require(parentIndex >= 0 && parentIndex < types.Length && seen.Add(current.Token) && seen.Count < 63,
                    "invalid/cyclic/deep class ancestry");
                current = types[parentIndex];
                Require((constructed || current.Arity == 0) && !current.IsValueType && (current.Attributes & 0x120) == 0,
                    "class base must be an unsealed class");
            }
        }
        Require(reader.GetTableRowCount(TableIndex.InterfaceImpl) <= 4096 && pseudo.GetInterfaceImplementations().Count == 0,
            "invalid interface relationship count/owner");
        var bases = new List<int>[types.Length];
        int edgeCount = 0;
        for (int i = 0; i < types.Length; i++)
        {
            bases[i] = [];
            var signatures = new List<NativeSignatureTypeRow>();
            var seenTargets = new HashSet<EntityHandle>();
            foreach (var edge in reader.GetTypeDefinition(MetadataTokens.TypeDefinitionHandle(i + 2)).GetInterfaceImplementations())
            {
                var target = reader.GetInterfaceImplementation(edge).Interface;
                NativeSignatureTypeRow signature;
                if (target.Kind == HandleKind.TypeReference)
                {
                    int row = MetadataTokens.GetRowNumber((TypeReferenceHandle)target) - 1;
                    Require(row >= 0 && row < typeReferences.Length && !typeReferences[row].Name.Contains('`') &&
                        signatures.Count < 256 && seenTargets.Add(target), "invalid/duplicate imported base interface");
                    signatures.Add(new(null, (uint)MetadataTokens.GetToken(target)));
                    edgeCount++;
                    continue;
                }
                if (target.Kind == HandleKind.TypeSpecification)
                {
                    var blob = reader.GetBlobReader(reader.GetTypeSpecification((TypeSpecificationHandle)target).Signature);
                    signature = Type(ref blob, false, allowSelf: (types[i].Attributes & 0x20) != 0, typeArity: types[i].Arity);
                    Require(blob.RemainingBytes == 0 && signature.Arguments is not null, "interface TypeSpec requires construction");
                }
                else
                {
                    Require(target.Kind == HandleKind.TypeDefinition, "interface requires local definition or construction");
                    signature = new(null, (uint)MetadataTokens.GetToken(target));
                }
                if (signature.TypeToken >> 24 == 1)
                {
                    Require(signatures.Count < 256 && seenTargets.Add(target), "duplicate/excessive imported interface construction");
                    signatures.Add(signature);
                    edgeCount++;
                    continue;
                }
                int index = (int)(signature.TypeToken & 0xffffff) - 2;
                Require(signature.TypeToken >> 24 == 2 && index >= 0 && index < types.Length &&
                    (types[index].Attributes & 0x20) != 0 && (signature.Arguments is not null || types[index].Arity == 0) &&
                    signatures.Count < 256 && seenTargets.Add(target), "invalid/duplicate local base interface");
                bases[i].Add(index);
                signatures.Add(signature);
                edgeCount++;
            }
            types[i] = types[i] with { NativeInterfaces = signatures.ToArray() };
        }
        Require(edgeCount == reader.GetTableRowCount(TableIndex.InterfaceImpl), "invalid interface relationship owner");
        var heights = new int[types.Length];
        int Height(int index, int depth)
        {
            Require(depth <= 256 && heights[index] != -1, "cyclic/deep interface inheritance");
            if (heights[index] > 0) return heights[index];
            heights[index] = -1;
            int height = 1;
            foreach (int parent in bases[index]) height = Math.Max(height, 1 + Height(parent, depth + 1));
            Require(height <= 256, "interface inheritance exceeds depth limit");
            return heights[index] = height;
        }
        for (int i = 0; i < types.Length; i++) Height(i, 1);
        AssemblyIdentity Identity(string name, Version version, string culture, byte[] key, uint flags)
        {
            Require(name.Length != 0 && culture.Length == 0 && flags == 0 && key.Length is 0 or 8, "unsupported assembly identity");
            return new(name, version, culture, Convert.ToHexString(key), flags);
        }
        var a = reader.GetAssemblyDefinition();
        Require(a.PublicKey.IsNil, "signed assembly outside profile");
        var identity = Identity(Text(a.Name), a.Version, Text(a.Culture), [], (uint)a.Flags);
        var references = reader.AssemblyReferences.Select(h =>
        {
            var r = reader.GetAssemblyReference(h);
            Require(r.HashValue.IsNil, "reference hash outside profile");
            return new ReferenceRow((uint)MetadataTokens.GetToken(h), Identity(Text(r.Name), r.Version, Text(r.Culture), reader.GetBlobBytes(r.PublicKeyOrToken), (uint)r.Flags));
        }).ToArray();
        Require(references.All(r => r.Identity.Name != identity.Name) && references.Select(r => r.Identity.Name).Distinct().Count() == references.Length, "duplicate/self assembly reference");
        for (int i = 0; i < types.Length; i++)
            if (types[i].IsValueType && types[i].BaseTypeToken >> 24 == 1)
            {
                var parent = typeReferences.Single(r => r.Token == types[i].BaseTypeToken);
                types[i] = types[i] with { ValueTypeCore = references.Single(r => r.Token == parent.Scope).Identity };
            }
        var fieldOwners = new HashSet<FieldDefinitionHandle>();
        var fields = new List<FieldRow>();
        var constants = new List<AssemblyConstantDefinition>();
        var constantNames = new HashSet<(string, string)>();
        foreach (var handle in pseudo.GetFields())
        {
            var field = reader.GetFieldDefinition(handle);
            var token = (uint)MetadataTokens.GetToken(handle);
            var ns = namespaces.GetValueOrDefault(token, "");
            var name = Text(field.Name);
            Require((features & 128) != 0 && (ushort)field.Attributes is 0x8053 or 0x8056 &&
                reader.GetBlobBytes(field.Signature).SequenceEqual(new byte[] { 6, 13 }) &&
                constantNames.Add((ns, name)) && !field.GetDefaultValue().IsNil, "invalid module constant field");
            var constant = reader.GetConstant(field.GetDefaultValue());
            var blob = reader.GetBlobReader(constant.Value);
            Require(constant.Parent == handle && constant.TypeCode == ConstantTypeCode.Double && blob.Length == 8,
                "invalid module constant value");
            constants.Add(new(ns, name, blob.ReadDouble(), (ushort)field.Attributes == 0x8056 ? MethodVisibility.Public : MethodVisibility.Internal));
            fieldOwners.Add(handle);
        }
        int nominalConstants = 0;
        foreach (var handle in reader.TypeDefinitions.Skip(1))
        {
            var names = new HashSet<string>();
            var ownerType = types[MetadataTokens.GetRowNumber(handle) - 2];
            int enumStorage = 0;
            int literalCount = 0;
            foreach (var fieldHandle in reader.GetTypeDefinition(handle).GetFields())
            {
                var field = reader.GetFieldDefinition(fieldHandle);
                string name = Text(field.Name);
                if (ownerType.IsEnum)
                {
                    Require(fieldOwners.Add(fieldHandle) && name.Length != 0 && names.Add(name) && !namespaces.ContainsKey((uint)MetadataTokens.GetToken(fieldHandle)), "invalid enum field owner/name");
                    var enumBlob = reader.GetBlobReader(field.Signature);
                    Require(enumBlob.ReadByte() == 6, "requires enum FIELD signature");
                    var enumType = Type(ref enumBlob, false);
                    Require(enumBlob.RemainingBytes == 0, "trailing enum field signature");
                    object? value = null;
                    if ((ushort)field.Attributes == 0x606 && name == "value__" && enumType.Primitive == PrimitiveType.Int32 && field.GetDefaultValue().IsNil)
                        enumStorage++;
                    else
                    {
                        Require((ushort)field.Attributes == 0x8056 && name != "value__" && enumType.TypeToken == ownerType.Token && !field.GetDefaultValue().IsNil, "invalid enum literal");
                        var literal = reader.GetConstant(field.GetDefaultValue());
                        var bytes = reader.GetBlobReader(literal.Value);
                        Require(literal.Parent == fieldHandle && literal.TypeCode == ConstantTypeCode.Int32 && bytes.Length == 4, "invalid enum constant");
                        value = bytes.ReadInt32();
                        nominalConstants++;
                    }
                    fields.Add(new((uint)MetadataTokens.GetToken(fieldHandle), ownerType.Token, name, (ushort)field.Attributes, [], enumType, value));
                    continue;
                }
                if ((field.Attributes & System.Reflection.FieldAttributes.Literal) != 0)
                {
                    Require(++literalCount <= 256 && fieldOwners.Add(fieldHandle) && name.Length != 0 && names.Add(name) &&
                        (ushort)field.Attributes is 0x8051 or 0x8053 or 0x8056 &&
                        (ownerType.Attributes & 0x20) == 0 && !field.GetDefaultValue().IsNil &&
                        !namespaces.ContainsKey((uint)MetadataTokens.GetToken(fieldHandle)), "invalid literal field");
                    var literalSignature = reader.GetBlobReader(field.Signature);
                    Require(literalSignature.ReadByte() == 6, "requires literal FIELD signature");
                    var literalType = Type(ref literalSignature, false);
                    Require(literalSignature.RemainingBytes == 0, "trailing literal signature");
                    var constant = reader.GetConstant(field.GetDefaultValue());
                    var value = reader.GetBlobReader(constant.Value);
                    Require(constant.Parent == fieldHandle, "invalid literal constant parent");
                    object literal = (literalType.Primitive, constant.TypeCode, value.Length) switch
                    {
                        (PrimitiveType.Int32, ConstantTypeCode.Int32, 4) => (object)value.ReadInt32(),
                        (PrimitiveType.Single, ConstantTypeCode.Single, 4) => value.ReadSingle(),
                        (PrimitiveType.Double, ConstantTypeCode.Double, 8) => value.ReadDouble(),
                        _ => throw new InvalidDataException("literal signature/constant mismatch")
                    };
                    fields.Add(new((uint)MetadataTokens.GetToken(fieldHandle), ownerType.Token, name, (ushort)field.Attributes, [], literalType, literal));
                    nominalConstants++;
                    continue;
                }
                Require(fieldOwners.Add(fieldHandle) && name.Length != 0 && names.Add(name) &&
                    ((ushort)field.Attributes & ~0x37) == 0 && ((ushort)field.Attributes & 7) is 1 or 3 or 6 &&
                    !namespaces.ContainsKey((uint)MetadataTokens.GetToken(fieldHandle)), "requires ordinary stored field");
                var fieldBlob = reader.GetBlobReader(field.Signature);
                Require(fieldBlob.ReadByte() == 6, "requires FIELD signature");
                var fieldType = Type(ref fieldBlob, false, typeArity: ownerType.Arity);
                Require(fieldBlob.RemainingBytes == 0 && (fieldType.Primitive is PrimitiveType.Boolean or PrimitiveType.SByte or PrimitiveType.Byte or PrimitiveType.Int16 or PrimitiveType.UInt16 or PrimitiveType.Int32 or PrimitiveType.UInt32 or PrimitiveType.Int64 or PrimitiveType.UInt64 or PrimitiveType.IntPtr or PrimitiveType.UIntPtr or PrimitiveType.RuntimeTypeHandle or PrimitiveType.Single or PrimitiveType.Double or PrimitiveType.String || fieldType.TypeToken != 0 || fieldType.TypeParameter is not null || fieldType.Function is not null || fieldType.FunctionReturn is not null || fieldType.TupleElements is not null || fieldType.CompositionKind is not null || fieldType.Element is not null),
                    "requires supported scalar, callable, tuple, composition or nominal field");
                fields.Add(new((uint)MetadataTokens.GetToken(fieldHandle), (uint)MetadataTokens.GetToken(handle), name,
                    (ushort)field.Attributes, [], fieldType));
            }
            Require(!ownerType.IsEnum || enumStorage == 1, "enum requires exactly one value__ field");
        }
        var activeLayouts = new HashSet<uint>();
        var completeLayouts = new HashSet<uint>();
        void VisitLayout(uint token, int depth)
        {
            // External layouts are validated after dependency resolution; a TypeRef RID
            // must never be used as an index into this assembly's TypeDef rows.
            if (token >> 24 != 2 || !types[(int)(token & 0xffffff) - 2].IsValueType || completeLayouts.Contains(token)) return;
            Require(depth < 64 && activeLayouts.Add(token), "recursive/deep value storage");
            foreach (var field in fields.Where(f => f.DeclaringToken == token && (f.Attributes & 0x10) == 0))
                if (field.NativeType!.TypeToken != 0) VisitLayout(field.NativeType.TypeToken, depth + 1);
            activeLayouts.Remove(token);
            completeLayouts.Add(token);
        }
        foreach (var type in types) VisitLayout(type.Token, 0);
        int parameterConstantCount = 0;
        Require(fieldOwners.Count == reader.FieldDefinitions.Count, "orphan field rows");
        var parameterOwners = new HashSet<ParameterHandle>();
        var propertyAccessorTokens = reader.PropertyDefinitions.SelectMany(h =>
        {
            var accessors = reader.GetPropertyDefinition(h).GetAccessors();
            return new[] { accessors.Getter, accessors.Setter }.Where(a => !a.IsNil);
        }).ToHashSet();
        var explicitMappings = new List<(TypeDefinitionHandle Owner, MethodDefinitionHandle Body, MethodDefinitionHandle Declaration, NativeSignatureTypeRow ContractOwner)>();
        var externalMappings = new List<(TypeDefinitionHandle Owner, MethodDefinitionHandle Body, MemberReferenceHandle Declaration, NativeSignatureTypeRow ContractOwner)>();
        var explicitBodies = new HashSet<MethodDefinitionHandle>();
        var explicitSlots = new HashSet<(TypeDefinitionHandle, EntityHandle)>();
        Require(reader.GetTableRowCount(TableIndex.MethodImpl) <= 4096, "MethodImpl limit");
        foreach (var owner in reader.TypeDefinitions)
        {
            foreach (var handle in reader.GetTypeDefinition(owner).GetMethodImplementations())
            {
                var mapping = reader.GetMethodImplementation(handle);
                Require(mapping.Type == owner && mapping.MethodBody.Kind == HandleKind.MethodDefinition &&
                    mapping.MethodDeclaration.Kind is HandleKind.MethodDefinition or HandleKind.MemberReference, "MethodImpl requires local method declaration");
                var body = (MethodDefinitionHandle)mapping.MethodBody;
                Require(!body.IsNil && MetadataTokens.GetRowNumber(body) <= reader.MethodDefinitions.Count &&
                    !mapping.MethodDeclaration.IsNil && explicitSlots.Add((owner, mapping.MethodDeclaration)), "invalid/duplicate MethodImpl");
                MethodDefinitionHandle declaration;
                NativeSignatureTypeRow contractOwner;
                if (mapping.MethodDeclaration.Kind == HandleKind.MemberReference)
                {
                    Require(MetadataTokens.GetRowNumber(mapping.MethodDeclaration) <= reader.MemberReferences.Count, "invalid MethodImpl MemberRef");
                    var member = reader.GetMemberReference((MemberReferenceHandle)mapping.MethodDeclaration);
                    NativeSignatureTypeRow? externalOwner = member.Parent.Kind == HandleKind.TypeReference
                        ? new(null, (uint)MetadataTokens.GetToken(member.Parent))
                        : member.Parent.Kind == HandleKind.TypeSpecification && !member.Parent.IsNil && MetadataTokens.GetRowNumber(member.Parent) <= specifications.Count
                            ? specifications[MetadataTokens.GetRowNumber(member.Parent) - 1] : null;
                    if (externalOwner is { TypeToken: var externalToken } && externalToken >> 24 == 1)
                    {
                        if (member.Parent.Kind == HandleKind.TypeSpecification)
                        {
                            var scopedOwner = reader.GetBlobReader(reader.GetTypeSpecification((TypeSpecificationHandle)member.Parent).Signature);
                            externalOwner = Type(ref scopedOwner, false, typeArity: reader.GetTypeDefinition(owner).GetGenericParameters().Count);
                            Require(scopedOwner.RemainingBytes == 0, "trailing explicit owner signature");
                        }
                        var externalBody = reader.GetMethodDefinition(body);
                        Require(externalBody.GetDeclaringType() == owner &&
                            ((uint)reader.GetTypeDefinition(owner).Attributes & 0x20) == 0 &&
                            ((ushort)externalBody.Attributes & ~(propertyAccessorTokens.Contains(body) ? 0x880 : 0x80)) == 0x161 &&
                            externalBody.GetGenericParameters().Count == 0, "invalid external explicit body");
                        externalMappings.Add((owner, body, (MemberReferenceHandle)mapping.MethodDeclaration, externalOwner));
                        explicitBodies.Add(body);
                        continue;
                    }
                    Require(member.Parent.Kind == HandleKind.TypeSpecification && !member.Parent.IsNil &&
                        MetadataTokens.GetRowNumber(member.Parent) <= specifications.Count, "MethodImpl MemberRef requires constructed owner");
                    var blob = reader.GetBlobReader(reader.GetTypeSpecification((TypeSpecificationHandle)member.Parent).Signature);
                    contractOwner = Type(ref blob, false, typeArity: reader.GetTypeDefinition(owner).GetGenericParameters().Count);
                    Require(blob.RemainingBytes == 0 && contractOwner.Arguments is not null && contractOwner.TypeToken >> 24 == 2,
                        "MethodImpl requires local constructed interface");
                    var candidates = reader.GetTypeDefinition(MetadataTokens.TypeDefinitionHandle((int)(contractOwner.TypeToken & 0xffffff))).GetMethods()
                        .Where(h => Text(reader.GetMethodDefinition(h).Name) == Text(member.Name) &&
                            reader.GetBlobBytes(reader.GetMethodDefinition(h).Signature).SequenceEqual(reader.GetBlobBytes(member.Signature))).ToArray();
                    Require(candidates.Length == 1, "MethodImpl declaration signature mismatch");
                    declaration = candidates[0];
                }
                else
                {
                    declaration = (MethodDefinitionHandle)mapping.MethodDeclaration;
                    Require(MetadataTokens.GetRowNumber(declaration) <= reader.MethodDefinitions.Count, "invalid MethodImpl MethodDef");
                    var declaring = reader.GetMethodDefinition(declaration).GetDeclaringType();
                    Require(reader.GetTypeDefinition(declaring).GetGenericParameters().Count == 0, "generic MethodImpl requires constructed declaration");
                    contractOwner = new(null, (uint)MetadataTokens.GetToken(declaring));
                }
                var implementation = reader.GetMethodDefinition(body);
                var contract = reader.GetMethodDefinition(declaration);
                Require(implementation.GetDeclaringType() == owner &&
                    ((uint)reader.GetTypeDefinition(owner).Attributes & 0x20) == 0 &&
                    ((uint)reader.GetTypeDefinition(contract.GetDeclaringType()).Attributes & 0x20) != 0 &&
                    ((ushort)implementation.Attributes & ~(propertyAccessorTokens.Contains(body) ? 0x880 : 0x80)) == 0x161 &&
                    ((ushort)contract.Attributes & ~(propertyAccessorTokens.Contains(declaration) ? 0x880 : 0x80)) == 0x546 &&
                    implementation.GetGenericParameters().Count == 0 && contract.GetGenericParameters().Count == 0 &&
                    contract.GetDeclaringType() != MetadataTokens.TypeDefinitionHandle(1),
                    "invalid explicit interface method shape");
                explicitMappings.Add((owner, body, declaration, contractOwner));
                explicitBodies.Add(body);
            }
        }
        Require(explicitMappings.Count + externalMappings.Count == reader.GetTableRowCount(TableIndex.MethodImpl), "orphan MethodImpl row");
        var rows = reader.MethodDefinitions.Select(h =>
        {
            var m = reader.GetMethodDefinition(h); var token = (uint)MetadataTokens.GetToken(h);
            string name = Text(m.Name);
            uint owner = (uint)MetadataTokens.GetToken(m.GetDeclaringType());
            if (owner == 0x02000001) owner = 0;
            bool contract = owner != 0 && (types[(int)(owner & 0xffffff) - 2].Attributes & 0x20) != 0;
            bool constructor = name == ".ctor";
            bool initializer = name == ".cctor";
            ushort methodFlags = (ushort)((ushort)m.Attributes & (propertyAccessorTokens.Contains(h) && !constructor ? ~0x800 : 0xffff));
            bool instance = ((int)m.Attributes & 0x10) == 0;
            bool abstractMethod = ((int)m.Attributes & 0x400) != 0;
            bool explicitImplementation = explicitBodies.Contains(h) && (methodFlags & ~0x80) == 0x161;
            // A base method may implement an interface introduced only by a derived class.
            bool finalVirtualNewSlot = (methodFlags & ~0x80) == 0x166 || explicitImplementation;
            Require(name.Length != 0 && (!name.Contains('.') || constructor || initializer || explicitImplementation) && ((ushort)m.ImplAttributes is 0 or 0x1000) &&
                (contract ? !initializer && (features & 64) != 0 &&
                            ((abstractMethod && (methodFlags & ~0x90) == 0x546 && m.RelativeVirtualAddress == 0) ||
                             (!abstractMethod && (methodFlags & ~0x80) == 0x16 && m.RelativeVirtualAddress != 0)) && !namespaces.ContainsKey(token)
                          : (methodFlags & ~0x1df7) == 0 &&
                            ((methodFlags & 0x20) == 0 || finalVirtualNewSlot) &&
                            (!abstractMethod || (owner != 0 && (types[(int)(owner & 0xffffff) - 2].Attributes & 0x80) != 0 && m.RelativeVirtualAddress == 0 && (methodFlags & ~0x80) is 0x546 or 0x446)) &&
                            ((methodFlags & 0x140) == 0 || (owner != 0 && !constructor && (finalVirtualNewSlot || (types[(int)(owner & 0xffffff) - 2].IsValueType ? (methodFlags & ~0x80) == 0x46 : (methodFlags & ~0x80) is 0x146 or 0x46 or 0x546 or 0x446)))) && ((methodFlags & 7) is 1 or 3 or 6 || constructor && (methodFlags & 7) == 4) &&
                            (initializer ? owner != 0 && methodFlags is 0x1811 or 0x1891 : constructor ? owner != 0 && (methodFlags & 0x1810) == 0x1800 : (methodFlags & 0x1800) == 0 && (owner != 0 || !instance)) &&
                            (owner == 0 || !namespaces.ContainsKey(token))),
                $"unsupported function/interface declaration: {name} owner={owner:x} flags={methodFlags:x} RVA={m.RelativeVirtualAddress}");
            bool internalCall = (ushort)m.ImplAttributes == 0x1000;
            Require(!internalCall || owner == 0 && !instance && !abstractMethod && m.RelativeVirtualAddress == 0, "internal call requires a bodyless global function");
            IReadOnlyList<CliExceptionRegion> exceptionRegions = [];
            if (!abstractMethod && !internalCall)
            {
                var body = pe.GetMethodBody(m.RelativeVirtualAddress);
                exceptionRegions = CliExceptionRegion.Read(body);
                Require(body.LocalSignature.IsNil || MetadataTokens.GetRowNumber(body.LocalSignature) <= reader.GetTableRowCount(TableIndex.StandAloneSig), "invalid local signature token");
                if (!body.LocalSignature.IsNil)
                {
                    var local = reader.GetBlobReader(reader.GetStandaloneSignature(body.LocalSignature).Signature);
                    Require(local.ReadByte() == 7, "requires LOCAL_SIG");
                    int localCount = Compressed(ref local);
                    int arity = owner == 0 ? 0 : types[(int)(owner & 0xffffff) - 2].Arity;
                    for (int j = 0; j < localCount; j++) _ = Type(ref local, false, typeArity: arity, methodArity: methodGenericNames.GetValueOrDefault(h)?.Count ?? 0, allowByReference: true);
                }
            }
            var signature = Signature(m.Signature, instance, contract, owner == 0 ? 0 : types[(int)(owner & 0xffffff) - 2].Arity, allowInit: true, methodNames: methodGenericNames.GetValueOrDefault(h)?.ToArray());
            Require(!(constructor || initializer) || (signature.Result.Primitive == PrimitiveType.Void && (signature.GenericNames?.Length ?? 0) == 0), "constructor requires no result");
            Require(!initializer || signature.Parameters.Length == 0, "initializer requires no parameters");
            var parameterNames = new Dictionary<int, string>();
            var parameterDefaults = new Dictionary<int, ParameterDefaultValue>();
            var outParameters = new List<int>();
            int previousSequence = -1;
            var annotations = new Dictionary<int, NullableAnnotation>();
            foreach (var p in m.GetParameters())
            {
                var parameter = reader.GetParameter(p);
                Require(parameterOwners.Add(p) && (ushort)parameter.Attributes is 0 or 2 or 0x1010 && parameter.SequenceNumber > previousSequence &&
                    parameter.SequenceNumber <= signature.Parameters.Length, "invalid Param ownership, flags or sequence");
                if ((ushort)parameter.Attributes == 2)
                {
                    Require(parameter.SequenceNumber != 0 && signature.Parameters[parameter.SequenceNumber - 1].IsByReference, "out requires a byref parameter");
                    outParameters.Add(parameter.SequenceNumber - 1);
                }
                bool hasDefault = (ushort)parameter.Attributes == 0x1010;
                Require(hasDefault == !parameter.GetDefaultValue().IsNil && (!hasDefault || parameter.SequenceNumber != 0), "invalid parameter default flags");
                if (hasDefault)
                {
                    var constant = reader.GetConstant(parameter.GetDefaultValue());
                    Require(constant.Parent == p, "invalid parameter constant owner");
                    var raw = reader.GetBlobBytes(constant.Value);
                    int expectedLength = constant.TypeCode switch {
                        ConstantTypeCode.Boolean or ConstantTypeCode.SByte or ConstantTypeCode.Byte => 1,
                        ConstantTypeCode.Int16 or ConstantTypeCode.UInt16 => 2,
                        ConstantTypeCode.Int32 or ConstantTypeCode.UInt32 or ConstantTypeCode.Single or ConstantTypeCode.NullReference => 4,
                        ConstantTypeCode.Int64 or ConstantTypeCode.UInt64 or ConstantTypeCode.Double => 8,
                        ConstantTypeCode.String when raw.Length % 2 == 0 => raw.Length,
                        _ => -1
                    };
                    Require(raw.Length == expectedLength && (constant.TypeCode != ConstantTypeCode.Boolean || raw[0] <= 1) &&
                        (constant.TypeCode != ConstantTypeCode.NullReference || raw.All(b => b == 0)), "invalid parameter constant bytes");
                    if (constant.TypeCode == ConstantTypeCode.String) _ = new UnicodeEncoding(false, false, true).GetString(raw);
                    var blob = reader.GetBlobReader(constant.Value);
                    var value = new ParameterDefaultValue(blob.ReadConstant(constant.TypeCode));
                    Require(blob.RemainingBytes == 0, "trailing parameter constant bytes");
                    var type = signature.Parameters[parameter.SequenceNumber - 1];
                    Require(!type.IsByReference && !type.IsPointer && (value.Value is null
                        ? type.Primitive == PrimitiveType.String || type.TypeToken != 0 || type.Element is not null || type.Function is not null || type.FunctionReturn is not null
                        : type.Primitive?.ToString() == value.Kind), "parameter default type mismatch");
                    parameterDefaults.Add(parameter.SequenceNumber - 1, value);
                    parameterConstantCount++;
                }
                previousSequence = parameter.SequenceNumber;
                string parameterName = Text(parameter.Name);
                Require(parameter.SequenceNumber != 0 || parameterName.Length == 0, "return parameter cannot have a name");
                if (parameterName.Length != 0) parameterNames.Add(parameter.SequenceNumber - 1, parameterName);
                if (nullableParameters.TryGetValue(p, out var annotation)) annotations.Add(parameter.SequenceNumber - 1, annotation);
            }
            signature = signature with { OutParameters = outParameters.ToArray() };
            var arrayParameters = m.GetParameters().Where(parameterArrays.Contains).ToArray();
            Require(arrayParameters.Length <= 1, "duplicate parameter-array parameter");
            int? parameterArray = null;
            if (arrayParameters.Length == 1)
            {
                int index = reader.GetParameter(arrayParameters[0]).SequenceNumber - 1;
                Require(index >= 0 && index == signature.Parameters.Length - 1 &&
                    signature.Parameters[index].Element is not null &&
                    !signature.Parameters[index].IsByReference && !signature.Parameters[index].IsPointer,
                    "parameter-array requires final by-value vector");
                parameterArray = index;
            }
            if (dependentSignatures.TryGetValue(token, out var dependent))
            {
                Require(!constructor && !initializer && !internalCall && m.GetParameters().Count == 0 && (dependent.Boxed == 0) == abstractMethod,
                    "dependent method requires unannotated abstract declaration or boxed implementation");
                var expression = reader.GetBlobReader(reader.GetTypeSpecification(MetadataTokens.TypeSpecificationHandle((int)(dependent.Type & 0xffffff))).Signature);
                var function = Type(ref expression, false, typeArity: owner == 0 ? 0 : types[(int)(owner & 0xffffff) - 2].Arity, methodArity: signature.GenericNames?.Length ?? 0);
                bool constrained = function.TypeParameter is { } ti && owner != 0 && types[(int)(owner & 0xffffff) - 2].NativeSpecialConstraints?.GetValueOrDefault(ti) == TypeParameterConstraints.FunctionType ||
                    function.MethodParameter is { } mi && methodCategories.GetValueOrDefault(h)?.GetValueOrDefault(mi) == TypeParameterConstraints.FunctionType;
                Require(expression.RemainingBytes == 0 && constrained, "dependent signature requires function-constrained parameter");
                NativeSignatureTypeRow? boxed = null;
                if (dependent.Boxed == 0)
                    Require(signature.Result.Primitive == PrimitiveType.Void && signature.Parameters.Length == 0, "abstract dependent transport requires void/no parameters");
                else
                {
                    boxed = signature.Result;
                    bool objectType = types.Any(t => t.Token == boxed.TypeToken && t.Namespace == "System" && t.Name == "Object") ||
                        typeReferences.Any(t => t.Token == boxed.TypeToken && t.Namespace == "System" && t.Name == "Object");
                    Require(objectType && signature.Parameters.Length == 1 && signature.Parameters[0].Element == boxed && !signature.Parameters[0].IsByReference && !signature.Parameters[0].IsPointer,
                        "dependent implementation requires Object(Object[]) transport");
                }
                signature = signature with { FunctionType = function, InteropObjectType = boxed };
            }
            return new MethodRow(token, owner, name, (ushort)m.Attributes, (ushort)m.ImplAttributes, signature.GenericNames?.Length ?? 0, [], false, outParameters.ToArray(), signature, namespaces.GetValueOrDefault(token, ""), ParameterArrayIndex: parameterArray, ParameterNames: parameterNames, ParameterDefaults: parameterDefaults, NullableAnnotations: annotations, ExceptionRegions: exceptionRegions, SpecialConstraints: methodCategories.GetValueOrDefault(h), InterfaceConstraints: methodBounds.GetValueOrDefault(h)?.ToArray(), StructuralConstraints: methodStructuralBounds.GetValueOrDefault(h)?.ToArray());
        }).ToArray();
        Require(reader.GetTableRowCount(TableIndex.Constant) == constants.Count + nominalConstants + parameterConstantCount, "orphan or unsupported constant row");
        Require(reader.GetTableRowCount(TableIndex.MethodSpec) <= 4096, "MethodSpec limit");
        var seenMethodSpecs = new HashSet<(EntityHandle, string)>();
        for (int i = 1; i <= reader.GetTableRowCount(TableIndex.MethodSpec); i++)
        {
            var spec = reader.GetMethodSpecification(MetadataTokens.MethodSpecificationHandle(i));
            int row = MetadataTokens.GetRowNumber(spec.Method);
            Require(row > 0 && (spec.Method.Kind == HandleKind.MethodDefinition && row <= rows.Length ||
                spec.Method.Kind == HandleKind.MemberReference && row <= reader.MemberReferences.Count), "invalid MethodSpec method");
            int arity = spec.Method.Kind == HandleKind.MethodDefinition ? rows[row - 1].Arity :
                ImportedMethodNames(reader.GetMemberReference((MemberReferenceHandle)spec.Method).Signature, true).Length;
            Require(arity > 0 && seenMethodSpecs.Add((spec.Method, Convert.ToHexString(reader.GetBlobBytes(spec.Signature)))), "invalid/duplicate generic method instantiation");
            var blob = reader.GetBlobReader(spec.Signature);
            Require(blob.ReadByte() == 0x0a && Compressed(ref blob) == arity, "MethodSpec arity mismatch");
            for (int j = 0; j < arity; j++) _ = Type(ref blob, false, typeArity: 32, methodArity: 32);
            Require(blob.RemainingBytes == 0, "trailing MethodSpec bytes");
        }
        Require(parameterOwners.Count == reader.GetTableRowCount(TableIndex.Param), "orphan Param rows");
        var properties = new List<PropertyRow>();
        var propertyOwners = new HashSet<PropertyDefinitionHandle>();
        var accessorOwners = new HashSet<MethodDefinitionHandle>();
        int semantics = 0, maps = 0;
        foreach (var owner in reader.TypeDefinitions)
        {
            var ownedProperties = reader.GetTypeDefinition(owner).GetProperties();
            if (ownedProperties.Count == 0) continue;
            maps++;
            Require(MetadataTokens.GetRowNumber(owner) > 1 && ownedProperties.Count <= 256, "invalid property owner/count");
            bool contract = ((uint)reader.GetTypeDefinition(owner).Attributes & 0x20) != 0;
            int propertyArity = genericNames.GetValueOrDefault(owner)?.Count ?? 0;
            foreach (var handle in ownedProperties)
            {
                var property = reader.GetPropertyDefinition(handle);
                var accessors = property.GetAccessors();
                Require(propertyOwners.Add(handle) && property.Attributes == 0 && accessors.Others.Length == 0 &&
                    (!accessors.Getter.IsNil || !accessors.Setter.IsNil), "unsupported property flags/accessors");
                string name = Text(property.Name);
                Require(!string.IsNullOrWhiteSpace(name) && !name.Any(char.IsControl), "invalid property name");
                var blob = reader.GetBlobReader(property.Signature);
                byte header = blob.ReadByte();
                Require(header is 0x08 or 0x28, "requires PROPERTY signature");
                int propertyCount = Compressed(ref blob);
                Require(propertyCount <= 256, "property parameter limit");
                var value = Type(ref blob, false, allowSelf: contract, typeArity: propertyArity);
                var parameters = new NativeSignatureTypeRow[propertyCount];
                for (int i = 0; i < propertyCount; i++) parameters[i] = Type(ref blob, false, allowSelf: contract, typeArity: propertyArity);
                Require(blob.RemainingBytes == 0, "trailing property signature");
                foreach (var accessor in new[] { accessors.Getter, accessors.Setter }.Where(h => !h.IsNil))
                {
                    Require(accessorOwners.Add(accessor) && reader.GetMethodDefinition(accessor).GetDeclaringType() == owner &&
                        (((uint)reader.GetMethodDefinition(accessor).Attributes & 0x10) == 0) == (header == 0x28) &&
                        Text(reader.GetMethodDefinition(accessor).Name) != ".ctor", "invalid property accessor ownership/staticness");
                    semantics++;
                }
                properties.Add(new((uint)MetadataTokens.GetToken(handle), (uint)MetadataTokens.GetToken(owner), name, 0,
                    reader.GetBlobBytes(property.Signature), accessors.Getter.IsNil ? 0 : (uint)MetadataTokens.GetToken(accessors.Getter),
                    accessors.Setter.IsNil ? 0 : (uint)MetadataTokens.GetToken(accessors.Setter), [], value, parameters, IsInitOnly: !accessors.Setter.IsNil && initSignatures.Contains(reader.GetMethodDefinition(accessors.Setter).Signature)));
            }
        }
        var initSetterTokens = properties.Where(p => p.IsInitOnly).Select(p => p.Setter).ToHashSet();
        foreach (var handle in reader.MethodDefinitions)
            Require(!initSignatures.Contains(reader.GetMethodDefinition(handle).Signature) || initSetterTokens.Contains((uint)MetadataTokens.GetToken(handle)), "init modifier requires associated property setter");
        Require(properties.Count <= 4096 && properties.Count == reader.GetTableRowCount(TableIndex.Property) &&
            maps == reader.GetTableRowCount(TableIndex.PropertyMap) && semantics == reader.GetTableRowCount(TableIndex.MethodSemantics), "orphan property relationships");
        int memberOffset = reader.GetTableMetadataOffset(TableIndex.MemberRef), memberSize = reader.GetTableRowSize(TableIndex.MemberRef);
        var members = new List<MemberReferenceRow>();
        var dependentMemberChecks = new List<(uint Owner, string Name, bool Instance, NativeSignatureTypeRow[] Arguments, NativeMethodSignatureRow Signature)>();
        foreach (var h in reader.MemberReferences)
        {
            int index = MetadataTokens.GetRowNumber(h) - 1;
            ushort parent = U16(memberOffset + memberSize * index);
            if ((parent & 7) == 4)
            {
                int row = parent >> 3;
                Require(row > 0 && row <= specifications.Count, "invalid MemberRef TypeSpec owner");
                var ownerBlob = reader.GetBlobReader(reader.GetTypeSpecification(MetadataTokens.TypeSpecificationHandle(row)).Signature);
                _ = Type(ref ownerBlob, false, typeArity: 32, methodArity: 32); // Executable member owners cannot bind Self.
                if (specifications[row - 1].TupleElements is { } tupleElements)
                {
                    var field = reader.GetMemberReference(h);
                    var tupleFieldName = Text(field.Name);
                    if (tupleFieldName == ".ctor")
                    {
                        var tupleSignature = reader.GetBlobReader(reader.GetTypeSpecification(MetadataTokens.TypeSpecificationHandle(row)).Signature);
                        tupleSignature.ReadByte();
                        int tupleArity = Compressed(ref tupleSignature);
                        var expected = new BlobBuilder();
                        expected.WriteByte(0x20); expected.WriteCompressedInteger(tupleArity); expected.WriteByte(1);
                        var tupleOwnerBytes = reader.GetBlobBytes(reader.GetTypeSpecification(MetadataTokens.TypeSpecificationHandle(row)).Signature);
                        for (int element = 0; element < tupleArity; element++)
                        {
                            tupleSignature.ReadBytes(Compressed(ref tupleSignature));
                            int start = tupleSignature.Offset;
                            _ = Type(ref tupleSignature, false, typeArity: 32);
                            expected.WriteBytes(tupleOwnerBytes.Skip(start).Take(tupleSignature.Offset - start).ToArray());
                        }
                        var tupleConstructorBytes = reader.GetBlobBytes(field.Signature);
                        Require(tupleConstructorBytes.SequenceEqual(expected.ToArray()) && !namespaces.ContainsKey((uint)MetadataTokens.GetToken(h)),
                            "tuple constructor signature mismatch");
                        members.Add(new((uint)MetadataTokens.GetToken(h), 0x1b000000u + (uint)row, tupleFieldName, tupleConstructorBytes));
                        continue;
                    }
                    int tuplePosition = 0;
                    Require(tupleFieldName.StartsWith("Item", StringComparison.Ordinal) &&
                        int.TryParse(tupleFieldName.AsSpan(4), out tuplePosition) && tuplePosition > 0 &&
                        tuplePosition <= tupleElements.Length && tupleFieldName == $"Item{tuplePosition}",
                        "invalid tuple field position");
                    var tupleBlob = reader.GetBlobReader(reader.GetTypeSpecification(MetadataTokens.TypeSpecificationHandle(row)).Signature);
                    tupleBlob.ReadByte();
                    Compressed(ref tupleBlob);
                    byte[] elementBytes = [];
                    for (int element = 0; element < tuplePosition; element++)
                    {
                        tupleBlob.ReadBytes(Compressed(ref tupleBlob));
                        int start = tupleBlob.Offset;
                        _ = Type(ref tupleBlob, false, typeArity: 32);
                        if (element == tuplePosition - 1)
                            elementBytes = reader.GetBlobBytes(reader.GetTypeSpecification(MetadataTokens.TypeSpecificationHandle(row)).Signature)
                                .Skip(start).Take(tupleBlob.Offset - start).ToArray();
                    }
                    var tupleFieldBytes = reader.GetBlobBytes(field.Signature);
                    Require(tupleFieldBytes.SequenceEqual(new byte[] { 6 }.Concat(elementBytes)) &&
                        !namespaces.ContainsKey((uint)MetadataTokens.GetToken(h)), "tuple field signature mismatch");
                    members.Add(new((uint)MetadataTokens.GetToken(h), 0x1b000000u + (uint)row, tupleFieldName, tupleFieldBytes));
                    continue;
                }
                if (specifications[row - 1] is { Arguments: not null } construction)
                {
                    var member = reader.GetMemberReference(h);
                    var memberBytes = reader.GetBlobBytes(member.Signature);
                    Require(memberBytes.Length != 0, "empty constructed member signature");
                    if (construction.TypeToken >> 24 == 1)
                    {
                        if (memberBytes[0] == 6)
                        {
                            Require(!namespaces.ContainsKey((uint)MetadataTokens.GetToken(h)), "field cannot own namespace relationship");
                            var fieldSignature = reader.GetBlobReader(member.Signature);
                            fieldSignature.ReadByte();
                            _ = Type(ref fieldSignature, false, typeArity: ReferenceArity(typeReferences[(int)(construction.TypeToken & 0xffffff) - 1].Name));
                            Require(fieldSignature.RemainingBytes == 0 && Text(member.Name).Length != 0, "invalid imported field signature/name");
                            members.Add(new((uint)MetadataTokens.GetToken(h), 0x1b000000u + (uint)row, Text(member.Name), memberBytes));
                            continue;
                        }
                        Require(memberBytes[0] is 0 or 0x10 or 0x20 or 0x30 && !namespaces.ContainsKey((uint)MetadataTokens.GetToken(h)), "unsupported imported constructed member");
                        var reference = typeReferences[(int)(construction.TypeToken & 0xffffff) - 1];
                        var signatureRow = Signature(member.Signature, (memberBytes[0] & 0x20) != 0, typeArity: ReferenceArity(reference.Name), allowInit: true, methodNames: ImportedMethodNames(member.Signature, true));
                        members.Add(new((uint)MetadataTokens.GetToken(h), 0x1b000000u + (uint)row, Text(member.Name), memberBytes, NativeSignature: signatureRow));
                        continue;
                    }
                    if (memberBytes[0] is 0 or 0x10 or 0x20 or 0x30)
                    {
                        var definition = types[(int)(construction.TypeToken & 0xffffff) - 2];
                        var memberName = Text(member.Name);
                        Require(!namespaces.ContainsKey((uint)MetadataTokens.GetToken(h)), "nominal method cannot own namespace relationship");
                        var signatureRow = Signature(member.Signature, (memberBytes[0] & 0x20) != 0, typeArity: definition.Arity, allowInit: true, methodNames: ImportedMethodNames(member.Signature, true));
                        var candidates = reader.GetTypeDefinition(MetadataTokens.TypeDefinitionHandle((int)(construction.TypeToken & 0xffffff))).GetMethods()
                            .Where(m => !dependentSignatures.ContainsKey((uint)MetadataTokens.GetToken(m)))
                            .Select(reader.GetMethodDefinition).Where(m => Text(m.Name) == memberName && reader.GetBlobBytes(m.Signature).SequenceEqual(memberBytes)).ToArray();
                        if (candidates.Length == 0 && rows.Any(m => m.DeclaringToken == construction.TypeToken && m.Name == memberName && m.NativeSignature?.FunctionType is not null))
                            dependentMemberChecks.Add((construction.TypeToken, memberName, (memberBytes[0] & 0x20) != 0, construction.Arguments!, signatureRow));
                        else Require(candidates.Length == 1, "constructed method definition/signature mismatch");
                        members.Add(new((uint)MetadataTokens.GetToken(h), 0x1b000000u + (uint)row, memberName, memberBytes, NativeSignature: signatureRow));
                        continue;
                    }
                    var field = reader.GetMemberReference(h);
                    var fieldName = Text(field.Name);
                    var signature = reader.GetBlobReader(field.Signature);
                    Require(signature.ReadByte() == 6 && !namespaces.ContainsKey((uint)MetadataTokens.GetToken(h)), "constructed field requires FIELD signature");
                    var owner = types[(int)(construction.TypeToken & 0xffffff) - 2];
                    _ = Type(ref signature, false, typeArity: owner.Arity);
                    Require(signature.RemainingBytes == 0, "trailing field signature");
                    var matches = reader.GetTypeDefinition(MetadataTokens.TypeDefinitionHandle((int)(construction.TypeToken & 0xffffff))).GetFields()
                        .Select(reader.GetFieldDefinition).Where(f => Text(f.Name) == fieldName && (f.Attributes & System.Reflection.FieldAttributes.Literal) == 0 &&
                            reader.GetBlobBytes(f.Signature).SequenceEqual(reader.GetBlobBytes(field.Signature))).ToArray();
                    Require(matches.Length == 1, "constructed field definition/signature mismatch");
                    members.Add(new((uint)MetadataTokens.GetToken(h), 0x1b000000u + (uint)row, fieldName, reader.GetBlobBytes(field.Signature)));
                    continue;
                }
                Require(row > 0 && row <= specifications.Count && specifications[row - 1].Function is not null, "callable member requires function TypeSpec");
                var callable = reader.GetMemberReference(h);
                var name = Text(callable.Name);
                var bytes = reader.GetBlobBytes(callable.Signature);
                var ownerBytes = reader.GetBlobBytes(reader.GetTypeSpecification(MetadataTokens.TypeSpecificationHandle(row)).Signature);
                Require(name == ".ctor" ? bytes.SequenceEqual(new byte[] { 0x20, 2, 1, 0x1c, 0x18 }) :
                    name == "Invoke" && bytes.SequenceEqual(new byte[] { 0x20 }.Concat(ownerBytes.Skip(2))), "invalid callable member signature");
                Require(!namespaces.ContainsKey((uint)MetadataTokens.GetToken(h)), "callable member cannot own namespace relationship");
                members.Add(new((uint)MetadataTokens.GetToken(h), 0x1b000000u + (uint)row, name, bytes,
                    NativeSignature: name == "Invoke" ? specifications[row - 1].Function : null));
                continue;
            }
            if ((parent & 7) == 1)
            {
                var reference = typeReferences.SingleOrDefault(r => r.Token == 0x01000000u + (uint)(parent >> 3));
                var constructor = reader.GetMemberReference(h);
                var signature = reader.GetBlobBytes(constructor.Signature);
                if (signature.Length != 0 && signature[0] == 6)
                {
                    Require(reference is not null && !namespaces.ContainsKey((uint)MetadataTokens.GetToken(h)) && Text(constructor.Name).Length != 0,
                        "invalid imported field owner/name");
                    var fieldSignature = reader.GetBlobReader(constructor.Signature);
                    fieldSignature.ReadByte();
                    _ = Type(ref fieldSignature, false);
                    Require(fieldSignature.RemainingBytes == 0, "trailing imported field signature");
                    members.Add(new((uint)MetadataTokens.GetToken(h), reference!.Token, Text(constructor.Name), signature));
                    continue;
                }
                if (attributeConstructors.Contains(h))
                {
                    Require(reference is not null && !namespaces.ContainsKey((uint)MetadataTokens.GetToken(h)), "invalid attribute constructor owner");
                    members.Add(new((uint)MetadataTokens.GetToken(h), reference!.Token, ".ctor", signature));
                    continue;
                }
                if (signature.Length != 0 && signature[0] is 0 or 0x10 or 0x20 or 0x30 && !(reference is { Namespace: "System", Name: "Object" or "Attribute" } && Text(constructor.Name) == ".ctor"))
                {
                    Require(reference is not null && !namespaces.ContainsKey((uint)MetadataTokens.GetToken(h)) &&
                        Text(constructor.Name).Length != 0 && (!Text(constructor.Name).Contains('.') || Text(constructor.Name) == ".ctor"), "invalid nominal member");
                    var nominalSignature = Signature(constructor.Signature, (signature[0] & 0x20) != 0, allowInit: true, methodNames: ImportedMethodNames(constructor.Signature, true));
                    if (Text(constructor.Name) == ".ctor")
                    {
                        var constructorSignature = reader.GetBlobReader(constructor.Signature);
                        Require(constructorSignature.ReadByte() == 0x20, "constructor must be instance and return void");
                        Compressed(ref constructorSignature);
                        Require(constructorSignature.ReadByte() == 1, "constructor must be instance and return void");
                    }
                    members.Add(new((uint)MetadataTokens.GetToken(h), reference!.Token, Text(constructor.Name), signature,
                        NativeSignature: nominalSignature));
                    continue;
                }
                Require(reference is { Namespace: "System", Name: "Object" or "Attribute" } && Text(constructor.Name) == ".ctor" &&
                    signature.SequenceEqual(new byte[] { 0x20, 0, 1 }) && !namespaces.ContainsKey((uint)MetadataTokens.GetToken(h)),
                    "only core Object/Attribute constructor MemberRef admitted");
                members.Add(new((uint)MetadataTokens.GetToken(h), reference!.Token, ".ctor", signature, NativeSignature: Signature(constructor.Signature, true)));
                continue;
            }
            Require((parent & 7) == 5 && (parent >> 3) > 0 && (parent >> 3) <= references.Length, "invalid function import assembly");
            var m = reader.GetMemberReference(h);
            Require(Text(m.Name).Length != 0 && !Text(m.Name).Contains('.'), "invalid imported function name");
            members.Add(new((uint)MetadataTokens.GetToken(h), 0x23000000u + (uint)(parent >> 3), Text(m.Name), reader.GetBlobBytes(m.Signature),
                namespaces.GetValueOrDefault((uint)MetadataTokens.GetToken(h), ""), Signature(m.Signature, methodNames: ImportedMethodNames(m.Signature))));
        }
        uint entry = (uint)pe.PEHeaders.CorHeader!.EntryPointTokenOrRelativeVirtualAddress;
        Require(entry == 0 || rows.Any(r => r.Token == entry && r.DeclaringToken == 0 && r.NativeSignature!.Parameters.Length == 0 &&
            r.NativeSignature.Result.Primitive is PrimitiveType.Int32 or PrimitiveType.Void), "invalid entry token/signature");
        if (arrayBackingToken != 0)
        {
            var backing = reader.GetTypeDefinition(MetadataTokens.TypeDefinitionHandle((int)(arrayBackingToken & 0xffffff)));
            var storage = backing.GetFields().ToArray();
            var backingRow = types.Single(t => t.Token == arrayBackingToken);
            Require(!backingRow.IsValueType && backingRow.NativePrimitive is null &&
                backingRow.MemoryView is null, "array backing must be an ordinary class");
            if (!backing.BaseType.IsNil)
            {
                string baseName, baseNamespace;
                if (backing.BaseType.Kind == HandleKind.TypeDefinition)
                {
                    var parent = reader.GetTypeDefinition((TypeDefinitionHandle)backing.BaseType);
                    baseName = Text(parent.Name); baseNamespace = Text(parent.Namespace);
                }
                else if (backing.BaseType.Kind == HandleKind.TypeReference)
                {
                    var parent = reader.GetTypeReference((TypeReferenceHandle)backing.BaseType);
                    baseName = Text(parent.Name); baseNamespace = Text(parent.Namespace);
                }
                else throw new InvalidDataException("array backing requires Object base");
                Require(baseName == "Object" && baseNamespace == "System", "array backing requires Object base");
            }
            Require(((uint)backing.Attributes & 0xa0) == 0 && backing.GetDeclaringType().IsNil &&
                backing.GetGenericParameters().Count == 1 && storage.Length == 1,
                "invalid array backing declaration");
            var parameter = reader.GetGenericParameter(backing.GetGenericParameters().Single());
            Require(parameter.Attributes == 0 && parameter.GetConstraints().Count == 0 &&
                reader.GetFieldDefinition(storage[0]).Attributes == System.Reflection.FieldAttributes.Private &&
                reader.GetBlobBytes(reader.GetFieldDefinition(storage[0]).Signature).SequenceEqual(new byte[] { 6, 0x1d, 0x13, 0 }),
                "invalid array backing storage");
        }
        var result = new AssemblyDefinition(identity, Text(reader.GetModuleDefinition().Name), reader.GetGuid(reader.GetModuleDefinition().Mvid),
            types, fields, properties, rows, members, references, typeReferences, null, owned, entry) { IsNative = true, IsExtendedCli = true };
        NativeSignatureTypeRow Project(NativeSignatureTypeRow type, NativeSignatureTypeRow[] arguments)
        {
            if (type.TypeParameter is { } index)
            {
                Require(index < arguments.Length, "MethodImpl type argument scope mismatch");
                return arguments[index];
            }
            NativeSignatureTypeRow P(NativeSignatureTypeRow t) => Project(t, arguments);
            return type with {
                Element = type.Element is { } element ? P(element) : null,
                Arguments = type.Arguments?.Select(P).ToArray(),
                FunctionReturn = type.FunctionReturn is { } operand ? P(operand) : null,
                Constituents = type.Constituents?.Select(P).ToArray(),
                TupleElements = type.TupleElements?.Select(P).ToArray(),
                Function = type.Function is { } function ? function with {
                    Result = P(function.Result), Parameters = function.Parameters.Select(P).ToArray(),
                    FunctionType = function.FunctionType is { } shape ? P(shape) : null,
                    InteropObjectType = function.InteropObjectType is { } boxed ? P(boxed) : null
                } : null
            };
        }
        foreach (var check in dependentMemberChecks)
        {
            var requested = check.Signature.Materialize(result.MainModule);
            var matches = rows.Where(m => m.DeclaringToken == check.Owner && m.Name == check.Name &&
                ((m.Attributes & 0x10) == 0) == check.Instance && m.NativeSignature?.FunctionType is not null)
                .Count(m => Project(m.NativeSignature!.FunctionType!, check.Arguments).Materialize(result.MainModule).FunctionSignature is { } shape &&
                    shape.Signature.Matches(requested));
            Require(matches == 1, "constructed dependent method definition/signature mismatch");
        }

        bool Implements(TypeDefinitionHandle owner, SignatureType contract, bool deferExternalAncestry = false)
        {
            var pending = new Stack<NativeSignatureTypeRow>();
            bool unresolvedAncestry = false;
            var seen = new HashSet<SignatureType>();
            int arity = reader.GetTypeDefinition(owner).GetGenericParameters().Count;
            pending.Push(new(null, (uint)MetadataTokens.GetToken(owner), Arguments: arity == 0 ? null :
                Enumerable.Range(0, arity).Select(i => new NativeSignatureTypeRow(null, 0, TypeParameter: i)).ToArray()));
            while (pending.TryPop(out var current))
            {
                if (!seen.Add(current.Materialize(result.MainModule))) continue;
                Require(seen.Count <= 4096, "MethodImpl interface closure limit");
                if (current.TypeToken >> 24 != 2)
                {
                    unresolvedAncestry |= current.TypeToken >> 24 == 1;
                    continue;
                }
                var definition = types[(int)(current.TypeToken & 0xffffff) - 2];
                foreach (var edge in definition.NativeInterfaces!)
                {
                    var target = Project(edge, current.Arguments ?? []);
                    if (target.Materialize(result.MainModule) == contract) return true;
                    pending.Push(target);
                }
                if (definition.BaseTypeToken >> 24 == 2)
                    pending.Push(new(null, definition.BaseTypeToken));
            }
            return deferExternalAncestry && unresolvedAncestry;
        }
        var resolvedSlots = new HashSet<(TypeDefinitionHandle, SignatureType, MethodDefinitionHandle)>();
        var loadedMappings = new Dictionary<MethodDefinitionHandle, List<ExplicitInterfaceImplementation>>();
        foreach (var mapping in explicitMappings)
        {
            var contract = reader.GetMethodDefinition(mapping.Declaration);
            var ownerSignature = mapping.ContractOwner.Materialize(result.MainModule);
            var declarationRow = rows.Single(r => r.Token == (uint)MetadataTokens.GetToken(mapping.Declaration));
            var bodyRow = rows.Single(r => r.Token == (uint)MetadataTokens.GetToken(mapping.Body));
            var signature = declarationRow.NativeSignature!;
            var projected = signature with {
                Result = Project(signature.Result, mapping.ContractOwner.Arguments ?? []),
                Parameters = signature.Parameters.Select(t => Project(t, mapping.ContractOwner.Arguments ?? [])).ToArray()
            };
            var expected = projected.Materialize(result.MainModule);
            var actual = bodyRow.NativeSignature!.Materialize(result.MainModule);
            Require(Implements(mapping.Owner, ownerSignature) && resolvedSlots.Add((mapping.Owner, ownerSignature, mapping.Declaration)) &&
                actual.ReturnType == expected.ReturnType && actual.NoResult == expected.NoResult &&
                actual.ParameterTypes.SequenceEqual(expected.ParameterTypes) && actual.OutParameters.SequenceEqual(expected.OutParameters),
                "invalid explicit interface signature or owner");
            var contractType = result.MainModule.GetTypeDefinition((uint)MetadataTokens.GetToken(contract.GetDeclaringType()))!;
            if (!loadedMappings.TryGetValue(mapping.Body, out var mappings)) loadedMappings.Add(mapping.Body, mappings = []);
            mappings.Add(new ExplicitInterfaceImplementation(new InterfaceImplementation(contractType.ToReference(),
                (mapping.ContractOwner.Arguments ?? []).Select(t => t.Materialize(result.MainModule))), Text(contract.Name)));
        }
        var externalSlots = new HashSet<(TypeDefinitionHandle, SignatureType, string)>();
        foreach (var mapping in externalMappings)
        {
            var member = members.Single(m => m.Token == (uint)MetadataTokens.GetToken(mapping.Declaration));
            var signature = member.NativeSignature ?? throw new InvalidDataException("MethodImpl requires a method signature");
            Require(member.Signature[0] == 0x20 && (signature.GenericNames?.Length ?? 0) == 0,
                "external MethodImpl requires a nongeneric instance declaration");
            var ownerSignature = mapping.ContractOwner.Materialize(result.MainModule);
            var projected = signature with {
                Result = Project(signature.Result, mapping.ContractOwner.Arguments ?? []),
                Parameters = signature.Parameters.Select(t => Project(t, mapping.ContractOwner.Arguments ?? [])).ToArray()
            };
            var expected = projected.Materialize(result.MainModule);
            var actual = rows.Single(r => r.Token == (uint)MetadataTokens.GetToken(mapping.Body)).NativeSignature!.Materialize(result.MainModule);
            Require(Implements(mapping.Owner, ownerSignature, deferExternalAncestry: true) && externalSlots.Add((mapping.Owner, ownerSignature, member.Name + Convert.ToHexString(member.Signature))) &&
                actual.ReturnType == expected.ReturnType && actual.NoResult == expected.NoResult &&
                actual.ParameterTypes.SequenceEqual(expected.ParameterTypes) && actual.OutParameters.SequenceEqual(expected.OutParameters),
                "invalid external explicit interface signature or owner");
            var reference = new NativeSignatureTypeRow(null, mapping.ContractOwner.TypeToken).Materialize(result.MainModule).ReferencedType!;
            if (!loadedMappings.TryGetValue(mapping.Body, out var mappings)) loadedMappings.Add(mapping.Body, mappings = []);
            mappings.Add(new ExplicitInterfaceImplementation(new InterfaceImplementation(reference,
                (mapping.ContractOwner.Arguments ?? []).Select(t => t.Materialize(result.MainModule))), member.Name));
        }
        foreach (var mapping in loadedMappings)
            result.MainModule.GetMethodDefinition((uint)MetadataTokens.GetToken(mapping.Key))!.SetLoadedExplicitInterfaces(mapping.Value);
        foreach (var owner in result.MainModule.Types)
        {
            var signatures = new List<(string Name, IReadOnlyList<SignatureType> Parameters)>();
            foreach (var property in owner.Properties)
            {
                Require(property.TryGetSignature(out var value, out var parameters, out _), "invalid property signature");
                Require(!signatures.Any(p => p.Name == property.Name && p.Parameters.SequenceEqual(parameters)), "duplicate property signature");
                signatures.Add((property.Name, parameters));
                foreach (var accessor in new[] { property.GetMethod, property.SetMethod }.OfType<MethodDefinition>())
                {
                    bool setter = ReferenceEquals(accessor, property.SetMethod);
                    Require(accessor.TryGetSignature(out var signature) &&
                        signature!.ReturnType == (setter ? (SignatureType)PrimitiveType.Void : value) &&
                        signature.ParameterTypes.SequenceEqual(setter ? parameters.Append(value!) : parameters), "property/accessor signature mismatch");
                }
            }
        }
        int attributeBytes = 0;
        var attributes = reader.CustomAttributes.Where(h => reader.GetCustomAttribute(h).Parent.Kind != HandleKind.Parameter || ordinaryParameterAttributes.Contains(h)).Select(h =>
        {
            var attribute = reader.GetCustomAttribute(h);
            var constructorSignature = attribute.Constructor.Kind == HandleKind.MethodDefinition
                ? reader.GetMethodDefinition((MethodDefinitionHandle)attribute.Constructor).Signature
                : reader.GetMemberReference((MemberReferenceHandle)attribute.Constructor).Signature;
            attributeBytes = checked(attributeBytes + reader.GetBlobReader(attribute.Value).Length + reader.GetBlobReader(constructorSignature).Length);
            Require(attributeBytes <= MetadataArtifactReader.MaxImageSize, "decoded attribute data exceeds limit");
            var value = new CustomAttributeDefinition(result.MainModule, (uint)MetadataTokens.GetToken(attribute.Constructor),
                reader.GetBlobBytes(constructorSignature), reader.GetBlobBytes(attribute.Value),
                (features & 32768) == 0 ? null : token =>
                {
                    Require(token >> 24 == 0x1b && (token & 0xffffff) > 0 && (token & 0xffffff) <= specifications.Count, "invalid structural attribute TypeSpec token");
                    return specifications[(int)(token & 0xffffff) - 1].Materialize(result.MainModule);
                });
            if (attribute.Constructor.Kind == HandleKind.MethodDefinition)
                Require(!value.AttributeType.Resolve().IsValueType, "attribute constructor requires a reference class");
            Require(value.GetArguments().All(a => a.Type.Primitive is PrimitiveType.String or PrimitiveType.Int32 or PrimitiveType.Boolean ||
                CustomAttributeArgument.IsTypeDescriptor(a.Type) && a.Value is CustomAttributeTypeValue ||
                a.Type.ReferencedType is { } enumReference && (enumReference.ResolutionScopeToken >> 24 == 0x23 || enumReference.Resolve().IsEnum)), "unsupported attribute arguments");
            _ = value.GetNamedArguments();
            return (Target: attribute.Parent.Kind, Token: (uint)MetadataTokens.GetToken(attribute.Parent), Value: value);
        }).ToArray();
        var assemblyAttributes = attributes.Where(a => a.Target == HandleKind.AssemblyDefinition).Select(a => a.Value).ToArray();
        var moduleAttributes = attributes.Where(a => a.Target == HandleKind.ModuleDefinition).Select(a => a.Value).ToArray();
        Require(assemblyAttributes.Length <= 256 && moduleAttributes.Length <= 256, "too many attributes on owner");
        foreach (var group in attributes.Where(a => a.Target == HandleKind.TypeDefinition).GroupBy(a => a.Token))
        {
            Require(group.Count() <= 256, "too many attributes on owner");
            result.MainModule.GetTypeDefinition(group.Key)!.SetLoadedAttributes(group.Select(a => a.Value).ToArray());
        }
        foreach (var group in attributes.Where(a => a.Target == HandleKind.MethodDefinition).GroupBy(a => a.Token))
        {
            Require(group.Count() <= 256, "too many attributes on owner");
            result.MainModule.GetMethodDefinition(group.Key)!.SetLoadedAttributes(group.Select(a => a.Value).ToArray());
        }
        foreach (var group in attributes.Where(a => a.Target == HandleKind.FieldDefinition).GroupBy(a => a.Token))
        {
            Require(group.Count() <= 256, "too many attributes on field");
            result.MainModule.GetFieldDefinition(group.Key)!.SetLoadedAttributes(group.Select(a => a.Value).ToArray());
        }
        foreach (var group in attributes.Where(a => a.Target == HandleKind.PropertyDefinition).GroupBy(a => a.Token))
        {
            Require(group.Count() <= 256, "too many attributes on property");
            result.MainModule.GetPropertyDefinition(group.Key)!.SetLoadedAttributes(group.Select(a => a.Value).ToArray());
        }
        foreach (var group in attributes.Where(a => a.Target == HandleKind.GenericParameter).GroupBy(a => a.Token))
        {
            Require(group.Count() <= 256, "too many attributes on generic parameter");
            var parameter = reader.GetGenericParameter((GenericParameterHandle)MetadataTokens.EntityHandle((int)group.Key));
            var values = group.Select(a => a.Value).ToArray();
            if (parameter.Parent.Kind == HandleKind.TypeDefinition)
                result.MainModule.GetTypeDefinition((uint)MetadataTokens.GetToken(parameter.Parent))!.SetLoadedGenericParameterAttributes(parameter.Index, values);
            else
                result.MainModule.GetMethodDefinition((uint)MetadataTokens.GetToken(parameter.Parent))!.SetLoadedGenericParameterAttributes(parameter.Index, values);
        }
        foreach (var methodHandle in reader.MethodDefinitions)
            foreach (var parameterHandle in reader.GetMethodDefinition(methodHandle).GetParameters())
            {
                var values = attributes.Where(a => a.Target == HandleKind.Parameter && a.Token == (uint)MetadataTokens.GetToken(parameterHandle)).Select(a => a.Value).ToArray();
                Require(values.Length <= 256, "too many attributes on parameter");
                if (values.Length != 0)
                {
                    var owner = result.MainModule.GetMethodDefinition((uint)MetadataTokens.GetToken(methodHandle))!;
                    int sequence = reader.GetParameter(parameterHandle).SequenceNumber;
                    if (sequence == 0) owner.SetLoadedReturnAttributes(values);
                    else owner.SetLoadedParameterAttributes(sequence - 1, values);
                }
            }
        result.SetLoadedAttributes(assemblyAttributes);
        result.MainModule.SetLoadedAttributes(moduleAttributes);
        result.MainModule.SetConstants(constants);
        if (declarationModules is not null)
        {
            result.DeclaredModuleNames = declarationModules;
            Require(result.GetMembers().All(m => declarationModules.Contains(m.Namespace, StringComparer.Ordinal)), "missing declaration module owner");
        }
        foreach (var enumType in result.MainModule.Types.Where(t => t.IsEnum))
            Require(enumType.CustomAttributes.Count(enumType.IsFlagsAttribute) <= 1, "duplicate core FlagsAttribute");
        result.MainModule.SetTypeSpecifications(specifications);
        return result;
    }
}
