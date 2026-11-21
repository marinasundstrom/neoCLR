using System.Reflection;
using NeoCLR.Metadata.Experimental.Model;
using AssemblyBuilder = NeoCLR.Metadata.Experimental.Model.AssemblyBuilder;
using AssemblyDefinition = NeoCLR.Metadata.Experimental.Model.AssemblyDefinition;

internal static class ExtendedToFloatChecks
{
    internal static void Run(string output)
    {
        Directory.CreateDirectory(output);
        var core = typeof(object).Assembly.GetName();
        var graph = new AssemblyBuilder(new("ToFloat", new(1, 0, 0, 0)), new(core.Name!, core.Version!));
        foreach (var (name, input, conversion, expected) in new (string, Action<IILGenerator>, OpCode, double)[] {
            ("Signed", il => il.LoadConstant(-42), OpCode.Conv_R8, -42.0),
            ("Wide", il => il.Emit(OpCode.Ldc_I8, -42L), OpCode.Conv_R8, -42.0),
            ("Unsigned", il => il.LoadConstant(-1), OpCode.Conv_R_Un, 4294967295.0),
            ("UnsignedWide", il => il.Emit(OpCode.Ldc_I8, -1L), OpCode.Conv_R_Un, 18446744073709551616.0),
            ("Single", il => il.LoadConstant(16777217), OpCode.Conv_R4, 16777216.0),
            ("Narrow", il => il.LoadConstant(16777217.0), OpCode.Conv_R4, 16777216.0),
            ("Infinity", il => il.LoadConstant(double.MaxValue), OpCode.Conv_R4, double.PositiveInfinity) })
        {
            var method = graph.AddFunction(name, new(PrimitiveType.Int32, []));
            var il = method.GetILGenerator();
            input(il); il.Emit(conversion); il.Emit(OpCode.Conv_R8);
            il.LoadConstant(expected); il.Emit(OpCode.Ceq);
            var good = il.DefineLabel(); il.Emit(OpCode.Brtrue, good);
            il.LoadConstant(0); il.Return(); il.MarkLabel(good); il.LoadConstant(42); il.Return();
        }
        var image = graph.WriteExtendedCliAssembly();
        if (!AssemblyDefinition.ReadExtendedCliAssembly(image).WriteExtendedCliAssembly().SequenceEqual(image)) throw new Exception("float conversion snapshot changed");
        var clr = Assembly.Load(image);
        foreach (var method in graph.Functions)
            if ((int)clr.ManifestModule.GetMethod(method.Name)!.Invoke(null, null)! != 42) throw new Exception("CLR floating conversion differs: " + method.Name);
        File.WriteAllBytes(Path.Combine(output, "ToFloat.dll"), image);
        Console.WriteLine("PASS standard floating conversions, precision boundaries, unsigned high bits, infinity and CLR controls");
    }
}
