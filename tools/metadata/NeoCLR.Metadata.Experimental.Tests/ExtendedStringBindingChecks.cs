using System.Buffers.Binary;
using System.Text.Json;
using NeoCLR.Metadata.Experimental.Model;
using AssemblyDefinition = NeoCLR.Metadata.Experimental.Model.AssemblyDefinition;

internal static class ExtendedStringBindingChecks
{
    private sealed class Resolver(AssemblyDefinition library) : IAssemblyResolver
    { public AssemblyDefinition? Resolve(AssemblyIdentity identity) => library.Identity.Equals(identity) ? library : null; }

    internal static void Run(string output)
    {
        var graph = new AssemblyBuilder(new("StringBinding", new(1, 0, 0, 0)), new("System.Runtime", new(10, 0, 0, 0)));
        var text = graph.AddClass("System", "String");
        text.SetNativePrimitive(PrimitiveType.String);
        var echo = text.AddInstanceMethod("Echo", new(PrimitiveType.String, []));
        echo.LoadArgument(0); echo.Return();
        var answer = text.AddInstanceMethod("Answer", new(PrimitiveType.Int32, []));
        answer.LoadConstant(42); answer.Return();
        var main = graph.AddFunction("StringMain", new(PrimitiveType.Int32, []));
        main.Emit(OpCode.Ldstr, "e\u0301 🦀"); main.Call(echo); main.Call(answer); main.Return();
        var roundtrip = graph.AddFunction("Roundtrip", new(PrimitiveType.String, []));
        roundtrip.Emit(OpCode.Ldstr, "e\u0301 🦀"); roundtrip.Call(echo); roundtrip.Return();
        var image = graph.WriteExtendedCliAssembly();
        var loaded = AssemblyDefinition.ReadExtendedCliAssembly(image).MainModule.Types.Single(t => t.Name == "String");
        if (loaded.NativePrimitive != PrimitiveType.String || loaded.IsValueType || loaded.BaseType?.Name != "Object")
            throw new Exception("String binding/ancestry lost");
        // A sole binding record is the final eight bytes of the required extension stream.
        using var pe = new System.Reflection.PortableExecutable.PEReader(new MemoryStream(image));
        int metadata = pe.PEHeaders.MetadataStartOffset;
        var marker = System.Text.Encoding.ASCII.GetBytes("#Nex\0");
        int header = image.AsSpan(metadata).IndexOf(marker) + metadata;
        int start = metadata + BinaryPrimitives.ReadInt32LittleEndian(image.AsSpan(header - 8));
        int length = BinaryPrimitives.ReadInt32LittleEndian(image.AsSpan(header - 4));
        int record = start + length - 8;
        foreach (var (offset, value) in new[] { (record + 4, (byte)15), (record + 4, (byte)8), (record + 5, (byte)1), (record + 6, (byte)1) })
        {
            var invalid = (byte[])image.Clone(); invalid[offset] = value;
            try { AssemblyDefinition.ReadExtendedCliAssembly(invalid); throw new Exception("invalid String binding accepted"); }
            catch (InvalidDataException) { }
        }
        var consumer = new AssemblyBuilder(new("StringInstanceConsumer", new(1, 0, 0, 0)), graph.CoreLibrary);
        var importedEcho = consumer.ImportReference(loaded.Methods.Single(m => m.Name == "Echo"), graph.CoreLibrary);
        var importedAnswer = consumer.ImportReference(loaded.Methods.Single(m => m.Name == "Answer"), graph.CoreLibrary);
        var importedMain = consumer.AddFunction("ImportMain", new(PrimitiveType.Int32, []));
        importedMain.Emit(OpCode.Ldstr, "e\u0301 🦀"); importedMain.Call(importedEcho); importedMain.Call(importedAnswer); importedMain.Return();
        var consumerBytes = consumer.WriteExtendedCliAssembly();
        var members = AssemblyDefinition.ReadExtendedCliAssembly(consumerBytes).MainModule.MemberReferences;
        foreach (var member in members)
            if (member.GetSignature()[0] != 0x20 || member.ResolveMethod(new Resolver(loaded.Module.Assembly)).IsStatic)
                throw new Exception("instance import lost receiver contract");
        File.WriteAllBytes(Path.Combine(output, "StringInstanceConsumer.dll"), consumerBytes);
        File.WriteAllBytes(Path.Combine(output, "StringBinding.dll"), image);
        File.WriteAllText(Path.Combine(output, "StringBinding.report.json"), JsonSerializer.Serialize(new { Record = record }) + "\n");
    }
}
