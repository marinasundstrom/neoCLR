using System.Buffers.Binary;
using System.Reflection;
using System.Reflection.Metadata;
using System.Reflection.Metadata.Ecma335;
using System.Reflection.PortableExecutable;
using NeoCLR.Metadata.Experimental.Model;
using AssemblyDefinition = NeoCLR.Metadata.Experimental.Model.AssemblyDefinition;

internal static class ExtendedLiteralFieldChecks
{
    internal static void Run(string output)
    {
        Directory.CreateDirectory(output);
        var core = typeof(object).Assembly.GetName();
        static byte[] Build(AssemblyIdentity core, string name)
        {
            var graph = new NeoCLR.Metadata.Experimental.Model.AssemblyBuilder(new(name, new(1, 0, 0, 0)), core);
            var values = graph.AddClass("Example", "Values");
            values.Definition.Fields.Add(new("Answer", 0x8056, PrimitiveType.Int32, 42));
            values.Definition.Fields.Add(new("SingleNaN", 0x8056, PrimitiveType.Single, BitConverter.Int32BitsToSingle(0x7fc01234)));
            values.Definition.Fields.Add(new("PositiveInfinity", 0x8056, PrimitiveType.Double, double.PositiveInfinity));
            values.Definition.Fields.Add(new("NegativeInfinity", 0x8056, PrimitiveType.Double, double.NegativeInfinity));
            values.Definition.Fields.Add(new("NegativeZero", 0x8056, PrimitiveType.Double, BitConverter.Int64BitsToDouble(long.MinValue)));
            var single = graph.AddValueType("System", "Single");
            single.SetNativePrimitive(PrimitiveType.Single);
            single.Definition.Fields.Add(new("NaN", 0x8056, PrimitiveType.Single, BitConverter.Int32BitsToSingle(0x7fc05678)));
            return graph.WriteExtendedCliAssembly();
        }
        var image = Build(new(core.Name!, core.Version!), "LiteralFields");
        var nativeCore = AssemblyDefinition.ReadAssembly(File.ReadAllBytes("api-docs/reference/NeoCLR.CoreProbe.dll"), false).Identity;
        File.WriteAllBytes(Path.Combine(output, "NativeLiteralFields.dll"), Build(nativeCore, "NativeLiteralFields"));
        var loaded = AssemblyDefinition.ReadExtendedCliAssembly(image);
        var fields = loaded.MainModule.Types.Single(t => t.Name == "Values").Fields;
        if (fields.Count != 5 || fields.Any(f => !f.IsLiteral) ||
            (int)fields.Single(f => f.Name == "Answer").Constant! != 42 ||
            BitConverter.SingleToInt32Bits((float)fields.Single(f => f.Name == "SingleNaN").Constant!) != 0x7fc01234 ||
            BitConverter.DoubleToInt64Bits((double)fields.Single(f => f.Name == "NegativeZero").Constant!) != long.MinValue)
            throw new Exception("literal metadata lost type or bits");
        var clr = Assembly.Load(image).GetType("Example.Values")!;
        if ((int)clr.GetField("Answer")!.GetRawConstantValue()! != 42 ||
            BitConverter.SingleToInt32Bits((float)clr.GetField("SingleNaN")!.GetRawConstantValue()!) != 0x7fc01234 ||
            BitConverter.DoubleToInt64Bits((double)clr.GetField("NegativeZero")!.GetRawConstantValue()!) != long.MinValue)
            throw new Exception("ordinary CLI literal reflection differs");
        using var pe = new PEReader(new MemoryStream(image));
        var md = pe.GetMetadataReader();
        int constants = pe.PEHeaders.MetadataStartOffset + md.GetTableMetadataOffset(TableIndex.Constant);
        int fieldsOffset = pe.PEHeaders.MetadataStartOffset + md.GetTableMetadataOffset(TableIndex.Field);
        var mismatch = (byte[])image.Clone();
        BinaryPrimitives.WriteUInt16LittleEndian(mismatch.AsSpan(constants), 12);
        var flags = (byte[])image.Clone();
        BinaryPrimitives.WriteUInt16LittleEndian(flags.AsSpan(fieldsOffset), 0x8046);
        foreach (var (name, invalid) in new[] { ("WrongLiteralType", mismatch), ("WrongLiteralFlags", flags) })
        {
            try { AssemblyDefinition.ReadExtendedCliAssembly(invalid); throw new Exception("invalid literal accepted"); }
            catch (InvalidDataException) { }
            File.WriteAllBytes(Path.Combine(output, name + ".dll"), invalid);
        }
        File.WriteAllBytes(Path.Combine(output, "LiteralFields.dll"), image);
        Console.WriteLine("PASS Int32/Single/Double literal fields, exact floating bits, CLR reflection and malformed constants");
    }
}
