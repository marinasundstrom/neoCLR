using Mono.Cecil;
using Mono.Cecil.Cil;

// Bounded reference update; unrelated legacy union projection remains unchanged.
static class DynamicArrayReference
{
    public static void Write(string input, string output)
    {
        if (Path.GetFullPath(input) == Path.GetFullPath(output))
            throw new InvalidDataException("Reference inputs must remain immutable.");
        using var assembly = AssemblyDefinition.ReadAssembly(input);
        var module = assembly.MainModule;
        var owner = module.GetType("System.Runtime.Reflection.ArrayReflection")
            ?? throw new InvalidDataException("Missing array reflection owner.");
        if (owner.Methods.Any(m => m.Name == "Create" && m.Parameters.Count == 2 && m.Parameters[1].ParameterType.MetadataType == MetadataType.Int32))
            throw new InvalidDataException("Length overload already exists.");
        var method = new MethodDefinition("Create", MethodAttributes.Public | MethodAttributes.Static | MethodAttributes.HideBySig, module.TypeSystem.Object);
        method.Parameters.Add(new ParameterDefinition("arrayType", ParameterAttributes.None, module.GetType("System.Introspection.TypeInfo")));
        method.Parameters.Add(new ParameterDefinition("length", ParameterAttributes.None, module.TypeSystem.Int32));
        method.Body.Instructions.Add(Instruction.Create(OpCodes.Ldnull));
        method.Body.Instructions.Add(Instruction.Create(OpCodes.Throw));
        owner.Methods.Add(method);
        if (ReflectionBindings.Bind(method, method) is null)
            throw new InvalidDataException("Array length overload contract mismatch.");
        assembly.Write(output);
    }
}
