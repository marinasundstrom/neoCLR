using System.Reflection;
using System.Reflection.Metadata;
using System.Reflection.PortableExecutable;
using NeoCLR.Metadata.Experimental.Model;
using AssemblyBuilder = NeoCLR.Metadata.Experimental.Model.AssemblyBuilder;

internal static class ExtendedStringScopeAudit
{
    internal static void Run(string output)
    {
        Directory.CreateDirectory(output);
        foreach (var scenario in new[] { "SameReference", "RepeatedLiteral", "NullArrayLoad", "NullArrayStore", "NullArrayReturn" })
        {
            var graph = new AssemblyBuilder(new("StringScope" + scenario, new(1, 0, 0, 0)), new("System.Runtime", new(1, 0, 0, 0)));
            var main = graph.AddFunction("Main", new(PrimitiveType.Int32, []));
            if (scenario == "NullArrayReturn") {
                var inner = graph.AddFunction("Read", new(PrimitiveType.String, []));
                inner.LoadDefault(SignatureType.ArrayOf(PrimitiveType.String));
                inner.LoadConstant(0); inner.LoadArrayElement(PrimitiveType.String); inner.Return();
                main.Call(inner); main.Emit(OpCode.Pop); main.LoadConstant(42);
            } else if (scenario.StartsWith("NullArray")) {
                main.LoadDefault(SignatureType.ArrayOf(PrimitiveType.String));
                main.LoadConstant(0);
                if (scenario == "NullArrayStore") {
                    main.LoadDefault(PrimitiveType.String);
                    main.StoreArrayElement(PrimitiveType.String);
                } else {
                    main.LoadArrayElement(PrimitiveType.String);
                    main.Emit(OpCode.Pop);
                }
                main.LoadConstant(42);
            } else {
                main.Emit(OpCode.Ldstr, "same text");
                if (scenario == "SameReference") main.Emit(OpCode.Dup);
                else main.Emit(OpCode.Ldstr, "same text");
                main.Emit(OpCode.Ceq);
                main.LoadConstant(42);
                main.Emit(OpCode.Mul);
            }
            main.Return();
            graph.EntryPoint = main;
            var image = graph.WriteExtendedCliAssembly();
            if (scenario.StartsWith("NullArray")) image = ExtendedCompactArrayChecks.Compact(image, out _, 0x9a, 0xa2);
            using (var pe = new PEReader(new MemoryStream(image))) {
                var metadata = pe.GetMetadataReader();
                if (metadata.TypeReferences.Select(metadata.GetTypeReference).Any(t => metadata.GetString(t.Name) == "Object"))
                    throw new Exception("scope audit must not contain an Object TypeRef");
            }
            if (!NeoCLR.Metadata.Experimental.Model.AssemblyDefinition.ReadExtendedCliAssembly(image).WriteExtendedCliAssembly().SequenceEqual(image))
                throw new Exception("scope audit snapshot differs");
            var loaded = Assembly.Load(image);
            try {
                var result = (int)loaded.ManifestModule.GetMethod("Main")!.Invoke(null, null)!;
                if (scenario.StartsWith("NullArray") || result != 42) throw new Exception("unexpected CLR result");
                Console.WriteLine(scenario + ": CLR 42");
            } catch (TargetInvocationException e) when (scenario.StartsWith("NullArray") && e.InnerException is NullReferenceException) {
                Console.WriteLine(scenario + ": CLR NullReferenceException");
            }
            File.WriteAllBytes(Path.Combine(output, scenario + ".dll"), image);
        }
    }
}
