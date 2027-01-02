# Release and development history

[Documentation index](../README.md)

Release notes describe the published version, not the current development tree.
The conversation record distinguishes author directions, assistant proposals and reported outcomes.

- [Planning archive before thematic consolidation](planning-20260927/README.md)
- [Development conversation record](../development-timeline.md)
- [Local Raven/neoCLR tools — 2026-09-14](../local-tools-20260914.md)
- [Preview 1: programs and their IL mappings](../preview-1-programs.md)
- [neoCLR Preview 1 — release notes](../preview-1-release-notes.md)
- [Preview 1 validation evidence](../preview-1-validation.md)
- [Preview 1 runnable walkthrough](../preview-1-walkthrough.md)
- [Preview 1: public source release](../preview-1.md)
- [neoCLR Preview 2 — release notes](../preview-2-release-notes.md)
- [neoCLR Preview 3 — runtime-library foundations](../preview-3-release-notes.md)
- [neoCLR Preview 4 — runtime and Raven](../preview-4-release-notes.md)
- [Preview 4 publication evidence](../preview-4-validation.md)
- [neoCLR Preview 5 — applications, patterns and queries](../preview-5-release-notes.md)
- [Preview 5 publication evidence](../preview-5-validation.md)
- [neoCLR Preview 6 — collections and target stabilization](../preview-6-release-notes.md)
- [Preview 6 validation record](../preview-6-validation.md)
- [neoCLR Preview 7 — project builds and compiler integration](../preview-7-release-notes.md)
- [Preview 7 validation requirements](../preview-7-validation.md)
- [Preview 12 release notes](../preview-12-release-notes.md) and [native bundle build procedure](../native-poc-bundle.md)
- [Work log](../work-log.md)

## Earlier preview workflows

- [Preview 7 runtime and Raven walkthrough](../runtime-raven-preview.md) and [original MSBuild project workflow](../raven-msbuild.md#build-a-bundled-project)
- [Library-focused preview plan](../library-preview.md) and [runtime-library API planning history](../runtime-api-plan.md)
- [Runtime library boundary](../runtime-library.md) and [early System.Runtime assembly design](../system-runtime-assembly.md)

## Earlier Raven integration

- [CLI bridge workflows and library porting evidence](raven-bridge-and-bootstrap.md), including the early local builds, worker adapter and console integration.
- [Native bootstrap build reproduction](../experiments/extended-cli-metadata/clean-bootstrap-reproduction-2026-10-07.md) and [self-built compiler qualification on Raven main](../validation/self-built-raven-main-20261230.md).

## Earlier release procedures

- [Pre-Preview 6 stabilization plan](../release-stabilization.md)
- [Preview readiness review, September 19, 2026](../preview-readiness-2026-09-19.md)
- [Release candidate validation guide](../next-preview-validation.md)
- [Source-preview packaging and audit](../source-release.md)

## Earlier Neo language

Neo was an experimental source language that lowered to neoIL. For current application development, see the [Raven and SDK guides](../guides/README.md).

- Language and tooling — [Neo concept language](../neo.md), [Neo grammar](../neo-grammar.md), [Neo slice plan](../neo-roadmap.md), [Neo console calculator](../neo-calculator.md), [Future Neo bootstrapping exercises](../neo-bootstrapping.md).
- Types and construction — [Neo classes, construction and default values](../classes-and-defaults.md), [Generic source records](../generic-source-records.md), [Public library constructors in Neo](../neo-library-constructors.md), [Interfaces in Neo](../neo-interfaces.md).
- Unions and matching — [Neo union declarations](../neo-unions.md), [Generic source union carriers](../generic-source-unions.md), [Union case imports](../neo-case-imports.md), [Conditional union bindings in Neo](../conditional-patterns.md), [Constructing Result in Neo](../result-construction.md).
- References and mutation — [Ordinary and output references in Neo](../neo-outputs.md), [Reference values and assignment in Neo](../reference-assignment.md), [Preliminary managed-reference identity](../reference-identity.md), [Binding immutability and readonly managed references](../mutability.md).

## Earlier design milestones and assessments

- [Preview 1 scope](../mvp.md), [HTTP proof-of-concept roadmap](../http-poc-roadmap.md), [platform backlog](../platform-backlog.md) and [migration roadmap](../roadmap.md). The [platform roadmap](../platform-roadmap.md) now sets priorities.
- [Runtime groundwork review](../runtime-groundwork-review.md) and [reference and value defaults evaluation](../reference-defaults-evaluation.md) record earlier alternatives and the decisions that followed.
- [Modules as namespaces assessment](../design/module-system-assessment.md) records the proposal that preceded the [declaration-module contract](../declaration-modules.md).

## Superseded proposals and alternatives

- The [function objects exploration](../proposals/function-types-and-objects.md) records earlier terminology and delegate alternatives. The [function types guide](../function-types.md) describes the adopted value model.
- The [SQL proposal](../proposals/sql-data-access.md) explored commands and readers. The [PostgreSQL implementation](../sql-data-access.md) adopted statements and owned buffered rows. Streaming remains an [open question](../proposals/README.md#open-questions).
- The [generic type relationships proposal](../proposals/generic-type-relationships.md) used lowercase `self` in type positions. The [Self contract](../self-types.md) records the adopted spelling and semantics.
