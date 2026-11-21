using System.Reflection;
using System.Reflection.Metadata;
using System.Reflection.Metadata.Ecma335;
using System.Reflection.PortableExecutable;
using NeoCLR.Metadata.Experimental.Model;
using AssemblyBuilder = NeoCLR.Metadata.Experimental.Model.AssemblyBuilder;
using AssemblyDefinition = NeoCLR.Metadata.Experimental.Model.AssemblyDefinition;

internal static class ExtendedStaticStorageChecks
{
    internal static void Run(string output)
    {
        Directory.CreateDirectory(output);
        var core = typeof(object).Assembly.GetName();
        var graph = new AssemblyBuilder(new("StaticStorage", new(1, 0, 0, 0)), new(core.Name!, core.Version!));
        var owner = graph.AddClass("Example", "State");
        var count = owner.AddField("Count", PrimitiveType.Int32, FieldVisibility.Public, isStatic: true);
        var answer = owner.AddField("Answer", PrimitiveType.Int32, FieldVisibility.Public, isReadOnly: true, isStatic: true);
        var init = owner.AddTypeInitializer();
        init.LoadField(count); init.LoadConstant(1); init.Add(); init.StoreField(count);
        init.LoadConstant(41); init.StoreField(answer); init.Return();
        var main = owner.AddMethod("Main", new(PrimitiveType.Int32, []));
        main.LoadField(answer); main.Emit(OpCode.Pop); main.LoadField(answer); main.LoadField(count); main.Add(); main.Return();
        var write = owner.AddMethod("Write", new(PrimitiveType.Void, []));
        write.LoadConstant(9); write.StoreField(count); write.Return();
        var baseCtor = owner.AddConstructor(new MethodSignature(PrimitiveType.Void, [])); baseCtor.Return();
        var derived = graph.AddClass("Example", "Derived", owner);
        var instance = derived.AddField("Number", PrimitiveType.Int32, FieldVisibility.Public);
        var ctor = derived.AddConstructor(new MethodSignature(PrimitiveType.Void, [PrimitiveType.Int32]));
        ctor.LoadArgument(0); ctor.Call(baseCtor);
        ctor.LoadArgument(0); ctor.LoadArgument(1); ctor.StoreField(instance); ctor.Return();
        var inherited = derived.AddMethod("Main", new(PrimitiveType.Int32, []));
        inherited.LoadConstant(42); inherited.NewObject(ctor); inherited.LoadField(instance); inherited.Return();
        var utility = graph.AddType("Example", "Utilities");
        var factory = utility.AddMethod("Answer", new(PrimitiveType.Int32, []));
        factory.LoadConstant(42); factory.Return();
        graph.AddValueType("Example", "Data").AddField("Value", PrimitiveType.Int32);
        var image = graph.WriteExtendedCliAssembly();
        var view = AssemblyDefinition.ReadExtendedCliAssembly(image);
        if (!view.WriteExtendedCliAssembly().SequenceEqual(image)) throw new Exception("static snapshot changed");
        if ((int)Assembly.Load(image).GetType("Example.State")!.GetMethod("Main")!.Invoke(null, null)! != 42)
            throw new Exception("CLR static initializer control differs");
        if ((view.MainModule.Types.Single(t => t.Name == "Utilities").Attributes & 0x180) != 0x180 ||
            (int)Assembly.Load(image).GetType("Example.Utilities")!.GetMethod("Answer")!.Invoke(null, null)! != 42)
            throw new Exception("static class flags or execution changed");
        File.WriteAllBytes(Path.Combine(output, "StaticStorage.dll"), image);
        using var pe = new PEReader(new MemoryStream(image));
        var md = pe.GetMetadataReader();
        var dataHandle = md.TypeDefinitions.Single(h => md.GetString(md.GetTypeDefinition(h).Name) == "Data");
        var abstractValue = (byte[])image.Clone();
        abstractValue[pe.PEHeaders.MetadataStartOffset + md.GetTableMetadataOffset(TableIndex.TypeDef)
            + (MetadataTokens.GetRowNumber(dataHandle) - 1) * md.GetTableRowSize(TableIndex.TypeDef)] |= 0x80;
        try { AssemblyDefinition.ReadExtendedCliAssembly(abstractValue); throw new Exception("abstract value type accepted"); }
        catch (InvalidDataException) { }
        File.WriteAllBytes(Path.Combine(output, "AbstractValue.dll"), abstractValue);
        var method = md.MethodDefinitions.Select(md.GetMethodDefinition).Single(m => md.GetString(m.Name) == "Main" && md.GetString(md.GetTypeDefinition(m.GetDeclaringType()).Name) == "State");
        var body = pe.GetMethodBody(method.RelativeVirtualAddress).GetILBytes()!;
        var section = pe.PEHeaders.SectionHeaders.Single(s => method.RelativeVirtualAddress >= s.VirtualAddress && method.RelativeVirtualAddress < s.VirtualAddress + s.VirtualSize);
        int raw = section.PointerToRawData + method.RelativeVirtualAddress - section.VirtualAddress;
        int header = (image[raw] & 3) == 2 ? 1 : (image[raw + 1] >> 4) * 4;
        var bad = (byte[])image.Clone(); bad[raw + header + Array.IndexOf(body, (byte)0x7e)] = 0x7b;
        File.WriteAllBytes(Path.Combine(output, "WrongOpcode.dll"), bad);
        var badStore = (byte[])image.Clone();
        badStore[pe.PEHeaders.MetadataStartOffset + md.GetTableMetadataOffset(TableIndex.Field)] |= 0x20;
        var readonlyView = AssemblyDefinition.ReadExtendedCliAssembly(badStore);
        if ((readonlyView.MainModule.Types.Single(t => t.Name == "State").Fields.Single(f => f.Name == "Count").Attributes & 0x30) != 0x30)
            throw new Exception("static readonly flags lost");
        File.WriteAllBytes(Path.Combine(output, "BadStore.dll"), badStore);
        var initializerHandle = md.MethodDefinitions.Single(h => md.GetString(md.GetMethodDefinition(h).Name) == ".cctor");
        int initializerFlags = pe.PEHeaders.MetadataStartOffset + md.GetTableMetadataOffset(TableIndex.MethodDef)
            + (MetadataTokens.GetRowNumber(initializerHandle) - 1) * md.GetTableRowSize(TableIndex.MethodDef) + 6;
        var badInitializer = (byte[])image.Clone(); badInitializer[initializerFlags] = 0x16;
        try { AssemblyDefinition.ReadExtendedCliAssembly(badInitializer); throw new Exception("public initializer accepted"); }
        catch (InvalidDataException) { }
        File.WriteAllBytes(Path.Combine(output, "BadInitializer.dll"), badInitializer);
        if ((int)Assembly.Load(image).GetType("Example.Derived")!.GetMethod("Main")!.Invoke(null, null)! != 42)
            throw new Exception("static base fields changed instance layout");
        Console.WriteLine("PASS static flags, initializer snapshot and CLR once-only control");
    }
}
