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
        main.ClearBody();
        var missing = main.DefineLabel();
        main.Emit(OpCode.Br, missing);
        Reject(() => assembly.WriteExtendedCliAssembly());
        main.MarkLabel(missing);
        Reject(() => assembly.WriteExtendedCliAssembly());
        Console.WriteLine("PASS extended CLI label fixups, snapshot preservation and invalid labels");
    }

    private static void Reject(Action action)
    {
        try { action(); } catch (InvalidDataException) { return; }
        throw new Exception("invalid branch accepted");
    }
}
