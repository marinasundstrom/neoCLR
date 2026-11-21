using System.Reflection;
using System.Reflection.Metadata;
using System.Reflection.Metadata.Ecma335;
using System.Reflection.PortableExecutable;
using NeoCLR.Metadata.Experimental.Model;
using AssemblyBuilder = NeoCLR.Metadata.Experimental.Model.AssemblyBuilder;
using AssemblyDefinition = NeoCLR.Metadata.Experimental.Model.AssemblyDefinition;

internal static class ExtendedReadonlyFieldChecks
{
    internal static void Run(string output)
    {
        Directory.CreateDirectory(output);
        foreach (var invalidStore in new[] { false, true })
        {
            var graph = new AssemblyBuilder(new(invalidStore ? "ReadonlyBadStore" : "ReadonlyFields", new(1, 0, 0, 0)), new("System.Runtime", new(10, 0, 0, 0)));
            var owner = graph.AddClass("Example", "Box");
            var field = owner.AddField("Value", PrimitiveType.Int32, FieldVisibility.Public, isReadOnly: !invalidStore);
            var ctor = owner.AddConstructor(new MethodSignature(PrimitiveType.Void, [PrimitiveType.Int32]));
            ctor.LoadArgument(0); ctor.LoadArgument(1); ctor.StoreField(field); ctor.Return();
            var get = owner.AddInstanceMethod("Get", new(PrimitiveType.Int32, []));
            if (invalidStore) { get.LoadArgument(0); get.LoadConstant(17); get.StoreField(field); }
            get.LoadArgument(0); get.LoadField(field); get.Return();
            var main = graph.AddFunction("Example", "Main", new(PrimitiveType.Int32, []));
            main.LoadConstant(42); main.NewObject(ctor); main.Call(get); main.Return();
            var image = graph.WriteExtendedCliAssembly();
            if (invalidStore)
            {
                using var pe = new PEReader(new MemoryStream(image));
                var md = pe.GetMetadataReader();
                var offset = pe.PEHeaders.MetadataStartOffset + md.GetTableMetadataOffset(TableIndex.Field);
                image[offset] |= 0x20;
            }
            var snapshot = AssemblyDefinition.ReadExtendedCliAssembly(image);
            if ((snapshot.MainModule.Types.Single(t => t.Name == "Box").Fields.Single().Attributes & 0x20) == 0 ||
                !snapshot.WriteExtendedCliAssembly().SequenceEqual(image)) throw new Exception("initonly flag lost");
            File.WriteAllBytes(Path.Combine(output, invalidStore ? "BadStore.dll" : "ReadonlyFields.dll"), image);
            if (!invalidStore)
            {
                var cli = Assembly.Load(image);
                if (!cli.GetType("Example.Box")!.GetField("Value")!.IsInitOnly ||
                    (int)cli.ManifestModule.GetMethod("Main")!.Invoke(null, null)! != 42)
                    throw new Exception("CLR readonly field behavior differs");
            }
        }
        Console.WriteLine("PASS initonly field snapshots, exact CLR constructor initialization and invalid-store fixture");
    }
}
