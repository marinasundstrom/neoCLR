# Nominal callable types on neoCLR

The experiment uses two arithmetic operations with the same function signature.
A consumer chooses the operation type when assigning a lambda or function value.
That choice determines which overload accepts the value.

```raven
let plus: Adder<int> = (left, right) => left + right
let sum = plus(6, 7)
let kind = Kind(plus)
```

Open `Main.rvn` for the consumer and `Operations.rvn` for the two pairs of
overloads. The experimental System.Runtime defines Adder and Multiplier beside
the platform Number interface. The arithmetic library and the consumer compile
separately. Native emission of a new type with a constraint owned by another
assembly remains a separate packaging limitation.

The experimental Raven compiler generates a struct with a structural function
field, a conversion from that function type and an Invoke method. The native
metadata retains the declaration text for editor display. This representation
supports exploring assignment, calls and overloads before choosing an ABI.

After building System.Runtime with the matching experiment compiler and
installing it in a development SDK, run the fixture with
`python3 verify.py --sdk SDK_DIRECTORY --compiler PATH_TO_RVNC_DLL`.

A future Neo.Web RequestDelegate could name the callable accepted by a request
pipeline. Its signature and any change to Neo.Web are separate design decisions.

The fixture also checks the compiler diagnostics for an ambiguous bare lambda,
assignment between the two nominal types and a string argument that violates
the Number constraint. Pass `--hover-probe PATH_TO_HOVERPROBE_DLL` to check the
definition, imported type references and a local value against those same
assemblies.
