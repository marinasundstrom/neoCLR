using System.Reflection;
using System.Reflection.Metadata;
using System.Reflection.Metadata.Ecma335;
using System.Reflection.PortableExecutable;
using System.Text.Json;
using NeoCLR.Metadata.Experimental.Model;
using AssemblyBuilder = NeoCLR.Metadata.Experimental.Model.AssemblyBuilder;
using AssemblyDefinition = NeoCLR.Metadata.Experimental.Model.AssemblyDefinition;

internal static class ExtendedNominalChecks
{
    internal static void RunContracts()
    {
        var output = Path.Combine(Path.GetTempPath(), "neoclr-nominal-" + Guid.NewGuid().ToString("N"));
        try { Run(output); } finally { if (Directory.Exists(output)) Directory.Delete(output, true); }
    }
    internal static void Run(string output)
    {
        Directory.CreateDirectory(output);
        var name = typeof(object).Assembly.GetName();
        var core = new AssemblyIdentity(name.Name!, name.Version!, "", Convert.ToHexString(name.GetPublicKeyToken()!));
        var graph = new AssemblyBuilder(new("ExtendedNominal", new(1, 0, 0, 0)), core);
        var cell = graph.AddClass("Example", "Cell");
        var pair = graph.AddValueType("Example", "Pair");
        foreach (var type in new[] { cell, pair })
        {
            var field = type.AddField("Number", PrimitiveType.Int32, FieldVisibility.Public);
            var constructor = type.AddConstructor([PrimitiveType.Int32]);
            constructor.LoadArgument(0); constructor.LoadArgument(1); constructor.StoreField(field); constructor.Return();
            var read = type.AddMethod("Read", new MethodSignature(PrimitiveType.Int32, [type]));
            if (type.IsValueType) read.GetILGenerator().LoadArgumentAddress(0); else read.LoadArgument(0);
            read.LoadField(field); read.Return();
            var instanceRead = type.AddInstanceMethod("ReadInstance", new(PrimitiveType.Int32, []));
            instanceRead.LoadArgument(0); instanceRead.LoadField(field); instanceRead.Return();
            var set = type.AddInstanceMethod("Set", new(PrimitiveType.Void, [PrimitiveType.Int32]));
            set.LoadArgument(0); set.LoadArgument(1); set.StoreField(field); set.Return();
            var instanceEntry = graph.AddFunction("Example", type == cell ? "ClassInstanceMain" : "StructInstanceMain", new(PrimitiveType.Int32, []));
            var local = instanceEntry.DeclareLocal(type);
            instanceEntry.LoadConstant(17); instanceEntry.NewObject(constructor); instanceEntry.StoreLocal(local);
            if (type.IsValueType) instanceEntry.GetILGenerator().LoadLocalAddress(local); else instanceEntry.LoadLocal(local);
            instanceEntry.LoadConstant(42);
            if (type.IsValueType) instanceEntry.Call(set); else instanceEntry.GetILGenerator().CallVirtual(set);
            if (type.IsValueType) instanceEntry.GetILGenerator().LoadLocalAddress(local); else instanceEntry.LoadLocal(local);
            if (type.IsValueType) instanceEntry.Call(instanceRead); else instanceEntry.GetILGenerator().CallVirtual(instanceRead);
            instanceEntry.Return();
            var entry = graph.AddFunction("Example", type == cell ? "ClassMain" : "StructMain", new(PrimitiveType.Int32, []));
            entry.LoadConstant(42); entry.NewObject(constructor); entry.Call(read); entry.Return();
        }
        var answer = cell.AddVirtualMethod("Answer", new(PrimitiveType.Int32, []));
        answer.LoadConstant(42); answer.Return();
        var virtualMain = graph.AddFunction("Example", "VirtualMain", new(PrimitiveType.Int32, []));
        virtualMain.LoadConstant(17); virtualMain.NewObject(cell.Methods.Single(m => m.IsConstructor));
        virtualMain.GetILGenerator().CallVirtual(answer); virtualMain.Return();
        var loaded = Assembly.Load(graph.Write());
        foreach (int token in new[] { 0x06000001, 0x06000002, 0x06000003, 0x06000004, 0x06000005 })
            if (!Equals(loaded.ManifestModule.ResolveMethod(token)!.Invoke(null, null), 42))
                throw new Exception("ordinary CLI comparison failed");
        var nullCall = graph.AddFunction("Example", "NullVirtualMain", new(PrimitiveType.Int32, []));
        nullCall.LoadDefault(cell); nullCall.GetILGenerator().CallVirtual(answer); nullCall.Return();
        var constant = cell.AddInstanceMethod("Constant", new(PrimitiveType.Int32, []));
        constant.LoadConstant(42); constant.Return();
        var nullNonvirtual = graph.AddFunction("Example", "NullNonvirtualMain", new(PrimitiveType.Int32, []));
        nullNonvirtual.LoadDefault(cell); nullNonvirtual.GetILGenerator().CallVirtual(constant); nullNonvirtual.Return();
        var ordinaryNull = Assembly.Load(graph.Write());
        foreach (var token in new[] { 0x06000006, 0x06000007 })
        try {
            ordinaryNull.ManifestModule.ResolveMethod(token)!.Invoke(null, null);
            throw new Exception("callvirt accepted null receiver");
        } catch (TargetInvocationException ex) when (ex.InnerException is NullReferenceException) { }
        var tuple = graph.CreateExperimentalTuple([cell, pair], ["Cell", "Pair"]);
        var echo = graph.AddFunction("Example", "Echo", new(tuple, [tuple]));
        echo.LoadArgument(0); echo.Return();
        var image = graph.WriteExtendedCliAssembly();
        var snapshot = AssemblyDefinition.ReadExtendedCliAssembly(image);
        if (!image.SequenceEqual(snapshot.WriteExtendedCliAssembly())) throw new Exception("nominal snapshot changed");
        var types = snapshot.MainModule.Types.ToArray();
        if (types.Length != 2 || types[0].IsValueType || !types[1].IsValueType ||
            types[0].BaseType?.Name != "Object" || types[1].BaseType?.Name != "ValueType" ||
            types.Any(t => t.Fields.Count != 1 || t.Methods.Count != (t.Name == "Cell" ? 6 : 4))) throw new Exception("nominal declarations lost");
        using var pe = new PEReader(new MemoryStream(image));
        var md = pe.GetMetadataReader();
        int metadata = pe.PEHeaders.MetadataStartOffset;
        int typeRows = metadata + md.GetTableMetadataOffset(TableIndex.TypeDef);
        int fieldRows = metadata + md.GetTableMetadataOffset(TableIndex.Field);
        int methodRows = metadata + md.GetTableMetadataOffset(TableIndex.MethodDef);
        var virtualHandle = md.MethodDefinitions.Single(h => md.GetString(md.GetMethodDefinition(h).Name) == "Answer");
        int virtualFlags = methodRows + (MetadataTokens.GetRowNumber(virtualHandle) - 1) * md.GetTableRowSize(TableIndex.MethodDef) + 6;
        int blob = metadata + md.GetHeapMetadataOffset(HeapIndex.Blob);
        var readHandle = md.MethodDefinitions.Single(h => md.GetString(md.GetMethodDefinition(h).Name) == "Read" &&
            MetadataTokens.GetRowNumber(md.GetMethodDefinition(h).GetDeclaringType()) == 3);
        int readRva = md.GetMethodDefinition(readHandle).RelativeVirtualAddress;
        var section = pe.PEHeaders.SectionHeaders.Single(s => readRva >= s.VirtualAddress && readRva < s.VirtualAddress + s.VirtualSize);
        int readBody = section.PointerToRawData + readRva - section.VirtualAddress;
        int readCode = readBody + ((image[readBody] & 3) == 2 ? 1 : (image[readBody + 1] >> 4) * 4);
        if (!image.AsSpan(readCode, 4).SequenceEqual(new byte[] { 0xfe, 0x0a, 0, 0 })) throw new Exception("value field receiver requires ldarga");
        int readSignature = blob + MetadataTokens.GetHeapOffset(md.GetMethodDefinition(readHandle).Signature);
        foreach (var (position, value) in new[] { (virtualFlags + 1, (byte)0), (virtualFlags, (byte)0x56), (methodRows + 6, (byte)0x86), (readSignature + 4, (byte)0x12), (fieldRows, (byte)0x16), (typeRows + 2 * md.GetTableRowSize(TableIndex.TypeDef) + 1, (byte)0) })
        {
            var bad = (byte[])image.Clone(); bad[position] = value;
            try { AssemblyDefinition.ReadExtendedCliAssembly(bad); throw new Exception("invalid nominal image accepted"); }
            catch (InvalidDataException) { }
        }
        File.WriteAllBytes(Path.Combine(output, "Contracts.dll"), image);
        File.WriteAllText(Path.Combine(output, "report.json"), JsonSerializer.Serialize(new {
            CoreName = core.Name, CoreVersion = core.Version.ToString(), CoreIdentity = $"{core.Name}, Version={core.Version}, Culture=neutral, PublicKeyToken={core.PublicKeyToken}",
            VirtualFlags = virtualFlags, MethodRows = methodRows, TypeRows = typeRows, TypeRowSize = md.GetTableRowSize(TableIndex.TypeDef), FieldRows = fieldRows, ReadSignature = readSignature, ReadCode = readCode
        }) + "\n");
        Console.WriteLine("PASS class/struct ancestry, constructors, fields, instance/static/virtual methods, null checks, structural nominal components and ordinary CLI comparison");
    }
}
