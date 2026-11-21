using System.Reflection;
using System.Reflection.Metadata;
using System.Reflection.PortableExecutable;
using NeoCLR.Metadata.Experimental.Model;
using AssemblyBuilder = NeoCLR.Metadata.Experimental.Model.AssemblyBuilder;
using AssemblyDefinition = NeoCLR.Metadata.Experimental.Model.AssemblyDefinition;

internal static class ExtendedObjectChecks
{
    internal static void Run(string output)
    {
        var host = typeof(object).Assembly.GetName();
        var core = new AssemblyIdentity(host.Name!, host.Version!);
        var app = new AssemblyBuilder(new("ObjectSignatures", new(1, 0, 0, 0)), core);
        var identity = app.AddFunction("Identity", new(app.CoreObjectType, [app.CoreObjectType]));
        identity.LoadArgument(0); identity.Return();
        var bytes = app.WriteExtendedCliAssembly();
        var snapshot = AssemblyDefinition.ReadExtendedCliAssembly(bytes);
        var method = snapshot.MainModule.Functions.Single();
        if (!method.TryGetSignature(out var signature) || signature!.ReturnType.ReferencedType?.Name != "Object" ||
            !signature.ReturnType.Equals(signature.ParameterTypes[0])) throw new Exception("Object signature scope lost");
        using var pe = new PEReader(new MemoryStream(bytes));
        var md = pe.GetMetadataReader();
        var blob = md.GetBlobBytes(md.GetMethodDefinition(md.MethodDefinitions.Single()).Signature);
        if (!blob.SequenceEqual(new byte[] { 0, 1, 0x1c, 0x1c })) throw new Exception("Object must use CLI short form");
        var clr = Assembly.Load(bytes).ManifestModule.ResolveMethod(0x06000001)!;
        var value = new object();
        if (!ReferenceEquals(value, clr.Invoke(null, [value])) || clr.Invoke(null, [null]) is not null)
            throw new Exception("Object round trip changed");
        File.WriteAllBytes(Path.Combine(output, "ObjectSignatures.dll"), bytes);
    }
}
