using System.Reflection;
using System.Reflection.Metadata;
using System.Reflection.Metadata.Ecma335;
using System.Reflection.PortableExecutable;
using NeoCLR.Metadata.Experimental.Model;
using AssemblyBuilder = NeoCLR.Metadata.Experimental.Model.AssemblyBuilder;
using AssemblyDefinition = NeoCLR.Metadata.Experimental.Model.AssemblyDefinition;

internal static class ExtendedPointerChecks
{
    internal static void Run(string output)
    {
        Directory.CreateDirectory(output);
        var core = typeof(object).Assembly.GetName();
        var graph = new AssemblyBuilder(new("Pointers", new(1, 0, 0, 0)), new(core.Name!, core.Version!));
        var owner = graph.AddGenericValueType("Example", "Cell", ["T"]);
        var pointer = SignatureType.PointerTo(SignatureType.TypeParameter(0));
        var field = owner.AddField("Pointer", pointer, FieldVisibility.Public);
        var echo = owner.AddMethod("Echo", new(pointer, [pointer]));
        echo.LoadArgument(0);
        echo.Return();
        var same = owner.AddMethod("Same", new(PrimitiveType.Boolean, [pointer, pointer]));
        same.LoadArgument(0); same.LoadArgument(1); same.Emit(OpCode.Ceq); same.Return();
        var main = graph.AddFunction("Main", new(PrimitiveType.Int32, []));
        var local = main.DeclareLocal(owner.MakeGenericInstance(PrimitiveType.Int32));
        main.LoadLocalAddress(local);
        main.InitializeObject(owner.MakeGenericInstance(PrimitiveType.Int32));
        main.LoadLocal(local);
        main.LoadField(field.MakeConstructedReference(PrimitiveType.Int32));
        main.Call(echo.MakeConstructedReference([PrimitiveType.Int32]));
        main.GetILGenerator().Duplicate();
        main.Call(same.MakeConstructedReference([PrimitiveType.Int32]));
        var sameLabel = main.GetILGenerator().DefineLabel();
        main.GetILGenerator().Emit(OpCode.Brtrue, sameLabel);
        main.LoadConstant(0); main.Return();
        main.GetILGenerator().MarkLabel(sameLabel);
        main.LoadConstant(42);
        main.Return();
        foreach (var (name, type) in new[] { ("VoidPointer", SignatureType.PointerTo(PrimitiveType.Void)), ("NestedPointer", SignatureType.PointerTo(SignatureType.PointerTo(PrimitiveType.Int32))) })
        {
            var method = graph.AddFunction(name, new(type, [type]));
            method.LoadArgument(0);
            method.Return();
        }
        var intPointer = SignatureType.PointerTo(PrimitiveType.Int32);
        foreach (var name in new[] { "Equal", "BranchEqual", "BranchNotEqual" })
        {
            var comparison = graph.AddFunction(name, new(PrimitiveType.Boolean, [intPointer, intPointer]));
            var il = comparison.GetILGenerator();
            il.LoadArgument(0); il.LoadArgument(1);
            if (name == "Equal") il.Emit(OpCode.Ceq);
            else
            {
                var yes = il.DefineLabel();
                il.Emit(OpCode.Ceq);
                il.Emit(name == "BranchEqual" ? OpCode.Brtrue : OpCode.Brfalse, yes);
                il.LoadConstant(0); il.Return();
                il.MarkLabel(yes); il.LoadConstant(1);
            }
            il.Return();
        }
        var image = graph.WriteExtendedCliAssembly();
        var snapshot = AssemblyDefinition.ReadExtendedCliAssembly(image);
        var loadedField = snapshot.MainModule.Types.Single(t => t.Name == "Cell`1").Fields.Single();
        if (!loadedField.TryGetSignature(out var loadedType) || loadedType!.PointerElement?.TypeParameterIndex != 0)
            throw new Exception("pointer field facade lost owner scope");
        if (!snapshot.WriteExtendedCliAssembly().SequenceEqual(image)) throw new Exception("pointer snapshot changed");
        if ((int)Assembly.Load(image).ManifestModule.GetMethod("Main")!.Invoke(null, null)! != 42) throw new Exception("CLR pointer control differs");
        var comparisons = Assembly.Load(image);
        foreach (var name in new[] { "Equal", "BranchEqual", "BranchNotEqual" })
        foreach (var (left, right) in new[] { (0, 0), (1, 1), (1, 2), (0, 1), (1, 0) })
        {
            var control = new System.Reflection.Emit.DynamicMethod("PointerControl", typeof(bool), []);
            var il = control.GetILGenerator();
            il.Emit(System.Reflection.Emit.OpCodes.Ldc_I4, left);
            il.Emit(System.Reflection.Emit.OpCodes.Conv_U);
            il.Emit(System.Reflection.Emit.OpCodes.Ldc_I4, right);
            il.Emit(System.Reflection.Emit.OpCodes.Conv_U);
            il.Emit(System.Reflection.Emit.OpCodes.Call, comparisons.ManifestModule.GetMethod(name)!);
            il.Emit(System.Reflection.Emit.OpCodes.Ret);
            if ((bool)control.Invoke(null, null)! != ((left == right) != (name == "BranchNotEqual")))
                throw new Exception("CLR pointer equality differs");
        }
        File.WriteAllBytes(Path.Combine(output, "Pointers.dll"), image);
        using var pe = new PEReader(new MemoryStream(image));
        var md = pe.GetMetadataReader();
        var equality = md.MethodDefinitions.Select(md.GetMethodDefinition)
            .Single(m => md.GetString(m.Name) == "Equal");
        var equalitySignature = md.GetBlobBytes(equality.Signature);
        if (!equalitySignature.SequenceEqual(new byte[] { 0, 2, 2, 15, 8, 15, 8 }))
            throw new Exception("unexpected equality signature");
        var mixed = (byte[])image.Clone();
        var mixedOffset = pe.PEHeaders.MetadataStartOffset + md.GetHeapMetadataOffset(HeapIndex.Blob)
            + MetadataTokens.GetHeapOffset(equality.Signature) + 7;
        mixed[mixedOffset] = 4; // The second parameter is now SByte*, not Int32*.
        File.WriteAllBytes(Path.Combine(output, "MixedPointerTargets.dll"), mixed);
        var signature = md.GetFieldDefinition(md.FieldDefinitions.Single()).Signature;
        var offset = pe.PEHeaders.MetadataStartOffset + md.GetHeapMetadataOffset(HeapIndex.Blob) + MetadataTokens.GetHeapOffset(signature);
        if (!image.AsSpan(offset, 5).SequenceEqual(new byte[] { 4, 6, 15, 19, 0 })) throw new Exception("unexpected field blob");
        foreach (var (name, position, value) in new[] { ("InvalidTarget", 3, (byte)14), ("OutOfScope", 4, (byte)32) })
        {
            var bad = (byte[])image.Clone();
            bad[offset + position] = value;
            try { AssemblyDefinition.ReadExtendedCliAssembly(bad); throw new Exception("malformed pointer accepted"); }
            catch (InvalidDataException) { }
            File.WriteAllBytes(Path.Combine(output, name + ".dll"), bad);
        }
        Console.WriteLine("PASS generic pointer storage and parameter/return flow with CLR control");
    }
}
