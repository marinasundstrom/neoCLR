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

`UserFault` identifies an explicit guest fault. The first frame gives the
failing instruction; the remaining frames lead back to the entry point. In an
embedding host, use `fault.code` to classify the failure. The message is for
the person reading the diagnostic. [Fault codes and host diagnostics](/docs/faults.html)
