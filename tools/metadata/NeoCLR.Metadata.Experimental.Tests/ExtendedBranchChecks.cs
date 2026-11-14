using System.Reflection.Metadata;
using System.Reflection.Metadata.Ecma335;
using System.Reflection.PortableExecutable;
using System.Text.Json;
using NeoCLR.Metadata.Experimental.Model;
using AssemblyDefinition = NeoCLR.Metadata.Experimental.Model.AssemblyDefinition;

internal static class ExtendedBranchChecks
{
    internal static void Run(string output)
    {
        Directory.CreateDirectory(output);
        var assembly = new AssemblyBuilder(new("BranchFlow", new(1, 0, 0, 0)), new("Core", new(1, 0, 0, 0)));
        var main = assembly.AddFunction("Main");
        assembly.EntryPoint = main;
        main.DeclareInt32Local();
        // Leave room for deterministic malformed-body and CFG test mutations.
        for (int i = 0; i < 64; i++) { main.LoadConstant(i); main.Emit(OpCode.Pop); }
        main.GetILGenerator().LoadTypeToken(SignatureType.ArrayOf(PrimitiveType.Int32));
        main.Emit(OpCode.Pop);
        main.LoadConstant(42);
        main.Return();
        var image = assembly.WriteExtendedCliAssembly();
        using var pe = new PEReader(new MemoryStream(image));
        var md = pe.GetMetadataReader();
        var method = md.GetMethodDefinition(MetadataTokens.MethodDefinitionHandle(1));
        var section = pe.PEHeaders.SectionHeaders.Single(s => method.RelativeVirtualAddress >= s.VirtualAddress && method.RelativeVirtualAddress < s.VirtualAddress + s.VirtualSize);
        int body = section.PointerToRawData + method.RelativeVirtualAddress - section.VirtualAddress;
        int code = body + (image[body + 1] >> 4) * 4;
        File.WriteAllBytes(Path.Combine(output, "flow.dll"), image);
        File.WriteAllText(Path.Combine(output, "flow-report.json"), JsonSerializer.Serialize(new { BodyOffset = body, CodeOffset = code, Capacity = pe.GetMethodBody(method.RelativeVirtualAddress).GetILBytes()!.Length }) + "\n");
        main.ClearBody();
        var yes = main.DefineLabel();
        var done = main.DefineLabel();
        main.Emit(OpCode.Ldc_Bool, true); main.Emit(OpCode.Brtrue, yes);
        main.LoadConstant(7); main.Emit(OpCode.Br, done);
        main.MarkLabel(yes); main.LoadConstant(42);
        main.MarkLabel(done); main.Return();
        var branches = assembly.WriteExtendedCliAssembly();
        if (!AssemblyDefinition.ReadExtendedCliAssembly(branches).WriteExtendedCliAssembly().SequenceEqual(branches))
            throw new Exception("branch body snapshot changed");
        File.WriteAllBytes(Path.Combine(output, "authored-branches.dll"), branches);
        foreach (var (comparison, whenTrue, opcode) in new[] {
            (OpCode.Ceq, true, 0x3b), (OpCode.Ceq, false, 0x40),
            (OpCode.Clt, true, 0x3f), (OpCode.Clt, false, 0x3c),
            (OpCode.Cgt, true, 0x3d), (OpCode.Cgt, false, 0x3e),
            (OpCode.Clt_Un, true, 0x44), (OpCode.Clt_Un, false, 0x41),
            (OpCode.Cgt_Un, true, 0x42), (OpCode.Cgt_Un, false, 0x43) })
        {
            foreach (bool interveningLabel in new[] { false, true })
            {
                main.ClearBody();
                var taken = main.DefineLabel();
                main.LoadConstant(-1); main.LoadConstant(0); main.Emit(comparison);
                if (interveningLabel) main.MarkLabel(main.DefineLabel());
                main.Emit(whenTrue ? OpCode.Brtrue : OpCode.Brfalse, taken);
                main.LoadConstant(0); main.Return();
                main.MarkLabel(taken); main.LoadConstant(1); main.Return();
                var comparisonImage = assembly.WriteExtendedCliAssembly();
                using var comparisonPe = new PEReader(new MemoryStream(comparisonImage));
                var definition = comparisonPe.GetMetadataReader().GetMethodDefinition(MetadataTokens.MethodDefinitionHandle(1));
                var bytes = comparisonPe.GetMethodBody(definition.RelativeVirtualAddress).GetILBytes()!;
                if (bytes[10] != (interveningLabel ? 0xfe : opcode))
                    throw new Exception("comparison fusion or label boundary changed");
                if (!AssemblyDefinition.ReadExtendedCliAssembly(comparisonImage).WriteExtendedCliAssembly().SequenceEqual(comparisonImage))
                    throw new Exception("comparison branch snapshot changed");
            }
        }
        main.ClearBody();
        var missing = main.DefineLabel();
        main.Emit(OpCode.Br, missing);
        Reject(() => assembly.WriteExtendedCliAssembly());
        main.MarkLabel(missing);
        Reject(() => assembly.WriteExtendedCliAssembly());
        Console.WriteLine("PASS extended CLI label fixups, comparison fusion, label boundaries, snapshots and invalid labels");
    }

    internal static void Report(string input, string output)
    {
        var image = File.ReadAllBytes(input);
        using var pe = new PEReader(new MemoryStream(image));
        var md = pe.GetMetadataReader();
        var bodies = md.MethodDefinitions.Select(handle =>
        {
            var method = md.GetMethodDefinition(handle);
            var section = pe.PEHeaders.SectionHeaders.Single(s => method.RelativeVirtualAddress >= s.VirtualAddress && method.RelativeVirtualAddress < s.VirtualAddress + s.VirtualSize);
            var body = section.PointerToRawData + method.RelativeVirtualAddress - section.VirtualAddress;
            var code = body + ((image[body] & 3) == 2 ? 1 : (image[body + 1] >> 4) * 4);
            return new { Name = md.GetString(method.Name), Offset = code, Length = pe.GetMethodBody(method.RelativeVirtualAddress).GetILBytes()!.Length };
        }).ToArray();
        if (!AssemblyDefinition.ReadExtendedCliAssembly(image).WriteExtendedCliAssembly().SequenceEqual(image))
            throw new Exception("Raven comparison body snapshot changed");
        File.WriteAllText(output, JsonSerializer.Serialize(bodies) + "\n");
        Console.WriteLine("PASS Raven comparison declaration snapshot and body report");
    }

    private static void Reject(Action action)
    {
        try { action(); } catch (InvalidDataException) { return; }
        throw new Exception("invalid branch accepted");
    }
}
