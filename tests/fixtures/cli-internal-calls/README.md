# Internal-call fixtures

Generate authored fixtures with --extended-internal-calls in the metadata contract
test executable. RavenInternalCalls.dll comes from the matching sample using the host
core bootstrap and --extended-cli --library. Body/Instance/UnsupportedFlag reject on
read; UnknownService reads successfully but fails runtime binding. See
`docs/validation/cli-internal-calls-20261121/README.md` for commands and limitations.
