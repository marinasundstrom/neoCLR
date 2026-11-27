using System.Reflection;
using NeoCLR.Metadata.Experimental.Model;
using AssemblyBuilder = NeoCLR.Metadata.Experimental.Model.AssemblyBuilder;
using AssemblyDefinition = NeoCLR.Metadata.Experimental.Model.AssemblyDefinition;

internal static class ExtendedNativeStackChecks
{
    internal static void Run(string output)
    {
        var graph = new AssemblyBuilder(new("NativeStack", new(1, 0, 0, 0)), new("System.Runtime", new(1, 0, 0, 0)));
        var length = graph.AddFunction("Length", new(PrimitiveType.UIntPtr, [SignatureType.ArrayOf(PrimitiveType.Int32)]));
        length.LoadArgument(0); length.Emit(OpCode.Ldlen); length.Return();
        var signed = graph.AddFunction("Signed", new(PrimitiveType.IntPtr, [PrimitiveType.UIntPtr]));
        signed.LoadArgument(0); signed.Return();
        var unsigned = graph.AddFunction("Unsigned", new(PrimitiveType.UIntPtr, [PrimitiveType.IntPtr]));
        unsigned.LoadArgument(0); unsigned.Return();
        var main = graph.AddFunction("Main", new(PrimitiveType.Int32, []));
        var array = main.DeclareLocal(SignatureType.ArrayOf(PrimitiveType.Int32));
        var count = main.DeclareLocal(PrimitiveType.UIntPtr);
        main.LoadConstant(1); main.NewArray(PrimitiveType.Int32); main.StoreLocal(array);
        void Index() { main.LoadConstant(0); main.NewArray(PrimitiveType.Byte); main.Emit(OpCode.Ldlen); }
        main.LoadLocal(array); Index(); main.LoadConstant(42); main.StoreArrayElement(PrimitiveType.Int32);
        main.LoadLocal(array); Index(); main.LoadArrayElement(PrimitiveType.Int32);
        main.LoadConstant(42); main.Emit(OpCode.Ceq);
        main.LoadLocal(array); Index(); main.Emit(OpCode.Ldelema, PrimitiveType.Int32);
        main.LoadObject(PrimitiveType.Int32); main.LoadConstant(42); main.Emit(OpCode.Ceq); main.Emit(OpCode.And);
        main.LoadLocal(array); main.Emit(OpCode.Ldlen); main.StoreLocal(count);
        main.LoadLocal(count); main.Call(signed); main.Emit(OpCode.Conv_I4);
        main.LoadConstant(1); main.Emit(OpCode.Ceq); main.Emit(OpCode.And);
        main.LoadLocal(array); main.Call(length); main.Call(signed); main.Emit(OpCode.Conv_I4);
        main.LoadConstant(1); main.Emit(OpCode.Ceq); main.Emit(OpCode.And);
        main.Emit(OpCode.Ldc_I8, -1L); main.Emit(OpCode.Conv_I); main.Call(unsigned);
        main.Call(signed); main.Emit(OpCode.Conv_I8); main.Emit(OpCode.Ldc_I8, -1L);
        main.Emit(OpCode.Ceq); main.Emit(OpCode.And); main.LoadConstant(42); main.Emit(OpCode.Mul); main.Return();
        var image = graph.WriteExtendedCliAssembly();
        if (!AssemblyDefinition.ReadExtendedCliAssembly(image).WriteExtendedCliAssembly().SequenceEqual(image)) throw new Exception("native stack snapshot differs");
        var loaded = Assembly.Load(image);
        if (loaded.ManifestModule.GetMethod("Length")!.ReturnType != typeof(UIntPtr) ||
            loaded.ManifestModule.GetMethod("Signed")!.ReturnType != typeof(IntPtr) ||
            loaded.ManifestModule.GetMethod("Unsigned")!.ReturnType != typeof(UIntPtr))
            throw new Exception("native storage signatures changed");
        if ((int)loaded.ManifestModule.GetMethod("Main")!.Invoke(null, null)! != 42) throw new Exception("CLR native stack differs");
        Directory.CreateDirectory(output);
        File.WriteAllBytes(Path.Combine(output, "Consumer.dll"), image);
        var invalid = new AssemblyBuilder(new("InvalidLengthReturn", new(1, 0, 0, 0)), new("System.Runtime", new(1, 0, 0, 0)));
        var wrong = invalid.AddFunction("Main", new(PrimitiveType.Int32, []));
        wrong.LoadConstant(0); wrong.NewArray(PrimitiveType.Byte); wrong.Emit(OpCode.Ldlen); wrong.Return();
        try { invalid.WriteExtendedCliAssembly(); throw new Exception("unconverted native length returned as I4"); }
        catch (InvalidDataException e) when (e.Message.Contains("evaluation stack type mismatch")) { }
        Console.WriteLine("PASS raw ldlen indexing/address/local/call/return and native signed/unsigned high-bit flow");
    }
}
