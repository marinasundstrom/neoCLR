using System.Reflection;
using System.Reflection.Metadata;
using System.Reflection.Metadata.Ecma335;
using System.Reflection.PortableExecutable;
using NeoCLR.Metadata.Experimental.Model;
using AssemblyBuilder = NeoCLR.Metadata.Experimental.Model.AssemblyBuilder;
using AssemblyDefinition = NeoCLR.Metadata.Experimental.Model.AssemblyDefinition;

internal static class ExtendedGenericMethodChecks
{
    internal static void Run(string output)
    {
        Directory.CreateDirectory(output);
        var core = typeof(object).Assembly.GetName();
        var graph = new AssemblyBuilder(new("GenericMethods", new(1, 0, 0, 0)), new(core.Name!, core.Version!));
        graph.AddGenericClass("Example", "Marker", ["T"]);
        graph.AddValueType("System", "Int32").SetNativePrimitive(PrimitiveType.Int32);
        graph.AddValueType("System", "Double").SetNativePrimitive(PrimitiveType.Double);
        var parameter = SignatureType.MethodParameter(0);
        var echo = graph.AddFunction("Echo", new(parameter, [parameter], ["T"]));
        var il = echo.GetILGenerator();
        il.LoadTypeToken(parameter); il.Emit(OpCode.Pop);
        var local = il.DeclareLocal(parameter);
        il.LoadArgument(0); il.StoreLocal(local); il.LoadLocal(local); il.Return();
        var forward = graph.AddFunction("Forward", new(parameter, [parameter], ["U"]));
        forward.LoadArgument(0); forward.GetILGenerator().Call(echo.MakeGenericInstance(parameter)); forward.Return();
        var main = graph.AddFunction("Main", new(PrimitiveType.Int32, []));
        main.LoadConstant(42); main.GetILGenerator().Call(forward.MakeGenericInstance(PrimitiveType.Int32)); main.Return();
        var doubleMain = graph.AddFunction("DoubleMain", new(PrimitiveType.Int32, []));
        var d = doubleMain.GetILGenerator();
        d.LoadConstant(42.75); d.Call(forward.MakeGenericInstance(PrimitiveType.Double)); d.Emit(OpCode.Conv_I4); d.Return();
        var helper = graph.AddClass("Example", "Helper");
        var ctor = helper.AddConstructor(new MethodSignature(PrimitiveType.Void, [])); ctor.Return();
        var instance = helper.AddInstanceMethod("Echo", new(parameter, [parameter], ["V"]));
        instance.LoadArgument(1); instance.Return();
        var instanceMain = graph.AddFunction("InstanceMain", new(PrimitiveType.Int32, []));
        instanceMain.NewObject(ctor); instanceMain.LoadConstant(42);
        instanceMain.GetILGenerator().Call(instance.MakeGenericInstance(PrimitiveType.Int32)); instanceMain.Return();
        var pick = graph.AddFunction("Pick", new(PrimitiveType.Int32, []));
        pick.LoadConstant(1); pick.Return();
        var genericPick = graph.AddFunction("Pick", new(PrimitiveType.Int32, [], ["T"]));
        genericPick.LoadConstant(41); genericPick.Return();
        var overloadMain = graph.AddFunction("OverloadMain", new(PrimitiveType.Int32, []));
        overloadMain.GetILGenerator().Call(pick);
        overloadMain.GetILGenerator().Call(genericPick.MakeGenericInstance(PrimitiveType.Int32));
        overloadMain.GetILGenerator().Emit(OpCode.Add); overloadMain.Return();
        var other = graph.AddFunction("Other", new(PrimitiveType.Int32, []));
        other.LoadConstant(0); other.Return();
        var image = graph.WriteExtendedCliAssembly();
        var snapshot = AssemblyDefinition.ReadExtendedCliAssembly(image);
        if (!snapshot.WriteExtendedCliAssembly().SequenceEqual(image)) throw new Exception("generic method snapshot changed");
        var loadedEcho = snapshot.MainModule.Functions.Single(m => m.Name == "Echo");
        if (loadedEcho.GenericArity != 1 || !loadedEcho.TryGetSignature(out var loadedSignature) || loadedSignature!.GenericParameterNames.Single() != "T")
            throw new Exception("generic method public signature lost");
        var cli = Assembly.Load(image);
        foreach (var name in new[] { "Main", "DoubleMain", "InstanceMain", "OverloadMain" })
            if ((int)cli.ManifestModule.GetMethod(name)!.Invoke(null, null)! != 42)
                throw new Exception("CLR generic method execution differs: " + name);
        File.WriteAllBytes(Path.Combine(output, "GenericMethods.dll"), image);
        using var pe = new PEReader(new MemoryStream(image));
        var md = pe.GetMetadataReader();
        var pickHandle = md.MethodDefinitions.Single(h => md.GetString(md.GetMethodDefinition(h).Name) == "Pick" &&
            md.GetMethodDefinition(h).GetGenericParameters().Count == 0);
        var otherHandle = md.MethodDefinitions.Single(h => md.GetString(md.GetMethodDefinition(h).Name) == "Other");
        var duplicate = (byte[])image.Clone();
        var nameOffset = pe.PEHeaders.MetadataStartOffset + md.GetTableMetadataOffset(TableIndex.MethodDef)
            + (MetadataTokens.GetRowNumber(otherHandle) - 1) * md.GetTableRowSize(TableIndex.MethodDef) + 8;
        System.Buffers.Binary.BinaryPrimitives.WriteUInt16LittleEndian(duplicate.AsSpan(nameOffset),
            checked((ushort)MetadataTokens.GetHeapOffset(md.GetMethodDefinition(pickHandle).Name)));
        File.WriteAllBytes(Path.Combine(output, "DuplicateOverload.dll"), duplicate);
        var parameterOffset = pe.PEHeaders.MetadataStartOffset + md.GetTableMetadataOffset(TableIndex.GenericParam);
        var specOffset = pe.PEHeaders.MetadataStartOffset + md.GetTableMetadataOffset(TableIndex.MethodSpec);
        var echoSignature = md.GetMethodDefinition(MetadataTokens.MethodDefinitionHandle(1)).Signature;
        var echoOffset = pe.PEHeaders.MetadataStartOffset + md.GetHeapMetadataOffset(HeapIndex.Blob) + MetadataTokens.GetHeapOffset(echoSignature);
        var specSignature = md.GetMethodSpecification(MetadataTokens.MethodSpecificationHandle(1)).Signature;
        var argumentOffset = pe.PEHeaders.MetadataStartOffset + md.GetHeapMetadataOffset(HeapIndex.Blob) + MetadataTokens.GetHeapOffset(specSignature);
        foreach (var (name, offset, value) in new[] {
            ("WrongOwner", parameterOffset + 4, (byte)0),
            ("InvalidMvar", echoOffset + 5, (byte)1),
            ("WrongArity", argumentOffset + 2, (byte)2),
            ("NongenericTarget", specOffset, (byte)6)
        })
        {
            var bad = (byte[])image.Clone(); bad[offset] = value;
            try { AssemblyDefinition.ReadExtendedCliAssembly(bad); throw new Exception("malformed generic method accepted: " + name); }
            catch (InvalidDataException) { }
            File.WriteAllBytes(Path.Combine(output, name + ".dll"), bad);
        }
        var methodParameterSpec = md.GetTypeSpecification(MetadataTokens.TypeSpecificationHandle(1)).Signature;
        if (!md.GetBlobBytes(methodParameterSpec).SequenceEqual(new byte[] { 0x1e, 0 }))
            throw new Exception("method type token requires MVAR TypeSpec");
        var tokenOffset = pe.PEHeaders.MetadataStartOffset + md.GetHeapMetadataOffset(HeapIndex.Blob) + MetadataTokens.GetHeapOffset(methodParameterSpec);
        var invalidTokenScope = (byte[])image.Clone(); invalidTokenScope[tokenOffset + 2] = 1;
        // Declaration inspection preserves the open TypeSpec; execution must validate it
        // against the referencing method's arity, rather than the global profile limit.
        _ = AssemblyDefinition.ReadExtendedCliAssembly(invalidTokenScope);
        File.WriteAllBytes(Path.Combine(output, "InvalidTokenScope.dll"), invalidTokenScope);
        var tuple = graph.CreateExperimentalTuple([PrimitiveType.Int32, PrimitiveType.Int32]);
        var tupleMain = graph.AddFunction("TupleForward", new(tuple, [tuple]));
        var ti = tupleMain.GetILGenerator(); ti.LoadArgument(0);
        ti.Call(forward.MakeGenericInstance(tuple)); ti.Return();
        File.WriteAllBytes(Path.Combine(output, "StructuralGenericMethods.dll"), graph.WriteExtendedCliAssembly());
        Console.WriteLine("PASS generic method locals, forwarding, two instantiations and CLR controls");
    }
}
