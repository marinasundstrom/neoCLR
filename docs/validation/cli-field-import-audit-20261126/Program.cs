using NeoCLR.Metadata.Experimental.Model;
var core = new AssemblyIdentity("System.Runtime", new(1, 0, 0, 0));
var provider = new AssemblyBuilder(new("FieldProvider", new(1, 0, 0, 0)), core);
var owner = provider.AddClass("Example", "Holder");
owner.AddField("Item", PrimitiveType.Int32, FieldVisibility.Public);
var snapshot = AssemblyDefinition.ReadExtendedCliAssembly(provider.WriteExtendedCliAssembly());
var consumer = new AssemblyBuilder(new("FieldConsumer", new(1, 0, 0, 0)), core);
var field = consumer.ImportReference(snapshot.MainModule.Types.Single().Fields.Single(), core);
var read = consumer.AddFunction("Read", new(PrimitiveType.Int32, [(SignatureType)field.DeclaringType]));
read.LoadArgument(0);
read.LoadField(field);
read.Return();
try {
    consumer.WriteExtendedCliAssembly();
    throw new Exception("Expected current imported-field persistence gap was not reproduced");
} catch (InvalidDataException ex) {
    Console.WriteLine($"Observed imported-field persistence gap: {ex.Message}");
}
