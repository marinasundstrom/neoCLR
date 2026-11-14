using System.Reflection;
using System.Reflection.Metadata;
using System.Reflection.Metadata.Ecma335;
using System.Reflection.PortableExecutable;
using NeoCLR.Metadata.Experimental.Model;
using AssemblyBuilder = NeoCLR.Metadata.Experimental.Model.AssemblyBuilder;

internal static class ExtendedNullFlowChecks
{
    internal static void CheckRavenDotNet(string path)
    {
        var assembly = Assembly.Load(File.ReadAllBytes(path));
        var methods = assembly.GetTypes().SelectMany(t => t.GetMethods()).Concat(assembly.ManifestModule.GetMethods()).ToArray();
        foreach (var name in new[] { "Local", "Calls", "Join", "Loop" })
            foreach (var value in new int[]?[] { null, [42] })
                foreach (var choose in new[] { false, true }) {
                    object argument = name == "Loop" ? (object)(choose ? 1 : 0) : choose;
                    if ((int)methods.Single(m => m.Name == name).Invoke(null, [value, argument])! != (value is null || !choose ? 1 : 0))
                        throw new Exception("Raven .NET null flow changed");
                }
        Console.WriteLine("PASS Raven .NET target: 16 null flow cases");
    }

    internal static void Run(string output)
    {
        Directory.CreateDirectory(output);
        var graph = new AssemblyBuilder(new("NullFlows", new(1, 0, 0, 0)), new("System.Runtime", new(10, 0, 0, 0)));
        var array = SignatureType.ArrayOf(PrimitiveType.Int32);
        // First method has room and a reference local for direct CLI CFG fixtures.
        var flow = graph.AddFunction("Flow", new(array, [array, PrimitiveType.Boolean]));
        flow.DeclareLocal(array);
        flow.DeclareInt32Local();
        for (int i = 0; i < 64; i++) { flow.LoadConstant(i); flow.Emit(OpCode.Pop); }
        flow.LoadArgument(0); flow.Return();
        var echo = graph.AddFunction("Echo", new(array, [array, array, PrimitiveType.Int32]));
        echo.LoadArgument(0); echo.Return();
        var result = graph.AddFunction("Null", new(array, []));
        result.LoadDefault(array); result.Return();
        var call = graph.AddFunction("Call", new(array, [array]));
        call.LoadDefault(array); call.LoadArgument(0); call.LoadConstant(42); call.Call(echo); call.Return();
        var store = graph.AddFunction("Store", new(array, []));
        var local = store.DeclareLocal(array);
        store.LoadDefault(array); store.StoreLocal(local); store.LoadLocal(local); store.Return();
        var nestedType = SignatureType.ArrayOf(array);
        var nested = graph.AddFunction("Nested", new(nestedType, []));
        nested.LoadDefault(nestedType); nested.Return();
        var cli = Assembly.Load(graph.Write());
        foreach (var name in new[] { "Null", "Call", "Store", "Nested" })
            if (cli.ManifestModule.GetMethods().Single(m => m.Name == name).Invoke(null, name == "Call" ? [new[] { 42 }] : []) is not null)
                throw new Exception(".NET null materialization mismatch");
        var bytes = graph.WriteExtendedCliAssembly();
        using (var pe = new PEReader(new MemoryStream(bytes))) {
            var method = pe.GetMetadataReader().GetMethodDefinition(MetadataTokens.MethodDefinitionHandle(3));
            if (!pe.GetMethodBody(method.RelativeVirtualAddress).GetILBytes()!.SequenceEqual(new byte[] { 0x14, 0x2a }))
                throw new Exception("LoadDefault must persist as ldnull/ret");
        }
        var path = Path.Combine(output, "flow.dll");
        File.WriteAllBytes(path, bytes);
        ExtendedBranchChecks.Report(path, Path.Combine(output, "bodies.json"));
        var cases = new List<object>();
        foreach (var choose in new[] { false, true })
            foreach (var (name, code, isNull) in new (string, byte[], bool)[] {
                ("return", [0x14, 0x2a], true),
                ("store", [0x14, 0x0a, 0x06, 0x2a], true),
                ("duplicate", [0x14, 0x25, 0x0a, 0x26, 0x06, 0x2a], true),
                ("join", [0x03, 0x2c, 3, 0x02, 0x2b, 1, 0x14, 0x2a], !choose),
                ("reverse join", [0x03, 0x2c, 3, 0x14, 0x2b, 1, 0x02, 0x2a], choose),
                ("taken edge", [0x14, 0x03, 0x2d, 3, 0x26, 0x02, 0x00, 0x2a], choose),
                ("ordered arguments", [0x14, 0x02, 0x1f, 42, 0x28, 2, 0, 0, 6, 0x2a], true),
                ("all-null join", [0x03, 0x2c, 3, 0x14, 0x2b, 1, 0x14, 0x2a], true),
                ("backedge", [0x14, 0x16, 0x0b, 0x2b, 6, 0x26, 0x02, 0x07, 0x17, 0x58, 0x0b, 0x07, 0x17, 0x32, 0xf6, 0x2a], false),
            }) {
                // Execute the exact same CIL in the CLR. The ordinary projection
                // has the same MethodDef tokens/local types but no extension stream.
                var ordinary = graph.Write();
                using (var pe = new PEReader(new MemoryStream(ordinary))) {
                    var definition = pe.GetMetadataReader().GetMethodDefinition(MetadataTokens.MethodDefinitionHandle(1));
                    var section = pe.PEHeaders.SectionHeaders.Single(s => definition.RelativeVirtualAddress >= s.VirtualAddress && definition.RelativeVirtualAddress < s.VirtualAddress + s.VirtualSize);
                    int header = section.PointerToRawData + definition.RelativeVirtualAddress - section.VirtualAddress;
                    int offset = header + (ordinary[header + 1] >> 4) * 4;
                    System.Buffers.Binary.BinaryPrimitives.WriteUInt16LittleEndian(ordinary.AsSpan(header + 2), 4);
                    System.Buffers.Binary.BinaryPrimitives.WriteInt32LittleEndian(ordinary.AsSpan(header + 4), code.Length);
                    code.CopyTo(ordinary, offset);
                }
                var original = new[] { 42 };
                var actual = Assembly.Load(ordinary).ManifestModule.GetMethods().Single(m => m.Name == "Flow").Invoke(null, [original, choose]);
                if (isNull ? actual is not null : !ReferenceEquals(actual, original)) throw new Exception("CLR null flow mismatch: " + name);
                cases.Add(new { Name = name, Code = code.Select(b => (int)b).ToArray(), Choose = choose, Null = isNull });
            }
        File.WriteAllText(Path.Combine(output, "cases.json"), System.Text.Json.JsonSerializer.Serialize(cases) + "\n");
        Console.WriteLine("PASS CLR oracle: 18 exact CIL null flow/CFG cases");
        // Do not erase the initialization of a local observed again later.
        var observed = graph.AddFunction("Observed", new(array, []));
        var observedLocal = observed.DeclareLocal(array);
        observed.LoadLocalAddress(observedLocal); observed.Emit(OpCode.Initobj, array);
        observed.LoadLocal(observedLocal); observed.Emit(OpCode.Pop);
        observed.LoadLocal(observedLocal); observed.Return();
        try { graph.WriteExtendedCliAssembly(); throw new Exception("observable initialization was folded"); }
        catch (InvalidDataException) { }
        Console.WriteLine("PASS null returns, stores, ordered call arguments, ldnull encoding and snapshot");
    }
}
