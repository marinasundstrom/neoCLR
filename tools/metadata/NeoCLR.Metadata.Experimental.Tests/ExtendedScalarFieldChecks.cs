using System.Reflection;
using System.Reflection.Metadata;
using System.Reflection.Metadata.Ecma335;
using System.Reflection.PortableExecutable;
using System.Text.Json;
using NeoCLR.Metadata.Experimental.Model;
using AssemblyBuilder = NeoCLR.Metadata.Experimental.Model.AssemblyBuilder;
using AssemblyDefinition = NeoCLR.Metadata.Experimental.Model.AssemblyDefinition;

internal static class ExtendedScalarFieldChecks
{
    internal static void Run(string output)
    {
        var core = typeof(object).Assembly.GetName();
        var graph = new AssemblyBuilder(new("ScalarFields", new(1, 0, 0, 0)), new(core.Name!, core.Version!));
        var main = graph.AddFunction("ScalarMain", new(PrimitiveType.Int32, []));
        var il = main.GetILGenerator();
        var failed = il.DefineLabel();
        foreach (bool isValue in new[] { false, true })
        {
            var owner = isValue ? graph.AddValueType("Example", "Value") : graph.AddClass("Example", "Reference");
            var ctor = owner.AddConstructor([]);
            var local = main.DeclareLocal(owner);
            main.NewObject(ctor); main.StoreLocal(local);
            void Receiver() { if (isValue) main.LoadLocalAddress(local); else main.LoadLocal(local); }
            foreach (var kind in new[] { PrimitiveType.Boolean, PrimitiveType.SByte, PrimitiveType.Byte, PrimitiveType.Int16, PrimitiveType.UInt16, PrimitiveType.Int32, PrimitiveType.UInt32 })
            {
                var field = owner.AddField(kind.ToString(), kind, FieldVisibility.Public);
                foreach (int value in new[] { -65537, -32769, -129, -1, 0, 1, 128, 258, 65536, int.MaxValue })
                {
                    int expected = kind switch {
                        PrimitiveType.Boolean or PrimitiveType.Byte => unchecked((byte)value),
                        PrimitiveType.SByte => unchecked((sbyte)value), PrimitiveType.Int16 => unchecked((short)value),
                        PrimitiveType.UInt16 => unchecked((ushort)value), _ => value
                    };
                    Receiver(); main.LoadConstant(value);
                    if (kind == PrimitiveType.UInt32) main.Emit(OpCode.Conv_U4);
                    main.StoreField(field);
                    Receiver(); main.LoadField(field); main.LoadConstant(expected); main.Emit(OpCode.Ceq); il.Emit(OpCode.Brfalse, failed);
                }
            }
            foreach (var kind in new[] { PrimitiveType.Single, PrimitiveType.Double })
            {
                var field = owner.AddField(kind.ToString(), kind, FieldVisibility.Public);
                foreach (double value in new[] { -0.0, 1.234567890123, double.PositiveInfinity })
                {
                    Receiver(); il.LoadConstant(value); main.StoreField(field);
                    Receiver(); main.LoadField(field); il.LoadConstant(kind == PrimitiveType.Single ? (double)(float)value : value);
                    main.Emit(OpCode.Ceq); il.Emit(OpCode.Brfalse, failed);
                }
            }
            var text = owner.AddField("Text", PrimitiveType.String, FieldVisibility.Public);
            Receiver(); main.Emit(OpCode.Ldstr, "field text"); main.StoreField(text);
            Receiver(); main.LoadField(text); main.Emit(OpCode.Pop);
            var readText = graph.AddFunction("Text" + owner.Name, new(PrimitiveType.String, []));
            var textLocal = readText.DeclareLocal(owner);
            readText.NewObject(ctor); readText.StoreLocal(textLocal);
            if (isValue) readText.LoadLocalAddress(textLocal); else readText.LoadLocal(textLocal);
            readText.Emit(OpCode.Ldstr, "field text"); readText.StoreField(text);
            readText.LoadLocal(textLocal); readText.LoadField(text); readText.Return();
            foreach (var field in owner.MetadataFields)
            {
                ctor.LoadArgument(0);
                if (field.FieldType.Primitive == PrimitiveType.String) ctor.Emit(OpCode.Ldstr, "");
                else if (field.FieldType.Primitive is PrimitiveType.Single or PrimitiveType.Double) ctor.GetILGenerator().LoadConstant(0.0);
                else ctor.LoadConstant(0);
                ctor.StoreField(field);
            }
            ctor.Return();
        }
        main.LoadConstant(42); main.Return();
        il.MarkLabel(failed); main.LoadConstant(1); main.Return();
        var image = graph.WriteExtendedCliAssembly();
        foreach (var bytes in new[] { graph.Write(), image })
        {
            var assembly = Assembly.Load(bytes);
            if (!Equals(assembly.ManifestModule.ResolveMethod(0x06000001)!.Invoke(null, null), 42))
                throw new Exception("scalar field storage differs from CLI");
            foreach (int token in new[] { 0x06000002, 0x06000003 })
                if (!Equals(assembly.ManifestModule.ResolveMethod(token)!.Invoke(null, null), "field text"))
                    throw new Exception("string field storage differs from CLI");
        }
        var snapshot = AssemblyDefinition.ReadExtendedCliAssembly(image);
        foreach (var type in snapshot.MainModule.Types.Where(t => t.Name is "Value" or "Reference"))
            foreach (var field in type.Fields)
                if (!field.TryGetSignature(out var signature) || signature!.Primitive?.ToString() != (field.Name == "Text" ? "String" : field.Name))
                    throw new Exception("scalar field signature lost");
        using var pe = new PEReader(new MemoryStream(image));
        var md = pe.GetMetadataReader();
        var fieldSignature = md.FieldDefinitions.Select(md.GetFieldDefinition).First(f => md.GetString(f.Name) == "Boolean").Signature;
        int kindOffset = pe.PEHeaders.MetadataStartOffset + md.GetHeapMetadataOffset(HeapIndex.Blob) + MetadataTokens.GetHeapOffset(fieldSignature) + 2;
        foreach (byte kind in new byte[] { 1, 0x18 })
        {
            var invalid = (byte[])image.Clone(); invalid[kindOffset] = kind;
            try { AssemblyDefinition.ReadExtendedCliAssembly(invalid); throw new Exception("unsupported field kind accepted"); }
            catch (InvalidDataException) { }
        }
        File.WriteAllText(Path.Combine(output, "ScalarFields.report.json"), JsonSerializer.Serialize(new { KindOffset = kindOffset }) + "\n");
        File.WriteAllBytes(Path.Combine(output, "ScalarFields.dll"), image);
    }
}
