using System.Reflection;
using System.Reflection.Metadata;
using System.Reflection.Metadata.Ecma335;
using System.Reflection.PortableExecutable;
using NeoCLR.Metadata.Experimental.Model;
using AssemblyBuilder = NeoCLR.Metadata.Experimental.Model.AssemblyBuilder;
using AssemblyDefinition = NeoCLR.Metadata.Experimental.Model.AssemblyDefinition;

internal static class ExtendedGenericDeclarationChecks
{
    internal static void Run(string output)
    {
        foreach (var initOnly in new[] { false, true })
        {
            var rejected = new AssemblyBuilder(new("Diagnostic", new(1, 0, 0, 0)), new("System.Runtime", new(10, 0, 0, 0)));
            var declaration = rejected.AddGenericClass("Example", "Rejected", ["T"]);
            string reason;
            if (initOnly)
            {
                var setter = declaration.AddInstanceMethod("set_Value", new(PrimitiveType.Void, [PrimitiveType.Int32]));
                setter.Return();
                declaration.AddProperty("Value", PrimitiveType.Int32, null, setter, isInitOnly: true);
                reason = "init-only property Value";
            }
            else
            {
                declaration.SetSpecialConstraints(0, TypeParameterConstraints.ReferenceType);
                reason = "generic special constraints";
            }
            try { rejected.WriteExtendedCliAssembly(); throw new Exception("unsupported declaration accepted"); }
            catch (InvalidDataException error) when (error.Message.Contains("Example.Rejected`1") && error.Message.Contains(reason)) { }
        }
        Directory.CreateDirectory(output);
        var graph = new AssemblyBuilder(new("GenericDeclarations", new(1, 0, 0, 0)), new("System.Runtime", new(10, 0, 0, 0)));
        foreach (var owner in new[] { graph.AddGenericClass("Example", "Identity", ["Element"]), graph.AddGenericValueType("Example", "Cell", ["Element"]), graph.AddGenericClass("Example", "Identity", ["Element", "Unused"]) })
        {
            var t = SignatureType.TypeParameter(0);
            var field = owner.AddField("Value", t, FieldVisibility.Public);
            var get = owner.AddInstanceMethod("Get", new(t, []));
            get.LoadArgument(0);
            get.LoadField(field);
            get.Return();
            var identity = owner.AddMethod("Echo", new(t, [t]));
            var local = identity.DeclareLocal(t);
            identity.LoadArgument(0);
            identity.StoreLocal(local);
            identity.LoadLocal(local);
            identity.Return();
        }
        var image = graph.WriteExtendedCliAssembly();
        var snapshot = AssemblyDefinition.ReadExtendedCliAssembly(image);
        foreach (var type in snapshot.MainModule.Types)
        {
            if (type.GenericArity is < 1 or > 2 || type.GenericParameterNames?.First() != "Element" || type.GenericParameterNames.Count != type.GenericArity ||
                !type.Fields.Single().TryGetSignature(out var fieldType) || fieldType!.TypeParameterIndex != 0 ||
                !type.Methods.Single(m => m.Name == "Echo").TryGetSignature(out var signature) || signature!.ReturnType.TypeParameterIndex != 0)
                throw new Exception("generic declaration/signature lost");
        }
        if (!snapshot.WriteExtendedCliAssembly().SequenceEqual(image)) throw new Exception("snapshot changed generic metadata");
        var cli = Assembly.Load(image);
        foreach (var name in new[] { "Identity", "Cell" })
        {
            var type = cli.GetType("Example." + name + "`1")!.MakeGenericType(typeof(int));
            if ((int)type.GetMethod("Echo")!.Invoke(null, [42])! != 42 || type.GetField("Value")!.FieldType != typeof(int))
                throw new Exception("CLR generic contract differs");
            if (name == "Cell")
            {
                var value = Activator.CreateInstance(type)!;
                type.GetField("Value")!.SetValue(value, 42);
                if ((int)type.GetMethod("Get")!.Invoke(value, null)! != 42)
                    throw new Exception("CLR generic struct storage differs");
            }
        }
        var secondArity = cli.GetType("Example.Identity`2")!.MakeGenericType(typeof(int), typeof(bool));
        if ((int)secondArity.GetMethod("Echo")!.Invoke(null, [42])! != 42) throw new Exception("generic arity identity changed");
        File.WriteAllBytes(Path.Combine(output, "GenericDeclarations.dll"), image);
        using var pe = new PEReader(new MemoryStream(image));
        var md = pe.GetMetadataReader();
        int parameters = pe.PEHeaders.MetadataStartOffset + md.GetTableMetadataOffset(TableIndex.GenericParam);
        foreach (var (name, offset, value) in new[] { ("WrongOrdinal", 0, (byte)1), ("WrongFlags", 2, (byte)1), ("WrongOwner", 4, (byte)3) })
        {
            var bad = (byte[])image.Clone();
            bad[parameters + offset] = value;
            try { AssemblyDefinition.ReadExtendedCliAssembly(bad); throw new Exception("malformed generic parameter admitted"); }
            catch (InvalidDataException) { }
            File.WriteAllBytes(Path.Combine(output, name + ".dll"), bad);
        }
        var method = md.GetMethodDefinition(MetadataTokens.MethodDefinitionHandle(2));
        int signatureOffset = pe.PEHeaders.MetadataStartOffset + md.GetHeapMetadataOffset(HeapIndex.Blob) + MetadataTokens.GetHeapOffset(method.Signature);
        var outOfScope = (byte[])image.Clone();
        // Small blob prefix, default header, parameter count, VAR return, ordinal.
        if (outOfScope[signatureOffset + 3] != 0x13) throw new Exception("expected VAR");
        outOfScope[signatureOffset + 4] = 1;
        try { AssemblyDefinition.ReadExtendedCliAssembly(outOfScope); throw new Exception("out-of-scope VAR admitted"); }
        catch (InvalidDataException) { }
        File.WriteAllBytes(Path.Combine(output, "WrongVariable.dll"), outOfScope);
        var body = pe.GetMethodBody(method.RelativeVirtualAddress);
        foreach (var (name, handle) in new[] {
            ("WrongFieldVariable", md.GetFieldDefinition(MetadataTokens.FieldDefinitionHandle(1)).Signature),
            ("WrongLocalVariable", md.GetStandaloneSignature(body.LocalSignature).Signature) })
        {
            var blob = CorruptVariableOrdinal(handle);
            File.WriteAllBytes(Path.Combine(output, name + ".dll"), blob);
            try { AssemblyDefinition.ReadExtendedCliAssembly(blob); throw new Exception("out-of-scope storage VAR admitted"); }
            catch (InvalidDataException) { }
        }
        byte[] CorruptVariableOrdinal(BlobHandle handle)
        {
            int offset = pe.PEHeaders.MetadataStartOffset + md.GetHeapMetadataOffset(HeapIndex.Blob) + MetadataTokens.GetHeapOffset(handle);
            var bad = (byte[])image.Clone();
            int size = bad[offset];
            int variable = Array.IndexOf(bad, (byte)0x13, offset + 1, size);
            if (variable < 0) throw new Exception("expected storage VAR");
            bad[variable + 1] = 1;
            return bad;
        }
        Console.WriteLine("PASS generic class/struct declarations, VAR storage/signatures, CLR comparison and malformed scope rejection");
    }
}
