using System.Reflection.Metadata;
using System.Reflection.Metadata.Ecma335;
using System.Reflection.PortableExecutable;
using System.Buffers.Binary;
using System.Security.Cryptography;
using NeoCLR.Metadata.Experimental.Model;
using AssemblyDefinition = NeoCLR.Metadata.Experimental.Model.AssemblyDefinition;

internal static class ExtendedImportedEnumStorageChecks
{
    internal static void Run(string output)
    {
        Directory.CreateDirectory(output);
        var core = new AssemblyIdentity("System.Runtime", new(1, 0, 0, 0));
        var identity = new AssemblyIdentity("EnumStorageProvider", new(1, 0, 0, 0));
        var provider = new AssemblyBuilder(identity, core);
        provider.AddEnum("Example", "Choice").AddEnumMember("Answer", 42);
        provider.AddEnum("Example", "Other").AddEnumMember("Answer", 42);
        var providerImage = provider.WriteExtendedCliAssembly();
        var app = new AssemblyBuilder(new("EnumStorageConsumer", new(1, 0, 0, 0)), core);
        var hash = Convert.ToHexString(SHA256.HashData(providerImage));
        var choice = app.CreateEnumReference(identity, core, hash, "Example", "Choice");
        var other = app.CreateEnumReference(identity, core, hash, "Example", "Other");
        var set = app.AddFunction("Set", new(PrimitiveType.Void, [SignatureType.ByReference(choice), PrimitiveType.Int32]));
        set.LoadArgument(0);
        set.LoadArgument(1);
        set.GetILGenerator().ConvertToEnum(choice);
        set.StoreObject(choice);
        set.Return();
        var read = app.AddFunction("Read", new(PrimitiveType.Int32, [SignatureType.ByReference(choice)]));
        read.LoadArgument(0);
        read.LoadObject(choice);
        read.GetILGenerator().ConvertFromEnum(choice);
        read.Return();
        var main = app.AddFunction("Main", new(PrimitiveType.Int32, []));
        var source = main.DeclareLocal(choice);
        var copy = main.DeclareLocal(choice);
        main.LoadLocalAddress(source);
        main.InitializeObject(choice);
        main.LoadLocalAddress(source);
        main.Call(read);
        main.LoadConstant(0);
        main.Emit(OpCode.Ceq);
        main.LoadLocalAddress(source);
        main.LoadConstant(-1);
        main.Call(set);
        main.LoadLocal(source);
        main.StoreLocal(copy);
        main.LoadLocalAddress(source);
        main.LoadConstant(42);
        main.Call(set);
        main.LoadLocalAddress(copy);
        main.Call(read);
        main.LoadConstant(-1);
        main.Emit(OpCode.Ceq);
        main.Emit(OpCode.And);
        main.LoadLocalAddress(source);
        main.Call(read);
        main.LoadConstant(42);
        main.Emit(OpCode.Ceq);
        main.Emit(OpCode.And);
        main.LoadConstant(42);
        main.Emit(OpCode.Mul);
        main.Return();
        var wrong = app.AddFunction("Wrong", new(PrimitiveType.Int32, [SignatureType.ByReference(other)]));
        wrong.LoadArgument(0);
        wrong.LoadObject(other);
        wrong.GetILGenerator().ConvertFromEnum(other);
        wrong.Return();
        var image = app.WriteExtendedCliAssembly();
        if (!AssemblyDefinition.ReadExtendedCliAssembly(image).WriteExtendedCliAssembly().SequenceEqual(image))
            throw new Exception("imported enum storage snapshot changed");
        var loaded = System.Reflection.Assembly.Load(providerImage);
        System.Runtime.Loader.AssemblyLoadContext.Default.Resolving += (_, name) => name.Name == "EnumStorageProvider" ? loaded : null;
        var consumer = System.Reflection.Assembly.Load(image);
        if ((int)consumer.ManifestModule.GetMethod("Main")!.Invoke(null, null)! != 42)
            throw new Exception("CLR imported enum storage differs");
        using var pe = new PEReader(new MemoryStream(image));
        var metadata = pe.GetMetadataReader();
        var method = metadata.MethodDefinitions.Select(metadata.GetMethodDefinition).Single(m => metadata.GetString(m.Name) == "Wrong");
        var section = pe.PEHeaders.SectionHeaders.Single(s => method.RelativeVirtualAddress >= s.VirtualAddress && method.RelativeVirtualAddress < s.VirtualAddress + s.VirtualSize);
        int bodyOffset = section.PointerToRawData + method.RelativeVirtualAddress - section.VirtualAddress;
        int codeOffset = bodyOffset + ((image[bodyOffset] & 3) == 2 ? 1 : (BinaryPrimitives.ReadUInt16LittleEndian(image.AsSpan(bodyOffset)) >> 12) * 4);
        int operand = Array.IndexOf(pe.GetMethodBody(method.RelativeVirtualAddress).GetILBytes()!, (byte)0x71) + 1;
        int token = MetadataTokens.GetToken(metadata.TypeReferences.Single(h => metadata.GetString(metadata.GetTypeReference(h).Name) == "Choice"));
        var mismatch = image.ToArray();
        BinaryPrimitives.WriteInt32LittleEndian(mismatch.AsSpan(codeOffset + operand), token);
        File.WriteAllBytes(Path.Combine(output, "WrongAddress.dll"), mismatch);
        File.WriteAllBytes(Path.Combine(output, "Provider.dll"), providerImage);
        File.WriteAllBytes(Path.Combine(output, "Consumer.dll"), image);
        Console.WriteLine("PASS imported enum initialization, addresses, copies and CLR execution");
    }
}
