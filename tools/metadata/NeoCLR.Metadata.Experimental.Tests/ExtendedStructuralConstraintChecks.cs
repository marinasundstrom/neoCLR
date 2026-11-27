using AssemblyDefinition = NeoCLR.Metadata.Experimental.Model.AssemblyDefinition;
using System.Reflection.Metadata;
using System.Reflection.Metadata.Ecma335;
using System.Reflection.PortableExecutable;
using NeoCLR.Metadata.Experimental.Model;

internal static class ExtendedStructuralConstraintChecks
{
    internal static void Run(string output)
    {
        Directory.CreateDirectory(output);
        foreach (var kind in new[] { ReferenceCompositionKind.Intersection, ReferenceCompositionKind.Union })
        {
            var host = typeof(object).Assembly.GetName();
            var graph = new AssemblyBuilder(new("Structural" + kind, new(1, 0, 0, 0)), new(host.Name!, host.Version!));
            var first = graph.AddInterface("Example", "First");
            var root = graph.AddClass("Example", "Root");
            var leaf = graph.AddClass("Example", "Leaf", root);
            leaf.AddInterfaceImplementation(first);
            var other = graph.AddClass("Example", "Other");
            var check = graph.AddFunction("Check", new(PrimitiveType.Int32, [], ["T"]));
            check.AddExperimentalStructuralConstraint(0, kind, root, first);
            check.LoadConstant(42); check.Return();
            var main = graph.AddFunction("Main", new(PrimitiveType.Int32, []));
            graph.EntryPoint = main;
            main.GetILGenerator().Call(check.MakeGenericInstance(kind == ReferenceCompositionKind.Union ? root : leaf));
            main.Return();
            var image = graph.WriteExtendedCliAssembly();
            var snapshot = AssemblyDefinition.ReadExtendedCliAssembly(image);
            var bound = snapshot.MainModule.Functions.Single(m => m.Name == "Check").TypeConstraints.Single().Bound;
            if (bound.Composition?.Kind != kind || bound.Composition.Constituents.Count != 2 ||
                !snapshot.WriteExtendedCliAssembly().SequenceEqual(image)) throw new Exception("structural snapshot differs");
            using var pe = new PEReader(new MemoryStream(image));
            var metadata = pe.GetMetadataReader();
            var constraint = metadata.GetGenericParameterConstraint(MetadataTokens.GenericParameterConstraintHandle(1));
            if (constraint.Type.Kind != HandleKind.TypeSpecification) throw new Exception("constraint did not use TypeSpec");
            foreach (bool special in new[] { false, true })
            {
                var malformed = image.ToArray();
                int rowOffset = pe.PEHeaders.MetadataStartOffset + metadata.GetTableMetadataOffset(
                    special ? TableIndex.GenericParam : TableIndex.GenericParamConstraint);
                System.Buffers.Binary.BinaryPrimitives.WriteUInt16LittleEndian(malformed.AsSpan(rowOffset + 2, 2),
                    special ? (ushort)4 : (ushort)2);
                try { AssemblyDefinition.ReadExtendedCliAssembly(malformed); throw new Exception("invalid structural bound accepted"); }
                catch (InvalidDataException) { }
                File.WriteAllBytes(Path.Combine(output, kind + (special ? "Special" : "Nil") + ".dll"), malformed);
            }
            File.WriteAllBytes(Path.Combine(output, kind + ".dll"), image);
            var spec = metadata.GetMethodSpecification(MetadataTokens.MethodSpecificationHandle(1));
            int offset = pe.PEHeaders.MetadataStartOffset + metadata.GetHeapMetadataOffset(HeapIndex.Blob) + MetadataTokens.GetHeapOffset(spec.Signature);
            var violated = image.ToArray();
            int otherRow = MetadataTokens.GetRowNumber(metadata.TypeDefinitions.Single(h => metadata.GetString(metadata.GetTypeDefinition(h).Name) == (kind == ReferenceCompositionKind.Intersection ? "Root" : "Other")));
            violated[offset + 4] = checked((byte)(otherRow << 2));
            File.WriteAllBytes(Path.Combine(output, kind + "Violated.dll"), violated);
        }
        Console.WriteLine("PASS structural constraint TypeSpec targets and exact snapshots");
    }
}
