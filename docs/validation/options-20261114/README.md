# Neo.Options foundation — 2026-11-14

Author-directed follow-up to asynchronous append/logging: minimal .NET-style options,
Configuration and DI support, and a sample. These are development APIs, not a claim
of complete Microsoft.Extensions.Options parity.

## Qualification

- Contract consumer passes in native, interpreter and JIT: configure ordering,
  named ordinal isolation, first-registration preservation, lazy default caches,
  singleton/scoped DI lifetimes, root-scope rejection, independent snapshot caches,
  reload replacement, stable prior values, named invalidation, listener ordering,
  listener/source disposal and collection with a live monitor.
- OptionsIntro uses JSON/environment configuration, explicit typed binding and a DI
  consumer. It demonstrates current monitor values versus cached defaults, existing
  scopes and new scopes, without modifying its JSON file. See sample-results.json.
- Native inventory boundary test passes at 2,048 types and rejects 2,049; the method
  budget remains 8,192. The previous 1,024-type limit rejected the 1,029-type graph.
- Four class-library layout checks and four native API snapshot checks pass. The
  matching snapshot includes all public Options declarations and manual source links
  where the native renderer omits generic/extension declaration locations.

Evidence is macOS ARM64. Windows and concurrent mutation are not qualified here.
No website build or performance claim is made. The contract run's original JSON
retains `passed: false` because the subsequent sample build initially hit an empty
collection-literal lowering gap; all three contract cases in that report passed.
The separately recorded sample run uses an explicit ArrayList and a local parsed
value to avoid current native lowering gaps. The validator now offers `--component`
so the unchanged successful contract cases need not be rerun to test the sample.
Its build timeout was subsequently increased to 600 seconds; recorded run hashes
preserve the validator versions actually used.

## Reproduction and inputs

Build the three projects under extensions/Neo.Options/src with the matching bundled
Raven 4f7619fd8-working compiler and `--no-build-references`, after their dependencies.
Build source codegen with `cargo build --release -p neoclr-codegen`. Compose the
verified asynchronous logging bundle with `compose-inputs.py --base-bundle ...
--output <fresh-bundle> --codegen target/release/neoclr-codegen`. The local qualified
bundle is `target/options-20261114/bundle`; result files fingerprint binaries and inputs.

```sh
python3 scripts/validate-options.py --bundle <matching-bundle> --output <fresh-directory>
cargo test -p neoclr-codegen inventory_bounds_tests
python3 -m unittest discover -s scripts -p 'test_class_library_layout.py'
python3 -m unittest discover -s scripts -p 'test_native_api_snapshot.py'
python3 scripts/build-api-docs.py --refresh api-docs/reference/NeoCLR.CoreProbe.dll --check
```

Audit uses `Audit.csproj -p:RavenBinaryRoot=<bundle>/sdk/tools/rvnc` to bind the matching
compiler and RavenDoc binaries. Interface class constraints and same-name nongeneric
facade imports remain bridge gaps documented in the [design](../../design/options-foundation.md).
Explicit factories and binding delegates are required. Automatic reflection binding,
post-configuration, validation/startup validation and general change tokens remain
unimplemented. See [the API contract](../../../api-docs/options.md).

A subsequent [DI registration callback sample](../options-di-registration-20261114/README.md)
encapsulates registration and applies a caller lambda after configuration binding.
The evidence above remains the original foundation qualification.
