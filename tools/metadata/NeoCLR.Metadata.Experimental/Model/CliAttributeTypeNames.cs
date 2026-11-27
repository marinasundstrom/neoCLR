using System.Reflection.Metadata;

namespace NeoCLR.Metadata.Experimental.Model;

// Serialized names carry metadata scopes, not host System.Type identities.
internal static class CliAttributeTypeNames
{
    internal static bool RequiresTypeSpec(SignatureType type) =>
        type.Tuple is not null || type.Composition is not null || type.FunctionSignature is not null ||
        type.FunctionReturnOperand is not null || Children(type).Any(RequiresTypeSpec);

    private static IEnumerable<SignatureType> Children(SignatureType type) =>
        type.ArrayElement is { } array ? [array] :
        type.Tuple is { } tuple ? tuple.ElementTypes :
        type.Composition is { } composition ? composition.Constituents :
        type.FunctionSignature is { } function ? function.ParameterTypes.Append(function.ReturnType) :
        type.FunctionReturnOperand is { } result ? [result] :
        type.ByReferenceElement is { } reference ? [reference] :
        type.PointerElement is { } pointer ? [pointer] :
        type.GenericInstance is { } local ? local.TypeArguments :
        type.ImportedType is { } imported ? imported.TypeArguments :
        type.ReferencedGenericInstance is { } loaded ? loaded.TypeArguments : [];

    internal static void ValidateStructuralConstant(SignatureType type)
    {
        void Closed(SignatureType value)
        {
            if (value.IsSelf || value.TypeParameterIndex is not null || value.MethodParameterIndex is not null)
                throw new InvalidDataException("attribute type constant requires a closed signature");
            foreach (var child in Children(value)) Closed(child);
        }
        if (!RequiresTypeSpec(type)) throw new InvalidDataException("extended attribute token requires a structural type");
        Closed(type);
    }

    internal static string Escape(string name)
    {
        foreach (char c in new[] { '\\', '+', ',', '[', ']', '*', '&' })
            name = name.Replace(c.ToString(), "\\" + c);
        return name;
    }

    internal static string Scope(AssemblyIdentity identity) =>
        $"{identity.Name}, Version={identity.Version}, Culture={(identity.Culture.Length == 0 ? "neutral" : identity.Culture)}, PublicKeyToken={(identity.PublicKeyToken.Length == 0 ? "null" : identity.PublicKeyToken)}";

    internal static string DefinitionName(TypeDefinition type) => type.DeclaringType is { } parent
        ? DefinitionName(parent) + "+" + Escape(type.Name)
        : (type.Namespace.Length == 0 ? "" : type.Namespace + ".") + Escape(type.Name);

    private static (string Name, AssemblyIdentity Scope) Reference(TypeReference type)
    {
        if (type.ResolutionScopeToken >> 24 == 1)
        {
            var parent = Reference(type.Module.TypeReferences.Single(t => t.MetadataToken == type.ResolutionScopeToken));
            return (parent.Name + "+" + Escape(type.Name), parent.Scope);
        }
        if (type.MetadataToken >> 24 == 2)
            return (DefinitionName(type.Resolve()), type.Module.Assembly.Identity);
        var scope = type.ExplicitScope ?? (type.ResolutionScopeToken >> 24 == 0x23
            ? type.Module.AssemblyReferences.Single(a => a.MetadataToken == type.ResolutionScopeToken).Identity
            : type.Module.Assembly.Identity);
        return ((type.Namespace.Length == 0 ? "" : type.Namespace + ".") + Escape(type.Name), scope);
    }

    private static string ImportedName(ImportedTypeReference type) => type.DeclaringType is { } parent
        ? ImportedName(parent) + "+" + Escape(type.Name)
        : (type.Namespace.Length == 0 ? "" : type.Namespace + ".") + Escape(type.Name);

    internal static string Encode(SignatureType type, AssemblyIdentity core, Action<SignatureType>? register = null)
    {
        int nodes = 0;
        (string Name, AssemblyIdentity Scope) Build(SignatureType value, int depth)
        {
            if (depth >= 16 || ++nodes > 256) throw new InvalidDataException("attribute type-name depth/node limit");
            if (value.ArrayElement is { } element)
            {
                var item = Build(element, depth + 1);
                return (item.Name + "[]", item.Scope);
            }
            register?.Invoke(value);
            (string Name, AssemblyIdentity Scope) result;
            IReadOnlyList<SignatureType> arguments = Array.Empty<SignatureType>();
            if (value.Primitive is { } primitive) result = ("System." + primitive, core);
            else if (value.GenericInstance is { } generic)
            {
                result = (DefinitionName(generic.Definition.Definition), generic.Definition.Definition.Module.Assembly.Identity);
                arguments = generic.TypeArguments;
            }
            else if (value.ClassType is { } local) result = (DefinitionName(local.Definition), local.Definition.Module.Assembly.Identity);
            else if (value.ImportedType is { } imported)
            {
                result = (ImportedName(imported), imported.AssemblyIdentity);
                arguments = imported.TypeArguments;
            }
            else if (value.ReferencedGenericInstance is { } reference)
            {
                result = Reference(reference.Definition);
                arguments = reference.TypeArguments;
            }
            else if (value.ReferencedType is { } referenceType) result = Reference(referenceType);
            else throw new InvalidDataException("attribute type name requires nominal, primitive, constructed or vector type");
            if (arguments.Count != 0)
                result.Name += "[" + string.Join(",", arguments.Select(argument =>
                {
                    var child = Build(argument, depth + 1);
                    return "[" + child.Name + ", " + Scope(child.Scope) + "]";
                })) + "]";
            return result;
        }
        var result = Build(type, 0);
        string text = result.Name + ", " + Scope(result.Scope);
        if (System.Text.Encoding.UTF8.GetByteCount(text) > 65536) throw new InvalidDataException("attribute type name exceeds limit");
        return text;
    }

    internal static SignatureType Decode(ModuleDefinition module, string text)
    {
        if (System.Text.Encoding.UTF8.GetByteCount(text) > 65536) throw new InvalidDataException("attribute type name exceeds limit");
        TypeName parsed;
        try { parsed = TypeName.Parse(text, new TypeNameParseOptions { MaxNodes = 256 }); }
        catch (Exception error) when (error is ArgumentException or InvalidOperationException)
        { throw new InvalidDataException("invalid or excessive attribute type name", error); }
        SignatureType Convert(TypeName value, int depth)
        {
            if (depth >= 16) throw new InvalidDataException("attribute type-name depth limit");
            if (value.IsSZArray) return SignatureType.ArrayOf(Convert(value.GetElementType(), depth + 1));
            if (value.IsArray || value.IsPointer || value.IsByRef) throw new InvalidDataException("unsupported attribute type-name shape");
            string name = value.IsConstructedGenericType ? value.GetGenericTypeDefinition().FullName : value.FullName;
            string? scope = value.AssemblyName?.FullName;
            var candidates = module.Types.Where(t => t.Name != "<Module>").Select(t => t.ToReference()).Concat(module.TypeReferences)
                .Where(t => { var identity = Reference(t); return identity.Name == name && (scope is null ? identity.Scope.Equals(module.Assembly.Identity) : Scope(identity.Scope) == scope); }).ToArray();
            if (candidates.Length == 0 && !value.IsNested && scope is not null)
            {
                var identity = module.AssemblyReferences.Select(a => a.Identity).SingleOrDefault(a => Scope(a) == scope);
                if (identity is not null)
                {
                    int separator = name.LastIndexOf('.');
                    candidates = [new TypeReference(module, identity, separator < 0 ? "" : name[..separator], name[(separator + 1)..])];
                }
            }
            if (candidates.Length == 0) throw new InvalidDataException("attribute type name lacks a matching nominal metadata identity: " + text);
            var identities = candidates.Select(Reference).Distinct().ToArray();
            if (identities.Length != 1) throw new InvalidDataException("ambiguous attribute type name");
            var reference = candidates[0];
            if (!value.IsConstructedGenericType) return SignatureType.FromReference(reference);
            var arguments = value.GetGenericArguments();
            int arity = 0;
            var definitionName = value.GetGenericTypeDefinition();
            while (true)
            {
                int separator = definitionName.Name.LastIndexOf('`');
                if (separator >= 0 && int.TryParse(definitionName.Name[(separator + 1)..], out int count)) arity = checked(arity + count);
                if (!definitionName.IsNested) break;
                definitionName = definitionName.DeclaringType;
            }
            if (arguments.Length != arity) throw new InvalidDataException("attribute type generic arity mismatch");
            return SignatureType.FromConstruction(reference, arguments.Select(a => Convert(a, depth + 1)));
        }
        return Convert(parsed, 0);
    }
}
