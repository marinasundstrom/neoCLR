# A parameterized PostgreSQL projection

The [people query](Main.rvn) builds a `SqlStatement` with `sql!` and supplies it to the existing `SqlMapper.Query<Person>` overload. Each Raven expression in `${...}` becomes a separate parameter, in source order. The macro runs in the Raven compiler on .NET. The generated statement runs on neoCLR.

## Inspect the command

Set `NeoClrBundleRoot` to a development SDK containing the PostgreSQL provider and host macro support. From this directory run:

```sh
python3 run.py
```

With no database argument, the app inspects the generated text and its typed parameters:

```text
SELECT $1::int AS id, $2::text AS name, $3::bool AS active
43: O'Brien
```

## Query a database

With a local PostgreSQL instance configured as in the [original people sample](../../docs/experiments/postgresql-people/README.md), pass its port:

```sh
python3 run.py --port 55432
python3 run.py --port 55432 --execution jit
```

PostgreSQL returns a row. The mapper populates a new `Person` and the app prints `43: O'Brien`.

## Edit the query

Open this folder in VS Code with the Raven extension and matching SDK selected. Launch the editor with `NeoClrBundleRoot` in its environment. In `Main.rvn`, shorten `SELECT` to `SEL` and request completion. Inside `${person.name}`, delete `name` and request completion after the dot. Replacing `AS` with an unexpected word produces a SQL structure diagnostic.

The [extension-host check](test/vscode.cjs) performs these edits in an unsaved document and restores the source. With the Raven extension installed, run it from this directory:

```sh
code --new-window --extensionDevelopmentPath="$PWD/test" --extensionTestsPath="$PWD/test/vscode.cjs" "$PWD"
```

## Prototype grammar

The macro accepts one case-insensitive `SELECT` with a comma-separated list of `${expression}::type AS alias` columns. The supported casts are `int`, `text` and `bool`. Aliases use unquoted ASCII identifiers. Keep braces out of the expression inside a hole in this prototype. SQL text, type names and aliases must be authored directly. Tables, schema completion, SQL literals and other clauses are outside this first grammar. Use the existing SQL APIs for other statements.

SQL grammar diagnostics point to the unexpected token. For errors inside a Raven
hole, use a development compiler with macro splice source mapping. The Preview 21
compiler rejects an unknown name but can report its location at the end of the file.
