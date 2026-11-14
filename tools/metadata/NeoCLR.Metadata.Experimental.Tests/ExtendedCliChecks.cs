using System.Buffers.Binary;
using System.Reflection.Metadata;
using System.Reflection.Metadata.Ecma335;
using System.Reflection.PortableExecutable;
using System.Text.Json;
using NeoCLR.Metadata.Experimental.Model;
using AssemblyDefinition = NeoCLR.Metadata.Experimental.Model.AssemblyDefinition;

internal static class ExtendedCliChecks
{
    private sealed class Resolver(AssemblyDefinition assembly) : IAssemblyResolver
    { public AssemblyDefinition? Resolve(AssemblyIdentity identity) => assembly; }
    internal static void Run(string output, bool typeSpecs = false)
    {
        Directory.CreateDirectory(output);
        var core = new AssemblyIdentity("Core", new Version(1, 0, 0, 0));
        var producer = new AssemblyBuilder(new("TupleLibrary", new Version(1, 0, 0, 0)), core);
        var pair = producer.CreateExperimentalTuple([PrimitiveType.Int32, PrimitiveType.Int32], ["left", "right"]);
        var tuple = producer.CreateExperimentalTuple([pair, PrimitiveType.Int32], ["pair", "value"]);
        var input = producer.CreateExperimentalTuple([pair, PrimitiveType.Int32], ["data", "number"]);
        var echo = producer.AddFunction("Example.Values", "Echo", new MethodSignature(tuple, [input]));
        if (typeSpecs)
        {
            echo.GetILGenerator().LoadTypeToken(input); echo.Emit(OpCode.Pop);
            echo.GetILGenerator().LoadTypeToken(input); echo.Emit(OpCode.Pop);
        }
        echo.LoadArgument(0); echo.Return();
        var other = producer.AddFunction("Other.Values", "Echo", new MethodSignature(tuple, [tuple]));
        other.LoadArgument(0); other.Return();
        var global = producer.AddFunction("Zero"); global.LoadConstant(0); global.Return();
        var library = producer.Definition.WriteExtendedCliAssembly();
        var snapshot = AssemblyDefinition.ReadAssembly(library);
        if (!AssemblyDefinition.ReadNativeAssembly(library).WriteExtendedCliAssembly().SequenceEqual(library)) throw new Exception("unified reader dispatch failed");
        var definition = snapshot.MainModule.Functions.Single(m => m.Namespace == "Example.Values");
        if (definition.Namespace != "Example.Values" || definition.DeclaringType is not null || !snapshot.Write().SequenceEqual(library) ||
            !definition.TryGetSignature(out var signature) || signature!.ReturnType.Tuple?.ElementTypes[0].Tuple?.ElementNames[1] != "right")
            throw new Exception("extended declaration shape changed");
        var consumer = new AssemblyBuilder(new("TupleConsumer", new Version(1, 0, 0, 0)), core);
        var imported = consumer.ImportExperimentalTupleReference(definition, core);
        var forward = consumer.AddFunction("Example.App", "Forward", imported.Signature);
        forward.LoadArgument(0); forward.Call(imported); forward.Return();
        Reject(() => consumer.WriteNativeAssembly());
        Reject(() => consumer.Write());
        var app = consumer.WriteExtendedCliAssembly();
        var consumerSnapshot = AssemblyDefinition.ReadExtendedCliAssembly(app);
        if (consumerSnapshot.MainModule.Functions.Single().Namespace != "Example.App") throw new Exception("namespace lost");
        var reference = consumerSnapshot.MainModule.MemberReferences.Single();
        if (reference.Namespace != "Example.Values" || reference.ParentToken != 0x23000001 ||
            reference.ResolveMethod(new Resolver(snapshot)) != definition) throw new Exception("extended import resolution lost");
        Reject(() => reference.ResolveMethod());
        Reject(() => reference.ResolveMethod(new Resolver(consumerSnapshot)));
        File.WriteAllBytes(Path.Combine(output, "tuple-library.dll"), library);
        File.WriteAllBytes(Path.Combine(output, "tuple-consumer.dll"), app);
        object Report(byte[] image)
        {
            using var pe = new PEReader(new MemoryStream(image));
            var md = pe.GetMetadataReader();
            var m = md.GetMethodDefinition(MetadataTokens.MethodDefinitionHandle(1));
            return new { MetadataOffset = pe.PEHeaders.MetadataStartOffset,
                MethodOffset = pe.PEHeaders.MetadataStartOffset + md.GetTableMetadataOffset(TableIndex.MethodDef),
                MemberOffset = pe.PEHeaders.MetadataStartOffset + md.GetTableMetadataOffset(TableIndex.MemberRef),
                SignatureOffset = pe.PEHeaders.MetadataStartOffset + md.GetHeapMetadataOffset(HeapIndex.Blob) + MetadataTokens.GetHeapOffset(m.Signature),
                AssemblyRefOffset = pe.PEHeaders.MetadataStartOffset + md.GetTableMetadataOffset(TableIndex.AssemblyRef) };
        }
        File.WriteAllText(Path.Combine(output, "tuple-report.json"), JsonSerializer.Serialize(new { Library = Report(library), Consumer = Report(app) }, new JsonSerializerOptions { WriteIndented = true }) + "\n");
        var bad = library.ToArray();
        using (var pe = new PEReader(new MemoryStream(bad))) bad[pe.PEHeaders.MetadataStartOffset + 26] = (byte)'9';
        Reject(() => AssemblyDefinition.ReadExtendedCliAssembly(bad));
        using (var pe = new PEReader(new MemoryStream(library)))
        {
            var md = pe.GetMetadataReader();
            int signatureStart = pe.PEHeaders.MetadataStartOffset + md.GetHeapMetadataOffset(HeapIndex.Blob) +
                MetadataTokens.GetHeapOffset(md.GetMethodDefinition(MetadataTokens.MethodDefinitionHandle(1)).Signature);
            foreach (var mutation in new[] { (signatureStart + 3, (byte)0x51), (signatureStart + 4, (byte)0), (signatureStart + 6, (byte)0xff) })
            {
                var altered = library.ToArray(); altered[mutation.Item1] = mutation.Item2;
                Reject(() => AssemblyDefinition.ReadExtendedCliAssembly(altered));
            }
        }
        using (var pe = new PEReader(new MemoryStream(app)))
        {
            int parent = pe.PEHeaders.MetadataStartOffset + pe.GetMetadataReader().GetTableMetadataOffset(TableIndex.MemberRef);
            var altered = app.ToArray(); altered[parent] = 5;
            Reject(() => AssemblyDefinition.ReadExtendedCliAssembly(altered));
        }
        var unsupported = new AssemblyBuilder(new("Unsupported", new Version(1, 0, 0, 0)), core);
        var f = unsupported.AddFunction("Main"); f.LoadConstant(1); f.LoadConstant(2); f.Emit(OpCode.Add); f.Return();
        Reject(() => unsupported.WriteExtendedCliAssembly());
        Console.WriteLine("PASS extended CLI writer/reader, nested named tuple, namespace function imports, immutable snapshot and fail-closed output");
    }
    private static void Reject(Action action)
    {
        try { action(); } catch (InvalidDataException) { return; }
        throw new Exception("invalid extended metadata accepted");
    }
}
