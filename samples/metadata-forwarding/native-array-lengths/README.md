# Native-sized allocation length provider

Provider.rvn returns a native-sized count. Compile it against full extended core,
then use metadata tests `--native-length-raven PROVIDER.dll OUTPUT.dll` to author an
allocation caller using that count directly. Both engines return 42.

This qualifies the runtime boundary. Array<T>.Create still takes an Int32 parameter;
this sample does not add a new source allocation overload. Separate authored fixtures
cover Byte/Int32/String/jagged allocation and invalid full-width counts.
