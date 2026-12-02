using System.Security.Cryptography;
using NeoCLR.Metadata.Experimental.Model;

internal static class ExtendedPrimitiveCallChecks
{
    internal static void Run(string output)
    {
        Directory.CreateDirectory(output);
        var identity = new AssemblyIdentity("ScalarCore", new(1, 0, 0, 0));
        var bytes = BuildCore(identity);
        File.WriteAllBytes(Path.Combine(output, "ScalarCore.dll"), bytes);
        var consumer = new AssemblyBuilder(new("ScalarConsumer", new(1, 0, 0, 0)), identity);
        var owner = consumer.CreateValueTypeReference(identity, identity,
            Convert.ToHexString(SHA256.HashData(bytes)), "System", "Int32");
        var method = consumer.CreateMethodReference(owner, "Read", new(PrimitiveType.Int32, []), nativePrimitive: PrimitiveType.Int32);
        var main = consumer.AddFunction("Main", new(PrimitiveType.Int32, []));
        var local = main.DeclareLocal(PrimitiveType.Int32);
        main.LoadConstant(42); main.StoreLocal(local); main.LoadLocalAddress(local);
        main.Call(method);
        main.Call(consumer.CreateMethodReference(owner, "Echo", new(PrimitiveType.Int32, [PrimitiveType.Int32]),
            isStatic: true, nativePrimitive: PrimitiveType.Int32));
        main.Return(); consumer.EntryPoint = main;
        File.WriteAllBytes(Path.Combine(output, "ScalarConsumer.dll"), consumer.WriteExtendedCliAssembly());
        Console.WriteLine("PASS extended imported scalar call fixture emission");
    }

    private static byte[] BuildCore(AssemblyIdentity identity)
    {
        var core = new AssemblyBuilder(identity, identity);
        var root = core.AddNativeObjectRoot();
        root.AddConstructor([], MethodVisibility.Protected).Return();
        var text = root.AddNativeObjectSlot("ToString", new(PrimitiveType.String, []));
        text.Emit(OpCode.Ldstr, "root"); text.Return();
        var equals = root.AddNativeObjectSlot("Equals", new(PrimitiveType.Boolean, [root]));
        equals.Emit(OpCode.Ldc_Bool, false); equals.Return();
        var hash = root.AddNativeObjectSlot("GetHashCode", new(PrimitiveType.Int32, []));
        hash.LoadConstant(7); hash.Return();
        var foundation = core.AddClass("System", "ValueType", root);
        foundation.SetAbstractClass();
        var number = core.AddValueType("System", "Int32");
        number.SetNativePrimitive(PrimitiveType.Int32);
        number.SetValueTypeBase(foundation);
        var read = number.AddInstanceMethod("Read", new(PrimitiveType.Int32, []));
        read.LoadArgument(0); read.GetILGenerator().LoadObject(PrimitiveType.Int32);
        read.Return();
        var echo = number.AddMethod("Echo", new(PrimitiveType.Int32, [PrimitiveType.Int32]));
        echo.LoadArgument(0); echo.Return();
        return core.WriteExtendedCliAssembly();
    }
}
