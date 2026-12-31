# Read a terminal fault trace

Use the neoCLR interpreter to find the function that stopped an invocation.
You need the neoCLR command-line host and the [fault trace sample](/samples/fault_trace.neoil).

## 1. Follow the calls

Open `fault_trace.neoil`. The entry point `Main` calls `Work`, which calls
`Fail`. The first instruction in `Fail` is `fault "Demonstration fault"`.

## 2. Run the program

From the directory containing the downloaded file, run:

```sh
neoclr run fault_trace.neoil --execution interpreter
```

The command exits with status 1 and writes this diagnostic to standard error:

```text
UserFault: Demonstration fault
   at Fail [instruction 0]
   at Work [instruction 0]
   at Main [instruction 0]
```

## 3. Locate the failure

Start with the first frame, `Fail [instruction 0]`. Count from zero to
find the instruction that raised `UserFault`. Read down the trace to see
who called it. Here `Work` called `Fail`, and `Main` called `Work`.

If you embed neoCLR, use `fault.code` to classify the failure and the
message to explain it to the reader. [Fault codes](/docs/faults.html)
