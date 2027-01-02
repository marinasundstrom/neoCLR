# Design principles and API guidelines

Start with the [API design guide](../api-design.md) when changing a public contract. Use the [platform roadmap](../platform-roadmap.md) to decide when to take up a change.

## Principles for new work

- Start from the .NET or CLR behavior a caller already knows. For a deliberate difference, document the caller benefit, costs and evidence. See [API policy](../api-policy.md) and [design research](../design-research.md).
- Choose the result a caller can act on. The guide covers [recoverable failures and terminal faults](../api-design.md#choosing-the-outcome) and [how to design an error type](../api-design.md#designing-the-error-type).
- Keep similar operations consistent across the library. Consult the guidance on [constructors and factories](../api-design.md#choosing-a-constructor-or-factory), [interfaces and parameter capabilities](../api-design.md#designing-an-interface), and [Raven conventions](../raven-conventions.md).

## Settled decisions and their contracts

| Decision | Where to check the behavior |
| --- | --- |
| An assembly can contain multiple declaration modules. | [Declaration modules](../declaration-modules.md) |
| Project commands belong to the Neo CLI. | [Command ownership and migration](neo-cli.md) and [build, run and publish commands](../jit-execution.md#build-run-and-publish) |
| The website separates application guides, API contracts and proposals. | [Website structure and editorial guidelines](feature-pages.md) |

## Open proposals

The [original proposals](../proposals/README.md) preserve the author’s inputs. For a design with implemented and exploratory parts, check the status of the specific feature:

- [Package distribution and restore](package-system.md) distinguishes today’s SDK dependency lookup from proposed package archives, version ranges and registry support.
- [A Neo target framework and project builder](neo-cli.md#exploring-a-neo-target-framework) explores future build tooling beyond the existing CLI commands.
- [Signals and reactive streams](signals-and-reactive-streams.md) proposes subscription APIs over structural callbacks.

<details>
<summary>Design studies by topic</summary>

These notes record implementation choices, comparisons and remaining questions. Each page gives the scope of its findings.

- [ARM64 JIT/AOT and mode-independent hot reload investigation](../native-execution-investigation.md)
- [Child process API proposal](process-api.md)
- [Assembler expressiveness](../assembler-design.md)
- [Asynchronous API design questions](../async-api-design.md)
- [Generic function method signatures](generic-function-methods.md)
- [Compiler-generated async feasibility](../async-state-machine-assessment.md)
- [Compatibility and innovation strategy](../compatibility-strategy.md)
- [Date and time API direction](../date-time-design.md)
- [File-system capability proposal](../filesystem-design.md)
- [Assembly syntax and CLI format direction](../format-direction.md)
- [Globalization API proposal](../globalization-design.md)
- [Introspection, RuntimeContext, Reflection and Emit](../introspection-design.md)
- [Managed heap strategy](../managed-heap-strategy.md)
- [neoCLR direction: familiar foundations, selective changes](../platform-direction.md)
- [Reflection as an inheritance and interface consumer](../reflection-hierarchy-plan.md)
- [Introspection and reflection: planned contract review](../reflection-model-review.md)
- [Stream API proposal](../stream-design.md)
- [Designing types and APIs for NeoCLR and Neo](../type-design.md)

</details>

[Contributor documentation](../README.md) · [Earlier design milestones and assessments](../history/README.md#earlier-design-milestones-and-assessments)
