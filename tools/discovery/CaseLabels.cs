internal sealed class CaseLabels
{
    internal SortedSet<string> Categories { get; } = new(StringComparer.Ordinal);
    internal SortedSet<string> Traits { get; } = new(StringComparer.Ordinal);

    internal void AddCategory(string? name)
    {
        if (string.IsNullOrEmpty(name)) throw new InvalidDataException("Category must be nonempty");
        Categories.Add(name);
    }

    internal void AddTrait(string? key, string? value)
    {
        if (string.IsNullOrEmpty(key) || key.Contains('=') || string.IsNullOrEmpty(value))
            throw new InvalidDataException("Trait requires a nonempty key without '=' and a nonempty value");
        Traits.Add(key + "=" + value);
    }

    private static string ArrayLiteral(IEnumerable<string> values) =>
        "[" + string.Join(", ", values.Select(RavenNames.StringLiteral)) + "]";

    internal string Arguments(bool testing)
    {
        if (!testing && Categories.Count == 0 && Traits.Count == 0) return "";
        var categories = ", " + ArrayLiteral(Categories);
        return testing && Traits.Count == 0 ? categories : categories + ", " + ArrayLiteral(Traits);
    }
}
