using NeoCLR.Metadata.Experimental.Model;

internal static class ExtendedBoxingCoreChecks
{
    internal static void Run(string output)
    {
        Directory.CreateDirectory(output);
        var identity = new AssemblyIdentity("BoxingCore", new(1, 0, 0, 0));
        var core = AssemblyDefinition.ReadAssembly(File.ReadAllBytes("api-docs/reference/NeoCLR.CoreProbe.dll"), false).Identity;
        var graph = new AssemblyBuilder(identity, core);
        var root = graph.AddNativeObjectRoot();
        root.AddConstructor([], MethodVisibility.Protected).Return();
        var text = root.AddNativeObjectSlot("ToString", new(PrimitiveType.String, []));
        text.Emit(OpCode.Ldstr, "root");
        text.Return();
        var equals = root.AddNativeObjectSlot("Equals", new(PrimitiveType.Boolean, [root]));
        equals.Emit(OpCode.Ldc_Bool, false);
        equals.Return();
        var hash = root.AddNativeObjectSlot("GetHashCode", new(PrimitiveType.Int32, []));
        hash.LoadConstant(7);
        hash.Return();
        var foundation = graph.AddClass("System", "ValueType", root);
        foundation.SetAbstractClass();
        var character = graph.AddValueType("System", "Character");
        character.SetNativeGrapheme();
        character.SetValueTypeBase(foundation);
        File.WriteAllBytes(Path.Combine(output, "BoxingCore.dll"), graph.WriteExtendedCliAssembly());
        var provider = AssemblyDefinition.ReadExtendedCliAssembly(File.ReadAllBytes(Path.Combine(output, "BoxingCore.dll")));
        var app = new AssemblyBuilder(new("AuthoredCharacterBoxes", new(1, 0, 0, 0)), core);
        var importedRoot = app.ImportReference(provider.MainModule.Types.Single(t => t.Name == "Object"), core);
        app.SetNativeObjectRoot(importedRoot);
        var rootSlots = new List<ImportedMethodReference>();
        foreach (var slot in new[] {
            ("ToString", new MethodSignature(PrimitiveType.String, [])),
            ("Equals", new MethodSignature(PrimitiveType.Boolean, [importedRoot])),
            ("GetHashCode", new MethodSignature(PrimitiveType.Int32, [])) })
            rootSlots.Add(app.CreateObjectSlotReference(slot.Item1, slot.Item2));
        app.CompleteClassBaseReference(importedRoot, rootSlots, 0);
        var importedChar = app.ImportReference(provider.MainModule.Types.Single(t => t.Name == "Character"), core);
        var copy = app.AddFunction("ImportedCopy", new(importedChar, [importedChar, importedChar]));
        copy.LoadArgument(1);
        copy.Emit(OpCode.Box, importedChar);
        copy.Emit(OpCode.Castclass, importedRoot);
        copy.Emit(OpCode.Isinst, importedChar);
        copy.Emit(OpCode.UnboxAny, importedChar);
        copy.Return();
        var derived = app.AddClass("Example", "Derived");
        derived.SetBaseType(importedRoot);
        var implicitRoot = app.AddClass("Example", "ImplicitRoot");
        implicitRoot.AddConstructor([]).Return();
        var setter = implicitRoot.AddInstanceMethod("set_Value", new(PrimitiveType.Void, [PrimitiveType.Int32]));
        setter.Return();
        implicitRoot.AddProperty("Value", PrimitiveType.Int32, null, setter, isInitOnly: true);
        var utilities = app.AddType("Example", "Utilities");
        var echo = utilities.AddMethod("Echo", new(importedRoot, [importedRoot]));
        echo.SetNullableAnnotation(0, new([2]));
        echo.SetNullableAnnotation(-1, new([2]));
        echo.LoadArgument(0); echo.Return();
        var image = app.WriteExtendedCliAssembly();
        var reread = AssemblyDefinition.ReadExtendedCliAssembly(image);
        if (!reread.WriteExtendedCliAssembly().SequenceEqual(image)) throw new Exception("selected-root nullable/static snapshot changed");
        using var pe = new System.Reflection.PortableExecutable.PEReader(new MemoryStream(image));
        var metadata = System.Reflection.Metadata.PEReaderExtensions.GetMetadataReader(pe);
        var roots = metadata.TypeReferences.Select(metadata.GetTypeReference).Where(t => metadata.GetString(t.Name) == "Object").ToArray();
        if (roots.Length != 1 || metadata.GetString(metadata.GetAssemblyReference((System.Reflection.Metadata.AssemblyReferenceHandle)roots[0].ResolutionScope).Name) != identity.Name)
            throw new Exception("boxing must retain exactly the selected Object provider");
        File.WriteAllBytes(Path.Combine(output, "AuthoredCharacterBoxes.dll"), image);
        Console.WriteLine("PASS extended CLI Object/ValueType and Character provider authoring");
    }
}
