using System.Text.Json;
using NeoCLR.Metadata.Experimental.Introspection;
using NeoCLR.Metadata.Experimental.Model;

// Metadata-only discovery: never load the target into the CLR or execute constructors.
// Typed Raven adapters make the discovered call graph explicit to native trimming.
try
{
    if (args.Length < 4)
        throw new ArgumentException("Usage: NeoCLR.BenchmarkDiscovery BENCHMARK-ASSEMBLY REGISTRY.rvn MANIFEST.json DEPENDENCY...");
    var snapshot = AssemblyDefinition.ReadNativeAssembly(File.ReadAllBytes(args[0]));
    var dependencies = args.Skip(3).Select(path => AssemblyDefinition.ReadNativeAssembly(File.ReadAllBytes(path))).ToArray();
    var context = new MetadataLoadContext(new[] { snapshot }.Concat(dependencies));
    var assembly = context.Resolve(snapshot.Identity);
    var framework = assembly.ReferencedAssemblies.SingleOrDefault(a => a.Name == "Neo.Benchmarking") ?? assembly;
    var marker = framework.GetTypes().Single(t => t.FullName == "Neo.Benchmarking.BenchmarkAttribute");
    var runtime = context.Assemblies.Single(a => a.Name == "System.Runtime");
    var attribute = runtime.GetTypes().Single(t => t.FullName == "System.Attribute");
    if (!ReferenceEquals(marker.BaseType, attribute))
        throw new InvalidDataException("BenchmarkAttribute must derive from the catalog's System.Attribute");
    var benchmarks = new List<(string Id, string Name, string Description, string Code, bool Dynamic, string[] Categories, string[] Traits)>();
    foreach (var definition in snapshot.MainModule.Methods)
    {
        // Filter before projecting signatures so unrelated unsupported methods do not
        // become accidental prerequisites of benchmark discovery.
        var matches = definition.CustomAttributes.Where(a => a.AttributeType.Namespace == "Neo.Benchmarking" && a.AttributeType.Name == "BenchmarkAttribute" && ReferenceEquals(context.Resolve(a.AttributeType), marker)).ToArray();
        if (matches.Length == 0) continue;
        var method = context.Resolve(definition);
        var name = method.DeclaringType is NominalTypeInfo owner ? owner.FullName + "." + method.Name :
            method.Namespace.Length == 0 ? method.Name : method.Namespace + "." + method.Name;
        if (matches.Length != 1 || matches[0].GetArguments().Count > 1 || matches[0].GetNamedArguments().Count > 1)
            throw new InvalidDataException(name + ": BenchmarkAttribute must occur once with an optional string description");
        if (method.DeclaringType is not null || !method.IsStatic || method.IsAbstract || method.IsGenericMethodDefinition ||
            method.Accessibility is not (MetadataAccessibility.Public or MetadataAccessibility.Assembly))
            throw new InvalidDataException(name + ": benchmarks require accessible nongeneric module functions");
        var resultType = method.ReturnType;
        var registration = "Add";
        if (resultType is ConstructedTypeInfo task && task.Definition.FullName == "System.Concurrency.Tasks.Task`1" &&
            ReferenceEquals(task.Definition.Module.Assembly, runtime))
        {
            resultType = task.TypeArguments.Single();
            registration = "AddAsync";
        }
        if (resultType is not PrimitiveTypeInfo { Kind: PrimitiveType.Int32 })
            throw new InvalidDataException(name + ": benchmarks require int or Task<int> (the worker correctness token)");
        var arguments = matches[0].GetArguments();
        var description = name;
        if (arguments.Count == 1)
        {
            if (arguments[0].Value is not string text) throw new InvalidDataException(name + ": description must be a string");
            if (text.Length != 0) description = text;
        }
        foreach (var named in matches[0].GetNamedArguments())
        {
            if (named.IsField || named.MemberName != "Description" || named.TypedValue.Value is not string text)
                throw new InvalidDataException(name + ": only the string Description property is supported");
            description = text.Length == 0 ? name : text;
        }
        var reference = RavenNames.Reference(method.Namespace, method.Name);
        var labels = new CaseLabels();
        foreach (var label in definition.CustomAttributes.Where(a => a.AttributeType.Namespace == "Neo.Benchmarking" &&
                     a.AttributeType.Name is "CategoryAttribute" or "TraitAttribute"))
        {
            var own = framework.GetTypes().SingleOrDefault(t => t.FullName == "Neo.Benchmarking." + label.AttributeType.Name);
            if (!ReferenceEquals(context.Resolve(label.AttributeType), own)) continue;
            var values = label.GetArguments();
            if (label.GetNamedArguments().Count != 0) throw new InvalidDataException("Unexpected named label arguments");
            if (label.AttributeType.Name == "CategoryAttribute" && values.Count == 1)
                labels.AddCategory(values[0].Value as string);
            else if (label.AttributeType.Name == "TraitAttribute" && values.Count == 2)
                labels.AddTrait(values[0].Value as string, values[1].Value as string);
            else throw new InvalidDataException("Unexpected number of label arguments");
        }
        // Length-prefixed components avoid punctuation ambiguities. Versions are intentionally
        // excluded: IDs remain stable across rebuilds and assembly version increments.
        static string Part(string value) => value.Length + ":" + value;
        var id = Part(assembly.Name) + Part(method.Module.Name) + Part(name) + "()";
        if (benchmarks.Any(benchmark => benchmark.Id == id)) throw new InvalidDataException("Duplicate benchmark ID: " + id);
        foreach (var row in DataAdapters.Read(definition, method, snapshot, context, framework, "Neo.Benchmarking", "ArgumentsSourceAttribute"))
        {
            var rowName = name + row.Suffix;
            var rowId = id + row.Suffix;
            var display = description + row.Suffix;
            var callback = row.Suffix.Length == 0 ? reference : "() => " + reference + "(" + row.Callback + ")";
            string Registration(string suffix) => "suite." + registration + "(" + Quote(rowName) + suffix + ", " + callback + labels.Arguments(testing: false) + ")";
            var code = row.Provider is null ? "    " + Registration("") + "\n" :
                "    if true {\n        let rows = " + row.ProviderReference + "()\n" +
                "        if rows.Length == 0 { Panic(\"Data source returned no rows\") }\n" +
                "        if rows.Length > 10000 { Panic(\"Data source exceeded 10000 rows\") }\n" +
                "        for index in 0..rows.Length {\n            let value = rows[index]\n            " + Registration(" + \"[\" + index.ToString() + \"]\"") + "\n        }\n    }\n";
            benchmarks.Add((rowId, rowName, display, code, row.Provider is not null, labels.Categories.ToArray(), labels.Traits.ToArray()));
        }
    }
    if (benchmarks.Count == 0) throw new InvalidDataException("No benchmarks discovered");
    benchmarks.Sort((left, right) => StringComparer.Ordinal.Compare(left.Name, right.Name));
    static string Quote(string value) => RavenNames.StringLiteral(value);
    var source = "// Generated from native metadata. Do not edit.\nmodule Neo.Benchmarking\n\nimport System.*\n\nfunc RegisterDiscoveredBenchmarks(suite: BenchmarkSuite) {\n" +
        string.Concat(benchmarks.Select(item => item.Code)) + "}\n";
    File.WriteAllText(args[1], source);
    File.WriteAllText(args[2], JsonSerializer.Serialize(new { assembly = assembly.Name, benchmarks = benchmarks.Select(t => new { id = t.Id, name = t.Name, description = t.Description, dynamic = t.Dynamic, categories = t.Categories, traits = t.Traits }) }, new JsonSerializerOptions { WriteIndented = true }) + "\n");
    Console.WriteLine("Discovered " + benchmarks.Count + " benchmarks");
    return 0;
}
catch (Exception error) when (error is ArgumentException or InvalidDataException or InvalidOperationException or NotSupportedException or IOException)
{
    if (args.Length >= 3) { File.Delete(args[1]); File.Delete(args[2]); }
    Console.Error.WriteLine("Benchmark discovery failed: " + error.Message);
    return 2;
}
