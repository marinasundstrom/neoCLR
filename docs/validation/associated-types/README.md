# Associated types across assemblies

Build the SDK core with the Raven compiler under test. Pass its rvnc.dll as
`--compiler` and the matching SDK directory as `--sdk` to each Python fixture.

- `verify_reader.py` compiles a generic configuration reader, then imports it into an app. The app checks integer success, byte overflow and culture-specific decimal parsing. It exercises Date, TimeOfDay and LocalDateTime with both Parse overloads, including typed failures, Arabic-Indic digits and 100 ns precision.
- `verify_fallible_decoder.py` compiles a cursor, decoder, filter and app separately. It checks both associated members, the error offset, clean exhaustion and diagnostics for missing or conflicting bindings.

Each consumer runs on the interpreter and JIT. The primitive parsing suite also tests all thirteen numeric conformances and an application-defined parsing error.
