# Captured interpolation in a structured log

The [Raven sample](Main.rvn) sends an event with ID 42 through the ordinary
`Logger.Log<TState>` contract. The sink reads the integer `7` from the
`status` field. Invoking the text formatter produces `Status [  07]`.
The second half checks capture and display side effects across composition,
repeated rendering, disabled holes, and left-to-right evaluation when enabled. The [overload checks](OverloadChecks.rvn) exercise the capture preference and ordinary string calls.

Build StructuredLogging.rvnproj with the development Raven compiler and matching
neoCLR bundle. Run the resulting assembly with System.Runtime and
Neo.Logging.Abstractions on the interpreter or JIT.
