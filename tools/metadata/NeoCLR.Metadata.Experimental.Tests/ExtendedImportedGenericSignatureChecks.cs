using System.Reflection.Metadata;
using System.Reflection.Metadata.Ecma335;
using System.Reflection.PortableExecutable;
using NeoCLR.Metadata.Experimental.Model;
using NeoCLR.Metadata.Experimental.Introspection;
using AssemblyDefinition = NeoCLR.Metadata.Experimental.Model.AssemblyDefinition;

internal static class ExtendedImportedGenericSignatureChecks
{
    internal static void Run(string output)
    {
        Directory.CreateDirectory(output);
        var core = new AssemblyIdentity("System.Runtime", new(1, 0, 0, 0));
        var provider = new AssemblyBuilder(new("GenericProvider", new(1, 0, 0, 0)), core);
        provider.AddGenericClass("Example", "Box", ["T"]);
        provider.AddGenericValueType("Example", "Cell", ["T"]);
        var providerBytes = provider.WriteExtendedCliAssembly();
        var definition = AssemblyDefinition.ReadExtendedCliAssembly(providerBytes);
        var app = new AssemblyBuilder(new("GenericForward", new(1, 0, 0, 0)), core);
        foreach (var name in new[] { "Box", "Cell" })
        {
            var imported = app.ImportReference(definition.MainModule.Types.Single(t => t.Name == name + "`1"), core);
            var construction = imported.MakeGenericInstance(PrimitiveType.Int32);
            var forward = app.AddFunction(name + "Forward", new(construction, [construction]));
            forward.LoadArgument(0);
            forward.Return();
            if (name == "Box")
            {
                var main = app.AddFunction("Main", new(PrimitiveType.Int32, []));
                main.LoadDefault(construction);
                main.Call(forward);
                main.Emit(OpCode.Pop);
                main.LoadConstant(42);
                main.Return();
            }
        }
        var bytes = app.WriteExtendedCliAssembly();
        var snapshot = AssemblyDefinition.ReadExtendedCliAssembly(bytes);
        var context = new MetadataLoadContext([definition, snapshot]);
        foreach (var method in context.Resolve(snapshot.Identity).GetModules().SelectMany(m => m.GetFunctions()))
        {
            if (method.Name != "Main" && (method.ReturnType is not ConstructedTypeInfo constructed || constructed.TypeArguments.Count != 1))
                throw new Exception("imported generic signature lost construction");
        }
        using var pe = new PEReader(new MemoryStream(bytes));
        var metadata = pe.GetMetadataReader();
        var forwardHandle = metadata.MethodDefinitions.First(h => metadata.GetString(metadata.GetMethodDefinition(h).Name) == "BoxForward");
        var blob = metadata.GetMethodDefinition(forwardHandle).Signature;
        var raw = metadata.GetBlobBytes(blob);
        if (!raw.SequenceEqual(new byte[] { 0, 1, 0x15, 0x12, 5, 1, 8, 0x15, 0x12, 5, 1, 8 }))
            throw new Exception("expected ordinary TypeRef-owned GENERICINST signature");
        int offset = pe.PEHeaders.MetadataStartOffset + metadata.GetHeapMetadataOffset(HeapIndex.Blob) + MetadataTokens.GetHeapOffset(blob) + 1;
        foreach (var (name, index, value) in new[] { ("WrongArity", 5, (byte)2), ("WrongCategory", 8, (byte)0x11) })
        {
            var invalid = (byte[])bytes.Clone();
            invalid[offset + index] = value;
            try { AssemblyDefinition.ReadExtendedCliAssembly(invalid); throw new Exception("invalid imported construction accepted"); }
            catch (InvalidDataException) { }
            File.WriteAllBytes(Path.Combine(output, name + ".dll"), invalid);
        }
        if (!snapshot.WriteExtendedCliAssembly().SequenceEqual(bytes)) throw new Exception("snapshot changed bytes");
        File.WriteAllBytes(Path.Combine(output, "GenericProvider.dll"), providerBytes);
        File.WriteAllBytes(Path.Combine(output, "GenericForward.dll"), bytes);
        Console.WriteLine("PASS imported generic class/struct signatures and snapshot identity");
    }
}
