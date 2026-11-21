using System.Reflection;
using System.Reflection.Metadata;
using System.Reflection.Metadata.Ecma335;
using System.Reflection.PortableExecutable;
using NeoCLR.Metadata.Experimental.Model;
using AssemblyBuilder = NeoCLR.Metadata.Experimental.Model.AssemblyBuilder;
using AssemblyDefinition = NeoCLR.Metadata.Experimental.Model.AssemblyDefinition;

internal static class ExtendedConstructedIsinstChecks
{
    internal static void Run(string output)
    {
        Directory.CreateDirectory(output);
        var host = typeof(object).Assembly.GetName();
        var graph = new AssemblyBuilder(new("ConstructedIsinst", new(1, 0, 0, 0)), new(host.Name!, host.Version!));
        var payload = graph.AddGenericValueType("Example", "Payload", ["T"]);
        var number = payload.AddField("Number", PrimitiveType.Int32);
        var ctor = payload.AddConstructor([PrimitiveType.Int32]);
        ctor.LoadArgument(0); ctor.LoadArgument(1); ctor.StoreField(number.MakeConstructedReference(SignatureType.TypeParameter(0))); ctor.Return();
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
        foreach (var bytes in new[] { graph.Write(), image })
        {
            var assembly = Assembly.Load(bytes);
            var generic = assembly.GetType("Example.Payload`1")!;
            var matched = Activator.CreateInstance(generic.MakeGenericType(typeof(int)), [42]);
            var other = Activator.CreateInstance(generic.MakeGenericType(typeof(bool)), [42]);
            var method = assembly.ManifestModule.GetMethod("Probe")!;
            if (!ReferenceEquals(matched, method.Invoke(null, [matched])) || method.Invoke(null, [other]) is not null || method.Invoke(null, [null]) is not null)
                throw new Exception("constructed isinst differs from CLR box identity/null behavior");
            foreach (var name in new[] { "Main", "Null", "Mismatch" })
                if (!Equals(assembly.ManifestModule.GetMethod(name)!.Invoke(null, null), 42)) throw new Exception("CLR control failed");
        }
        using var pe = new PEReader(new MemoryStream(image));
        var md = pe.GetMetadataReader();
        var probeDefinition = md.GetMethodDefinition(md.MethodDefinitions.Single(h => md.GetString(md.GetMethodDefinition(h).Name) == "Probe"));
        var code = pe.GetMethodBody(probeDefinition.RelativeVirtualAddress).GetILBytes()!;
        var offset = Array.IndexOf(code, (byte)0x75);
        if (offset < 0 || BitConverter.ToUInt32(code, offset + 1) >> 24 != 0x1b) throw new Exception("isinst must use TypeSpec");
        File.WriteAllBytes(Path.Combine(output, "ConstructedIsinst.dll"), image);
        Console.WriteLine("PASS constructed value isinst TypeSpec, exact snapshot, box identity and CLR null/mismatch controls");
    }
}
