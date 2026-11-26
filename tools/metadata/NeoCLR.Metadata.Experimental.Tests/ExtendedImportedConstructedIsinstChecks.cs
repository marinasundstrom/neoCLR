using System.Reflection;
using System.Reflection.Metadata;
using System.Reflection.Metadata.Ecma335;
using System.Reflection.PortableExecutable;
using NeoCLR.Metadata.Experimental.Model;
using AssemblyBuilder = NeoCLR.Metadata.Experimental.Model.AssemblyBuilder;
using AssemblyDefinition = NeoCLR.Metadata.Experimental.Model.AssemblyDefinition;

internal static class ExtendedImportedConstructedIsinstChecks
{
    internal static void Run(string output)
    {
        Directory.CreateDirectory(output);
        var core = new AssemblyIdentity("System.Runtime", new(1, 0, 0, 0));
        var provider = new AssemblyBuilder(new("ConstructedIsinstProvider", new(1, 0, 0, 0)), core);
        var declaration = provider.AddGenericValueType("Example", "Payload", ["T"]);
        var number = declaration.AddField("Number", PrimitiveType.Int32, FieldVisibility.Public);
        var constructor = declaration.AddConstructor([PrimitiveType.Int32]);
        constructor.LoadArgument(0); constructor.LoadArgument(1);
        constructor.StoreField(number.MakeConstructedReference(SignatureType.TypeParameter(0))); constructor.Return();
        var providerImage = provider.WriteExtendedCliAssembly();
        var source = AssemblyDefinition.ReadExtendedCliAssembly(providerImage).MainModule.Types.Single();
        var graph = new AssemblyBuilder(new("ImportedConstructedIsinst", new(1, 0, 0, 0)), core);
        var payload = graph.ImportReference(source, core);
        var ctor = graph.ImportReference(source.Methods.Single(), core);
        var closed = payload.MakeGenericInstance(PrimitiveType.Int32);
        var probe = graph.AddFunction("Probe", new(graph.CoreObjectType, [graph.CoreObjectType]));
        probe.LoadArgument(0); probe.Emit(OpCode.Isinst, closed); probe.Return();
        var main = graph.AddFunction("Main", new(PrimitiveType.Int32, []));
        var il = main.GetILGenerator();
        var box = il.DeclareLocal(graph.CoreObjectType);
        il.LoadConstant(42);
        il.NewObject(ctor.MakeConstructedReference([PrimitiveType.Int32]));
        il.Emit(OpCode.Box, closed); il.StoreLocal(box);
        il.LoadLocal(box); il.Call(probe); il.LoadLocal(box); il.Emit(OpCode.Ceq);
        var success = il.DefineLabel();
        il.Emit(OpCode.Brtrue, success);
        il.LoadConstant(0); il.Return();
        il.MarkLabel(success); il.LoadConstant(42); il.Return();
        foreach (var name in new[] { "Null", "Mismatch" })
        {
            var test = graph.AddFunction(name, new(PrimitiveType.Int32, []));
            var check = test.GetILGenerator();
            if (name == "Null") check.LoadDefault(graph.CoreObjectType);
            else
            {
                check.LoadConstant(42);
                check.NewObject(ctor.MakeConstructedReference([PrimitiveType.Boolean]));
                check.Emit(OpCode.Box, payload.MakeGenericInstance(PrimitiveType.Boolean));
            }
            check.Call(probe); check.LoadDefault(graph.CoreObjectType); check.Emit(OpCode.Ceq);
            var done = check.DefineLabel();
            check.Emit(OpCode.Brtrue, done); check.LoadConstant(0); check.Return();
            check.MarkLabel(done); check.LoadConstant(42); check.Return();
        }
        var image = graph.WriteExtendedCliAssembly();
        if (!AssemblyDefinition.ReadExtendedCliAssembly(image).WriteExtendedCliAssembly().SequenceEqual(image)) throw new Exception("snapshot differs");
        using var pe = new PEReader(new MemoryStream(image));
        var md = pe.GetMetadataReader();
        var probeDefinition = md.GetMethodDefinition(md.MethodDefinitions.Single(h => md.GetString(md.GetMethodDefinition(h).Name) == "Probe"));
        var code = pe.GetMethodBody(probeDefinition.RelativeVirtualAddress).GetILBytes()!;
        var offset = Array.IndexOf(code, (byte)0x75);
        if (offset < 0 || BitConverter.ToUInt32(code, offset + 1) >> 24 != 0x1b) throw new Exception("isinst must use TypeSpec");
        var section = pe.PEHeaders.SectionHeaders.Single(s => probeDefinition.RelativeVirtualAddress >= s.VirtualAddress && probeDefinition.RelativeVirtualAddress < s.VirtualAddress + s.VirtualSize);
        int body = section.PointerToRawData + probeDefinition.RelativeVirtualAddress - section.VirtualAddress;
        int header = (image[body] & 3) == 2 ? 1 : (image[body + 1] >> 4) * 4;
        var invalid = image.ToArray();
        BitConverter.GetBytes(0x1b00ffff).CopyTo(invalid, body + header + offset + 1);
        File.WriteAllBytes(Path.Combine(output, "MissingTypeSpec.dll"), invalid);
        File.WriteAllBytes(Path.Combine(output, "ConstructedIsinstProvider.dll"), providerImage);
        File.WriteAllBytes(Path.Combine(output, "ImportedConstructedIsinst.dll"), image);
        Console.WriteLine("PASS imported constructed value isinst TypeSpec and snapshot");
    }
}
