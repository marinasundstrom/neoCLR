using System.Reflection;
using System.Reflection.Metadata;
using System.Reflection.PortableExecutable;
using NeoCLR.Metadata.Experimental.Model;
using AssemblyBuilder = NeoCLR.Metadata.Experimental.Model.AssemblyBuilder;
using AssemblyDefinition = NeoCLR.Metadata.Experimental.Model.AssemblyDefinition;

internal static class ExtendedNominalTokenChecks
{
    internal static void Run(string output)
    {
        Directory.CreateDirectory(output);
        var core = typeof(object).Assembly.GetName();
        var graph = new AssemblyBuilder(new("NominalTokens", new(1, 0, 0, 0)), new(core.Name!, core.Version!));
        var handle = graph.AddValueType("System", "RuntimeTypeHandle");
        handle.SetNativePrimitive(PrimitiveType.RuntimeTypeHandle);
        var unit = graph.AddValueType("System", "Void"); unit.SetNativePrimitive(PrimitiveType.Void);
        var number = graph.AddValueType("System", "Int32"); number.SetNativePrimitive(PrimitiveType.Int32);
        var item = graph.AddClass("Example", "Item");
        var pair = graph.AddValueType("Example", "Pair");
        var box = graph.AddGenericClass("Example", "Box", ["T"]);
        var main = graph.AddFunction("Main", new(PrimitiveType.Int32, []));
        foreach (var (name, type, definition) in new (string, SignatureType, bool)[] {
            ("Unit", unit, false), ("Number", number, false), ("Class", item, false),
            ("Struct", pair, false), ("Imported", graph.CoreObjectType, false),
            ("Definition", box.MakeGenericInstance(PrimitiveType.Int32), true),
            ("Constructed", box.MakeGenericInstance(PrimitiveType.Int32), false) })
        {
            var method = graph.AddFunction(name, new(handle, []));
            if (definition) method.GetILGenerator().LoadTypeDefinitionToken(type);
            else method.GetILGenerator().LoadTypeToken(type);
            method.Return(); main.Call(method); main.Emit(OpCode.Pop);
        }
        main.LoadConstant(42); main.Return();
        var image = graph.WriteExtendedCliAssembly();
        if (!AssemblyDefinition.ReadExtendedCliAssembly(image).WriteExtendedCliAssembly().SequenceEqual(image))
            throw new Exception("nominal token snapshot differs");
        using var pe = new PEReader(new MemoryStream(image));
        var md = pe.GetMetadataReader();
        foreach (var row in md.MethodDefinitions)
        {
            var method = md.GetMethodDefinition(row);
            var name = md.GetString(method.Name);
            if (name == "Main") continue;
            var code = pe.GetMethodBody(method.RelativeVirtualAddress).GetILBytes()!;
            var table = name == "Imported" ? 0x01 : name is "Constructed" or "Number" ? 0x1b : 0x02;
            if (code[0] != 0xd0 || (BitConverter.ToUInt32(code, 1) >> 24) != table)
                throw new Exception("wrong ldtoken table for " + name);
        }
        File.WriteAllBytes(Path.Combine(output, "NominalTokens.dll"), image);
        var unitMethod = md.MethodDefinitions.Single(h => md.GetString(md.GetMethodDefinition(h).Name) == "Unit");
        var rva = md.GetMethodDefinition(unitMethod).RelativeVirtualAddress;
        var section = pe.PEHeaders.SectionHeaders.Single(s => rva >= s.VirtualAddress && rva < s.VirtualAddress + s.VirtualSize);
        int body = section.PointerToRawData + rva - section.VirtualAddress;
        int header = (image[body] & 3) == 2 ? 1 : (image[body + 1] >> 4) * 4;
        foreach (var (name, token) in new[] { ("ModuleToken", 0x02000001), ("MissingType", 0x0200ffff), ("MissingReference", 0x0100ffff) })
        {
            var bad = image.ToArray(); BitConverter.GetBytes(token).CopyTo(bad, body + header + 1);
            File.WriteAllBytes(Path.Combine(output, name + ".dll"), bad);
        }
        // Execute the same nominal ldtoken bodies in ordinary CLR and extended images.
        var control = new AssemblyBuilder(new("NominalTokenControl", new(1, 0, 0, 0)), graph.CoreLibrary);
        var local = control.AddClass("Example", "Local");
        var generic = control.AddGenericClass("Example", "Generic", ["T"]);
        var tokenMethod = control.AddFunction("Main", new(PrimitiveType.Int32, []));
        var il = tokenMethod.GetILGenerator();
        il.LoadTypeToken(local); il.Emit(OpCode.Pop);
        il.LoadTypeToken(control.CoreObjectType); il.Emit(OpCode.Pop);
        il.LoadTypeDefinitionToken(generic.MakeGenericInstance(PrimitiveType.Int32)); il.Emit(OpCode.Pop);
        il.LoadConstant(42); il.Return();
        foreach (var bytes in new[] { control.Write(), control.WriteExtendedCliAssembly() })
            if (!Equals(Assembly.Load(bytes).ManifestModule.GetMethod("Main")!.Invoke(null, null), 42))
                throw new Exception("CLR nominal token control differs");
        Console.WriteLine("PASS nominal ldtoken tables, immutable snapshots, malformed fixtures and CLR control");
    }
}
