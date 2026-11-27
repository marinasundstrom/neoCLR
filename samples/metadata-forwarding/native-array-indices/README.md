# Native array indices

Consumer.rvn reproduces Raven's current NEOMETA001 rejection of nint array indices.
It is an explicit failing compiler probe, not a working application sample.

Provider.rvn compiles and exports a native-sized index and stored value. The metadata
test command `--native-index-raven PROVIDER.dll OUTPUT.dll` authors a caller that
uses the provider's index directly for array reads and writes. That harness returns
42 in both engines. See docs/validation/cli-native-indices-20261127 for evidence.
