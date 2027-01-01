# Query an in-memory collection

`query!` takes a source, an optional filter and a projection. Import `System.Linq.*` for the collection operators and `Raven.Macros.*` for the macro. In the [sample](Main.rvn), `people` is an `ArrayList<Person>` and `minimum` is a local variable.

```raven
let names = query! {
    from person in people
    where person.Age >= minimum
    select person.Name
}
```

This expands to `people.Filter(person => person.Age >= minimum).Map(person => person.Name)`. The source supplies the type of `person` in both clauses. Enumeration is deferred: Jo is added after the query is built and appears when the loop runs. Omitting `where` maps every element, as in the sample’s second query.

From this directory, run the [manifest](raven.toml) with the development SDK.

```sh
neo run --interpreter
```

Use `neo run` for the JIT. Expected output:

```text
Ada
Jo
36
15
22
```

In VS Code, place the cursor after `person.` inside `select` to complete `Name`
or `Age`. The macro describes the range variable to the editor using the
source collection’s element type.
