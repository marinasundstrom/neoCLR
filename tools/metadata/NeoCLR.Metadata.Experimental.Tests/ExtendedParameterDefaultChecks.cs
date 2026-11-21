using System.Reflection;
using System.Reflection.Metadata;
using System.Reflection.Metadata.Ecma335;
using System.Reflection.PortableExecutable;
using NeoCLR.Metadata.Experimental.Model;
using AssemblyBuilder = NeoCLR.Metadata.Experimental.Model.AssemblyBuilder;
using AssemblyDefinition = NeoCLR.Metadata.Experimental.Model.AssemblyDefinition;

internal static class ExtendedParameterDefaultChecks
{
    internal static void Run(string output)
    {
        Directory.CreateDirectory(output);
        var host = typeof(object).Assembly.GetName();
        var graph = new AssemblyBuilder(new("ExtendedDefaults", new(1, 0, 0, 0)), new(host.Name!, host.Version!));
        (PrimitiveType Type, object? Value)[] cases = [
            (PrimitiveType.Int32, 42), (PrimitiveType.Boolean, true), (PrimitiveType.SByte, (sbyte)-7),
            (PrimitiveType.Byte, (byte)255), (PrimitiveType.Int16, (short)-32768), (PrimitiveType.UInt16, (ushort)65535),
            (PrimitiveType.UInt32, uint.MaxValue), (PrimitiveType.Int64, long.MinValue), (PrimitiveType.UInt64, ulong.MaxValue),
            (PrimitiveType.Single, -0.0f), (PrimitiveType.Double, -0.0d), (PrimitiveType.String, "héllo 🌍"), (PrimitiveType.String, null)
        ];
        var owner = graph.AddType("Example", "Defaults");
        var read = owner.AddMethod("Read", new(PrimitiveType.Int32, cases.Select(c => (SignatureType)c.Type).ToArray()));
        for (int i = 0; i < cases.Length; i++) read.SetParameterDefault(i, new(cases[i].Value));
        read.LoadArgument(0); read.Return();
        var token = graph.AddValueType("Example", "Token");
        token.AddField("Requested", PrimitiveType.Boolean);
        var nominal = owner.AddMethod("Nominal", new(PrimitiveType.Int32, [token, SignatureType.ArrayOf(PrimitiveType.Int32)]));
        nominal.SetParameterDefault(0, new(null));
        nominal.SetParameterDefault(1, new(null));
        nominal.LoadConstant(42); nominal.Return();
        var image = graph.WriteExtendedCliAssembly();
        var view = AssemblyDefinition.ReadExtendedCliAssembly(image);
        var values = view.MainModule.Types.Single(t => t.Name == "Defaults").Methods.Single(m => m.Name == "Read").ParameterDefaults;
        if (values.Count != cases.Length || !view.WriteExtendedCliAssembly().SequenceEqual(image)) throw new Exception("default snapshot lost");
        for (int i = 0; i < cases.Length; i++)
            if (!Equals(values[i].Value, cases[i].Value)) throw new Exception("default value lost");
        if (BitConverter.SingleToUInt32Bits((float)values[9].Value!) != 0x80000000 ||
            BitConverter.DoubleToUInt64Bits((double)values[10].Value!) != 0x8000000000000000) throw new Exception("default float bits lost");
        var method = Assembly.Load(image).GetType("Example.Defaults")!.GetMethod("Read")!;
        if (method.GetParameters().Any(p => !p.IsOptional || !p.HasDefaultValue) ||
            (int)method.Invoke(null, Enumerable.Repeat<object>(Type.Missing, cases.Length).ToArray())! != 42)
            throw new Exception("CLR optional-parameter control differs");
        if ((int)Assembly.Load(image).GetType("Example.Defaults")!.GetMethod("Nominal")!.Invoke(null, [Type.Missing, Type.Missing])! != 42)
            throw new Exception("CLR nominal/array default differs");
        File.WriteAllBytes(Path.Combine(output, "Defaults.dll"), image);
        using var pe = new PEReader(new MemoryStream(image));
        var md = pe.GetMetadataReader();
        void Reject(string name, Action<byte[]> mutate)
        {
            var bad = (byte[])image.Clone(); mutate(bad);
            try { AssemblyDefinition.ReadExtendedCliAssembly(bad); throw new Exception("accepted " + name); }
            catch (InvalidDataException) { }
            File.WriteAllBytes(Path.Combine(output, name + ".dll"), bad);
        }
        int parameterOffset = pe.PEHeaders.MetadataStartOffset + md.GetTableMetadataOffset(TableIndex.Param);
        Reject("MissingOptional", bytes => bytes[parameterOffset] = 0);
        Reject("ReturnDefault", bytes => bytes[parameterOffset + 2] = 0);
        int constantOffset = pe.PEHeaders.MetadataStartOffset + md.GetTableMetadataOffset(TableIndex.Constant);
        Reject("MismatchedKind", bytes => bytes[constantOffset] = 12);
        int constantSize = md.GetTableRowSize(TableIndex.Constant);
        Reject("DuplicateConstant", bytes => { bytes[constantOffset + constantSize + 2] = bytes[constantOffset + 2]; bytes[constantOffset + constantSize + 3] = bytes[constantOffset + 3]; });
        var boolean = md.GetConstant(md.GetParameter(MetadataTokens.ParameterHandle(2)).GetDefaultValue());
        int booleanOffset = pe.PEHeaders.MetadataStartOffset + md.GetHeapMetadataOffset(HeapIndex.Blob) + MetadataTokens.GetHeapOffset(boolean.Value) + 1;
        Reject("InvalidBoolean", bytes => bytes[booleanOffset] = 2);
        var nullValue = md.GetConstant(md.GetParameter(MetadataTokens.ParameterHandle(cases.Length)).GetDefaultValue());
        int nullOffset = pe.PEHeaders.MetadataStartOffset + md.GetHeapMetadataOffset(HeapIndex.Blob) + MetadataTokens.GetHeapOffset(nullValue.Value) + 1;
        Reject("InvalidNull", bytes => bytes[nullOffset] = 1);
        var text = md.GetConstant(md.GetParameter(MetadataTokens.ParameterHandle(12)).GetDefaultValue());
        int textOffset = pe.PEHeaders.MetadataStartOffset + md.GetHeapMetadataOffset(HeapIndex.Blob) + MetadataTokens.GetHeapOffset(text.Value) + 1;
        Reject("InvalidUtf16", bytes => { bytes[textOffset] = 0; bytes[textOffset + 1] = 0xdc; });
        Console.WriteLine("PASS extended parameter defaults: scalar/UTF-16/null/float bits, CLR optional invocation, snapshot and malformed rows");
    }
}
