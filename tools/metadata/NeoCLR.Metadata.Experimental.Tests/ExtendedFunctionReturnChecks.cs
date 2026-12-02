using System.Reflection.Metadata;
using System.Reflection.Metadata.Ecma335;
using System.Reflection.PortableExecutable;
using System.Text.Json;
using NeoCLR.Metadata.Experimental.Model;
using AssemblyBuilder = NeoCLR.Metadata.Experimental.Model.AssemblyBuilder;
using AssemblyDefinition = NeoCLR.Metadata.Experimental.Model.AssemblyDefinition;

internal static class ExtendedFunctionReturnChecks
{
    internal static void Run(string output)
    {
        Directory.CreateDirectory(output);
        var host = typeof(object).Assembly.GetName();
        var graph = new AssemblyBuilder(new("FunctionReturns", new(1, 0, 0, 0)), new(host.Name!, host.Version!));
        graph.AddValueType("System", "Int32").SetNativePrimitive(PrimitiveType.Int32);
        var projected = SignatureType.FunctionReturn(SignatureType.MethodParameter(0));
        var echo = graph.AddFunction("Echo", new(projected, [projected], ["T"]));
        echo.SetSpecialConstraints(0, TypeParameterConstraints.FunctionType);
        echo.GetILGenerator().LoadTypeToken(projected); echo.Emit(OpCode.Pop);
        echo.GetILGenerator().LoadTypeToken(SignatureType.Function(new(projected, []))); echo.Emit(OpCode.Pop);
        var local = echo.DeclareLocal(projected);
        echo.LoadArgument(0); echo.StoreLocal(local); echo.LoadLocal(local); echo.Return();
        var owner = graph.AddGenericClass("Example", "Projector", ["T"]);
        owner.SetSpecialConstraints(0, TypeParameterConstraints.FunctionType);
        var ownerResult = SignatureType.FunctionReturn(SignatureType.TypeParameter(0));
        var projectedField = owner.AddField("Item", ownerResult);
        owner.AddField("Nested", SignatureType.Function(new(ownerResult, [])));
        var forward = owner.AddMethod("Forward", new(ownerResult, [ownerResult]));
        forward.LoadArgument(0); forward.Return();
        var shape = SignatureType.Function(new(PrimitiveType.Int32, []));
        if (projectedField.MakeConstructedReference(shape).FieldType != PrimitiveType.Int32)
            throw new Exception("local projected field substitution lost");
        var caller = new AssemblyBuilder(new("ProjectedFieldCaller", new(1, 0, 0, 0)), graph.CoreLibrary);
        var importedOwner = caller.CreateTypeReference(graph.Identity, graph.CoreLibrary, new string('a', 64), "Example", "Projector`1", 1);
        caller.SetSpecialConstraints(importedOwner, 0, TypeParameterConstraints.FunctionType);
        var importedField = caller.CreateFieldReference(importedOwner, "Item", ownerResult, 0);
        try { importedField.MakeConstructedReference(PrimitiveType.Int32); throw new Exception("non-function owner argument accepted"); }
        catch (ArgumentException) { }
        try { caller.CreateFieldReference(importedOwner, "BadScope", SignatureType.FunctionReturn(SignatureType.TypeParameter(1)), 1); throw new Exception("out-of-scope projection accepted"); }
        catch (ArgumentException) { }
        var closedField = importedField.MakeConstructedReference(shape);
        if (closedField.FieldType != PrimitiveType.Int32)
            throw new Exception("imported projected field substitution lost");
        var read = caller.AddFunction("Read", new(PrimitiveType.Int32, [importedOwner.MakeGenericInstance(shape)]));
        read.LoadArgument(0); read.LoadField(closedField); read.Return();
        var callerImage = caller.WriteExtendedCliAssembly();
        if (!AssemblyDefinition.ReadExtendedCliAssembly(callerImage).WriteExtendedCliAssembly().SequenceEqual(callerImage))
            throw new Exception("projected field reference snapshot lost");
        _ = caller.WriteNativeAssembly();
        var main = graph.AddFunction("Main", new(PrimitiveType.Int32, []));
        main.LoadConstant(42); main.GetILGenerator().Call(echo.MakeGenericInstance(shape)); main.Return();
        var ownerMain = graph.AddFunction("Owner", new(PrimitiveType.Int32, []));
        ownerMain.LoadConstant(42); ownerMain.GetILGenerator().Call(forward.MakeConstructedReference([shape])); ownerMain.Return();
        var image = graph.WriteExtendedCliAssembly();
        var snapshot = AssemblyDefinition.ReadExtendedCliAssembly(image);
        if (!snapshot.WriteExtendedCliAssembly().SequenceEqual(image)) throw new Exception("snapshot changed");
        var loaded = snapshot.MainModule.Functions.Single(m => m.Name == "Echo");
        if (!loaded.TryGetSignature(out var signature) || signature!.ReturnType.FunctionReturnOperand?.MethodParameterIndex != 0)
            throw new Exception("open projection lost");
        foreach (var dependencySnapshot in new[] {
            snapshot,
            AssemblyDefinition.ReadNativeAssembly(NeoCLR.Metadata.Experimental.NativeModuleContainer.WriteBinary(graph.WriteNativeAssembly())) })
        {
            var importer = new AssemblyBuilder(new("ProjectedFunctionCaller", new(1, 0, 0, 0)), graph.CoreLibrary);
            var importedEcho = importer.ImportReference(dependencySnapshot.MainModule.Functions.Single(m => m.Name == "Echo"), graph.CoreLibrary);
            var call = importedEcho.MakeGenericInstance(shape);
            if (call.Signature.ReturnType != PrimitiveType.Int32 || call.Signature.ParameterTypes.Single() != PrimitiveType.Int32)
                throw new Exception("imported function projection substitution lost");
            try { importedEcho.MakeGenericInstance(PrimitiveType.Int32); throw new Exception("imported function constraint lost"); }
            catch (ArgumentException) { }
            var importedMain = importer.AddFunction("Main", new(PrimitiveType.Int32, []));
            importedMain.LoadConstant(42); importedMain.Call(call); importedMain.Return();
            var importedImage = importer.WriteExtendedCliAssembly();
            if (!AssemblyDefinition.ReadExtendedCliAssembly(importedImage).WriteExtendedCliAssembly().SequenceEqual(importedImage))
                throw new Exception("imported projected function snapshot lost");
        }
        using var pe = new PEReader(new MemoryStream(image));
        var md = pe.GetMetadataReader();
        var method = md.GetMethodDefinition(md.MethodDefinitions.Single(h => md.GetString(md.GetMethodDefinition(h).Name) == "Echo"));
        var bytes = md.GetBlobBytes(method.Signature);
        var offset = Array.IndexOf(bytes, (byte)0x55);
        if (offset < 0) throw new Exception("missing projection signature");
        int blob = pe.PEHeaders.MetadataStartOffset + md.GetHeapMetadataOffset(HeapIndex.Blob) + MetadataTokens.GetHeapOffset(method.Signature);
        if (image[blob] >= 128) throw new Exception("expected short blob");
        var operand = blob + 1 + offset + 1;
        var bad = (byte[])image.Clone(); bad[operand] = 8;
        try { AssemblyDefinition.ReadExtendedCliAssembly(bad); throw new Exception("non-variable projection accepted"); }
        catch (InvalidDataException) { }
        File.WriteAllBytes(Path.Combine(output, "FunctionReturns.dll"), image);
        File.WriteAllText(Path.Combine(output, "report.json"), JsonSerializer.Serialize(new { Operand = operand, Features = image.AsSpan().IndexOf("NXMD"u8) + 8 }) + "\n");
        Console.WriteLine("PASS method/type result projections, locals/nested fields, snapshots and malformed operand rejection");
    }
}
