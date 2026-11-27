using System.Reflection;
using NeoCLR.Metadata.Experimental.Model;
using AssemblyBuilder = NeoCLR.Metadata.Experimental.Model.AssemblyBuilder;

internal static class ExtendedStringScopeAudit
{
    internal static void Run(string output)
    {
        Directory.CreateDirectory(output);
        foreach (var scenario in new[] { "SameReference", "RepeatedLiteral", "NullArrayLoad" })
        {
            var graph = new AssemblyBuilder(new("StringScope" + scenario, new(1, 0, 0, 0)), new("System.Runtime", new(1, 0, 0, 0)));
            var main = graph.AddFunction("Main", new(PrimitiveType.Int32, []));
            if (scenario == "NullArrayLoad") {
                main.LoadDefault(SignatureType.ArrayOf(PrimitiveType.String));
                main.LoadConstant(0);
                main.LoadArrayElement(PrimitiveType.String);
                main.Emit(OpCode.Pop);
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
            if (scenario == "NullArrayLoad") image = ExtendedCompactArrayChecks.Compact(image, out _, 0x9a, 0xa2);
            var loaded = Assembly.Load(image);
            try {
                var result = (int)loaded.ManifestModule.GetMethod("Main")!.Invoke(null, null)!;
                if (scenario == "NullArrayLoad" || result != 42) throw new Exception("unexpected CLR result");
                Console.WriteLine(scenario + ": CLR 42");
            } catch (TargetInvocationException e) when (scenario == "NullArrayLoad" && e.InnerException is NullReferenceException) {
                Console.WriteLine(scenario + ": CLR NullReferenceException");
            }
            File.WriteAllBytes(Path.Combine(output, scenario + ".dll"), image);
        }
    }
}
