using System.Reflection;
using System.Reflection.Metadata;
using System.Reflection.Metadata.Ecma335;
using System.Reflection.PortableExecutable;
using NeoCLR.Metadata.Experimental.Model;
using AssemblyDefinition = NeoCLR.Metadata.Experimental.Model.AssemblyDefinition;
using AssemblyBuilder = NeoCLR.Metadata.Experimental.Model.AssemblyBuilder;

internal static class ExtendedFloatingBranchChecks
{
    internal static void Run()
    {
        FloatingPointChecks.Run();
        foreach (var (comparison, whenTrue, opcode, predicate) in new[] {
            (OpCode.Ceq, true, 0x3b, false), (OpCode.Ceq, false, 0x40, false),
            (OpCode.Clt, true, 0x3f, false), (OpCode.Clt, false, 0x41, false),
            (OpCode.Cgt, true, 0x3d, false), (OpCode.Cgt, false, 0x43, false),
            (OpCode.Clt_Un, true, 0x44, true), (OpCode.Clt_Un, false, 0x3c, true),
            (OpCode.Cgt_Un, true, 0x42, true), (OpCode.Cgt_Un, false, 0x3e, true) })
        {
            foreach (bool single in new[] { false, true })
            {
                var graph = new AssemblyBuilder(new("FloatBranch" + Guid.NewGuid().ToString("N"), new(1, 0, 0, 0)), new("System.Runtime", new(10, 0, 0, 0)));
                var main = graph.AddFunction("Main");
                graph.EntryPoint = main;
                var taken = main.DefineLabel();
                if (single) { main.GetILGenerator().LoadConstant(float.NaN); main.GetILGenerator().LoadConstant(0.0f); }
                else { main.GetILGenerator().LoadConstant(double.NaN); main.GetILGenerator().LoadConstant(0.0); }
                main.Emit(comparison); main.Emit(whenTrue ? OpCode.Brtrue : OpCode.Brfalse, taken);
                main.LoadConstant(0); main.Return();
                main.MarkLabel(taken); main.LoadConstant(1); main.Return();
                var image = graph.WriteExtendedCliAssembly();
                using var pe = new PEReader(new MemoryStream(image));
                var method = pe.GetMetadataReader().GetMethodDefinition(MetadataTokens.MethodDefinitionHandle(1));
                var bytes = pe.GetMethodBody(method.RelativeVirtualAddress).GetILBytes()!;
                if (bytes[single ? 10 : 18] != opcode) throw new Exception("incorrect floating branch encoding");
                if (!AssemblyDefinition.ReadExtendedCliAssembly(image).WriteExtendedCliAssembly().SequenceEqual(image))
                    throw new Exception("floating snapshot changed");
                var cli = Assembly.Load(graph.Write());
                if ((int)cli.EntryPoint!.Invoke(null, null)! != (predicate == whenTrue ? 1 : 0))
                    throw new Exception(".NET unordered branch semantics changed");
            }
        }
        var mixed = new AssemblyBuilder(new("MixedFloat", new(1, 0, 0, 0)), new("System.Runtime", new(10, 0, 0, 0)));
        var compare = mixed.AddFunction("Compare", new(PrimitiveType.Int32, [PrimitiveType.Single, PrimitiveType.Double]));
        var il = compare.GetILGenerator();
        il.LoadArgument(0); il.LoadArgument(1); il.Emit(OpCode.Ceq); il.Return();
        _ = mixed.WriteExtendedCliAssembly();
        var mixedCli = Assembly.Load(mixed.Write());
        if ((int)mixedCli.ManifestModule.GetMethod("Compare")!.Invoke(null, [0.0f, -0.0])! != 1)
            throw new Exception("Single and Double did not share the F category");
        Console.WriteLine("PASS floating authoring, all branch mappings, snapshots and .NET execution");
    }
}
