using Mono.Cecil;

// The nominal array factory maps directly to standard initialized vector allocation.
static class InitializedArrayBindings
{
    public const string Declarations = """
        public sealed partial class Array<T> {
            public static T[] Create(int length) => default;
        }
        """;
    public static ResultBindings.Binding? Bind(MethodReference reference, MethodDefinition definition, Func<TypeReference, string> map)
    {
        if (reference.DeclaringType.GetElementType().FullName != "System.Array`1" || reference.Name != "Create") return null;
        if (!RuntimeSignatures.IsCore(reference.DeclaringType.Scope)
            || reference.HasThis || definition.IsVirtual || reference is GenericInstanceMethod
            || reference.DeclaringType is not GenericInstanceType owner || owner.GenericArguments.Count != 1
            || definition.HasGenericParameters || definition.DeclaringType.GenericParameters.Count != 1
            || definition.ReturnType is not ArrayType { IsVector: true, ElementType: GenericParameter parameter }
            || parameter.Owner != definition.DeclaringType || parameter.Position != 0)
            throw new InvalidDataException("Unsupported initialized-array factory.");
        var signature = RuntimeSignatures.Match(reference, definition, map, allowOpenMethodParameters: true);
        var element = map(owner.GenericArguments[0]);
        if (!signature.Args.SequenceEqual(new[] { "Int32" }) || signature.Result != "arrayref<" + element + ">")
            throw new InvalidDataException("Invalid initialized-array signature.");
        return new("", signature.Args, signature.Result, Instruction: "newarr " + element);
    }
}
