using System.Buffers.Binary;
using System.Text.Json;
using System.Reflection.Metadata;
using System.Reflection.Metadata.Ecma335;
using System.Reflection.PortableExecutable;
using AssemblyDefinition = NeoCLR.Metadata.Experimental.Model.AssemblyDefinition;
using NeoCLR.Metadata.Experimental.Model;

internal static class ExtendedModuleChecks
{
    internal static void Run(string output)
    {
        Directory.CreateDirectory(output);
        var assembly = new AssemblyBuilder(new("ModuleLibrary", new(1, 0, 0, 0)), new("Core", new(1, 0, 0, 0)));
        assembly.DefineModule("Example.Empty.Child");
        var owner = assembly.DefineModule("Example.Values");
        if (!ReferenceEquals(owner, assembly.DefineModule("Example.Values"))) throw new Exception("module identity lost");
        var echo = owner.AddFunction("Echo", new MethodSignature(PrimitiveType.Int32, [PrimitiveType.Int32]));
        echo.LoadArgument(0); echo.Return();
        var global = assembly.AddFunction("Zero"); global.LoadConstant(0); global.Return();
        var image = assembly.WriteExtendedCliAssembly();
        var snapshot = AssemblyDefinition.ReadExtendedCliAssembly(image);
        var modules = snapshot.GetModules();
        if (!modules.Select(m => m.Name).SequenceEqual(new[] { "", "Example.Empty.Child", "Example.Values" }) ||
            modules.Any(m => m.IsProjection) || modules[1].GetMembers().Count != 0 ||
            modules[2].GetMembers().Single().Name != "Echo" || !snapshot.WriteExtendedCliAssembly().SequenceEqual(image))
            throw new Exception("explicit module shape/empty declaration lost");
        var projection = new AssemblyBuilder(new("Projection", new(1, 0, 0, 0)), assembly.CoreLibrary);
        var plain = projection.AddFunction("Answer"); plain.LoadConstant(42); plain.Return();
        if (!AssemblyDefinition.ReadExtendedCliAssembly(projection.WriteExtendedCliAssembly()).GetModules().Single().IsProjection)
            throw new Exception("absent manifest became explicit");
        int extension = image.AsSpan().IndexOf("NXMD"u8);
        int count = extension + 16 + checked((int)BinaryPrimitives.ReadUInt32LittleEndian(image.AsSpan(extension + 12))) * 8;
        using var pe = new PEReader(new MemoryStream(image));
        var md = pe.GetMetadataReader();
        uint unrelatedName = (uint)MetadataTokens.GetHeapOffset(md.GetMethodDefinition(MetadataTokens.MethodDefinitionHandle(2)).Name);
        File.WriteAllBytes(Path.Combine(output, "module-library.dll"), image);
        File.WriteAllText(Path.Combine(output, "module-report.json"), JsonSerializer.Serialize(new { ExtensionOffset = extension, CountOffset = count, UnrelatedName = unrelatedName }) + "\n");
        foreach (var (offset, value) in new[] { (extension + 8, 3u), (extension + 8, 51u), (count, 4097u), (count + 8, 0u), (count + 12, 0u), (count + 8, uint.MaxValue), (count + 12, unrelatedName) })
        {
            var bad = image.ToArray(); BinaryPrimitives.WriteUInt32LittleEndian(bad.AsSpan(offset), value);
            try { AssemblyDefinition.ReadExtendedCliAssembly(bad); } catch (InvalidDataException) { continue; }
            throw new Exception("invalid module manifest accepted");
        }
        Console.WriteLine("PASS explicit/empty/global modules, projection distinction, snapshot and malformed manifests");
    }
}
