# Imported generic interface upcasts

Generate with metadata-test mode `--extended-generic-upcasts`, implemented by
ExtendedGenericUpcastChecks.cs. Leaf<T> inherits Middle<T>, which inherits Parent<T>.
The consumer returns Leaf<int> as Parent<int> and executes on the CLR. Negative
fixtures reverse the conversion or change the result argument to Int64; neither
is an implicit conversion. The Rust regression decodes, links and executes the
valid provider/consumer and rejects both invalid signatures.
