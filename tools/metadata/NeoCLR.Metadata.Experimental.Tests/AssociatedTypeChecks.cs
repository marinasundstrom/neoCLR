using System.Text;
using System.Text.Json.Nodes;
using NeoCLR.Metadata.Experimental;
using NeoCLR.Metadata.Experimental.Introspection;
using NeoCLR.Metadata.Experimental.Model;

internal static class AssociatedTypeChecks
{
    internal static void Run()
    {
        var core = new AssemblyIdentity("Core", new Version(1, 0, 0, 0));
        var graph = new AssemblyBuilder(new("Contracts", new Version(1, 0, 0, 0)), core);
        graph.AddGenericInterface("Example", "Reader", ["Witness"]).DefineAssociatedType("Error");
        graph.AddGenericInterface("Example", "Ordinary", ["__Associated_Error"]);
        var cursor = graph.AddGenericInterface("Example", "Cursor", ["ItemWitness", "ErrorWitness"]);
        cursor.DefineAssociatedType("Item");
        cursor.DefineAssociatedType("Error");
        foreach (var image in new[] { NativeModuleContainer.WriteLibraryBinary(graph), RuntimeAssemblyContainer.WriteLibraryBinary(graph) })
        {
            var snapshot = AssemblyDefinition.ReadNativeAssembly(image);
            var types = new MetadataLoadContext([snapshot]).Resolve(snapshot.Identity).GetTypes();
            if (!types.Single(t => t.Name == "Cursor`2").AssociatedTypes.SequenceEqual(
                [new AssociatedTypeDeclaration("Item", 0), new AssociatedTypeDeclaration("Error", 1)]))
                throw new Exception("Associated witness slots did not round-trip.");
            if (types.Single(t => t.Name == "Reader`1").AssociatedType != new AssociatedTypeDeclaration("Error", 0) ||
                types.Single(t => t.Name == "Ordinary`1").AssociatedType is not null)
                throw new Exception("Associated type identity was lost or inferred from a parameter name.");
        }

        var native = graph.WriteNativeAssembly();
        foreach (var invalid in new[] { """{"name":"Error","parameter":1}""", """{"name":"","parameter":0}""" })
        {
            var image = JsonNode.Parse(native)!;
            image["types"]![0]!["associated_type"] = JsonNode.Parse(invalid);
            Reject<InvalidDataException>(() => NativeAssemblyDefinition.ReadAssembly(Encoding.UTF8.GetBytes(image.ToJsonString())));
        }
        foreach (var invalid in new[] {
            """[{"name":"Item","parameter":0},{"name":"Item","parameter":1}]""",
            """[{"name":"Item","parameter":1},{"name":"Error","parameter":0}]""" })
        {
            var image = JsonNode.Parse(native)!;
            var row = image["types"]!.AsArray().Single(t => t!["associated_types"] is not null)!;
            row["associated_types"] = JsonNode.Parse(invalid);
            Reject<InvalidDataException>(() => NativeAssemblyDefinition.ReadAssembly(Encoding.UTF8.GetBytes(image.ToJsonString())));
        }
        Reject<NotSupportedException>(() => graph.Write());
        Reject<NotSupportedException>(() => graph.WriteExtendedCliAssembly());
        Reject<NotSupportedException>(() => NativeAssemblyDefinition.ReadAssembly(native).CreateReferenceAssembly(core));
        Console.WriteLine("PASS native associated type declarations");
    }

    private static void Reject<T>(Action action) where T : Exception
    {
        try { action(); }
        catch (T) { return; }
        throw new Exception($"Expected {typeof(T).Name}.");
    }
}
