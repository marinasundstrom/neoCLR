# Platform proposals

Start here to find an open design question or trace an idea to its current contract. The original texts remain as supplied. The [design guide](../design/README.md) records settled decisions, and the [platform roadmap](../platform-roadmap.md) sets implementation priorities.

## Open questions

| Question | Proposal and current scope |
| --- | --- |
| Should values with one callable signature share an interface? | [Callable interface](callable-interface.md). Raven already supports [structural and named function signatures](../../website/content/features/functions/index.md). |
| Should an interface constrain its implementing type? | [Generic type relationships](generic-type-relationships.md) explores receiver constraints. The [implemented Self contract](../self-types.md) covers references to the implementing type. |
| How should an application discover capabilities supplied by its shell? | [Shell environment](environment-api.md) proposes a contextual entry point. The [process environment API](../environment.md) exposes arguments and environment variables. |
| How should SQL providers support streaming results? | [SQL data access](sql-data-access.md) leaves streaming and SQLite open. The [PostgreSQL contract](../sql-data-access.md) uses statements and buffered rows. |

The [signals and reactive streams design](../design/signals-and-reactive-streams.md) explores subscriptions over structural callbacks. It is a later design discussion.

## Adopted ideas and their current contracts

The right column identifies the part contributors can rely on. Individual proposals also contain alternatives and extensions.

| Original proposal | Current contract or implemented scope |
| --- | --- |
| [Runtime architecture](runtime-architecture.md) and [metadata format](metadata-format.md) | [Runtime layers](../architecture.md), [assembly metadata](../metadata-format.md) and [execution policies](../jit-execution.md) |
| [First-class modules](first-class-module-system.md) | [Declaration modules](../declaration-modules.md) group declarations within assemblies. The proposal’s separate artifact names remain illustrative. |
| [Delegates evolved](delegates-evolved.md) | [Function types and values](../function-types.md) and [named callable signatures](../../website/content/features/functions/index.md#give-a-function-signature-a-name-and-identity) |
| [Structural types](structural-types.md) and [runtime unions and intersections](runtime-unions-and-intersection-types.md) | [Structural type families](../../api-docs/structural-types.md) and [supported runtime operations by family](../structural-runtime-operations.md) |
| [Dynamic dispatch](dynamic-dispatch.md) | [Runtime dispatch service and call-site contract](../dynamic-dispatch.md) |
| [Introspection model](introspection-model.md) and [reflection and emit](introspection-and-reflection-api.md) | [Type inspection](../../website/content/features/introspection/index.md) and [reflection APIs](../../api-docs/reflection.md) |
| [Error propagation and context](error-propagation-and-context.md) | [Propagating typed errors](../../website/content/features/error-handling/index.md) and [adding context](../../api-docs/error-context.md) |
| [Strings](string-api.md), [collections](collections-api.md), [date and time](datetime-api.md) and [globalization](globalization-api.md) | [UTF-8 text](../../website/content/features/strings/index.md), [collection APIs](../../website/content/features/collections/index.md), [time types](../../website/content/features/time/index.md) and [culture-aware formatting](../../website/content/features/globalization/index.md) |
| [Storage](storage-api.md), [storage extensions](storage-api-extensions.md) and [streams](streams-api.md) | [Storage items](../../api-docs/storage-items.md), [file operations](../../website/content/features/files/index.md) and [stream contracts](../../api-docs/streams.md) |
| [Tasks and async](task-model.md) and [networking](network-api.md) | [Task execution](../../website/content/features/tasks/index.md) and [networking APIs](../../website/content/features/networking/index.md) |

[Earlier proposals and superseded alternatives](../history/README.md#superseded-proposals-and-alternatives)
