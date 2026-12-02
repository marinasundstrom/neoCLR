# Scoped intersection fields and forwarding

Holder<T> stores First<T> & Second. Echo<U> forwards First<U> & Second.
Main constructs Both, forwards it and reads the field through Holder<int>; the
importing consumer exercises the same operations through a separate provider.
Runtime intersections are neoCLR-specific.

Use the [runner](../../../docs/validation/cli-open-intersection-fields-20261202/run.py)
and [receipt](../../../docs/validation/cli-open-intersection-fields-20261202/README.md).
