using System.Buffers.Binary;
using System.Reflection;
using System.Reflection.Emit;
using System.Reflection.Metadata;
using System.Reflection.PortableExecutable;
using AssemblyDefinition = NeoCLR.Metadata.Experimental.Model.AssemblyDefinition;

internal static class ExtendedCompactArrayChecks
{
    internal static void RewriteRaven(string input, string output, byte load = 0x94, byte store = 0x9e)
    {
        var image = Compact(File.ReadAllBytes(input), out var changed, load, store);
        if (changed == 0) throw new Exception("no typed array operations in Raven probe");
        File.WriteAllBytes(output, image);
        Console.WriteLine($"Normalized Raven array operations ({load:X2}/{store:X2}): {changed}");
    }

    internal static void Run(string output)
    {
        ExtendedImportedEnumArrayChecks.Run(output);
        var path = Path.Combine(output, "Consumer.dll");
        var image = File.ReadAllBytes(path);
        image = Compact(image, out var changed);
        if (changed != 5) throw new Exception("unexpected typed array operation count: " + changed);
        if (!AssemblyDefinition.ReadExtendedCliAssembly(image).WriteExtendedCliAssembly().SequenceEqual(image))
            throw new Exception("compact array snapshot changed");
        var consumer = Assembly.Load(image);
        if (!consumer.ManifestModule.GetMethod("Main")!.GetMethodBody()!.GetILAsByteArray()!.Contains((byte)0x9e))
            throw new Exception("CLR did not load compact body");
        if ((int)consumer.ManifestModule.GetMethod("Main")!.Invoke(null, null)! != 42)
            throw new Exception("CLR compact enum array control differs");
        foreach (var (name, error) in new[] { ("Null", typeof(NullReferenceException)), ("Bounds", typeof(IndexOutOfRangeException)) })
        {
            try { consumer.ManifestModule.GetMethod(name)!.Invoke(null, null); throw new Exception("expected " + error.Name); }
            catch (TargetInvocationException e) when (e.InnerException?.GetType() == error) { }
        }
        File.WriteAllBytes(path, image);
        foreach (var (name, element) in new[] {
            ("Int32", NeoCLR.Metadata.Experimental.Model.PrimitiveType.Int32),
            ("UInt32", NeoCLR.Metadata.Experimental.Model.PrimitiveType.UInt32),
            ("WrongWidth", NeoCLR.Metadata.Experimental.Model.PrimitiveType.Byte) })
        {
            var core = new NeoCLR.Metadata.Experimental.Model.AssemblyIdentity("System.Runtime", new(1, 0, 0, 0));
            var graph = new NeoCLR.Metadata.Experimental.Model.AssemblyBuilder(new("Compact" + name, new(1, 0, 0, 0)), core);
            var main = graph.AddFunction("Main", new(NeoCLR.Metadata.Experimental.Model.PrimitiveType.Int32, []));
            var array = main.DeclareLocal(NeoCLR.Metadata.Experimental.Model.SignatureType.ArrayOf(element));
            main.LoadConstant(1);
            main.NewArray(element);
            main.StoreLocal(array);
            main.LoadLocal(array);
            main.LoadConstant(0);
            main.LoadConstant(42);
            main.StoreArrayElement(element);
            main.LoadLocal(array);
            main.LoadConstant(0);
            main.LoadArrayElement(element);
            main.Return();
            var scalar = Compact(graph.WriteExtendedCliAssembly(), out var count);
            if (count != 2) throw new Exception("scalar array operation count differs");
            if (name != "WrongWidth" && (int)Assembly.Load(scalar).ManifestModule.GetMethod("Main")!.Invoke(null, null)! != 42)
                throw new Exception("CLR compact scalar differs");
            File.WriteAllBytes(Path.Combine(output, name + ".dll"), scalar);
        }
        Console.WriteLine("PASS compact I4 array instructions, .NET execution and exact snapshots");
    }
    internal static byte[] Compact(byte[] image, out int changed, byte load = 0x94, byte store = 0x9e)
    {
        var opcodes = typeof(OpCodes).GetFields(BindingFlags.Public | BindingFlags.Static)
            .Where(f => f.FieldType == typeof(OpCode)).Select(f => (OpCode)f.GetValue(null)!)
            .ToDictionary(op => unchecked((ushort)op.Value));
        changed = 0;
        using (var pe = new PEReader(new MemoryStream(image)))
        {
            var metadata = pe.GetMetadataReader();
            foreach (var handle in metadata.MethodDefinitions)
            {
                var method = metadata.GetMethodDefinition(handle);
                if (method.RelativeVirtualAddress == 0) continue;
                var section = pe.PEHeaders.SectionHeaders.Single(s => method.RelativeVirtualAddress >= s.VirtualAddress && method.RelativeVirtualAddress < s.VirtualAddress + s.VirtualSize);
                int body = section.PointerToRawData + method.RelativeVirtualAddress - section.VirtualAddress;
                int start = body + ((image[body] & 3) == 2 ? 1 : (BinaryPrimitives.ReadUInt16LittleEndian(image.AsSpan(body)) >> 12) * 4);
                var il = pe.GetMethodBody(method.RelativeVirtualAddress).GetILBytes()!;
                for (int pc = 0; pc < il.Length;)
                {
                    int offset = pc;
                    ushort value = il[pc++];
                    if (value == 0xfe) value = (ushort)(0xfe00 | il[pc++]);
                    var op = opcodes[value];
                    int size = op.OperandType switch
                    {
                        OperandType.InlineNone => 0,
                        OperandType.ShortInlineBrTarget or OperandType.ShortInlineI or OperandType.ShortInlineVar => 1,
                        OperandType.InlineVar => 2,
                        OperandType.InlineI8 or OperandType.InlineR => 8,
                        OperandType.InlineSwitch => 4 + 4 * BinaryPrimitives.ReadInt32LittleEndian(il.AsSpan(pc)),
                        _ => 4
                    };
                    if (value is 0xa3 or 0xa4)
                    {
                        // Keep method/branch offsets fixed; token bytes become four nops.
                        image[start + offset] = value == 0xa3 ? load : store;
                        image.AsSpan(start + pc, 4).Clear();
                        changed++;
                    }
                    pc += size;
                }
            }
        }
        return image;
    }

}
