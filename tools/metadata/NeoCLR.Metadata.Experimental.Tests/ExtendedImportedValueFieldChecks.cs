using NeoCLR.Metadata.Experimental.Model;

internal static class ExtendedImportedValueFieldChecks
{
    internal static void Run(string output)
    {
        Directory.CreateDirectory(output);
        var core = new AssemblyIdentity("System.Runtime", new(1, 0, 0, 0));
        var provider = new AssemblyBuilder(new("ValueFieldProvider", new(1, 0, 0, 0)), core);
        var value = provider.AddValueType("Example", "Number");
        var field = value.AddField("Value", PrimitiveType.Int32, FieldVisibility.Public);
        var ctor = value.AddConstructor([PrimitiveType.Int32]);
        ctor.LoadArgument(0);
        ctor.LoadArgument(1);
        ctor.StoreField(field);
        ctor.Return();
        var read = value.AddInstanceMethod("Read", new(PrimitiveType.Int32, []));
        read.LoadArgument(0);
        read.LoadField(field);
        read.Return();
        var create = provider.AddFunction("Create", new(value, []));
        create.LoadConstant(42);
        create.NewObject(ctor);
        create.Return();
        var cell = provider.AddGenericValueType("Example", "Cell", ["T"]);
        var item = cell.AddField("Item", SignatureType.TypeParameter(0), FieldVisibility.Public);
        var cellCtor = cell.AddConstructor(new MethodSignature(PrimitiveType.Void, [SignatureType.TypeParameter(0)]));
        cellCtor.LoadArgument(0);
        cellCtor.LoadArgument(1);
        cellCtor.StoreField(item);
        cellCtor.Return();
        var createCell = provider.AddFunction("CreateCell", new(cell.MakeGenericInstance(PrimitiveType.Int32), []));
        createCell.LoadConstant(42);
        createCell.NewObject(cellCtor.MakeConstructedReference([PrimitiveType.Int32]));
        createCell.Return();
        var providerBytes = provider.WriteExtendedCliAssembly();
        var snapshot = AssemblyDefinition.ReadExtendedCliAssembly(providerBytes);
        var consumer = new AssemblyBuilder(new("ValueFieldConsumer", new(1, 0, 0, 0)), core);
        var imported = consumer.ImportReference(snapshot.MainModule.Types.Single(t => t.Name == "Number").Fields.Single(), core);
        var factory = consumer.ImportReference(snapshot.MainModule.Functions.Single(m => m.Name == "Create"), core);
        var generic = consumer.ImportReference(snapshot.MainModule.Types.Single(t => t.Name == "Cell`1").Fields.Single(), core).MakeConstructedReference(PrimitiveType.Int32);
        var genericFactory = consumer.ImportReference(snapshot.MainModule.Functions.Single(m => m.Name == "CreateCell"), core);
        var main = consumer.AddFunction("Main", new(PrimitiveType.Int32, []));
        main.Call(factory);
        main.LoadField(imported);
        main.Return();
        var addressed = consumer.AddFunction("Addressed", new(PrimitiveType.Int32, []));
        var local = addressed.DeclareLocal(factory.Signature.ReturnType);
        addressed.Call(factory);
        addressed.StoreLocal(local);
        addressed.LoadLocalAddress(local);
        addressed.LoadField(imported);
        addressed.Return();
        var constructed = consumer.AddFunction("Generic", new(PrimitiveType.Int32, []));
        constructed.Call(genericFactory);
        constructed.LoadField(generic);
        constructed.Return();
        var importedRead = consumer.ImportReference(snapshot.MainModule.Types.Single(t => t.Name == "Number").Methods.Single(m => m.Name == "Read"), core);
        var call = consumer.AddFunction("ReadMethod", new(PrimitiveType.Int32, []));
        var receiver = call.DeclareLocal(factory.Signature.ReturnType);
        call.Call(factory);
        call.StoreLocal(receiver);
        call.LoadLocalAddress(receiver);
        call.Call(importedRead);
        call.Return();
        var importedConstructor = consumer.ImportReference(snapshot.MainModule.Types.Single(t => t.Name == "Number").Methods.Single(m => m.Name == ".ctor"), core);
        var construct = consumer.AddFunction("Construct", new(PrimitiveType.Int32, []));
        construct.LoadConstant(42);
        construct.NewObject(importedConstructor);
        construct.LoadField(imported);
        construct.Return();
        consumer.EntryPoint = construct;
        var bytes = consumer.WriteExtendedCliAssembly();
        if (!AssemblyDefinition.ReadExtendedCliAssembly(bytes).WriteExtendedCliAssembly().SequenceEqual(bytes)) throw new Exception("value field snapshot changed");
        File.WriteAllBytes(Path.Combine(output, "ValueFieldProvider.dll"), providerBytes);
        File.WriteAllBytes(Path.Combine(output, "ValueFieldConsumer.dll"), bytes);
        foreach (bool write in new[] { false, true })
        {
            var invalid = new AssemblyBuilder(new("InvalidValueField", new(1, 0, 0, 0)), core);
            var invalidField = invalid.ImportReference(snapshot.MainModule.Types.Single(t => t.Name == "Number").Fields.Single(), core);
            var method = invalid.AddFunction("Invalid", new(write ? PrimitiveType.Void : PrimitiveType.Int32, []));
            var slot = method.DeclareLocal((SignatureType)invalidField.DeclaringType);
            method.LoadLocalAddress(slot);
            if (write) { method.LoadConstant(1); method.StoreField(invalidField); }
            else method.LoadField(invalidField);
            method.Return();
            try { invalid.WriteExtendedCliAssembly(); throw new Exception("invalid value field access admitted"); }
            catch (InvalidDataException error)
            {
                string expected = write ? "external value-type field stores" : "initialized local";
                if (!error.Message.Contains(expected)) throw;
            }
        }
        var invalidCall = new AssemblyBuilder(new("InvalidValueCall", new(1, 0, 0, 0)), core);
        var invalidFactory = invalidCall.ImportReference(snapshot.MainModule.Functions.Single(m => m.Name == "Create"), core);
        var invalidRead = invalidCall.ImportReference(snapshot.MainModule.Types.Single(t => t.Name == "Number").Methods.Single(m => m.Name == "Read"), core);
        var invalidBody = invalidCall.AddFunction("Invalid", new(PrimitiveType.Int32, []));
        invalidBody.Call(invalidFactory);
        invalidBody.Call(invalidRead);
        invalidBody.Return();
        try
        {
            invalidCall.WriteExtendedCliAssembly();
            throw new Exception("value receiver admitted without a managed address");
        }
        catch (InvalidDataException error)
        {
            if (!error.Message.Contains("ref call requires initialized storage of the exact type")) throw;
        }
        Console.WriteLine("PASS imported struct and generic struct field reads, managed-receiver instance call, imported constructor and snapshot");
    }
}
