using NeoCLR.Metadata.Experimental.Model;

internal static class BooleanStackChecks
{
    internal static void Run()
    {
        var host = typeof(object).Assembly.GetName();
        var core = new AssemblyIdentity(host.Name!, host.Version!, host.CultureName ?? "", Convert.ToHexString(host.GetPublicKeyToken() ?? []));
        var assembly = new AssemblyBuilder(new("BooleanStack", new Version(1, 0, 0, 0)), core);
        var echo = assembly.AddFunction("Echo", new(PrimitiveType.Boolean, [PrimitiveType.Boolean]));
        echo.LoadArgument(0);
        echo.Return();
        var main = assembly.AddFunction("Main");
        assembly.EntryPoint = main;
        var local = main.DeclareLocal(PrimitiveType.Boolean);
        main.LoadConstant(258);
        main.StoreLocal(local);
        main.LoadLocal(local);
        main.Call(echo);
        main.LoadConstant(2);
        main.Emit(OpCode.Ceq);
        main.LoadConstant(41);
        main.Add();
        main.Return();
        var actual = System.Reflection.Assembly.Load(assembly.Write()).EntryPoint!.Invoke(null, null);
        if (!Equals(actual, 42)) throw new Exception("CLI Boolean storage and Int32 evaluation disagree");
        _ = assembly.WriteNativeAssembly();
        _ = assembly.WriteExtendedCliAssembly();
        Console.WriteLine("PASS Boolean stack categories, locals, calls and comparison arithmetic");
    }
}
