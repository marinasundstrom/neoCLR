# SQL databases

Use `System.Data.Sql` to map query results to Raven objects. The PostgreSQL
provider opens the connection and sends the query and its parameter values
separately. Use a local server with the user and database `postgres` and passwordless
loopback access (trust authentication).
The [PostgreSQL walkthrough](/cases/postgresql/) shows how to start a disposable
server. Use its published port in place of `5432` below.

## Query objects with PostgreSQL

```raven
import System.*
import System.Concurrency.Tasks.*
import System.Data.PostgreSql.*
import System.Data.Sql.*

public class Person {
    init() { }
    var id: int { get; set; } = 0
    var name: string { get; set; } = ""
}

async func Main() -> Task<Result<(), SqlError>> {
    use connection = (await PostgresDatabase("postgres", "postgres", 5432, 60000).Open())?
    let people = (await SqlMapper.Query<Person>(connection,
        "SELECT $1::int AS id, $2::text AS name", 42, "Café team"))?
    for person in people {
        Console.WriteLine(person.id.ToString() + ": " + person.name)
    }
    return Ok(())
}
```

The program prints `42: Café team`. The query returns the two supplied
parameters as a row. Its column names match the properties on `Person`, so
the mapper can populate the object. No table setup is required.

> **Preview availability** — Use a matching development bundle with the PostgreSQL provider.

## Use named parameters

The walkthrough adds an `active: bool` property to `Person`. It also uses a
`Person` instance to supply values for named placeholders:

```raven
{{SQL_NAMED_PEOPLE}}
```

PostgreSQL owns the placeholder translation. The common mapper passes SQL to the
selected provider without imposing PostgreSQL syntax on other database engines.

[Run the PostgreSQL people example →](/cases/postgresql/)
The walkthrough includes connection setup, a disposable Docker database and the
complete downloadable source.

<a id="connections-errors-and-transactions"></a>

## Open a connection and handle failures

Open a connection with `await database.Open()` and own it with `use`. Query results
are buffered snapshots and remain readable after the connection closes.
If a column overflows an integer, the mapping error identifies the column,
the requested type and the underlying overflow. If a query asks for `@id`
and the parameter object has no readable `id`, the error names that missing
member. [Row access](/docs/api/System/Data/Sql/SqlRow/index.html) ·
[Mapping errors](/docs/api/System/Data/Sql/SqlMappingError/index.html)

PostgreSQL socket failures identify the operation (connect, send or receive) and
carry the original socket error. Server errors retain SQLSTATE.

The provider supports local IPv4 loopback with trust authentication. Remote servers,
password authentication, TLS, pooling and streaming are unsupported.

## Finish a transaction

Transactions support awaited commit and rollback. Explicit rollback permits
connection reuse. Disposing an active transaction closes the connection, allowing
PostgreSQL to roll it back on disconnect.

[SQL API and mapping rules](/docs/sql.html) ·
[PostgresDatabase](xref:System.Data.PostgreSql.PostgresDatabase) ·
[SqlMapper](xref:System.Data.Sql.SqlMapper)
