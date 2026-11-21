using System.Reflection;
using System.Reflection.Metadata;
using System.Reflection.Metadata.Ecma335;
using System.Reflection.PortableExecutable;
using NeoCLR.Metadata.Experimental.Model;
using AssemblyBuilder = NeoCLR.Metadata.Experimental.Model.AssemblyBuilder;
using AssemblyDefinition = NeoCLR.Metadata.Experimental.Model.AssemblyDefinition;

internal static class ExtendedStringConstructionChecks
{
    internal static void Run(string output)
    {
        Directory.CreateDirectory(output);
        var graph = new AssemblyBuilder(new("ArgumentStores", new(1, 0, 0, 0)), new("System.Runtime", new(10, 0, 0, 0)));
        var replace = graph.AddFunction("Replace", new(PrimitiveType.Int32, [PrimitiveType.Int32]));
        replace.LoadConstant(42); replace.StoreArgument(0); replace.LoadArgument(0); replace.Return();
        var main = graph.AddFunction("Main", new(PrimitiveType.Int32, []));
        main.LoadConstant(0); main.Call(replace); main.Return();
        var image = graph.WriteExtendedCliAssembly();
        var snapshot = AssemblyDefinition.ReadExtendedCliAssembly(image);
        if (!snapshot.WriteExtendedCliAssembly().SequenceEqual(image)) throw new Exception("argument store snapshot changed");
        var cli = Assembly.Load(image);
        if ((int)cli.ManifestModule.GetMethod("Main")!.Invoke(null, null)! != 42) throw new Exception("CLR argument store differs");
        File.WriteAllBytes(Path.Combine(output, "ArgumentStores.dll"), image);
        using var pe = new PEReader(new MemoryStream(image));
        var md = pe.GetMetadataReader();
        var method = md.MethodDefinitions.Select(md.GetMethodDefinition).Single(m => md.GetString(m.Name) == "Replace");
        var body = pe.GetMethodBody(method.RelativeVirtualAddress).GetILBytes()!;
        int instruction = Array.IndexOf(body, (byte)0xfe);
        if (body[instruction + 1] != 0x0b) throw new Exception("expected starg");
        var section = pe.PEHeaders.SectionHeaders.Single(s => method.RelativeVirtualAddress >= s.VirtualAddress && method.RelativeVirtualAddress < s.VirtualAddress + s.VirtualSize);
        int raw = section.PointerToRawData + method.RelativeVirtualAddress - section.VirtualAddress;
        int header = (image[raw] & 3) == 2 ? 1 : (image[raw + 1] >> 4) * 4;
        int offset = raw + header + instruction;
        var shortForm = (byte[])image.Clone(); shortForm[offset] = 0x10; Array.Clear(shortForm, offset + 1, 3);
        File.WriteAllBytes(Path.Combine(output, "ShortStore.dll"), shortForm);
        var bad = (byte[])image.Clone(); bad[offset + 2] = 1;
        File.WriteAllBytes(Path.Combine(output, "BadIndex.dll"), bad);

        var strings = new AssemblyBuilder(new("StringConstruction", new(1, 0, 0, 0)), graph.CoreLibrary);
        var text = strings.AddClass("System", "String"); text.SetNativePrimitive(PrimitiveType.String);
        var ctor = text.AddConstructor(new MethodSignature(PrimitiveType.Void, [PrimitiveType.String]));
        ctor.LoadArgument(1); ctor.StoreArgument(0); ctor.Return();
        var roundtrip = strings.AddFunction("Roundtrip", new(PrimitiveType.String, []));
        roundtrip.Emit(OpCode.Ldstr, "e\u0301 🦀"); roundtrip.NewObject(ctor); roundtrip.Return();
        var stringImage = strings.WriteExtendedCliAssembly();
        var stringSnapshot = AssemblyDefinition.ReadExtendedCliAssembly(stringImage);
        if (!stringSnapshot.WriteExtendedCliAssembly().SequenceEqual(stringImage) || !stringSnapshot.MainModule.Types.Single().Methods.Any(m => m.Name == ".ctor"))
            throw new Exception("String constructor metadata lost");
        File.WriteAllBytes(Path.Combine(output, "StringConstruction.dll"), stringImage);
        Console.WriteLine("PASS String constructor metadata and ordinary CLI starg CLR control, short form and bad-index fixture");
    }
}
