using System.Reflection;
using System.Reflection.Metadata;
using System.Reflection.Metadata.Ecma335;
using System.Reflection.PortableExecutable;
using NeoCLR.Metadata.Experimental.Model;
using AssemblyBuilder = NeoCLR.Metadata.Experimental.Model.AssemblyBuilder;
using AssemblyDefinition = NeoCLR.Metadata.Experimental.Model.AssemblyDefinition;

internal static class ExtendedNominalInitializationChecks
{
    internal static void Run(string output)
    {
        Directory.CreateDirectory(output);
        var graph = new AssemblyBuilder(new("NominalInitialization", new(1, 0, 0, 0)), new("System.Runtime", new(10, 0, 0, 0)));
        var cell = graph.AddValueType("Example", "Cell");
        var field = cell.AddField("Value", PrimitiveType.Int32, FieldVisibility.Public);
        var ctor = cell.AddConstructor([PrimitiveType.Int32]);
        ctor.LoadArgument(0); ctor.LoadArgument(1); ctor.StoreField(field); ctor.Return();
        var reference = graph.AddClass("Example", "Reference");
        var refCtor = reference.AddConstructor([]); refCtor.Return();
        graph.AddGenericValueType("Example", "Generic", ["T"]);
        foreach (var reset in new[] { false, true })
        {
            var main = graph.AddFunction("Example", reset ? "ResetMain" : "FreshMain", new(PrimitiveType.Int32, []));
            var local = main.DeclareLocal(cell);
            if (reset) { main.LoadConstant(42); main.NewObject(ctor); main.StoreLocal(local); }
            main.LoadLocalAddress(local); main.InitializeObject(cell);
            main.LoadLocalAddress(local); main.LoadField(field); main.Return();
        }
        foreach (var (name, type) in new (string, SignatureType)[] { ("ReferenceMain", reference), ("ObjectMain", graph.CoreObjectType) })
        {
            var main = graph.AddFunction("Example", name, new(PrimitiveType.Int32, []));
            var local = main.DeclareLocal(type);
            main.NewObject(refCtor);
            if (name == "ObjectMain") main.CastReference(graph.CoreObjectType);
            main.StoreLocal(local);
            main.LoadLocalAddress(local); main.InitializeObject(type);
            main.LoadLocal(local); main.GetILGenerator().IsNull();
            var yes = main.DefineLabel(); main.Emit(OpCode.Brtrue, yes);
            main.LoadConstant(7); main.Return();
            main.MarkLabel(yes); main.LoadConstant(0); main.Return();
        }
        var image = graph.WriteExtendedCliAssembly();
        if (!AssemblyDefinition.ReadExtendedCliAssembly(image).WriteExtendedCliAssembly().SequenceEqual(image))
            throw new Exception("nominal initialization snapshot changed");
        var cli = Assembly.Load(image);
        foreach (var name in new[] { "FreshMain", "ResetMain", "ReferenceMain", "ObjectMain" })
            if ((int)cli.ManifestModule.GetMethod(name)!.Invoke(null, null)! != 0)
                throw new Exception("CLR initialization differs: " + name);
        File.WriteAllBytes(Path.Combine(output, "NominalInitialization.dll"), image);
        using var pe = new PEReader(new MemoryStream(image));
        var md = pe.GetMetadataReader();
        var method = md.MethodDefinitions.Select(md.GetMethodDefinition).Single(m => md.GetString(m.Name) == "FreshMain");
        var il = pe.GetMethodBody(method.RelativeVirtualAddress).GetILBytes()!;
        int initialize = Enumerable.Range(0, il.Length - 1).Single(i => il[i] == 0xfe && il[i + 1] == 0x15);
        var section = pe.PEHeaders.SectionHeaders.Single(s => method.RelativeVirtualAddress >= s.VirtualAddress && method.RelativeVirtualAddress < s.VirtualAddress + s.VirtualSize);
        int raw = section.PointerToRawData + method.RelativeVirtualAddress - section.VirtualAddress;
        int header = (image[raw] & 3) == 2 ? 1 : (image[raw + 1] >> 4) * 4;
        foreach (var (name, token) in new[] { ("Nil", 0x02000000), ("Module", 0x02000001), ("WrongType", 0x02000003), ("WrongFamily", 0x06000001), ("Uninstantiated", 0x02000004) })
        {
            var bad = (byte[])image.Clone();
            System.Buffers.Binary.BinaryPrimitives.WriteInt32LittleEndian(bad.AsSpan(raw + header + initialize + 2), token);
            File.WriteAllBytes(Path.Combine(output, name + ".dll"), bad);
        }
        Console.WriteLine("PASS nominal TypeDef/TypeRef initobj, exact snapshot and CLR default/reset comparison");
    }
}
