using System.Buffers.Binary;
using System.Reflection.PortableExecutable;
using System.Text;
namespace NeoCLR.Metadata.Experimental;
internal static class ExtendedCliContainer
{
    internal static bool Recognizes(ReadOnlySpan<byte> image)
    {
        if (image.Length < 2 || image.Length > 16 * 1024 * 1024 || !image[..2].SequenceEqual("MZ"u8)) return false;
        try
        {
            using var pe = new PEReader(new MemoryStream(image.ToArray()));
            var root = pe.GetMetadata().GetContent();
            return root.Length >= 27 && root.AsSpan(16, 11).SequenceEqual("neoCLR.CLI."u8);
        }
        catch (BadImageFormatException) { return false; }
    }
    internal static byte[] Attach(byte[] image, byte[] extension)
    {
        using var pe = new PEReader(new MemoryStream(image, writable: false));
        var headers = pe.PEHeaders;
        var metadata = pe.GetMetadata().GetContent().ToArray();
        int position = 16 + I32(metadata, 12);
        int count = BinaryPrimitives.ReadUInt16LittleEndian(metadata.AsSpan(position + 2));
        position += 4;
        var streams = new SortedDictionary<string, byte[]>(StringComparer.Ordinal);
        for (int i = 0; i < count; i++)
        {
            int offset = I32(metadata, position), size = I32(metadata, position + 4);
            int start = position + 8, end = Array.IndexOf(metadata, (byte)0, start);
            streams.Add(Encoding.ASCII.GetString(metadata, start, end - start), metadata.AsSpan(offset, size).ToArray());
            position = start + Align(end - start + 1, 4);
        }
        streams.Add("#Nex", extension);
        var marker = Encoding.ASCII.GetBytes("neoCLR.CLI.1\0");
        int versionSize = Align(marker.Length, 4);
        int directorySize = streams.Sum(s => 8 + Align(s.Key.Length + 1, 4));
        int payloadStart = 16 + versionSize + 4 + directorySize;
        byte[] root = new byte[payloadStart + streams.Sum(s => Align(s.Value.Length, 4))];
        metadata.AsSpan(0, 12).CopyTo(root);
        Put(root, 12, versionSize); marker.CopyTo(root, 16);
        BinaryPrimitives.WriteUInt16LittleEndian(root.AsSpan(18 + versionSize), (ushort)streams.Count);
        position = 20 + versionSize;
        foreach (var (name, payload) in streams)
        {
            Put(root, position, payloadStart); Put(root, position + 4, payload.Length);
            Encoding.ASCII.GetBytes(name).CopyTo(root, position + 8);
            position += 8 + Align(name.Length + 1, 4);
            payload.CopyTo(root, payloadStart); payloadStart += Align(payload.Length, 4);
        }
        int peOffset = I32(image, 0x3c), optional = peOffset + 24;
        int row = optional + 224 + headers.SectionHeaders.Length * 40;
        if (row + 40 > headers.PEHeader!.SizeOfHeaders || image.AsSpan(row, 40).ContainsAnyExcept((byte)0))
            throw new InvalidDataException("no free PE section header");
        int raw = Align(image.Length, headers.PEHeader.FileAlignment);
        int rawSize = Align(root.Length, headers.PEHeader.FileAlignment);
        int rva = Align(headers.SectionHeaders.Max(s => s.VirtualAddress + Math.Max(s.VirtualSize, s.SizeOfRawData)), headers.PEHeader.SectionAlignment);
        byte[] result = new byte[raw + rawSize]; image.CopyTo(result, 0); root.CopyTo(result, raw);
        result.AsSpan(headers.MetadataStartOffset, metadata.Length).Clear();
        ".neometa"u8.CopyTo(result.AsSpan(row));
        Put(result, row + 8, root.Length); Put(result, row + 12, rva);
        Put(result, row + 16, rawSize); Put(result, row + 20, raw); Put(result, row + 36, 0x40000040);
        BinaryPrimitives.WriteUInt16LittleEndian(result.AsSpan(peOffset + 6), (ushort)(headers.SectionHeaders.Length + 1));
        Put(result, optional + 8, checked(I32(image, optional + 8) + rawSize));
        Put(result, optional + 56, Align(rva + root.Length, headers.PEHeader.SectionAlignment));
        Put(result, headers.CorHeaderStartOffset + 8, rva); Put(result, headers.CorHeaderStartOffset + 12, root.Length);
        return result;
    }
    private static int Align(int value, int alignment) => checked(value + alignment - 1) & ~(alignment - 1);
    private static int I32(byte[] image, int offset) => BinaryPrimitives.ReadInt32LittleEndian(image.AsSpan(offset));
    private static void Put(byte[] image, int offset, int value) => BinaryPrimitives.WriteInt32LittleEndian(image.AsSpan(offset), value);
}
