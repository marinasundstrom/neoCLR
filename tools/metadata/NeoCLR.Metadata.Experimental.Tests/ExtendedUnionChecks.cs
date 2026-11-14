using System.Reflection.Metadata;
using System.Reflection.Metadata.Ecma335;
using System.Reflection.PortableExecutable;
using System.Text.Json;
using NeoCLR.Metadata.Experimental.Model;

using AssemblyDefinition = NeoCLR.Metadata.Experimental.Model.AssemblyDefinition;

internal static class ExtendedUnionChecks
{
    internal static void Run(string output, bool typeSpecs = false)
    {
        Directory.CreateDirectory(output);
        var core = new AssemblyIdentity("Core", new Version(1, 0, 0, 0));
        var library = new AssemblyBuilder(new("UnionLibrary", new Version(1, 0, 0, 0)), core);
        var input = library.CreateExperimentalReferenceComposition(ReferenceCompositionKind.Union, PrimitiveType.Int32, PrimitiveType.Boolean);
        var result = library.CreateExperimentalReferenceComposition(ReferenceCompositionKind.Union, PrimitiveType.Boolean, PrimitiveType.Int32);
        var echo = library.AddFunction("Example.Unions", "Echo", new MethodSignature(result, [input]));
        if (typeSpecs)
        {
            echo.GetILGenerator().LoadTypeToken(input); echo.Emit(OpCode.Pop);
            echo.GetILGenerator().LoadTypeToken(input); echo.Emit(OpCode.Pop);
        }
        echo.LoadArgument(0); echo.Return();
        var producer = library.WriteExtendedCliAssembly();
        var snapshot = AssemblyDefinition.ReadAssembly(producer);
        var definition = snapshot.MainModule.Functions.Single();
        if (!definition.TryGetSignature(out var signature) || signature!.ReturnType != signature.ParameterTypes[0] ||
            signature.ReturnType.Composition?.Constituents.Count != 2) throw new Exception("union identity changed");
        var consumer = new AssemblyBuilder(new("UnionConsumer", new Version(1, 0, 0, 0)), core);
        var target = consumer.ImportExperimentalCompositionReference(definition, core);
        consumer.EnableExperimentalCompositionStorage(target);
        var forward = consumer.AddFunction("Example.App", "ForwardUnion", target.Signature);
        forward.LoadArgument(0); forward.Call(target); forward.Return();
        var app = consumer.WriteExtendedCliAssembly();
        _ = AssemblyDefinition.ReadAssembly(app);
        File.WriteAllBytes(Path.Combine(output, "union-library.dll"), producer);
        File.WriteAllBytes(Path.Combine(output, "union-consumer.dll"), app);
        using var pe = new PEReader(new MemoryStream(producer));
        var md = pe.GetMetadataReader();
        int offset = pe.PEHeaders.MetadataStartOffset + md.GetHeapMetadataOffset(HeapIndex.Blob) +
            MetadataTokens.GetHeapOffset(md.GetMethodDefinition(MetadataTokens.MethodDefinitionHandle(1)).Signature);
        File.WriteAllText(Path.Combine(output, "union-report.json"), JsonSerializer.Serialize(new { SignatureOffset = offset }) + "\n");
        foreach (var change in new[] { (offset + 4, (byte)1), (offset + 5, (byte)1) })
        {
            var bad = producer.ToArray(); bad[change.Item1] = change.Item2;
            try { AssemblyDefinition.ReadAssembly(bad); } catch (InvalidDataException) { continue; }
            throw new Exception("invalid union accepted");
        }
        Console.WriteLine("PASS extended scalar-union persistence, reordered signature identity, cross-assembly imports and invalid alternatives");
    }
}
