# Guid contracts

Run `scripts/test-runtime-library.py --suite guid --bundle <matching-bundle>
--output <fresh-directory> --mode interpreter --mode jit --mode native`.

Nine discovered cases cover known encodings, parsing/formatting, value semantics,
byte-copy ownership, UUIDv4 and UUIDv7 generation, timestamp boundaries/order and
system-clock sampling. A small entrypoint also permits isolated
terminal guards through `--guard short-bytes`, `long-bytes` and `format`; the standard
harness runs those plus four invalid UUIDv7 timestamp guards in every selected mode. See the
[qualification record](../../../../docs/validation/guid-v7-20261113/README.md).
