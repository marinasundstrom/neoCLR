using System.Reflection;
using NeoCLR.Metadata.Experimental.Model;
using AssemblyBuilder = NeoCLR.Metadata.Experimental.Model.AssemblyBuilder;
using AssemblyDefinition = NeoCLR.Metadata.Experimental.Model.AssemblyDefinition;

internal static class ExtendedNativeLengthChecks
{
    internal static void RunRaven(string providerPath, string output)
    {
        var provider = AssemblyDefinition.ReadExtendedCliAssembly(File.ReadAllBytes(providerPath));
        var core = new AssemblyIdentity("System.Runtime", new(1, 0, 0, 0));
        var graph = new AssemblyBuilder(new("RavenNativeLengthHarness", new(1, 0, 0, 0)), core);
        var length = graph.ImportReference(provider.MainModule.Functions.Single(f => f.Name == "Length"), core);
        var main = graph.AddFunction("Main", new(PrimitiveType.Int32, []));
        main.Call(length); main.NewArray(PrimitiveType.Int32); main.LoadArrayLength();
        main.LoadConstant(42); main.Emit(OpCode.Mul); main.Return();
        graph.EntryPoint = main;
        File.WriteAllBytes(output, graph.WriteExtendedCliAssembly());
        Console.WriteLine("PASS Raven native-length provider harness emission");
    }

    internal static void Run(string output)
    {
        Directory.CreateDirectory(output);
        foreach (var kind in new[] { "Byte", "Int32", "String", "Jagged" })
        {
            var graph = new AssemblyBuilder(new("NativeLength" + kind, new(1, 0, 0, 0)), new("System.Runtime", new(1, 0, 0, 0)));
            SignatureType element = kind switch {
                "Byte" => PrimitiveType.Byte, "Int32" => PrimitiveType.Int32,
                "String" => PrimitiveType.String, _ => SignatureType.ArrayOf(PrimitiveType.Byte)
            };
            foreach (var (name, length) in new[] { ("Main", 1L), ("Zero", 0L), ("Negative", -1L), ("High", 4294967296L) })
            {
                var method = graph.AddFunction(name, new(PrimitiveType.Int32, []));
                method.Emit(OpCode.Ldc_I8, length); method.Emit(OpCode.Conv_I);
                method.NewArray(element);
                method.LoadArrayLength(); method.LoadConstant(42); method.Emit(OpCode.Mul); method.Return();
            }
            var fromLength = graph.AddFunction("FromLength", new(PrimitiveType.Int32, []));
            fromLength.LoadConstant(1); fromLength.NewArray(element);
            fromLength.Emit(OpCode.Ldlen); fromLength.NewArray(element);
            fromLength.LoadArrayLength(); fromLength.LoadConstant(42); fromLength.Emit(OpCode.Mul); fromLength.Return();
            var image = graph.WriteExtendedCliAssembly();
            if (!AssemblyDefinition.ReadExtendedCliAssembly(image).WriteExtendedCliAssembly().SequenceEqual(image)) throw new Exception("length snapshot differs");
            var loaded = Assembly.Load(image);
            foreach (var (name, expected) in new[] { ("Main", 42), ("Zero", 0), ("FromLength", 42) })
                if ((int)loaded.ManifestModule.GetMethod(name)!.Invoke(null, null)! != expected) throw new Exception("CLR length differs");
            foreach (var name in new[] { "Negative", "High" }) {
                try { loaded.ManifestModule.GetMethod(name)!.Invoke(null, null); throw new Exception("expected allocation failure"); }
                catch (TargetInvocationException e) when (e.InnerException is OverflowException || name == "High" && e.InnerException is OutOfMemoryException) {
                    Console.WriteLine(kind + "." + name + ": CLR " + e.InnerException!.GetType().Name);
                }
            }
            File.WriteAllBytes(Path.Combine(output, kind + ".dll"), image);
        }
        Console.WriteLine("PASS native allocation lengths, direct ldlen, zero/one and snapshots");
    }
}
