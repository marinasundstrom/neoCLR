# TOML 1.1 reader conformance

Build TomlCorpus.rvnproj against the development bundle, and clone
[toml-test](https://github.com/toml-lang/toml-test) at revision
`96fd088448ec0f4d9f061c730ed7854399c46faf`. Run the following for each engine,
supplying System.Runtime and System.Data as modules.

```sh
python3 docs/experiments/toml/verify.py /path/to/toml-test \
  "$NEOCLR" run /path/to/TomlCorpus.dll --execution interpreter \
  --instructions 600000000 --system "$LIB/System.runtime.neox" \
  --object-root "$LIB/System.Runtime.dll" --module "$LIB/System.Runtime.dll" \
  --module "$LIB/System.Data.dll"
```

For JIT use `--execution jit --jit-host "$JIT_HOST" --jit-compiler "$JIT_COMPILER"`
in place of the interpreter and instruction arguments. The driver uses the upstream
1.1 manifest and compares every valid document with its typed expected output.
Invalid UTF-8 fails during file decoding. Other invalid documents must fail parsing.

On macOS ARM64, both the interpreter and JIT returned the expected result for
all 720 files (218 valid and 502 invalid). The consumer matches all three
TomlValue subtypes without a fallback. A separate compilation attempting to
derive an external fourth subtype produced RAV0306.
