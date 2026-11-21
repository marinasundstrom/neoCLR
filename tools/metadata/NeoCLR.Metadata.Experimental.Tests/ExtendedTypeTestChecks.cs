using System.Reflection;
using NeoCLR.Metadata.Experimental.Model;
using AssemblyBuilder = NeoCLR.Metadata.Experimental.Model.AssemblyBuilder;
using AssemblyDefinition = NeoCLR.Metadata.Experimental.Model.AssemblyDefinition;

internal static class ExtendedTypeTestChecks
{
    internal static void Run(string output)
    {
        var host = typeof(object).Assembly.GetName();
        var app = new AssemblyBuilder(new("TypeTests", new(1, 0, 0, 0)), new(host.Name!, host.Version!));
        var cell = app.AddClass("Example", "Cell");
        cell.AddConstructor(new MethodSignature(PrimitiveType.Void, [])).Return();
        var test = app.AddFunction("Test", new(cell, [app.CoreObjectType]));
        test.LoadArgument(0); test.Emit(OpCode.Isinst, cell); test.Return();
        var textTest = app.AddFunction("Text", new(PrimitiveType.String, [app.CoreObjectType]));
        textTest.LoadArgument(0); textTest.Emit(OpCode.Isinst, (SignatureType)PrimitiveType.String); textTest.Return();
        var bytes = app.WriteExtendedCliAssembly();
        if (!AssemblyDefinition.ReadExtendedCliAssembly(bytes).WriteExtendedCliAssembly().SequenceEqual(bytes))
            throw new Exception("isinst snapshot changed");
        foreach (var image in new[] { app.Write(), bytes })
        {
            var clr = Assembly.Load(image);
            var value = Activator.CreateInstance(clr.GetType("Example.Cell")!)!;
            var method = clr.ManifestModule.GetMethod("Test")!;
            var textMethod = clr.ManifestModule.GetMethod("Text")!;
            var text = new string('x', 3);
            if (!ReferenceEquals(text, textMethod.Invoke(null, [text])) ||
                textMethod.Invoke(null, [value]) is not null || textMethod.Invoke(null, [null]) is not null)
                throw new Exception("String isinst identity/null changed");
            if (!ReferenceEquals(value, method.Invoke(null, [value])) ||
                method.Invoke(null, [new object()]) is not null || method.Invoke(null, [null]) is not null)
                throw new Exception("isinst must preserve compatible reference identity or return null");
        }
        File.WriteAllBytes(Path.Combine(output, "TypeTests.dll"), bytes);
    }
}
