using System.Reflection;
using NeoCLR.Metadata.Experimental.Model;
using AssemblyBuilder = NeoCLR.Metadata.Experimental.Model.AssemblyBuilder;
using AssemblyDefinition = NeoCLR.Metadata.Experimental.Model.AssemblyDefinition;

internal static class ExtendedNativeIndexChecks
{
    internal static void RunRaven(string providerPath, string output)
    {
        var provider = AssemblyDefinition.ReadExtendedCliAssembly(File.ReadAllBytes(providerPath));
        var core = new AssemblyIdentity("System.Runtime", new(1, 0, 0, 0));
        var app = new AssemblyBuilder(new("RavenNativeIndexHarness", new(1, 0, 0, 0)), core);
        var index = app.ImportReference(provider.MainModule.Functions.Single(f => f.Name == "Index"), core);
        var value = app.ImportReference(provider.MainModule.Functions.Single(f => f.Name == "Value"), core);
        var main = app.AddFunction("Main", new(PrimitiveType.Int32, []));
        var array = main.DeclareLocal(SignatureType.ArrayOf(PrimitiveType.Int32));
        main.LoadConstant(1); main.NewArray(PrimitiveType.Int32); main.StoreLocal(array);
        main.LoadLocal(array); main.Call(index); main.Call(value); main.StoreArrayElement(PrimitiveType.Int32);
        main.LoadLocal(array); main.Call(index); main.LoadArrayElement(PrimitiveType.Int32); main.Return();
        app.EntryPoint = main;
        File.WriteAllBytes(output, app.WriteExtendedCliAssembly());
        Console.WriteLine("PASS Raven native-index provider harness emission");
    }

    internal static void Run(string output)
    {
        Directory.CreateDirectory(output);
        foreach (var element in new[] { PrimitiveType.Int32, PrimitiveType.String })
        {
            var graph = new AssemblyBuilder(new("NativeIndex" + element, new(1, 0, 0, 0)), new("System.Runtime", new(1, 0, 0, 0)));
            // Declare the core Object scope through ordinary class ancestry.
            graph.AddClass("Example", "ScopeAnchor");
            void Index(MethodBuilder method, long value) {
                method.Emit(OpCode.Ldc_I8, value);
                method.Emit(OpCode.Conv_I);
            }
            void Value(MethodBuilder method) {
                if (element == PrimitiveType.String) method.Emit(OpCode.Ldstr, "stored");
                else method.LoadConstant(42);
            }
            var main = graph.AddFunction("Main", new(PrimitiveType.Int32, []));
            var array = main.DeclareLocal(SignatureType.ArrayOf(element));
            var expected = main.DeclareLocal(element);
            Value(main); main.StoreLocal(expected);
            main.LoadConstant(1); main.NewArray(element); main.StoreLocal(array);
            main.LoadLocal(array); Index(main, 0); main.LoadLocal(expected); main.StoreArrayElement(element);
            main.LoadLocal(array); Index(main, 0); main.LoadArrayElement(element);
            main.LoadLocal(expected);
            main.Emit(OpCode.Ceq);
            if (element == PrimitiveType.Int32) {
                main.LoadLocal(array); Index(main, 0); main.Emit(OpCode.Ldelema, element);
                main.Emit(OpCode.Ldobj, element); main.LoadConstant(42); main.Emit(OpCode.Ceq); main.Emit(OpCode.And);
            }
            main.LoadConstant(42); main.Emit(OpCode.Mul); main.Return();
            var names = new List<string>();
            foreach (var operation in element == PrimitiveType.Int32 ? new[] { "Read", "Write", "Address" } : new[] { "Read", "Write" })
            foreach (var (suffix, index, isNull) in new[] { ("High", 4294967296L, false), ("Negative", -1L, false), ("Null", 0L, true), ("NegativeNull", -1L, true), ("HighNull", 4294967296L, true), ("NegativeI4Null", -1L, true) })
            {
                var name = operation + suffix;
                names.Add(name);
                var method = graph.AddFunction(name, new(PrimitiveType.Int32, []));
                if (isNull) method.LoadDefault(SignatureType.ArrayOf(element));
                else { method.LoadConstant(1); method.NewArray(element); }
                if (suffix == "NegativeI4Null") method.LoadConstant(-1);
                else Index(method, index);
                if (operation == "Write") { Value(method); method.StoreArrayElement(element); }
                else {
                    if (operation == "Address") method.Emit(OpCode.Ldelema, element);
                    else method.LoadArrayElement(element);
                    method.Emit(OpCode.Pop);
                }
                method.LoadConstant(42); method.Return();
            }
            var original = graph.WriteExtendedCliAssembly();
            foreach (var compact in new[] { false, true })
            {
                var image = compact ? ExtendedCompactArrayChecks.Compact(original, out _, element == PrimitiveType.String ? (byte)0x9a : (byte)0x94, element == PrimitiveType.String ? (byte)0xa2 : (byte)0x9e) : original;
                // Assembly.Load(byte[]) isolates each executable control.
                if (!AssemblyDefinition.ReadExtendedCliAssembly(image).WriteExtendedCliAssembly().SequenceEqual(image)) throw new Exception("native index snapshot differs");
                var loaded = Assembly.Load(image);
                if ((int)loaded.ManifestModule.GetMethod("Main")!.Invoke(null, null)! != 42) throw new Exception("CLR native index differs");
                foreach (var name in names) {
                    try { loaded.ManifestModule.GetMethod(name)!.Invoke(null, null); throw new Exception("expected fault: " + name); }
                    catch (TargetInvocationException e) when (name.EndsWith("Null") ? e.InnerException is NullReferenceException : e.InnerException is IndexOutOfRangeException) { }
                }
                File.WriteAllBytes(Path.Combine(output, element + (compact ? "Compact" : "Typed") + ".dll"), image);
            }
        }
        Console.WriteLine("PASS typed/compact native indices, high bits, negative indices, nulls and address faults");
    }
}
