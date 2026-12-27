# Associated types across assemblies

Build the SDK core with the Raven compiler under test. Pass its rvnc.dll as
`--compiler` and the matching SDK directory as `--sdk` to each Python fixture.

- `verify_reader.py` compiles a generic configuration reader, then imports it into an app. The app checks integer success, byte overflow and culture-specific decimal parsing. It exercises Date, TimeOfDay and LocalDateTime with both Parse overloads, including typed failures, Arabic-Indic digits and 100 ns precision.
- `verify_fallible_decoder.py` compiles a cursor, decoder, filter and app separately. It checks both associated members, the error offset, clean exhaustion and diagnostics for missing or conflicting bindings.

Each consumer runs on the interpreter and JIT. The primitive parsing suite also tests all thirteen numeric conformances and an application-defined parsing error.

## Other SDK contracts

Run `verify_sdk_candidates.py` with the same SDK and compiler arguments. The consumer injects a formatter by its decimal value and string options, delegates to DecimalFormatter through the caller's FormatWriter and checks the Swedish decimal separator. Its union implements an imported contract with the associated members declared in residual, output order. The consumer reads the integer success and string failure independently.

Keep the generic Formatter contract for now. LengthFormatter already accepts an interface by value and options, independently of the concrete formatter. Switching that interface to associated types would require one consistent value/options pair per implementing type. The probe demonstrates the existing injection scenario with either spelling.

System.Propagatable also participates in Raven's binding of the propagation operator. Extracting values through the candidate interface tests the library contract. Migrating the operator requires its binder to resolve Output and Residual by declaration name and validate the carrier's extraction and reconstruction methods. The fixture compiles the generic extractor in a second library and closes its type parameters in the application. An initial probe placing the contract and extractor in the same source file received `NEOMETA001` during native emission.
