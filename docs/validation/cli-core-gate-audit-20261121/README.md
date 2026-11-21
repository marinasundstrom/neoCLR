# Full-core declaration gate audit — 2026-11-21

The preceding readonly-field slice reported KeyValuePair<K,V> as the first full-core
rejection. A targeted writer inspection establishes that its flags (0x100109),
ordinary value-type overrides (0xc6) and unconstrained generic declaration are already
within the admitted nominal profile. Its Key/Value properties are init-only, which
the extended writer explicitly rejects. This is an accessor-signature persistence
gap, not a new record type category or a reason to change record semantics.

Temporary instrumentation recorded this state in instrumented-audit.txt and was
removed from the implementation. Production diagnostics now name init-only properties,
property attributes, generic constraint categories and closed hierarchies when those
are the cause, rather than only saying the nominal profile is unsupported. Two
contract controls check init-only and constrained-generic diagnostics. Unsupported
inputs still reject; this change admits no new metadata or runtime behavior.

## Independent gates

Separate full-core attempts with the same 263 source inputs also reported:

- ContextError<E>: existing generic nominal constraints are outside extended admission.
- HashSet<T>.buckets: the emitted array field shape is outside the field whitelist.
- The final uninstrumented run reaches GZipTree.<Counts>k__BackingField, another
  array field (readonly flags 0x21 alone are now supported).

The first error depends on declaration ordering. A later first error does **not**
prove that every previously encountered declaration is now admitted. Earlier logs
remain accurate observations of their runs, not an exhaustive ordered migration list.
The unchanged project is retained. No sources were excluded or altered.

The next implementation should encode init-only setter return modifiers using the
ordinary CLI required IsExternalInit modifier, retain property association and the
existing runtime init-accessor privilege, and validate both readers, constructed
setter MemberRefs and Raven consumers. This is a plan, not implemented support.
Constraints and array field admission remain independent gaps.

An attempted tiny Raven record sample using NeoCLR.CoreProbe.dll failed before the
writer (NEOMETA001: unsupported BoundDeclarationPattern from class object to Error).
It supplies no execution evidence; future record qualification needs the appropriate
matched core contracts. The full source-core diagnostic is the evidence used here.
Raven compiler source remains 5cadb9164 on unified main, with a rebuilt metadata DLL.
Runtime Contract and AsyncLibrary settings are unchanged.

## Validation

All 203 C# metadata contract groups pass. Run the executable with the repository .NET environment. Its
extended nominal group exercises both diagnostic cases. For full core, copy the
retained project into a fresh directory and run the matched compiler with
`neoclr --project <copy>`. The terminal logs retain each observed gate. No execution
semantics changed, so both-engine consumer evidence from the preceding feature
slice remains applicable; this audit does not claim new runtime qualification.
