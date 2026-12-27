---
title: YAML documents
---
# YAML documents (development)

`System.Data.Yaml.YamlDocument.Parse(text)` returns `Result<YamlDocument, YamlParseError>`. A document's `Root` is a `YamlNode`. Pattern matching distinguishes the three node kinds.

| Node | Reading its contents |
| --- | --- |
| `YamlMapping` | `Find(key)` returns an optional node. Keys are strings compared ordinally. Iteration yields key/value pairs in source order. |
| `YamlSequence` | Read `Count`, index by position or iterate the child nodes. |
| `YamlScalar` | Inspect `Kind` and `Text`. Quoted strings are decoded. Numbers retain their spelling and precision. |

The reader accepts a single document, including nested block mappings and sequences, scalar flow sequences such as `[web, 'release notes']`, empty collections, comments and optional document markers. Plain scalars resolve to null, Boolean, integer, float or string. Quote a value such as `'true'` to keep it a string. Single quotes escape by doubling. Double quotes support JSON string escapes. Empty input yields a null root. The node shapes and scalar resolution follow the [YAML 1.2.2 representation model and core schema](https://yaml.org/spec/1.2.2/).

The initial reader targets metadata documents up to 64 KiB with at most 64 nested levels below the root. Keys must be strings. Duplicate keys, inconsistent indentation and unsupported syntax return a one-based `Line` and a `Message`. The reader does not support nonempty flow mappings, nested flow collections, block or multiline scalars, aliases, anchors, explicit tags, directives, tabs, complex keys or multidocument streams.

```raven
let document = YamlDocument.Parse("title: 'Café: 茶'\ntags: [web, docs]")!
if document.Root is YamlMapping fields && fields.Find("title") is Some(YamlScalar title) {
    Console.WriteLine(title.Text)
}
```
