# Read people from PostgreSQL

This console app sends a person's ID, name and active flag to PostgreSQL, maps the returned row to a Raven object, and prints its ID and name. The queries select their own parameter values, so you can run the example on an empty database.

<a id="case-query-postgresql-objects"></a>
<a id="open-and-own-the-connection"></a>

## Follow one person through the query

After opening a connection, `ShowPeople` constructs a `Person` with ID `43`, name `O'Brien` and active flag `true`. It passes that object and the following SQL to `SqlMapper.Query<Person>`:

```sql
SELECT @id::int AS id, @name::text AS name, @active::bool AS active
```

The mapper takes the parameter values from the object's properties. The apostrophe in the name travels as part of the text value. PostgreSQL returns one row. The three column aliases match writable properties on `Person`, so the mapper can populate a new object. The loop prints `43: O'Brien` from its `id` and `name`. The [SQL guide](/features/sql/#use-named-parameters) shows the Raven call alongside the positional version.

## Start a local database

> **Preview availability** — Use a matching development bundle with the optional PostgreSQL provider.

Install Docker and Python 3. See [setup](/try/#development) for the toolchain.
The current provider supports local IPv4 loopback and trust authentication only.

```sh
docker run --detach --rm --name neoclr-people \
  --publish 127.0.0.1:55432:5432 \
  --env POSTGRES_HOST_AUTH_METHOD=trust postgres:18
```

Wait for PostgreSQL to report that it is ready. This trust-authenticated database
is for local testing; keep the published port bound to loopback.

## Run the sample

Extract the [sample project](/samples/postgresql-people.zip) and run:

```sh
python3 run.py --bundle /absolute/path/to/neoclr-bundle --port 55432
```

The runner builds with that bundle's compiler and runs using its default JIT mode.
It also retains the model metadata required for property mapping.

```text
42: Café team
43: O'Brien
```

The first line comes from the positional query. The second comes from the named query traced above. Both share one connection, which the app disposes when the queries finish.
The runner saves its build and execution results in `build/validation.json`.

Stop the disposable database when finished:

```sh
docker stop neoclr-people
```

[SQL contracts and limits](/docs/sql.html) ·
[PostgreSQL API](xref:System.Data.PostgreSql)
