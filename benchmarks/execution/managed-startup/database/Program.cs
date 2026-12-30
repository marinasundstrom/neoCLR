using Npgsql;
using System.Globalization;
var builder = WebApplication.CreateBuilder(args);
builder.Services.AddSingleton(_ => NpgsqlDataSource.Create("Host=127.0.0.1;Port=5432;Database=shipping;Username=postgres;Pooling=false;SSL Mode=Disable"));
var app = builder.Build();
app.MapPost("/quote", async (HttpRequest request, NpgsqlDataSource rates) =>
{
    var form = await request.ReadFormAsync();
    await using var query = rates.CreateCommand("SELECT price_per_kg, currency_code FROM shipping_rates WHERE country_code = $1");
    query.Parameters.Add(new NpgsqlParameter { Value = form["country"].ToString() });
    await using var row = await query.ExecuteReaderAsync();
    if (!await row.ReadAsync()) return Results.NotFound();
    var value = decimal.Parse(form["weight"].ToString(), CultureInfo.InvariantCulture) * row.GetDecimal(0);
    return Results.Text(FormattableString.Invariant($"{value:F2} {row.GetString(1)}"));
});
app.Run();
