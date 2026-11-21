using System.Buffers.Binary;
using System.Text.Json;
using NeoCLR.Metadata.Experimental.Model;

internal static class ExtendedPrimitiveChecks
{
    internal static void Run(string output)
    {
        var matrix = new AssemblyBuilder(new("PrimitiveKinds", new(1, 0, 0, 0)), new("System.Runtime", new(10, 0, 0, 0)));
        var kinds = new[] { PrimitiveType.Boolean, PrimitiveType.SByte, PrimitiveType.Byte,
            PrimitiveType.Int16, PrimitiveType.UInt16, PrimitiveType.Int32, PrimitiveType.UInt32,
            PrimitiveType.Single, PrimitiveType.Double };
        foreach (var kind in kinds)
            matrix.AddValueType("System", kind.ToString()).SetNativePrimitive(kind);
        var answer = matrix.AddFunction("KindsMain", new(PrimitiveType.Int32, []));
        answer.LoadConstant(42); answer.Return();
        var matrixImage = matrix.WriteExtendedCliAssembly();
        var matrixView = AssemblyDefinition.ReadExtendedCliAssembly(matrixImage);
        foreach (var kind in kinds)
            if (matrixView.MainModule.Types.Single(t => t.Name == kind.ToString()).NativePrimitive != kind)
                throw new Exception("primitive kind lost");
        File.WriteAllBytes(Path.Combine(output, "PrimitiveKinds.dll"), matrixImage);
        int matrixBinding = matrixImage.AsSpan().IndexOf("NXMD"u8) + 20;
        foreach (int offset in new[] { matrixBinding + 8, matrixBinding + 12 })
        {
            var duplicate = (byte[])matrixImage.Clone();
            matrixImage.AsSpan(offset - 8, 4).CopyTo(duplicate.AsSpan(offset));
            try
            {
                AssemblyDefinition.ReadExtendedCliAssembly(duplicate);
                throw new Exception("duplicate binding token/kind accepted");
            }
            catch (InvalidDataException) { }
        }
        foreach (var (name, local, reference) in new[]
        {
            ("PrimitiveStorage", false, false), ("PrimitiveStorageDuplicate", false, false),
            ("PrimitiveReference", false, true), ("PrimitiveFoundation", true, false)
        })
        {
            var graph = new AssemblyBuilder(new(name, new(1, 0, 0, 0)), new("System.Runtime", new(10, 0, 0, 0)));
            TypeBuilder? foundation = null;
            if (local)
            {
                var root = graph.AddNativeObjectRoot();
                root.AddConstructor([], MethodVisibility.Protected).Return();
                var text = root.AddNativeObjectSlot("ToString", new(PrimitiveType.String, []));
                text.Emit(OpCode.Ldstr, "root"); text.Return();
                var equals = root.AddNativeObjectSlot("Equals", new(PrimitiveType.Boolean, [root]));
                equals.Emit(OpCode.Ldc_Bool, false); equals.Return();
                var hash = root.AddNativeObjectSlot("GetHashCode", new(PrimitiveType.Int32, []));
                hash.LoadConstant(0); hash.Return();
                foundation = graph.AddClass("System", "ValueType", root);
                foundation.SetAbstractClass();
            }
            var scalar = graph.AddValueType("System", "SByte");
            if (reference) scalar.SetNativePrimitiveReference(PrimitiveType.SByte);
            else scalar.SetNativePrimitive(PrimitiveType.SByte);
            if (foundation is not null) scalar.SetValueTypeBase(foundation);
            var main = reference ? null : graph.AddFunction(name == "PrimitiveStorageDuplicate" ? "DuplicateMain" : "PrimitiveMain", new(PrimitiveType.Int32, []));
            if (reference || name == "PrimitiveStorageDuplicate")
            {
                main?.LoadConstant(42); main?.Return();
            }
            else
            {
                var copy = scalar.AddInstanceMethod("Read", new(PrimitiveType.SByte, []));
                copy.LoadArgument(0);
                copy.GetILGenerator().LoadObject(PrimitiveType.SByte);
                copy.Return();
                var replace = scalar.AddInstanceMethod("Replace", new(PrimitiveType.Void, [PrimitiveType.SByte]));
                replace.LoadArgument(0);
                replace.LoadArgument(1);
                replace.GetILGenerator().StoreObject(PrimitiveType.SByte);
                replace.Return();
                var boundary = scalar.AddInstanceMethod("IsNegative", new(PrimitiveType.Boolean, []));
                boundary.LoadArgument(0);
                boundary.GetILGenerator().LoadObject(PrimitiveType.SByte);
                boundary.LoadConstant(0);
                boundary.Emit(OpCode.Clt);
                boundary.Return();
                var il = main!.GetILGenerator();
                var value = il.DeclareLocal(PrimitiveType.SByte);
                var failed = il.DefineLabel();
                il.LoadConstant(-128); il.Emit(OpCode.Conv_I1); il.StoreLocal(value);
                il.LoadLocalAddress(value); il.Call(boundary); il.Emit(OpCode.Brfalse, failed);
                il.LoadLocalAddress(value); il.LoadConstant(-1); il.Emit(OpCode.Conv_I1); il.Call(replace);
                il.LoadLocalAddress(value); il.Call(boundary); il.Emit(OpCode.Brfalse, failed);
                il.LoadConstant(20); il.Emit(OpCode.Conv_I1); il.StoreLocal(value);
                il.LoadLocalAddress(value); il.Call(copy);
                il.LoadLocalAddress(value); il.LoadConstant(22); il.Emit(OpCode.Conv_I1); il.Call(replace);
                il.LoadLocalAddress(value); il.Call(copy); il.Emit(OpCode.Conv_I4);
                il.Emit(OpCode.Add); il.Return();
                il.MarkLabel(failed); il.LoadConstant(1); il.Return();
            }
            var image = graph.WriteExtendedCliAssembly();
            var snapshot = AssemblyDefinition.ReadExtendedCliAssembly(image);
            var loaded = snapshot.MainModule.Types.Single(t => t.Name == "SByte");
            if (loaded.NativePrimitive != PrimitiveType.SByte || loaded.IsNativePrimitiveReference != reference || !loaded.IsValueType)
                throw new Exception("primitive binding facts lost");
            if (local && (snapshot.MainModule.Types.Single(t => t.Name == "ValueType").IsValueType || loaded.BaseType?.Name != "ValueType"))
                throw new Exception("local ValueType ancestry facts lost");
            File.WriteAllBytes(Path.Combine(output, name + ".dll"), image);
            if (name == "PrimitiveStorage")
            {
                int extension = image.AsSpan().IndexOf("NXMD"u8);
                int binding = extension + 20; // no namespaces or declaration module section
                foreach (var (offset, value) in new[]
                {
                    (binding, 0u), (binding, 0x01000001u), (binding, 0x02000001u),
                    (binding + 4, 0u), (binding + 4, 5u), (binding + 4, 0x204u),
                    (binding + 4, 0x10004u), (binding + 4, 0x104u),
                    (extension + 8, 3u), (extension + 8, 0x303u), (extension + 16, 0u),
                    (extension + 16, 2u)
                })
                {
                    var invalid = (byte[])image.Clone();
                    BinaryPrimitives.WriteUInt32LittleEndian(invalid.AsSpan(offset), value);
                    try
                    {
                        AssemblyDefinition.ReadExtendedCliAssembly(invalid);
                        throw new Exception("invalid primitive binding accepted");
                    }
                    catch (InvalidDataException) { }
                }
                var wrongBase = (byte[])image.Clone();
                int baseName = image.AsSpan().IndexOf("ValueType\0"u8);
                "Attribute"u8.CopyTo(wrongBase.AsSpan(baseName));
                try
                {
                    AssemblyDefinition.ReadExtendedCliAssembly(wrongBase);
                    throw new Exception("primitive with reference-class ancestry accepted");
                }
                catch (InvalidDataException) { }
                File.WriteAllText(Path.Combine(output, name + ".report.json"), JsonSerializer.Serialize(new { Extension = extension, Binding = binding }) + "\n");
            }
        }
    }
}
