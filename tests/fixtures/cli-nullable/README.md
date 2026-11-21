# Nullable annotation fixtures

Generated 2026-11-21 by NullableAnnotationChecks using NEOCLR_NULLABLE_EXTENDED_ARTIFACT,
and Raven unified main compiler source baseline 8b49fc998 with the matching metadata API.
Sources: samples/metadata-forwarding/nullable-annotations/{Library,Consumer}.rvn.

NullableContracts.dll covers scalar/vector flags and return-only annotations. InvalidFlags,
InvalidVectorLength and InvalidProlog deliberately corrupt standard attribute blobs.
RavenNullable.dll is an independently compiled library; RavenNullableConsumer.dll imports
it and executes a nullable reference call. See docs/validation/cli-nullable-20261121/README.md.
