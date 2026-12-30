foreach (var property in typeof(Parcel).GetProperties())
{
    if (property.Name == "Weight")
    {
        Console.WriteLine(property.Name);
        return 0;
    }
}
return 1;

public class Parcel
{
    public int Weight { get; } = 2;
}
