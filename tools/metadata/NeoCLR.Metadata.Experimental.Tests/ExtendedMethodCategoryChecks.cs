using System.Reflection;
using System.Reflection.Metadata;
using System.Reflection.Metadata.Ecma335;
using System.Reflection.PortableExecutable;
using NeoCLR.Metadata.Experimental.Model;
using AssemblyBuilder = NeoCLR.Metadata.Experimental.Model.AssemblyBuilder;
using AssemblyDefinition = NeoCLR.Metadata.Experimental.Model.AssemblyDefinition;

internal static class ExtendedMethodCategoryChecks
{
    internal static void Run(string output)
    {
        Directory.CreateDirectory(output);
        var core = typeof(object).Assembly.GetName();
        var graph = new AssemblyBuilder(new("MethodCategories", new(1, 0, 0, 0)), new(core.Name!, core.Version!));
        foreach (var (name, flags, argument) in new[] {
            ("Value", TypeParameterConstraints.ValueType, PrimitiveType.Int32),
            ("Reference", TypeParameterConstraints.ReferenceType, PrimitiveType.String),
            ("Constructor", TypeParameterConstraints.DefaultConstructor, PrimitiveType.Int32),
            ("ValueConstructor", TypeParameterConstraints.ValueType | TypeParameterConstraints.DefaultConstructor, PrimitiveType.Int32) })
        {
            var method = graph.AddFunction(name, new(PrimitiveType.Int32, [], ["T"]));
            method.SetSpecialConstraints(0, flags); method.LoadConstant(42); method.Return();
            var main = graph.AddFunction(name + "Main", new(PrimitiveType.Int32, []));
            main.Call(method.MakeGenericInstance(argument)); main.Return();
        }
        var image = graph.WriteExtendedCliAssembly();
        var snapshot = AssemblyDefinition.ReadExtendedCliAssembly(image);
        if (!snapshot.WriteExtendedCliAssembly().SequenceEqual(image)) throw new Exception("constraint snapshot differs");
        var clr = Assembly.Load(image);
        foreach (var method in graph.Functions.Where(m => m.Signature.GenericParameterNames.Count != 0))
        {
            var loaded = snapshot.MainModule.Functions.Single(m => m.Name == method.Name);
            if (loaded.SpecialConstraints[0] != method.Definition.SpecialConstraints[0]) throw new Exception("category lost");
            var control = clr.ManifestModule.GetMethod(method.Name)!;
            if ((int)control.GetGenericArguments()[0].GenericParameterAttributes != (int)loaded.SpecialConstraints[0]) throw new Exception("CLR flags differ");
            if ((int)clr.ManifestModule.GetMethod(method.Name + "Main")!.Invoke(null, null)! != 42) throw new Exception("CLR constrained call differs");
        }
        try { clr.ManifestModule.GetMethod("Value")!.MakeGenericMethod(typeof(string)); throw new Exception("invalid CLR value argument admitted"); }
        catch (ArgumentException) { }
        File.WriteAllBytes(Path.Combine(output, "Categories.dll"), image);
        using var pe = new PEReader(new MemoryStream(image));
        var md = pe.GetMetadataReader();
        int flagsOffset = pe.PEHeaders.MetadataStartOffset + md.GetTableMetadataOffset(TableIndex.GenericParam) + 2;
        foreach (var flags in new byte[] { 1, 12, 32 })
        {
            var bad = (byte[])image.Clone(); bad[flagsOffset] = flags;
            try { AssemblyDefinition.ReadExtendedCliAssembly(bad); throw new Exception("invalid method flags admitted"); }
            catch (InvalidDataException) { }
            File.WriteAllBytes(Path.Combine(output, "Invalid" + flags + ".dll"), bad);
        }
        var violated = (byte[])image.Clone(); violated[flagsOffset] = 4;
        File.WriteAllBytes(Path.Combine(output, "Violated.dll"), violated);
        var nativeOnly = graph.AddFunction("FunctionOnly", new(PrimitiveType.Int32, [], ["T"]));
        nativeOnly.SetSpecialConstraints(0, TypeParameterConstraints.FunctionType);
        nativeOnly.LoadConstant(42); nativeOnly.Return();
        var functionImage = graph.WriteExtendedCliAssembly();
        var functionSnapshot = AssemblyDefinition.ReadExtendedCliAssembly(functionImage);
        if (functionSnapshot.MainModule.Functions.Single(m => m.Name == "FunctionOnly").SpecialConstraints[0] != TypeParameterConstraints.FunctionType)
            throw new Exception("function category lost");
        Console.WriteLine("PASS method category flags, CLR constraints/execution, snapshots and malformed flags");
    }
}
