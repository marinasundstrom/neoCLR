using System.Buffers.Binary;
using System.Reflection;
using System.Reflection.Metadata;
using System.Reflection.Metadata.Ecma335;
using System.Reflection.PortableExecutable;
using System.Text.Json;
using NeoCLR.Metadata.Experimental.Model;
using AssemblyBuilder = NeoCLR.Metadata.Experimental.Model.AssemblyBuilder;
using AssemblyDefinition = NeoCLR.Metadata.Experimental.Model.AssemblyDefinition;

internal static class ExtendedFinallyChecks
{
    private sealed class Body
    {
        internal readonly List<byte> Code = [];
        internal readonly Dictionary<string, int> Labels = [];
        private readonly List<(int Operand, string Label, bool Short)> branches = [];
        internal void Emit(params byte[] bytes) => Code.AddRange(bytes);
        internal void Mark(string label) => Labels.Add(label, Code.Count);
        internal void Branch(byte opcode, string label, bool shortForm = true)
        {
            Emit(opcode); branches.Add((Code.Count, label, shortForm)); Emit(shortForm ? [0] : [0, 0, 0, 0]);
        }
        internal byte[] Finish()
        {
            var bytes = Code.ToArray();
            foreach (var (operand, label, shortForm) in branches) {
                int delta = Labels[label] - operand - (shortForm ? 1 : 4);
                if (shortForm) bytes[operand] = unchecked((byte)checked((sbyte)delta));
                else BinaryPrimitives.WriteInt32LittleEndian(bytes.AsSpan(operand), delta);
            }
            return bytes;
        }
    }
    private static Body Create(string name)
    {
        var b = new Body();
        if (name == "Run") {
            b.Emit(0x02, 0x0a, 0x1f, 99); // Nonempty stack deliberately cleared by leave.
            b.Branch(0xde, "Exit");
        } else if (name == "Choose") {
            b.Emit(0x02); b.Branch(0x2c, "Early");
            b.Emit(0x02, 0x0a); b.Branch(0xdd, "Exit", false);
            b.Mark("Early"); b.Emit(0x1d, 0x0a); b.Branch(0xde, "Exit");
        } else {
            b.Emit(0x16, 0x0a); b.Branch(0x2b, "Condition");
            b.Mark("Increment"); b.Emit(0x06, 0x17, 0x58, 0x0a);
            b.Mark("Condition"); b.Emit(0x06, 0x02); b.Branch(0x32, "Increment");
            b.Branch(0xde, "Exit");
        }
        b.Mark("Handler"); b.Emit(0x06, 0x1f, 10, 0x58, 0x0a, 0xdc);
        b.Mark("Exit"); b.Emit(0x06, 0x2a);
        return b;
    }
    private static object Patch(byte[] image, int row, Body body, bool fat)
    {
        using var pe = new PEReader(new MemoryStream(image));
        var m = pe.GetMetadataReader().GetMethodDefinition(MetadataTokens.MethodDefinitionHandle(row));
        var section = pe.PEHeaders.SectionHeaders.Single(s => m.RelativeVirtualAddress >= s.VirtualAddress && m.RelativeVirtualAddress < s.VirtualAddress + s.VirtualSize);
        int header = section.PointerToRawData + m.RelativeVirtualAddress - section.VirtualAddress;
        int code = header + 12;
        var bytes = body.Finish(); int eh = (code + bytes.Length + 3) & ~3;
        if (eh + (fat ? 28 : 16) > code + pe.GetMethodBody(m.RelativeVirtualAddress).GetILBytes()!.Length) throw new Exception("fixture capacity");
        image[header] |= 8;
        BinaryPrimitives.WriteUInt16LittleEndian(image.AsSpan(header + 2), 4);
        BinaryPrimitives.WriteInt32LittleEndian(image.AsSpan(header + 4), bytes.Length);
        bytes.CopyTo(image, code);
        image.AsSpan(eh, fat ? 28 : 16).Clear();
        image[eh] = fat ? (byte)0x41 : (byte)1; image[eh + 1] = fat ? (byte)28 : (byte)16;
        int start = body.Labels["Handler"], end = body.Labels["Exit"];
        if (fat) {
            BinaryPrimitives.WriteInt32LittleEndian(image.AsSpan(eh + 4), 2);
            BinaryPrimitives.WriteInt32LittleEndian(image.AsSpan(eh + 12), start);
            BinaryPrimitives.WriteInt32LittleEndian(image.AsSpan(eh + 16), start);
            BinaryPrimitives.WriteInt32LittleEndian(image.AsSpan(eh + 20), end - start);
        } else {
            BinaryPrimitives.WriteUInt16LittleEndian(image.AsSpan(eh + 4), 2);
            image[eh + 8] = checked((byte)start);
            BinaryPrimitives.WriteUInt16LittleEndian(image.AsSpan(eh + 9), checked((ushort)start));
            image[eh + 11] = checked((byte)(end - start));
        }
        return new { Rva = m.RelativeVirtualAddress, Header = header, Code = code, Length = bytes.Length, Section = eh, Fat = fat, Handler = start, End = end };
    }
    internal static int Expected(string name, int input) => unchecked(10 + (name == "Choose" && input == 0 ? 7 : name == "Loop" ? Math.Max(0, input) : input));
    internal static void Run(string output)
    {
        Directory.CreateDirectory(output);
        var graph = new AssemblyBuilder(new("Cleanup", new(1, 0, 0, 0)), new("System.Runtime", new(10, 0, 0, 0)));
        string[] names = ["Run", "Choose", "Loop"];
        var methods = names.Select(name => graph.AddFunction("Example.Cleanup", name, new(PrimitiveType.Int32, [PrimitiveType.Int32]))).ToArray();
        foreach (var method in methods) {
            method.DeclareInt32Local();
            for (int i = 0; i < 64; i++) { method.LoadConstant(i); method.Emit(OpCode.Pop); }
            method.LoadArgument(0); method.Return();
        }
        var extended = graph.WriteExtendedCliAssembly();
        var reports = names.Select((name, i) => Patch(extended, i + 1, Create(name), i == 1)).ToArray();
        var snapshot = AssemblyDefinition.ReadExtendedCliAssembly(extended);
        if (!snapshot.WriteExtendedCliAssembly().SequenceEqual(extended)) throw new Exception("EH snapshot changed");
        // Expose the same CLI bodies through ordinary .NET static imports.
        var facade = graph.AddClass("Example", "Cleanup");
        foreach (var target in methods) {
            var method = facade.AddMethod(target.Name, new MethodSignature(PrimitiveType.Int32, [PrimitiveType.Int32]));
            method.LoadArgument(0); method.Call(target); method.Return();
        }
        var ordinary = graph.Write();
        for (int i = 0; i < names.Length; i++) Patch(ordinary, i + 1, Create(names[i]), i == 1);
        var clr = Assembly.Load(ordinary).GetType("Example.Cleanup")!;
        foreach (var input in new[] { -1, 0, 1, 3 })
            foreach (var name in names)
                if ((int)clr.GetMethod(name)!.Invoke(null, [input])! != Expected(name, input)) throw new Exception("CLR cleanup mismatch");
        var regions = snapshot.MainModule.Functions.SelectMany(m => m.ExceptionRegions).ToArray();
        if (regions.Length != 3 || regions.Any(r => r.Kind != ExceptionRegionKind.Finally || r.HandlerLength != 6 || r.TryOffset != 0)) throw new Exception("EH facade mismatch");
        var ordinarySnapshot = AssemblyDefinition.ReadAssembly(ordinary, expectedExtended: false);
        if (ordinarySnapshot.MainModule.Functions.Sum(m => m.ExceptionRegions.Count) != 3)
            throw new Exception("ordinary EH facade mismatch");
        using (var reader = new PEReader(new MemoryStream(extended))) {
            var metadata = reader.GetMetadataReader();
            int rva = metadata.GetMethodDefinition(MetadataTokens.MethodDefinitionHandle(1)).RelativeVirtualAddress;
            var section = reader.PEHeaders.SectionHeaders.Single(s => rva >= s.VirtualAddress && rva < s.VirtualAddress + s.VirtualSize);
            int code = section.PointerToRawData + rva - section.VirtualAddress + 12;
            int eh = (code + Create("Run").Finish().Length + 3) & ~3;
            foreach (var (kind, payload) in new[] { (0, 0x01000001), (1, 0), (4, 0) }) {
                var altered = (byte[])extended.Clone();
                BinaryPrimitives.WriteUInt16LittleEndian(altered.AsSpan(eh + 4), (ushort)kind);
                BinaryPrimitives.WriteInt32LittleEndian(altered.AsSpan(eh + 12), payload);
                var inspected = AssemblyDefinition.ReadExtendedCliAssembly(altered);
                if (!inspected.WriteExtendedCliAssembly().SequenceEqual(altered) ||
                    (int)inspected.MainModule.Functions[0].ExceptionRegions[0].Kind != kind)
                    throw new Exception("inspection-only clause was not preserved");
            }
        }
        File.WriteAllBytes(Path.Combine(output, "Cleanup.dll"), extended);
        File.WriteAllBytes(Path.Combine(output, "DotNet.dll"), ordinary);
        File.WriteAllText(Path.Combine(output, "bodies.json"), JsonSerializer.Serialize(reports) + "\n");
        Console.WriteLine("PASS small/fat finally regions, immutable facade, exact snapshot and 12 CLR normal-exit cleanup cases");
    }
    internal static void CheckRaven(string consumer, string library)
    {
        System.Runtime.Loader.AssemblyLoadContext.Default.LoadFromAssemblyPath(Path.GetFullPath(library));
        var assembly = Assembly.Load(File.ReadAllBytes(consumer));
        var methods = assembly.GetTypes().SelectMany(t => t.GetMethods()).ToArray();
        foreach (var input in new[] { -1, 0, 1, 3 })
            foreach (var name in new[] { "Run", "Choose", "Loop" })
                if ((int)methods.Single(m => m.Name == "Use" + name).Invoke(null, [input])! != Expected(name, input)) throw new Exception("Raven cleanup mismatch");
        Console.WriteLine("PASS 12 Raven .NET cleanup consumer cases");
    }
}
