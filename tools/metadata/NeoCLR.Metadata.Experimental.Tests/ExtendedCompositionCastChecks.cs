using System.Reflection.Metadata;
using System.Reflection.Metadata.Ecma335;
using System.Reflection.PortableExecutable;
using NeoCLR.Metadata.Experimental.Model;
using AssemblyDefinition = NeoCLR.Metadata.Experimental.Model.AssemblyDefinition;

internal static class ExtendedCompositionCastChecks
{
    internal static void Run(string output, string? corePath = null)
    {
        Directory.CreateDirectory(output);
        var host = typeof(object).Assembly.GetName();
        var core = corePath is null ? new AssemblyIdentity(host.Name!, host.Version!)
            : AssemblyDefinition.ReadExtendedCliAssembly(File.ReadAllBytes(corePath)).Identity;
        foreach (var scenario in new[] { "Narrow", "Test", "Mismatch", "NullCast", "NullTest", "FailedCast" })
        {
            var graph = new AssemblyBuilder(new("Composition" + scenario, new(1, 0, 0, 0)), core);
            var first = graph.AddInterface("Example", "First");
            var get = first.AddInterfaceMethod("Get", new(PrimitiveType.Int32, []));
            var second = graph.AddInterface("Example", "Second");
            var both = graph.AddClass("Example", "Both");
            both.AddInterfaceImplementation(first); both.AddInterfaceImplementation(second);
            var ctor = both.AddConstructor([]); ctor.Return();
            var implementation = both.AddInstanceMethod("Get", new(PrimitiveType.Int32, []));
            implementation.LoadConstant(42); implementation.Return();
            var neither = graph.AddClass("Example", "Neither");
            var otherCtor = neither.AddConstructor([]); otherCtor.Return();
            var union = graph.CreateExperimentalReferenceComposition(ReferenceCompositionKind.Union, first, second);
            var intersection = graph.CreateExperimentalReferenceComposition(ReferenceCompositionKind.Intersection, first, second);
            var main = graph.AddFunction("Main", new(PrimitiveType.Int32, []));
            if (scenario.StartsWith("Null")) main.LoadDefault(both);
            else main.NewObject(scenario is "Mismatch" or "FailedCast" ? otherCtor : ctor);
            if (scenario == "Narrow")
            {
                main.CastReference(union);
                var local = main.DeclareLocal(union); main.StoreLocal(local); main.LoadLocal(local);
                main.CastReference(intersection); main.CastReference(first); main.CallVirtual(get);
            }
            else
            {
                bool test = scenario is "Test" or "Mismatch" or "NullTest";
                main.Emit(test ? OpCode.Isinst : OpCode.Castclass, scenario == "FailedCast" ? intersection : union);
                main.Emit(OpCode.ReferenceIsNull);
                if (scenario == "Test") { main.LoadConstant(0); main.Emit(OpCode.Ceq); }
                main.LoadConstant(42); main.Emit(OpCode.Mul);
            }
            main.Return(); graph.EntryPoint = main;
            File.WriteAllBytes(Path.Combine(output, scenario + ".neox"), NeoCLR.Metadata.Experimental.NativeModuleContainer.WriteBinary(graph.WriteNativeAssembly()));
            var image = graph.WriteExtendedCliAssembly();
            var snapshot = AssemblyDefinition.ReadExtendedCliAssembly(image);
            if (!snapshot.WriteExtendedCliAssembly().SequenceEqual(image)) throw new Exception("cast snapshot differs");
            using var pe = new PEReader(new MemoryStream(image));
            var md = pe.GetMetadataReader();
            var method = md.MethodDefinitions.Select(md.GetMethodDefinition).Single(m => md.GetString(m.Name) == "Main");
            var il = pe.GetMethodBody(method.RelativeVirtualAddress).GetILBytes()!;
            // Each case begins with newobj/typed default, then a structural cast or test.
            bool found = false;
            for (int i = 0; i + 4 < il.Length; i++)
                if (il[i] is 0x74 or 0x75 && il[i + 4] == 0x1b)
                {
                    var token = BitConverter.ToInt32(il, i + 1);
                    var signature = md.GetBlobBytes(md.GetTypeSpecification((TypeSpecificationHandle)MetadataTokens.Handle(token)).Signature);
                    if (signature[0] is 0x51 or 0x52) found = true;
                }
            if (!found) throw new Exception("structural cast/test TypeSpec missing");
            File.WriteAllBytes(Path.Combine(output, scenario + ".dll"), image);
        }
        Console.WriteLine("PASS structural cast/test TypeSpec operands and exact snapshots");
    }
}
