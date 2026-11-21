using System.Reflection;
using System.Reflection.Metadata;
using System.Reflection.Metadata.Ecma335;
using System.Reflection.PortableExecutable;
using NeoCLR.Metadata.Experimental.Model;
using AssemblyBuilder = NeoCLR.Metadata.Experimental.Model.AssemblyBuilder;
using AssemblyDefinition = NeoCLR.Metadata.Experimental.Model.AssemblyDefinition;

internal static class ExtendedGenericInitializationChecks
{
    internal static void Run(string output)
    {
        Directory.CreateDirectory(output);
        var graph = new AssemblyBuilder(new("GenericInitialization", new(1, 0, 0, 0)), new("System.Runtime", new(10, 0, 0, 0)));
        foreach (var owner in new[] { graph.AddGenericClass("Example", "Identity", ["T"]), graph.AddGenericValueType("Example", "Cell", ["T"]) })
        {
            var t = SignatureType.TypeParameter(0);
            var reset = owner.AddMethod("Reset", new(t, [t]));
            var local = reset.DeclareLocal(t);
            reset.LoadArgument(0);
            reset.StoreLocal(local);
            reset.LoadLocalAddress(local);
            reset.InitializeObject(t);
            reset.LoadLocal(local);
            reset.Return();
        }
        var image = graph.WriteExtendedCliAssembly();
        var snapshot = AssemblyDefinition.ReadExtendedCliAssembly(image);
        if (!snapshot.WriteExtendedCliAssembly().SequenceEqual(image)) throw new Exception("snapshot changed initobj metadata");
        var cli = Assembly.Load(image);
        foreach (var name in new[] { "Identity", "Cell" })
        {
            var definition = cli.GetType("Example." + name + "`1")!;
            if ((int)definition.MakeGenericType(typeof(int)).GetMethod("Reset")!.Invoke(null, [42])! != 0 ||
                definition.MakeGenericType(typeof(string)).GetMethod("Reset")!.Invoke(null, ["old"]) is not null)
                throw new Exception("CLR initialization contract differs");
        }
        File.WriteAllBytes(Path.Combine(output, "GenericInitialization.dll"), image);
        using var pe = new PEReader(new MemoryStream(image));
        var md = pe.GetMetadataReader();
        var handle = md.GetTypeSpecification(MetadataTokens.TypeSpecificationHandle(1)).Signature;
        var bytes = md.GetBlobBytes(handle);
        if (!bytes.SequenceEqual(new byte[] { 0x13, 0 })) throw new Exception("expected standard VAR TypeSpec");
        int offset = pe.PEHeaders.MetadataStartOffset + md.GetHeapMetadataOffset(HeapIndex.Blob) + MetadataTokens.GetHeapOffset(handle);
        var bad = (byte[])image.Clone();
        bad[offset + 2] = 1;
        File.WriteAllBytes(Path.Combine(output, "WrongScope.dll"), bad);
        var method = md.GetMethodDefinition(MetadataTokens.MethodDefinitionHandle(1));
        var il = pe.GetMethodBody(method.RelativeVirtualAddress).GetILBytes()!;
        var section = pe.PEHeaders.SectionHeaders.Single(s => method.RelativeVirtualAddress >= s.VirtualAddress && method.RelativeVirtualAddress < s.VirtualAddress + s.VirtualSize);
        int raw = section.PointerToRawData + method.RelativeVirtualAddress - section.VirtualAddress;
        int header = (image[raw] & 3) == 2 ? 1 : (image[raw + 1] >> 4) * 4;
        int initialize = Enumerable.Range(0, il.Length - 1).Single(i => il[i] == 0xfe && il[i + 1] == 0x15);
        int address = Enumerable.Range(0, il.Length - 1).Single(i => il[i] == 0xfe && il[i + 1] == 0x0d);
        foreach (var (name, relative, value) in new[] {
            ("NilToken", initialize + 2, (byte)0),
            ("WrongTokenFamily", initialize + 5, (byte)6),
            ("WrongLocal", address + 2, (byte)1) })
        {
            var invalid = (byte[])image.Clone();
            invalid[raw + header + relative] = value;
            File.WriteAllBytes(Path.Combine(output, name + ".dll"), invalid);
        }
        Console.WriteLine("PASS standard initobj/VAR persistence, exact snapshot and CLR value/reference default comparison");
    }
}
