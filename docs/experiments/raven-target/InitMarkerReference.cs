using Mono.Cecil;

// Validate the existing reference marker against the newly supplied Raven declaration.
static class InitMarkerReference
{
    public static void Write(string input, string output)
    {
        if (Path.GetFullPath(input) == Path.GetFullPath(output))
            throw new InvalidDataException("Reference inputs must remain immutable.");
        using var assembly = AssemblyDefinition.ReadAssembly(input);
        var marker = assembly.MainModule.GetType("System.Runtime.CompilerServices.IsExternalInit")
            ?? throw new InvalidDataException("Missing init-only marker.");
        if (!marker.IsPublic || !marker.IsAbstract || !marker.IsSealed ||
            marker.BaseType.FullName != "System.Object" || marker.HasMethods || marker.HasFields)
            throw new InvalidDataException("Init-only marker does not match the empty static class contract.");
        assembly.Write(output);
    }
}
