using System.Reflection;
using System.Reflection.Emit;
using NeoCLR.Metadata.Experimental.Model;
using AssemblyBuilder = NeoCLR.Metadata.Experimental.Model.AssemblyBuilder;
using OpCode = NeoCLR.Metadata.Experimental.Model.OpCode;

internal static class ExtendedPointerCastChecks
{
    internal static void Run(string output)
    {
        Directory.CreateDirectory(output);
        var core = typeof(object).Assembly.GetName();
        var graph = new AssemblyBuilder(new("PointerCasts", new(1, 0, 0, 0)), new(core.Name!, core.Version!));
        var source = SignatureType.PointerTo(PrimitiveType.Int32);
        var middle = SignatureType.PointerTo(PrimitiveType.Byte);
        var target = graph.AddFunction("Equal", new(PrimitiveType.Boolean, [source, source]));
        target.LoadArgument(0); target.Emit(OpCode.PointerCast, middle); target.Emit(OpCode.PointerCast, source);
        target.LoadArgument(1); target.Emit(OpCode.Ceq); target.Return();
        var image = graph.WriteExtendedCliAssembly();
        if (!AssemblyDefinition.ReadExtendedCliAssembly(image).WriteExtendedCliAssembly().SequenceEqual(image))
            throw new Exception("pointer cast snapshot differs");
        var loaded = Assembly.Load(image).ManifestModule.GetMethod("Equal")!;
        foreach (var (left, right) in new[] { (0, 0), (1, 1), (1, 2), (0, 1), (1, 0) })
        {
            var control = new DynamicMethod("PointerControl", typeof(bool), []);
            var il = control.GetILGenerator();
            il.Emit(OpCodes.Ldc_I4, left); il.Emit(OpCodes.Conv_U);
            il.Emit(OpCodes.Ldc_I4, right); il.Emit(OpCodes.Conv_U);
            il.Emit(OpCodes.Call, loaded); il.Emit(OpCodes.Ret);
            if ((bool)control.Invoke(null, null)! != (left == right)) throw new Exception("CLR pointer cast differs");
        }
        File.WriteAllBytes(Path.Combine(output, "PointerCasts.dll"), image);
        Console.WriteLine("PASS pointer cast snapshots and five .NET address controls");
    }
}
