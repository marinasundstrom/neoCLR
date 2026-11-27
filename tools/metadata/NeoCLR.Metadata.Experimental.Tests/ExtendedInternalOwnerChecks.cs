using System.Reflection.Metadata;
using System.Reflection.Metadata.Ecma335;
using System.Reflection.PortableExecutable;
using NeoCLR.Metadata.Experimental.Model;
using AssemblyDefinition = NeoCLR.Metadata.Experimental.Model.AssemblyDefinition;

internal static class ExtendedInternalOwnerChecks
{
    internal static void Run(string output)
    {
        Directory.CreateDirectory(output);
        var core = new AssemblyIdentity("System.Runtime", new(1, 0, 0, 0));
        var provider = new AssemblyBuilder(new("InternalProvider", new(1, 0, 0, 0)), core);
        var helper = provider.AddClass("Example", "Helper", TypeVisibility.Internal);
        var value = helper.AddNestedClass("Nested").AddMethod("Value", new(PrimitiveType.Int32, []));
        value.LoadConstant(20); value.Return();
        var probe = provider.AddFunction("Library", "Probe", new(PrimitiveType.Int32, []));
        probe.Call(value); probe.Return();
        provider.AddClass("Example", "Helper2");
        var providerImage = provider.WriteExtendedCliAssembly();
        var snapshot = AssemblyDefinition.ReadExtendedCliAssembly(providerImage);
        var consumer = new AssemblyBuilder(new("InternalConsumer", new(1, 0, 0, 0)), core);
        var local = consumer.AddClass("Example", "Helper", TypeVisibility.Internal);
        var localValue = local.AddNestedClass("Nested").AddMethod("Value", new(PrimitiveType.Int32, []));
        localValue.LoadConstant(22); localValue.Return();
        var main = consumer.AddFunction("Main", new(PrimitiveType.Int32, []));
        main.Call(localValue);
        main.Call(consumer.ImportReference(snapshot.MainModule.Functions.Single(), core));
        main.Emit(OpCode.Add); main.Return();
        var image = consumer.WriteExtendedCliAssembly();
        foreach (var bytes in new[] { providerImage, image })
        {
            var read = AssemblyDefinition.ReadExtendedCliAssembly(bytes);
            if (!read.MainModule.Types.Any(t => t.Name == "Helper") || !read.WriteExtendedCliAssembly().SequenceEqual(bytes))
                throw new Exception("source identity or snapshot changed");
        }
        using var pe = new PEReader(new MemoryStream(providerImage));
        var md = pe.GetMetadataReader();
        int table = pe.PEHeaders.MetadataStartOffset + md.GetTableMetadataOffset(TableIndex.TypeDef);
        int rowSize = md.GetTableRowSize(TableIndex.TypeDef);
        var duplicate = providerImage.ToArray();
        // Small string heap: duplicate the name index, retaining different visibility.
        int helperRow = MetadataTokens.GetRowNumber(md.TypeDefinitions.Single(h => md.GetString(md.GetTypeDefinition(h).Name) == "Helper")) - 1;
        int otherRow = MetadataTokens.GetRowNumber(md.TypeDefinitions.Single(h => md.GetString(md.GetTypeDefinition(h).Name) == "Helper2")) - 1;
        Array.Copy(duplicate, table + helperRow * rowSize + 4, duplicate, table + otherRow * rowSize + 4, 2);
        try { AssemblyDefinition.ReadExtendedCliAssembly(duplicate); throw new Exception("duplicate source declaration admitted"); }
        catch (InvalidDataException) { }
        File.WriteAllBytes(Path.Combine(output, "InvalidDuplicate.dll"), duplicate);
        File.WriteAllBytes(Path.Combine(output, "InternalProvider.dll"), providerImage);
        File.WriteAllBytes(Path.Combine(output, "InternalConsumer.dll"), image);
        Console.WriteLine("PASS independent internal owners retain source metadata identity");
    }
}
