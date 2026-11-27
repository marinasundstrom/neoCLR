using System.Reflection.Metadata;
using System.Text.Json;

string[] names = [
    "Example.Local",
    " Example.Local",
    "Example.Pair`2[System.Int32, System.String]",
    "System.Int32[][], System.Runtime, Version=10.0.0.0, Culture=neutral, PublicKeyToken=b03f5f7f11d50a3a",
    "Example.Outer`1+Inner`1[[System.Int32, Core],[System.String, Core]], Library",
    "Example.Pair`2[System.Int32,System.String][]",
    @"Example.Escaped\+Name\,Value\[\]\\",
    "Example.Box`1[[Example.Box`1[[System.String[], Core]], Library]]",
    @"Example.Literal\+",
    @"Example.Literal\++Nested",
    "Example.Open`1",
    "Example.Ünicode, Library"
];
object Project(TypeName value)
{
    string? assembly = value.AssemblyName?.FullName;
    int vectors = 0;
    while (value.IsSZArray) { vectors++; value = value.GetElementType(); }
    var arguments = value.GetGenericArguments().Select(Project).ToArray();
    return new { name = value.IsConstructedGenericType ? value.GetGenericTypeDefinition().FullName : value.FullName, arguments, vectors, assembly };
}
Console.WriteLine(JsonSerializer.Serialize(names.Select(input => new { input, expected = Project(TypeName.Parse(input)) }), new JsonSerializerOptions { WriteIndented = true }));
