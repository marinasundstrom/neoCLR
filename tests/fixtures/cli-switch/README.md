# Switch fixtures

Switches.dll is the authored extended CLI supplier; native/Switches.dll is its
native counterpart. Consumer.dll and native/Consumer.dll compile the same Raven
SwitchConsumer.rvn against the matching supplier. DotNet.dll exposes an ordinary
CLI static facade for the same source's .NET imports. bodies.json records the
extended supplier body locations and exact snapshot roundtrip.

Regeneration, semantics, compiler/core revisions and hashes:
`docs/validation/cli-switch-20261114/README.md`.
