# Native text archive linkage — 2026-12-10

The macOS native project linker now requests `-Wl,-dead_strip`. The panic-abort,
no_std text archive can pull prebuilt compiler-builtins unwind metadata into a
small host; unused sections otherwise leave an unresolved `rust_eh_personality`.
Dead stripping removes the unreachable metadata while retaining referenced code.
No dummy personality routine or unwinding behavior is introduced. Windows linking
and guest metadata/compiler semantics are unchanged.

The independent C consumer `main.c` links the text-only archive and checks valid
and invalid grapheme segmentation. Without dead stripping it reproduces the missing
symbol; with it the host links and returns 42. `result.json` identifies the archive
and Clang. The migrated Web sample's four tests also pass after relinking its
unchanged native object. This is a link-layer correction, separate from generic
boxing and the Neo.Web API. The final Web qualification uses the updated build script.
