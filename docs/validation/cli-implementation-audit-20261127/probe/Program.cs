using NeoCLR.Metadata.Experimental.Model;
var core = new AssemblyIdentity("System.Runtime", new(1, 0, 0, 0));
var provider = new AssemblyBuilder(new("ConstructedIsinstProvider", new(1, 0, 0, 0)), core);
provider.AddGenericValueType("Example", "Cell", ["T"]);
var source = AssemblyDefinition.ReadExtendedCliAssembly(provider.WriteExtendedCliAssembly());
var consumer = new AssemblyBuilder(new("ConstructedIsinstConsumer", new(1, 0, 0, 0)), core);
var cell = consumer.ImportReference(source.MainModule.Types.Single(), core).MakeGenericInstance(PrimitiveType.Int32);
var probe = consumer.AddFunction("Probe", new(consumer.CoreObjectType, [consumer.CoreObjectType]));
probe.LoadArgument(0); probe.Emit(OpCode.Isinst, cell); probe.Return();
try { consumer.WriteExtendedCliAssembly(); Console.WriteLine("Constructed imported isinst succeeds"); }
catch (InvalidDataException error) { Console.WriteLine("Confirmed writer gap: " + error.Message); }
