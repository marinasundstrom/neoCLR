using System.Reflection;
using System.Reflection.Metadata;
using System.Reflection.Metadata.Ecma335;
using System.Reflection.PortableExecutable;
using NeoCLR.Metadata.Experimental.Model;
using AssemblyBuilder = NeoCLR.Metadata.Experimental.Model.AssemblyBuilder;
using AssemblyDefinition = NeoCLR.Metadata.Experimental.Model.AssemblyDefinition;

internal static class ExtendedSystemNamespaceChecks
{
    internal static void Run(string output)
    {
        Directory.CreateDirectory(output);
        var core = typeof(object).Assembly.GetName();
        var graph = new AssemblyBuilder(new("SystemNamespace", new(1, 0, 0, 0)), new(core.Name!, core.Version!));
        foreach (var ns in new[] { "System", "System.Collections", "System.Runtime" })
        {
            var owner = graph.AddClass(ns, "Probe");
            var field = owner.AddField("Number", PrimitiveType.Int32, FieldVisibility.Public);
            var ctor = owner.AddConstructor(new MethodSignature(PrimitiveType.Void, [PrimitiveType.Int32]));
            ctor.LoadArgument(0); ctor.LoadArgument(1); ctor.StoreField(field); ctor.Return();
            var entry = graph.AddFunction(ns, "Main", new(PrimitiveType.Int32, []));
            entry.LoadConstant(42); entry.NewObject(ctor); entry.LoadField(field); entry.Return();
        }
        var image = graph.WriteExtendedCliAssembly();
        var snapshot = AssemblyDefinition.ReadExtendedCliAssembly(image);
        if (!snapshot.WriteExtendedCliAssembly().SequenceEqual(image)) throw new Exception("namespace snapshot changed");
        var cli = Assembly.Load(image);
        foreach (var ns in new[] { "System", "System.Collections", "System.Runtime" })
        {
            var type = cli.GetType(ns + ".Probe")!;
            if ((int)type.GetField("Number")!.GetValue(Activator.CreateInstance(type, 42))! != 42)
                throw new Exception("CLR namespace control differs");
        }
        File.WriteAllBytes(Path.Combine(output, "SystemNamespace.dll"), image);
        using var pe = new PEReader(new MemoryStream(image));
        var md = pe.GetMetadataReader();
        var definition = md.GetTypeDefinition(MetadataTokens.TypeDefinitionHandle(2));
        int offset = pe.PEHeaders.MetadataStartOffset + md.GetHeapMetadataOffset(HeapIndex.String) + MetadataTokens.GetHeapOffset(definition.Name);
        var unbound = (byte[])image.Clone();
        System.Text.Encoding.UTF8.GetBytes("Int32").CopyTo(unbound, offset);
        try { AssemblyDefinition.ReadExtendedCliAssembly(unbound); throw new Exception("unbound intrinsic image admitted"); }
        catch (InvalidDataException) { }
        File.WriteAllBytes(Path.Combine(output, "UnboundIntrinsic.dll"), unbound);
        foreach (var (ns, name) in new[] { ("System", "Int32"), ("System", "Value"), ("System.Runtime", "Value"), ("System", "RuntimeTypeHandle"), ("System", "Memory") })
        {
            var bad = new AssemblyBuilder(new("Unbound", new(1, 0, 0, 0)), graph.CoreLibrary);
            bad.AddValueType(ns, name);
            try { AssemblyDefinition.ReadExtendedCliAssembly(bad.WriteExtendedCliAssembly()); throw new Exception("unbound intrinsic name admitted"); }
            catch (InvalidDataException) { }
        }
        Console.WriteLine("PASS ordinary System namespace types, exact snapshot, CLR controls and unbound intrinsic rejection");
    }
}
