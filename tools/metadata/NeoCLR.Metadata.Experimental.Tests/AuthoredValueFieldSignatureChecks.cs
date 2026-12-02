using NeoCLR.Metadata.Experimental.Model;

internal static class AuthoredValueFieldSignatureChecks
{
    internal static void Run()
    {
        RunCase(false);
        RunCase(true);
        Console.WriteLine("PASS top-level/nested nominal value field signatures, substitution, snapshots and scope/ownership rejection");
    }
    private static void RunCase(bool nested)
    {
        var core = new AssemblyIdentity("Core", new(1, 0, 0, 0));
        var dependency = new AssemblyIdentity("Provider", new(1, 0, 0, 0));
        var hash = new string('a', 64);
        var app = new AssemblyBuilder(new("Consumer", new(1, 0, 0, 0)), core);
        var holder = app.CreateTypeReference(dependency, core, hash, "Example", "Holder`1", 1);
        var outer = app.CreateTypeReference(dependency, core, hash, "Example", "Envelope");
        var payload = nested ? app.CreateNestedTypeReference(outer, "Payload`1", 1, isValueType: true)
            : app.CreateValueTypeReference(dependency, core, hash, "Example", "Payload`1", 1);
        var open = payload.MakeGenericInstance(SignatureType.TypeParameter(0));
        var field = app.CreateFieldReference(holder, "Item", open, 0);
        if (!ReferenceEquals(field, app.CreateFieldReference(holder, "Item", open, 0)))
            throw new Exception("value field reference interning lost");
        var bound = field.MakeConstructedReference(PrimitiveType.Int32);
        if (bound.FieldType.ImportedType is not { IsValueType: true } retained || retained.TypeArguments.Single() != (SignatureType)PrimitiveType.Int32)
            throw new Exception("value field substitution lost");
        var read = app.AddFunction("Read", new(bound.FieldType, [bound.DeclaringType]));
        read.LoadArgument(0); read.LoadField(bound); read.Return();
        Reject(() => app.CreateFieldReference(holder, "WrongScope", payload.MakeGenericInstance(SignatureType.TypeParameter(1)), 1));
        Reject(() => app.CreateFieldReference(holder, "MethodScope", payload.MakeGenericInstance(SignatureType.MethodParameter(0)), 1));
        var foreign = new AssemblyBuilder(new("Foreign", new(1, 0, 0, 0)), core);
        var other = foreign.CreateValueTypeReference(dependency, core, hash, "Example", "Other");
        Reject(() => app.CreateFieldReference(holder, "Foreign", other, 1));
        _ = app.WriteNativeAssembly();
        var image = app.WriteExtendedCliAssembly();
        var snapshot = AssemblyDefinition.ReadExtendedCliAssembly(image);
        if (!snapshot.WriteExtendedCliAssembly().SequenceEqual(image))
            throw new Exception("value field signature snapshot lost");
        if (nested && (!snapshot.MainModule.Functions.Single().TryGetSignature(out var signature) ||
            signature!.ReturnType.ReferencedGenericInstance?.Definition is not { } nestedReference ||
            nestedReference.Module.TypeReferences.SingleOrDefault(t => t.MetadataToken == nestedReference.ResolutionScopeToken)?.Name != "Envelope"))
            throw new Exception("nested field signature lost its declaring scope");

    }
    private static void Reject(Action action)
    {
        try { action(); } catch (ArgumentException) { return; }
        throw new Exception("invalid field contract accepted");
    }
}
