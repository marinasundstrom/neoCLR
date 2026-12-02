using System.Reflection;
using NeoCLR.Metadata.Experimental.Introspection;
using NeoCLR.Metadata.Experimental.Model;
using AssemblyBuilder = NeoCLR.Metadata.Experimental.Model.AssemblyBuilder;
using AssemblyDefinition = NeoCLR.Metadata.Experimental.Model.AssemblyDefinition;

internal static class MethodFinalityChecks
{
    internal static void InspectCore(string path)
    {
        var snapshot = AssemblyDefinition.ReadExtendedCliAssembly(File.ReadAllBytes(path));
        var context = new MetadataLoadContext([snapshot]);
        var owner = context.Resolve(snapshot.Identity).GetTypes().Single(t => t.Name == "ArrayList`1");
        var count = owner.GetMethods().Single(m => m.Name == "get_Count");
        var capacity = owner.GetMethods().Single(m => m.Name == "get_Capacity");
        if (!count.IsFinal || !count.IsVirtual || capacity.IsFinal || capacity.IsVirtual)
            throw new Exception("full-core Count/Capacity flags differ from persisted contract");
        Console.WriteLine("PASS full-core ArrayList<T>.Count final/virtual and Capacity nonvirtual views");
    }

    internal static void Run()
    {
        var host = typeof(object).Assembly.GetName();
        var graph = new AssemblyBuilder(new("Finality", new(1, 0, 0, 0)), new(host.Name!, host.Version!));
        var contract = graph.AddInterface("Example", "Contract");
        var parameter = SignatureType.MethodParameter(0);
        contract.AddInterfaceMethod("Apply", new(parameter, [parameter], ["U"]));
        var box = graph.AddGenericClass("Example", "Box", ["T"]);
        box.AddInterfaceImplementation(contract);
        var apply = box.AddInstanceMethod("Apply", new(parameter, [parameter], ["U"]));
        apply.LoadArgument(1); apply.Return();
        var ordinary = box.AddInstanceMethod("Ordinary", new(PrimitiveType.Int32, []));
        ordinary.LoadConstant(42); ordinary.Return();
        var virtualMethod = box.AddVirtualMethod("Overridable", new(PrimitiveType.Int32, []));
        virtualMethod.LoadConstant(42); virtualMethod.Return();
        var image = graph.WriteExtendedCliAssembly();
        var snapshot = AssemblyDefinition.ReadExtendedCliAssembly(image);
        var context = new MetadataLoadContext([snapshot]);
        var owner = context.Resolve(snapshot.Identity).GetTypes().Single(t => t.Name == "Box`1");
        var integer = context.ResolveSignature(PrimitiveType.Int32);
        var clr = Assembly.Load(image).GetType("Example.Box`1")!;
        foreach (var method in owner.GetMethods())
        {
            var reflected = clr.GetMethod(method.Name)!;
            if (method.IsFinal != reflected.IsFinal || method.IsVirtual != reflected.IsVirtual)
                throw new Exception("method flags differ from CLR: " + method.Name);
        }
        foreach (var methods in new[] { owner.GetMethods(), owner.MakeGenericType(integer).GetMethods() })
        {
            var final = methods.Single(m => m.Name == "Apply");
            if (!final.IsFinal || !final.IsVirtual || !final.IsNewSlot || !final.MakeGenericMethod(integer).IsFinal)
                throw new Exception("constructed final interface implementation lost flags");
            if (methods.Single(m => m.Name == "Ordinary").IsFinal || methods.Single(m => m.Name == "Overridable").IsFinal)
                throw new Exception("nonfinal method became final");
        }
        var declaration = context.Resolve(snapshot.Identity).GetTypes().Single(t => t.Name == "Contract").GetMethods().Single();
        if (declaration.IsFinal || !declaration.IsAbstract || !declaration.IsVirtual)
            throw new Exception("interface declaration flags differ");
        Console.WriteLine("PASS MethodInfo.IsFinal, CLR parity and generic owner/method projections");
    }
}
