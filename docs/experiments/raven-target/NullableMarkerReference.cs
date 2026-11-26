using Mono.Cecil;

// Match the production public marker on the established documentation reference.
// Full reference regeneration still has the separately documented union blocker.
static class NullableMarkerReference
{
    public static void Write(string input, string output)
    {
        if (Path.GetFullPath(input) == Path.GetFullPath(output))
            throw new InvalidDataException("Reference inputs must remain immutable.");
        using var assembly = AssemblyDefinition.ReadAssembly(input);
        var marker = assembly.MainModule.GetType("System.Runtime.CompilerServices.NullableAttribute")
            ?? throw new InvalidDataException("Missing embedded nullable marker.");
        var field = marker.Fields.Single();
        var signatures = marker.Methods.Where(m => m.IsConstructor && m.IsPublic && !m.IsStatic)
            .Select(m => string.Join(",", m.Parameters.Select(p => p.ParameterType.FullName))).Order().ToArray();
        if (!marker.IsSealed || marker.BaseType.FullName != "System.Attribute" ||
            field.Name != "NullableFlags" || !field.IsPublic || !field.IsInitOnly || field.FieldType.FullName != "System.Byte[]" ||
            !signatures.SequenceEqual(new[] { "System.Byte", "System.Byte[]" }))
            throw new InvalidDataException("Embedded nullable marker does not match the source contract.");
        var usage = marker.CustomAttributes.Single(a => a.AttributeType.FullName == "System.AttributeUsageAttribute");
        if ((int)usage.ConstructorArguments.Single().Value != 27524 ||
            !usage.Properties.Any(p => p.Name == "Inherited" && p.Argument.Value is false))
            throw new InvalidDataException("Embedded nullable usage does not match the source contract.");
        marker.IsPublic = true;
        assembly.Write(output);
        using var check = AssemblyDefinition.ReadAssembly(output);
        if (!check.MainModule.GetType(marker.FullName).IsPublic)
            throw new InvalidDataException("Public nullable marker projection was lost.");
    }
}
