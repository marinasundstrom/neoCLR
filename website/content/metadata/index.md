# Metadata and compiled libraries

How does a tool list the types in a compiled library when it has no source files?
The compiler records declarations in the assembly’s metadata. A running Raven
program can read the declarations through `System.Introspection`.

## One library, several uses

The [introspection tour](/samples/library-introspection-tour.rvn) starts with
the assembly containing the running code. It prints that assembly’s name,
the assemblies it references, and the types it finds in each of its modules:

```raven
{{TOUR_DISCOVERY}}
```

Use the reference list to see which libraries this assembly depends on. Use
the module list to see what the assembly itself declares. For the source-level
view of the same ownership, see [Raven declarations and imports](/features/modules/#raven-declarations-and-imports).

## From a type to its members

The same tour asks for the methods declared on `int`. It prints the count,
classifies the first descriptor as `Method` and lists that method’s parameter names:

```raven
{{METADATA_TOUR_METHODS}}
```

The method name and parameter list are enough for an editor to offer completion.
A tool that needs to call the method can use [reflection](/features/reflection/).
For descriptor identity and member lookup, see the [introspection contracts](/docs/introspection.html).

## Read a compiled file

When implementing a reader, start with the [artifact layers](format-details.html#the-existing-native-artifact-layers)
to distinguish the PE container, CLI tables and neoCLR payload. If a library is
rejected, check [compatibility and validation](format-details.html#compatibility-and-validation).
The [reader and writer contract](format-details.html#implementing-a-reader-or-writer)
describes which representation supplies each piece of information.

> **Preview availability** — The extended CLI profiles in the format reference describe the development toolchain.

<details>
<summary>Find a topic in the format reference</summary>
<ul>
<li id="cli-authoritative-migration"><a id="what-an-artifact-contains"></a><a id="neox-framing-and-payload"></a><a id="cli-authoritative-migration-in-development"></a><a href="format-details.html#cli-authoritative-migration">CLI-authoritative migration</a></li>
<li id="the-existing-native-artifact-layers"><a href="format-details.html#the-existing-native-artifact-layers">The existing native artifact layers</a></li>
<li id="compatibility-and-validation"><a id="pe-is-a-container-not-a-compatibility-promise"></a><a id="validation-and-evolution"></a><a href="format-details.html#compatibility-and-validation">Compatibility and validation</a></li>
<li id="implementing-a-reader-or-writer"><a href="format-details.html#implementing-a-reader-or-writer">Implementing a reader or writer</a></li>
<li id="extended-cli-persistence"><a id="extended-cli-persistence-development"></a><a href="format-details.html#extended-cli-persistence">Extended CLI persistence</a></li>
<li id="cleanup-regions"><a id="development-cleanup-regions"></a><a href="format-details.html#cleanup-regions">Cleanup regions</a></li>
<li id="authoring-cleanup"><a id="development-authoring-cleanup"></a><a href="format-details.html#authoring-cleanup">Authoring cleanup</a></li>
<li id="structural-function-signatures"><a id="development-structural-function-signatures"></a><a href="format-details.html#structural-function-signatures">Structural function signatures</a></li>
<li id="physical-module-annotations"><a id="physical-module-annotations-development"></a><a href="format-details.html#physical-module-annotations">Physical module annotations</a></li>
<li id="string-literals"><a id="string-literals-development"></a><a href="format-details.html#string-literals">String literals</a></li>
<li id="local-struct-storage"><a id="local-struct-storage-development"></a><a href="format-details.html#local-struct-storage">Local struct storage</a></li>
<li id="primitive-storage-bindings"><a id="primitive-storage-bindings-development"></a><a href="format-details.html#primitive-storage-bindings">Primitive storage bindings</a></li>
<li id="type-level-attributes"><a id="type-level-attributes-development"></a><a href="format-details.html#type-level-attributes">Type-level attributes</a></li>
<li id="local-enums"><a id="local-enums-development"></a><a href="format-details.html#local-enums">Local enums</a></li>
<li id="enum-valued-attribute-data"><a id="enum-valued-attribute-data-development"></a><a href="format-details.html#enum-valued-attribute-data">Enum-valued attribute data</a></li>
<li id="grapheme-storage"><a id="grapheme-storage-development"></a><a href="format-details.html#grapheme-storage">Grapheme storage</a></li>
<li id="nested-declarations"><a id="nested-declarations-development"></a><a href="format-details.html#nested-declarations">Nested declarations</a></li>
<li id="value-overrides"><a id="value-overrides-development"></a><a href="format-details.html#value-overrides">Value overrides</a></li>
<li id="carrier-storage"><a id="carrier-storage-development"></a><a href="format-details.html#carrier-storage">Carrier storage</a></li>
<li id="scalar-field-storage"><a id="scalar-field-storage-development"></a><a href="format-details.html#scalar-field-storage">Scalar field storage</a></li>
<li id="owned-string-storage"><a id="owned-string-storage-development"></a><a href="format-details.html#owned-string-storage">Owned String storage</a></li>
<li id="nominal-static-imports"><a id="nominal-static-imports-development"></a><a href="format-details.html#nominal-static-imports">Nominal static imports</a></li>
<li id="core-object-signatures"><a id="core-object-signatures-development"></a><a href="format-details.html#core-object-signatures">Core Object signatures</a></li>
<li id="reference-type-tests"><a id="reference-type-tests-development"></a><a href="format-details.html#reference-type-tests">Reference type tests</a></li>
<li id="imported-instance-calls"><a id="imported-instance-calls-development"></a><a href="format-details.html#imported-instance-calls">Imported instance calls</a></li>
<li id="local-value-boxing"><a id="local-value-boxing-development"></a><a href="format-details.html#local-value-boxing">Local value boxing</a></li>
<li id="floating-arithmetic"><a id="floating-arithmetic-development"></a><a href="format-details.html#floating-arithmetic">Floating arithmetic</a></li>
<li id="generic-declarations"><a id="generic-declarations-development"></a><a href="format-details.html#generic-declarations">Generic declarations</a></li>
<li id="generic-defaults-in-extended-cli"><a id="generic-defaults-in-extended-cli-development-2026-11-21"></a><a href="format-details.html#generic-defaults-in-extended-cli">Generic defaults in extended CLI</a></li>
<li id="constructed-generic-fields"><a id="constructed-generic-fields-development-2026-11-21"></a><a href="format-details.html#constructed-generic-fields">Constructed generic fields</a></li>
<li id="constructed-generic-calls"><a id="constructed-generic-calls-development-2026-11-21"></a><a href="format-details.html#constructed-generic-calls">Constructed generic calls</a></li>
<li id="wide-integers-in-extended-cli-2026-11-21"><a id="development-wide-integers-in-extended-cli-2026-11-21"></a><a href="format-details.html#wide-integers-in-extended-cli-2026-11-21">Wide integers in extended CLI (2026-11-21)</a></li>
<li id="constructed-generic-field-storage-2026-11-21"><a id="development-constructed-generic-fields-2026-11-21"></a><a href="format-details.html#constructed-generic-field-storage-2026-11-21">Constructed generic field storage (2026-11-21)</a></li>
<li id="readonly-instance-fields-2026-11-21"><a id="development-readonly-instance-fields-2026-11-21"></a><a href="format-details.html#readonly-instance-fields-2026-11-21">Readonly instance fields (2026-11-21)</a></li>
<li id="init-only-setter-persistence-2026-11-21"><a id="development-init-only-setter-persistence-2026-11-21"></a><a href="format-details.html#init-only-setter-persistence-2026-11-21">Init-only setter persistence (2026-11-21)</a></li>
<li id="array-fields-and-executable-array-bodies-2026-11-21"><a id="development-array-fields-and-executable-array-bodies-2026-11-21"></a><a href="format-details.html#array-fields-and-executable-array-bodies-2026-11-21">Array fields and executable array bodies (2026-11-21)</a></li>
<li id="argument-stores-and-string-construction-2026-11-21"><a id="development-argument-stores-and-string-construction-2026-11-21"></a><a href="format-details.html#argument-stores-and-string-construction-2026-11-21">Argument stores and String construction (2026-11-21)</a></li>
<li id="runtime-value-storage-2026-11-21"><a id="development-runtime-value-storage-2026-11-21"></a><a href="format-details.html#runtime-value-storage-2026-11-21">Runtime Value storage (2026-11-21)</a></li>
<li id="native-integers-2026-11-21"><a id="development-native-integers-2026-11-21"></a><a href="format-details.html#native-integers-2026-11-21">Native integers (2026-11-21)</a></li>
<li id="static-storage-2026-11-21"><a id="development-static-storage-2026-11-21"></a><a href="format-details.html#static-storage-2026-11-21">Static storage (2026-11-21)</a></li>
<li id="unit-storage-2026-11-21"><a id="development-unit-storage-2026-11-21"></a><a href="format-details.html#unit-storage-2026-11-21">Unit storage (2026-11-21)</a></li>
<li id="generic-category-constraints-2026-11-21"><a id="development-generic-category-constraints-2026-11-21"></a><a href="format-details.html#generic-category-constraints-2026-11-21">Generic category constraints (2026-11-21)</a></li>
<li id="closed-families-2026-11-21"><a id="development-closed-families-2026-11-21"></a><a href="format-details.html#closed-families-2026-11-21">Closed families (2026-11-21)</a></li>
<li id="nested-generics-2026-11-21"><a id="development-nested-generics-2026-11-21"></a><a href="format-details.html#nested-generics-2026-11-21">Nested generics (2026-11-21)</a></li>
<li id="pointer-storage-2026-11-21"><a id="development-pointer-storage-2026-11-21"></a><a href="format-details.html#pointer-storage-2026-11-21">Pointer storage (2026-11-21)</a></li>
<li id="runtime-type-handles-2026-11-21"><a id="development-runtime-type-handles-2026-11-21"></a><a href="format-details.html#runtime-type-handles-2026-11-21">Runtime type handles (2026-11-21)</a></li>
<li id="nominal-generic-bounds-2026-11-21"><a id="development-nominal-generic-bounds-2026-11-21"></a><a href="format-details.html#nominal-generic-bounds-2026-11-21">Nominal generic bounds (2026-11-21)</a></li>
<li id="class-library-namespaces-2026-11-21"><a id="development-class-library-namespaces-2026-11-21"></a><a href="format-details.html#class-library-namespaces-2026-11-21">Class-library namespaces (2026-11-21)</a></li>
<li id="generic-methods-in-the-development-cli-profile"><a href="format-details.html#generic-methods-in-the-development-cli-profile">Generic methods in the development CLI profile</a></li>
<li id="dependent-function-signatures"><a id="dependent-function-signatures-development"></a><a href="format-details.html#dependent-function-signatures">Dependent function signatures</a></li>
<li id="closed-structural-tuple-fields-2026-12-02"><a href="format-details.html#closed-structural-tuple-fields-2026-12-02">Closed structural tuple fields (2026-12-02)</a></li>
<li id="callable-field-imports-2026-12-02"><a href="format-details.html#callable-field-imports-2026-12-02">Callable field imports (2026-12-02)</a></li>
<li id="structural-union-fields-2026-12-02"><a href="format-details.html#structural-union-fields-2026-12-02">Structural union fields (2026-12-02)</a></li>
<li id="generic-union-field-substitution-2026-12-02"><a href="format-details.html#generic-union-field-substitution-2026-12-02">Generic union field substitution (2026-12-02)</a></li>
<li id="intersection-field-persistence-2026-12-02"><a href="format-details.html#intersection-field-persistence-2026-12-02">Intersection field persistence (2026-12-02)</a></li>
<li id="intersection-namespace-function-imports-2026-12-02"><a href="format-details.html#intersection-namespace-function-imports-2026-12-02">Intersection namespace-function imports (2026-12-02)</a></li>
<li id="pointer-field-imports-2026-12-02"><a href="format-details.html#pointer-field-imports-2026-12-02">Pointer field imports (2026-12-02)</a></li>
<li id="return-type-projection-fields-2026-12-02"><a href="format-details.html#return-type-projection-fields-2026-12-02">Return-type projection fields (2026-12-02)</a></li>
<li id="scoped-nominal-intersection-operands-2026-12-02"><a href="format-details.html#scoped-nominal-intersection-operands-2026-12-02">Scoped nominal intersection operands (2026-12-02)</a></li>
<li id="imported-explicit-interface-mappings-2026-12-02"><a href="format-details.html#imported-explicit-interface-mappings-2026-12-02">Imported explicit interface mappings (2026-12-02)</a></li>
</ul>
</details>
