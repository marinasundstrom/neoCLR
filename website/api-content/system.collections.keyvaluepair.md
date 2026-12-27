---
uid: T:System.Collections.KeyValuePair`2
---

> **Preview availability** — This API reference describes the development libraries.

Generic records support generated equality, hashes and the self-equality
interface. See the [complete pair contracts](/docs/key-value-pair.html), including
both operators, null/text behavior, component limits and allocation costs. Generic
formatting now produces named Key and Value components with quoted text and explicit null.
The rebuilt library includes this override; generic value components still box.
