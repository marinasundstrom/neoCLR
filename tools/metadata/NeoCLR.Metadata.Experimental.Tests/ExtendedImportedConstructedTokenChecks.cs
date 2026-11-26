using System.Reflection.Metadata;
using System.Reflection.Metadata.Ecma335;
using System.Reflection.PortableExecutable;
using NeoCLR.Metadata.Experimental.Model;
using AssemblyDefinition = NeoCLR.Metadata.Experimental.Model.AssemblyDefinition;

internal static class ExtendedImportedConstructedTokenChecks
{
    internal static void Run(string output)
    {
        Directory.CreateDirectory(output);
        var core = new AssemblyIdentity("System.Runtime", new(1, 0, 0, 0));
        var provider = new AssemblyBuilder(new("ConstructedTokenProvider", new(1, 0, 0, 0)), core);
        provider.AddGenericClass("Example", "Box", ["T"]);
        provider.AddGenericValueType("Example", "Cell", ["T"]);
        var providerImage = provider.WriteExtendedCliAssembly();
        var source = AssemblyDefinition.ReadExtendedCliAssembly(providerImage);
        var consumer = new AssemblyBuilder(new("ConstructedTokenConsumer", new(1, 0, 0, 0)), core);
        var handle = consumer.AddValueType("System", "RuntimeTypeHandle"); handle.SetNativePrimitive(PrimitiveType.RuntimeTypeHandle);
        consumer.AddValueType("System", "Int32").SetNativePrimitive(PrimitiveType.Int32);
        consumer.AddValueType("System", "Double").SetNativePrimitive(PrimitiveType.Double);
        var box = consumer.ImportReference(source.MainModule.Types.Single(t => t.Name == "Box`1"), core);
        var cell = consumer.ImportReference(source.MainModule.Types.Single(t => t.Name == "Cell`1"), core);
        var main = consumer.AddFunction("Main", new(PrimitiveType.Int32, []));
        foreach (var (name, type) in new[] { ("BoxInt", box.MakeGenericInstance(PrimitiveType.Int32)), ("BoxDouble", box.MakeGenericInstance(PrimitiveType.Double)), ("CellInt", cell.MakeGenericInstance(PrimitiveType.Int32)) })
        {
            var method = consumer.AddFunction(name, new(handle, []));
            method.GetILGenerator().LoadTypeToken(type); method.Return();
            main.Call(method); main.Emit(OpCode.Pop);
        }
        var forward = consumer.AddFunction("Forward", new(handle, [], ["T"]));
        forward.GetILGenerator().LoadTypeToken(box.MakeGenericInstance(SignatureType.MethodParameter(0))); forward.Return();
        var closed = consumer.AddFunction("Closed", new(handle, []));
        closed.Call(forward.MakeGenericInstance(PrimitiveType.Int32)); closed.Return();
        main.Call(closed); main.Emit(OpCode.Pop); main.LoadConstant(42); main.Return();
        var image = consumer.WriteExtendedCliAssembly();
        if (!AssemblyDefinition.ReadExtendedCliAssembly(image).WriteExtendedCliAssembly().SequenceEqual(image)) throw new Exception("constructed token snapshot changed");
        using var pe = new PEReader(new MemoryStream(image));
        var md = pe.GetMetadataReader();
        foreach (var name in new[] { "BoxInt", "BoxDouble", "CellInt", "Forward" })
        {
            var row = md.GetMethodDefinition(md.MethodDefinitions.Single(h => md.GetString(md.GetMethodDefinition(h).Name) == name));
            var code = pe.GetMethodBody(row.RelativeVirtualAddress).GetILBytes()!;
            uint token = BitConverter.ToUInt32(code, 1);
            if (code[0] != 0xd0 || token >> 24 != 0x1b) throw new Exception("constructed ldtoken requires TypeSpec");
            var bytes = md.GetBlobBytes(md.GetTypeSpecification(MetadataTokens.TypeSpecificationHandle((int)(token & 0xffffff))).Signature);
            if (name == "BoxInt")
            {
                var section = pe.PEHeaders.SectionHeaders.Single(s => row.RelativeVirtualAddress >= s.VirtualAddress && row.RelativeVirtualAddress < s.VirtualAddress + s.VirtualSize);
                int offset = section.PointerToRawData + row.RelativeVirtualAddress - section.VirtualAddress;
                int header = (image[offset] & 3) == 2 ? 1 : (image[offset + 1] >> 4) * 4;
                var bad = image.ToArray();
                BitConverter.GetBytes(0x1b00ffff).CopyTo(bad, offset + header + 1);
                File.WriteAllBytes(Path.Combine(output, "MissingTypeSpec.dll"), bad);
            }
            if (bytes[0] != 0x15 || bytes[1] != (name == "CellInt" ? 0x11 : 0x12)) throw new Exception("constructed token lost category");
        }
        File.WriteAllBytes(Path.Combine(output, "ConstructedTokenProvider.dll"), providerImage);
        File.WriteAllBytes(Path.Combine(output, "ConstructedTokenConsumer.dll"), image);
        Console.WriteLine("PASS imported constructed ldtoken categories, open forwarding and snapshot");
    }
}
