using Mono.Cecil;
using Mono.Cecil.Cil;

// Bounded update of the established compiler reference while its unrelated union
// re-projection remains blocked. This does not rebuild or qualify other APIs.
static class InitializedArrayReference
{
    public static void Write(string input, string output)
    {
        if (Path.GetFullPath(input) == Path.GetFullPath(output))
            throw new InvalidDataException("Reference inputs must remain immutable.");
        using var assembly = AssemblyDefinition.ReadAssembly(input);
        var module = assembly.MainModule;
        var array = module.GetType("System.Array`1")
            ?? throw new InvalidDataException("Missing generic Array reference owner.");
        if (array.Methods.Any(m => m.Name == "Create"))
            throw new InvalidDataException("Allocation reference already exists.");
        var method = new MethodDefinition("Create", MethodAttributes.Public | MethodAttributes.Static | MethodAttributes.HideBySig, module.TypeSystem.Void);
        var parameter = array.GenericParameters.Single();
        method.ReturnType = new ArrayType(parameter);
        method.Parameters.Add(new ParameterDefinition("length", ParameterAttributes.None, module.TypeSystem.Int32));
        method.Body.Instructions.Add(Instruction.Create(OpCodes.Ldnull));
        method.Body.Instructions.Add(Instruction.Create(OpCodes.Throw));
        array.Methods.Add(method);
        var owner = new GenericInstanceType(array);
        owner.GenericArguments.Add(module.TypeSystem.Int32);
        var instance = new MethodReference(method.Name, method.ReturnType, owner);
        instance.Parameters.Add(new ParameterDefinition(module.TypeSystem.Int32));
        var binding = InitializedArrayBindings.Bind(instance, method, t => ManagedArrayBindings.Type(t) ?? GenericUnionBindings.Type(t));
        if (binding?.Instruction != "newarr Int32")
            throw new InvalidDataException("Initialized array reference contract mismatch.");
        var retired = module.GetType("System.Runtime.CompilerServices.CheckedStorage");
        if (retired is not null) module.Types.Remove(retired);
        assembly.Write(output);
    }
}
