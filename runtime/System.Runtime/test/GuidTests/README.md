# Guid contracts

Run `scripts/test-runtime-library.py --suite guid --bundle <matching-bundle>
--output <fresh-directory> --mode interpreter --mode jit --mode native`.

Five discovered cases cover known encodings, parsing/formatting, value semantics,
byte-copy ownership and UUIDv4 generation. A small entrypoint also permits isolated
terminal guards through `--guard short-bytes`, `long-bytes` and `format`; the standard
harness runs all three in every selected mode. See the
[qualification record](../../../../docs/validation/guid-20261113/README.md).
