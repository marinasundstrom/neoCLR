using System.Reflection;
using NeoCLR.Metadata.Experimental.Model;
using AssemblyBuilder = NeoCLR.Metadata.Experimental.Model.AssemblyBuilder;
using AssemblyDefinition = NeoCLR.Metadata.Experimental.Model.AssemblyDefinition;

internal static class ExtendedReferenceCompactArrayChecks
{
    internal static void Run(string output)
    {
        Directory.CreateDirectory(output);
        foreach (var kind in new[] { "Class", "Object", "String", "Jagged" })
        {
            var graph = new AssemblyBuilder(new("CompactReference" + kind, new(1, 0, 0, 0)), new("System.Runtime", new(1, 0, 0, 0)));
            var item = graph.AddClass("Example", "Item");
            var ctor = item.AddConstructor([]);
            ctor.Return();
            SignatureType element = kind switch {
                "Class" => item,
                "Object" => graph.CoreObjectType,
                "String" => PrimitiveType.String,
                _ => SignatureType.ArrayOf(PrimitiveType.Byte)
            };
            var main = graph.AddFunction("Main", new(PrimitiveType.Int32, []));
            var array = main.DeclareLocal(SignatureType.ArrayOf(element));
            var value = main.DeclareLocal(element);
            if (kind == "String") main.Emit(OpCode.Ldstr, "reference value");
            else if (kind == "Jagged") { main.LoadConstant(1); main.NewArray(PrimitiveType.Byte); }
            else main.NewObject(ctor);
            // Select the Object view explicitly, as required by bootstrap-root authoring.
            if (kind == "Object") main.Emit(OpCode.Castclass, element);
            main.StoreLocal(value);
            main.LoadConstant(1);
            main.NewArray(element);
            main.StoreLocal(array);
            main.LoadLocal(array);
            main.LoadConstant(0);
            main.LoadArrayElement(element);
            main.LoadDefault(element);
            main.Emit(OpCode.Ceq);
            main.LoadLocal(array);
            main.LoadConstant(0);
            main.LoadLocal(value);
            main.StoreArrayElement(element);
            main.LoadLocal(array);
            main.LoadConstant(0);
            main.LoadArrayElement(element);
            main.LoadLocal(value);
            main.Emit(OpCode.Ceq);
            main.Emit(OpCode.And);
            main.LoadLocal(array);
            main.LoadConstant(0);
            main.LoadDefault(element);
            main.StoreArrayElement(element);
            main.LoadLocal(array);
            main.LoadConstant(0);
            main.LoadArrayElement(element);
            main.LoadDefault(element);
            main.Emit(OpCode.Ceq);
            main.Emit(OpCode.And);
            main.LoadConstant(42);
            main.Emit(OpCode.Mul);
            main.Return();
            foreach (var name in new[] { "Null", "Bounds" })
            {
                var method = graph.AddFunction(name, new(PrimitiveType.Int32, []));
                if (name == "Null") method.LoadDefault(SignatureType.ArrayOf(element));
                else { method.LoadConstant(0); method.NewArray(element); }
                method.LoadConstant(0);
                method.LoadArrayElement(element);
                method.Emit(OpCode.Pop);
                method.LoadConstant(42);
                method.Return();
            }
            var image = ExtendedCompactArrayChecks.Compact(graph.WriteExtendedCliAssembly(), out var count, 0x9a, 0xa2);
            if (count != 7) throw new Exception("reference operation count differs");
            if (!AssemblyDefinition.ReadExtendedCliAssembly(image).WriteExtendedCliAssembly().SequenceEqual(image))
                throw new Exception("reference compact snapshot differs");
            var loaded = Assembly.Load(image);
            if ((int)loaded.ManifestModule.GetMethod("Main")!.Invoke(null, null)! != 42)
                throw new Exception("CLR reference array differs: " + kind);
            foreach (var (name, error) in new[] { ("Null", typeof(NullReferenceException)), ("Bounds", typeof(IndexOutOfRangeException)) })
            {
                try { loaded.ManifestModule.GetMethod(name)!.Invoke(null, null); throw new Exception("expected " + error.Name); }
                catch (TargetInvocationException e) when (e.InnerException?.GetType() == error) { }
            }
            File.WriteAllBytes(Path.Combine(output, kind + ".dll"), image);
        }
        var invalid = new AssemblyBuilder(new("InvalidReferenceArray", new(1, 0, 0, 0)), new("System.Runtime", new(1, 0, 0, 0)));
        var invalidMain = invalid.AddFunction("Main", new(PrimitiveType.Int32, []));
        invalidMain.LoadConstant(1);
        invalidMain.NewArray(PrimitiveType.Int32);
        invalidMain.LoadConstant(0);
        invalidMain.LoadArrayElement(PrimitiveType.Int32);
        invalidMain.Return();
        // Deliberately invalid IL: a reference load cannot read scalar storage.
        File.WriteAllBytes(Path.Combine(output, "InvalidScalar.dll"),
            ExtendedCompactArrayChecks.Compact(invalid.WriteExtendedCliAssembly(), out _, 0x9a, 0xa2));
        Console.WriteLine("PASS compact reference arrays: default/null stores, identity, null/bounds and snapshots");
    }
}
