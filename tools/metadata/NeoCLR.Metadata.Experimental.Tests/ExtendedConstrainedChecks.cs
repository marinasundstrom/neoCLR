using System.Reflection;
using NeoCLR.Metadata.Experimental.Model;
using AssemblyBuilder = NeoCLR.Metadata.Experimental.Model.AssemblyBuilder;

internal static class ExtendedConstrainedChecks
{
    internal static void Run(string output)
    {
        ConstrainedInterfaceChecks.Run(output);
        foreach (bool self in new[] { false, true })
        {
            var host = typeof(object).Assembly.GetName();
            var graph = new AssemblyBuilder(new("ConstrainedStatic" + self, new Version(1, 0, 0, 0)),
                new(host.Name!, host.Version!, "", Convert.ToHexString(host.GetPublicKeyToken()!)));
            var contract = graph.AddInterface("Example", "Number");
            var value = graph.AddValueType("Example", "Count");
            value.AddInterfaceImplementation(contract);
            var field = value.AddField("Value", PrimitiveType.Int32, FieldVisibility.Public);
            var ctor = value.AddConstructor([PrimitiveType.Int32]);
            var il = ctor.GetILGenerator();
            il.LoadArgument(0); il.LoadArgument(1); il.StoreField(field); il.Return();
            SignatureType signatureType = self ? SignatureType.Self : PrimitiveType.Int32;
            var add = contract.AddInterfaceMethod("Add", new(signatureType, [signatureType, signatureType]), isStatic: true);
            SignatureType bodyType = self ? value : PrimitiveType.Int32;
            var impl = value.AddMethod("Add", new(bodyType, [bodyType, bodyType]));
            il = impl.GetILGenerator();
            il.LoadArgument(0); if (self) il.LoadField(field);
            il.LoadArgument(1); if (self) il.LoadField(field);
            il.Add(); if (self) il.NewObject(ctor); il.Return();
            SignatureType parameter = SignatureType.MethodParameter(0);
            SignatureType sumType = self ? parameter : PrimitiveType.Int32;
            var sum = graph.AddFunction("Sum", new(sumType, [sumType, sumType], ["T"]));
            sum.AddInterfaceConstraint(0, contract);
            il = sum.GetILGenerator();
            il.LoadArgument(0); il.LoadArgument(1); il.CallConstrained(parameter, add); il.Return();
            var main = graph.AddFunction("Main", new(PrimitiveType.Int32, []));
            graph.EntryPoint = main;
            il = main.GetILGenerator();
            il.LoadConstant(20); if (self) il.NewObject(ctor);
            il.LoadConstant(22); if (self) il.NewObject(ctor);
            il.Call(sum.MakeGenericInstance(value));
            if (self) il.LoadField(field);
            il.Return();
            if (!self && !Equals(42, Assembly.Load(graph.Write()).EntryPoint!.Invoke(null, null)))
                throw new Exception("static constrained .NET control failed");
            var image = graph.WriteExtendedCliAssembly();
            if (!AssemblyDefinition.ReadExtendedCliAssembly(image).WriteExtendedCliAssembly().SequenceEqual(image))
                throw new Exception("static constrained snapshot differs");
            File.WriteAllBytes(Path.Combine(output, self ? "Self.dll" : "Static.dll"), image);
        }
        Console.WriteLine("PASS constrained instance mutation/copy and static generic/Self authoring");
    }
}
