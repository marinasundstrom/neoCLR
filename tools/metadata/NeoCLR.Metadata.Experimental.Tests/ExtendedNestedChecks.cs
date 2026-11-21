using System.Buffers.Binary;
using System.Reflection;
using System.Reflection.Metadata;
using System.Reflection.Metadata.Ecma335;
using System.Reflection.PortableExecutable;
using System.Text.Json;
using NeoCLR.Metadata.Experimental.Model;
using AssemblyBuilder = NeoCLR.Metadata.Experimental.Model.AssemblyBuilder;
using AssemblyDefinition = NeoCLR.Metadata.Experimental.Model.AssemblyDefinition;

internal static class ExtendedNestedChecks
{
    internal static void Run(string output)
    {
        var host = typeof(object).Assembly.GetName();
        var graph = new AssemblyBuilder(new("NestedTypes", new(1, 0, 0, 0)), new(host.Name!, host.Version!));
        var first = graph.AddClass("Example", "First");
        var firstCell = first.AddNestedValueType("Cell");
        var second = graph.AddClass("Example", "Second");
        var secondCell = second.AddNestedClass("Cell");
        var main = graph.AddFunction("NestedMain", new(PrimitiveType.Int32, []));
        foreach (var (type, value) in new[] { (firstCell, 20), (secondCell, 22) })
        {
            var field = type.AddField("Number", PrimitiveType.Int32, FieldVisibility.Public);
            var ctor = type.AddConstructor([PrimitiveType.Int32]);
            ctor.LoadArgument(0);
            ctor.LoadArgument(1);
            ctor.StoreField(field);
            ctor.Return();
            main.LoadConstant(value);
            main.NewObject(ctor);
            main.LoadField(field);
        }
        main.Emit(OpCode.Add);
        main.Return();
        foreach (var image in new[] { graph.Write(), graph.WriteExtendedCliAssembly() })
        {
            var assembly = Assembly.Load(image);
            foreach (string parent in new[] { "First", "Second" })
            {
                var type = assembly.GetType($"Example.{parent}+Cell")!;
                if (!type.IsNestedPublic || type.DeclaringType!.Name != parent) throw new Exception(".NET nested ownership differs");
            }
            if (!Equals(assembly.ManifestModule.ResolveMethod(0x06000001)!.Invoke(null, null), 42)) throw new Exception("nested execution differs");
        }
        var extended = graph.WriteExtendedCliAssembly();
        var snapshot = AssemblyDefinition.ReadExtendedCliAssembly(extended);
        foreach (var parent in snapshot.MainModule.Types.Where(t => t.Name is "First" or "Second"))
            if (parent.NestedTypes.Single().DeclaringType != parent) throw new Exception("nested facade ownership lost");
        using var pe = new PEReader(new MemoryStream(extended));
        var md = pe.GetMetadataReader();
        int rows = pe.PEHeaders.MetadataStartOffset + md.GetTableMetadataOffset(TableIndex.NestedClass);
        foreach (var (offset, value) in new[] { (rows, (ushort)0), (rows, (ushort)1), (rows + 2, (ushort)3), (rows + 2, (ushort)99), (rows + 4, (ushort)3) })
        {
            var invalid = (byte[])extended.Clone();
            BinaryPrimitives.WriteUInt16LittleEndian(invalid.AsSpan(offset), value);
            try { AssemblyDefinition.ReadExtendedCliAssembly(invalid); throw new Exception("invalid nested owner accepted"); }
            catch (InvalidDataException) { }
        }
        var cycle = (byte[])extended.Clone();
        BinaryPrimitives.WriteUInt16LittleEndian(cycle.AsSpan(rows + 2), 5);
        BinaryPrimitives.WriteUInt16LittleEndian(cycle.AsSpan(rows + 6), 3);
        try { AssemblyDefinition.ReadExtendedCliAssembly(cycle); throw new Exception("cyclic ownership accepted"); }
        catch (InvalidDataException) { }
        File.WriteAllBytes(Path.Combine(output, "NestedTypes.dll"), extended);
        File.WriteAllText(Path.Combine(output, "NestedTypes.report.json"), JsonSerializer.Serialize(new { Rows = rows }) + "\n");
    }
}
