# Read a neoIL program

<a id="neoil-the-assembler-representation"></a>

neoIL is the assembly language for neoCLR. Use it to see which instructions
a function executes and which types its signature preserves. The example below
calls `AddTwo` through a callback with the argument `40` and returns `42`.

Raven can emit a compiled module directly. To follow the instructions by
hand, start with the [complete neoIL sample](https://github.com/marinasundstrom/neoCLR/blob/main/samples/neoil-tour/main.neoil).
Keep track of the values on the evaluation stack as you read.

## A module and a function

The first two lines name the module and select `Main` as its entry point.

```neoil
{{NEOIL_TOUR}}
```

Directives begin with a dot. `.end` closes a declaration. Parameters use
`Type name`. The arrow `->` introduces the return type. Type keywords such as `int32`,
`string` and `void` are aliases for System types. Fully qualified names such as
`System.Int32` can also be used.

Follow `AddTwo` with `value` set to `40`. The rightmost value is on top.

| Instruction | Stack afterwards | What happened |
| --- | --- | --- |
| `ldarg value` | `40` | Load the argument. |
| `ldc.i4 2` | `40, 2` | Push the constant. |
| `add` | `42` | Replace both numbers with their sum. |
| `ret` | Empty | Return `42` to the caller. |

## Structural function types

Here is the entry point from the same executable sample:

```neoil
{{NEOIL_FUNCTION}}
```

`fn<int32,int32>` takes one integer and returns an integer. The last type
is the result. `function.bind` connects this signature to `AddTwo` and
`stloc transform` saves the function in a local variable.

After `Complete` returns, `ldloc transform` puts the function back on the
stack. `Invoke` calls it with `40` and leaves `42` for `ret`. You can store
another function with the same signature in `transform`.
[Function types](../functions/) explains what a binding keeps alive.

<a id="void-is-a-type-a-direct-return-has-no-result"></a>

## What does a void call leave on the stack?

```neoil
{{NEOIL_VOID}}
```

`Identity<T>` returns the value it receives. When `T` is `void`, `ldvoid`
supplies that value and `stloc result` stores the returned value. The
`Complete` function itself returns with an empty stack. Its caller can
continue straight to `ldloc transform`.

<a id="other-concepts-in-the-encoding"></a>
<a id="from-text-to-execution"></a>

## Read another program

Look for `.entry` first. For each call, follow the argument types and check
what the return instruction leaves for the caller. Check the
[execution profile](../native-compilation/) before running a program that
uses [native imports](../native-interop/).
