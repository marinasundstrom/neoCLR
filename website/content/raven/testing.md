# Test a Raven application

Use Neo.Testing to check what your application does. In the [parcel-count sample](https://github.com/marinasundstrom/neoCLR/tree/main/samples/cli/parcel-count), a carton holds twelve items. The tests cover an empty order, a full carton and an order that needs one more carton.

## Write a test

Open `test/CartonTests.rvn` in the sample. This test passes zero items to the application’s packing function and checks the number of cartons it returns.

```raven
{{PARCEL_COUNT_FIRST_TEST}}
```

The backtick name describes the expected behavior. Mark the function with `[Test]` and return the assertion result so the runner can report a failure. For a new application, `neo init --tests` creates a starter test in the same folder.

## Run the suite

Use the standalone Neo CLI with a development SDK containing Neo.Testing. From the parcel-count project root, run:

```sh
neo test
```

With the development SDK, the terminal shows `RUN` and the test name as each case starts. Its result appears as soon as the case finishes. The CLI discovers the three tests. The summary should show three passes and zero failures. To see a failure, change the empty-order expectation from `0` to `1` and run the suite again. The failed test’s name identifies the behavior to investigate. Restore the expectation before continuing.

For parameterized cases, async tests, filters and JUnit reports, see the [testing contracts](/docs/testing.html). To measure how long a calculation takes, [write a benchmark](benchmarking.md).
