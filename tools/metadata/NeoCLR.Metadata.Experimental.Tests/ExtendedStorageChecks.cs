using System.Reflection;
using System.Reflection.Metadata;
using System.Reflection.Metadata.Ecma335;
using System.Reflection.PortableExecutable;
using System.Text.Json;
using NeoCLR.Metadata.Experimental.Model;
using AssemblyBuilder = NeoCLR.Metadata.Experimental.Model.AssemblyBuilder;

internal static class ExtendedStorageChecks
{
    internal static void Run(string output)
    {
        var core = typeof(object).Assembly.GetName();
        var graph = new AssemblyBuilder(new("StructStorage", new(1, 0, 0, 0)),
            new(core.Name!, core.Version!, "", Convert.ToHexString(core.GetPublicKeyToken()!)));
        var pair = graph.AddValueType("Example", "Pair");
        var other = graph.AddValueType("Example", "OtherPair");
        other.AddField("Number", PrimitiveType.Int32, FieldVisibility.Public);
        graph.AddClass("Example", "Reference");
        var field = pair.AddField("Number", PrimitiveType.Int32, FieldVisibility.Public);
        var ctor = pair.AddConstructor([PrimitiveType.Int32]);
        ctor.LoadArgument(0);
        ctor.LoadArgument(1);
        ctor.StoreField(field);
        ctor.Return();
        var copy = pair.AddInstanceMethod("Copy", new(pair, []));
        copy.LoadArgument(0);
        copy.GetILGenerator().LoadObject(pair);
        copy.Return();
        var replace = pair.AddInstanceMethod("Replace", new(PrimitiveType.Void, [pair]));
        replace.LoadArgument(0);
        replace.LoadArgument(1);
        replace.GetILGenerator().StoreObject(pair);
        replace.Return();
        var main = graph.AddFunction("StorageMain", new(PrimitiveType.Int32, []));
        var original = main.DeclareLocal(pair);
        var saved = main.DeclareLocal(pair);
        var il = main.GetILGenerator();
        il.LoadConstant(20);
        il.NewObject(ctor);
        il.StoreLocal(original);
        il.LoadLocalAddress(original);
        il.Call(copy);
        il.StoreLocal(saved);
        il.LoadLocalAddress(original);
        il.LoadConstant(22);
        il.NewObject(ctor);
        il.Call(replace);
        il.LoadLocalAddress(saved);
        il.LoadField(field);
        il.LoadLocalAddress(original);
        il.LoadField(field);
        il.Emit(OpCode.Add);
        il.Return();
        foreach (var image in new[] { graph.Write(), graph.WriteExtendedCliAssembly() })
            if (!Equals(Assembly.Load(image).ManifestModule.ResolveMethod(0x06000001)!.Invoke(null, null), 42))
                throw new Exception("typed struct storage CLI comparison failed");
        var extended = graph.WriteExtendedCliAssembly();
        using var pe = new PEReader(new MemoryStream(extended));
        var md = pe.GetMetadataReader();
        var offsets = new Dictionary<string, int>();
        foreach (var handle in md.MethodDefinitions)
        {
            var method = md.GetMethodDefinition(handle);
            var name = md.GetString(method.Name);
            if (name is not ("Copy" or "Replace")) continue;
            var body = pe.GetMethodBody(method.RelativeVirtualAddress);
            var code = body.GetILBytes()!;
            int instruction = Array.IndexOf(code, name == "Copy" ? (byte)0x71 : (byte)0x81);
            var section = pe.PEHeaders.SectionHeaders.Single(s => method.RelativeVirtualAddress >= s.VirtualAddress && method.RelativeVirtualAddress < s.VirtualAddress + s.VirtualSize);
            int bodyStart = section.PointerToRawData + method.RelativeVirtualAddress - section.VirtualAddress;
            int header = (extended[bodyStart] & 3) == 2 ? 1 : (extended[bodyStart + 1] >> 4) * 4;
            offsets.Add(name, bodyStart + header + instruction + 1);
        }
        File.WriteAllText(Path.Combine(output, "StructStorage.report.json"), JsonSerializer.Serialize(offsets) + "\n");
        File.WriteAllBytes(Path.Combine(output, "StructStorage.dll"), extended);
    }
}
