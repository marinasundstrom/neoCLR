using System.Reflection;
using NeoCLR.Metadata.Experimental.Model;
using AssemblyBuilder = NeoCLR.Metadata.Experimental.Model.AssemblyBuilder;
using AssemblyDefinition = NeoCLR.Metadata.Experimental.Model.AssemblyDefinition;

internal static class ExtendedFloatingConversionChecks
{
    internal static void Run(string output)
    {
        Directory.CreateDirectory(output);
        var core = typeof(object).Assembly.GetName();
        var graph = new AssemblyBuilder(new("FloatingConversions", new(1, 0, 0, 0)), new(core.Name!, core.Version!));
        var cases = new (OpCode Op, double Input, long Expected, bool Clr)[] {
            (OpCode.Conv_I1, -42.75, -42, true), (OpCode.Conv_U1, 42.75, 42, true),
            (OpCode.Conv_I2, -42.75, -42, true), (OpCode.Conv_U2, 42.75, 42, true),
            (OpCode.Conv_I4, -42.75, -42, true), (OpCode.Conv_U4, 42.75, 42, true),
            (OpCode.Conv_I8, -42.75, -42, true), (OpCode.Conv_U8, 42.75, 42, true),
            (OpCode.Conv_I, -42.75, -42, true), (OpCode.Conv_U, 42.75, 42, true),
            (OpCode.Conv_I1, double.PositiveInfinity, 127, false), (OpCode.Conv_I1, double.NegativeInfinity, -128, false),
            (OpCode.Conv_U1, double.PositiveInfinity, 255, false), (OpCode.Conv_U1, -1.0, 0, false),
            (OpCode.Conv_I2, double.PositiveInfinity, 32767, false), (OpCode.Conv_I2, double.NegativeInfinity, -32768, false),
            (OpCode.Conv_U2, double.PositiveInfinity, 65535, false), (OpCode.Conv_U2, -1.0, 0, false),
            (OpCode.Conv_I4, double.PositiveInfinity, int.MaxValue, true), (OpCode.Conv_I4, double.NegativeInfinity, int.MinValue, true),
            (OpCode.Conv_U4, double.PositiveInfinity, -1, true), (OpCode.Conv_U4, -1.0, 0, true),
            (OpCode.Conv_I8, double.PositiveInfinity, long.MaxValue, true), (OpCode.Conv_I8, double.NegativeInfinity, long.MinValue, true),
            (OpCode.Conv_U8, double.PositiveInfinity, -1, true), (OpCode.Conv_U8, -1.0, 0, true),
            (OpCode.Conv_I, double.PositiveInfinity, long.MaxValue, true), (OpCode.Conv_U, double.PositiveInfinity, -1, true),
        }.ToList();
        foreach (var op in new[] { OpCode.Conv_I1, OpCode.Conv_U1, OpCode.Conv_I2, OpCode.Conv_U2, OpCode.Conv_I4, OpCode.Conv_U4, OpCode.Conv_I8, OpCode.Conv_U8, OpCode.Conv_I, OpCode.Conv_U })
        {
            cases.Add((op, double.NaN, 0, op is not (OpCode.Conv_I1 or OpCode.Conv_U1 or OpCode.Conv_I2 or OpCode.Conv_U2)));
            cases.Add((op, -0.0, 0, true));
        }
        var main = graph.AddFunction("Main", new(PrimitiveType.Int32, []));
        var il = main.GetILGenerator();
        var failed = il.DefineLabel();
        var controls = new List<(string Name, object Input, long Expected)>();
        int index = 0;
        foreach (var single in new[] { false, true })
        foreach (var item in cases)
        {
            var name = "Case" + index++;
            var method = graph.AddFunction(name, new(PrimitiveType.Int64, [single ? PrimitiveType.Single : PrimitiveType.Double]));
            method.LoadArgument(0);
            method.Emit(item.Op);
            method.Emit(OpCode.Conv_I8);
            method.Return();
            if (single) il.LoadConstant((float)item.Input); else il.LoadConstant(item.Input);
            il.Call(method);
            il.Emit(OpCode.Ldc_I8, item.Expected);
            il.Emit(OpCode.Ceq);
            il.Emit(OpCode.Brfalse, failed);
            if (item.Clr) controls.Add((name, single ? (object)(float)item.Input : item.Input, item.Expected));
        }
        il.LoadConstant(42); il.Emit(OpCode.Ret);
        il.MarkLabel(failed); il.LoadConstant(0); il.Emit(OpCode.Ret);
        var image = graph.WriteExtendedCliAssembly();
        var snapshot = AssemblyDefinition.ReadExtendedCliAssembly(image);
        if (!snapshot.WriteExtendedCliAssembly().SequenceEqual(image)) throw new Exception("conversion snapshot changed");
        var cli = Assembly.Load(image);
        foreach (var (name, input, expected) in controls)
            if ((long)cli.ManifestModule.GetMethod(name)!.Invoke(null, [input])! != expected)
                throw new Exception("CLR conversion differs: " + name);
        File.WriteAllBytes(Path.Combine(output, "FloatingConversions.dll"), image);
        Console.WriteLine($"PASS {index} conversion cases; {controls.Count} CLR controls (small overflow retains existing neoCLR saturation)");
    }
}
