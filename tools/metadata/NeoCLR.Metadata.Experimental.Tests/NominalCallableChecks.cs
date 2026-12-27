using NeoCLR.Metadata.Experimental;
using NeoCLR.Metadata.Experimental.Introspection;
using NeoCLR.Metadata.Experimental.Model;

internal static class NominalCallableChecks
{
    internal static void Run()
    {
        var graph = new AssemblyBuilder(new("Arithmetic", new Version(1, 0, 0, 0)), new("Core", new Version(1, 0, 0, 0)));
        var t = SignatureType.TypeParameter(0);
        var signature = SignatureType.Function(new(t, [t, t]));
        foreach (var name in new[] { "Adder", "Multiplier", "Ordinary" })
        {
            var owner = graph.AddGenericValueType("Example", name, ["T"]);
            owner.AddField("callback", signature, FieldVisibility.Private, isReadOnly: true);
            if (name != "Ordinary") owner.SetCallableSignature(signature);
        }
        foreach (var image in new[] { NativeModuleContainer.WriteLibraryBinary(graph), RuntimeAssemblyContainer.WriteLibraryBinary(graph) })
        {
            var snapshot = AssemblyDefinition.ReadNativeAssembly(image);
            var context = new MetadataLoadContext([snapshot]);
            var types = context.Resolve(snapshot.Identity).GetTypes();
            var integer = context.ResolveSignature(PrimitiveType.Int32);
            var adder = types.Single(t => t.Name == "Adder`1");
            var closed = adder.MakeGenericType(integer);
            var multiplier = types.Single(t => t.Name == "Multiplier`1").MakeGenericType(integer);
            if (adder.CallableSignature?.ReturnType != adder.GetGenericArguments().Single() ||
                closed == multiplier || closed.CallableSignature != multiplier.CallableSignature ||
                closed.CallableSignature?.ReturnType != integer ||
                !closed.CallableSignature.ParameterTypes.SequenceEqual([integer, integer]) ||
                types.Single(t => t.Name == "Ordinary`1").CallableSignature is not null)
                throw new Exception("Nominal callable metadata lost its identity or invocation contract.");
        }
        var mismatch = graph.AddGenericValueType("Example", "Mismatch", ["T"]);
        mismatch.AddField("callback", SignatureType.Function(new(t, [t])), FieldVisibility.Private);
        mismatch.SetCallableSignature(signature);
        try
        {
            graph.WriteNativeAssembly();
            throw new Exception("Mismatched invocation signature was admitted.");
        }
        catch (InvalidDataException) { }
        Console.WriteLine("PASS nominal callable metadata in NEOX and native PE");
    }
}
