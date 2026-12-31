# A Raven macro that writes a navigation link

Select the development bundle with `NeoClrBundleRoot` and build from this folder
with `rvnc neoclr --project NavigationDemo.rvnproj`. Run the resulting
`bin/neoclr/NavigationDemo.dll` with the interpreter and JIT using that bundle's
native modules. Success prints `Navigation template matches handwritten UTF-8`.

With the compiler on PATH, these commands build and run the same fixture:

```sh
rvnc neoclr --project NavigationDemo.rvnproj --run "$NeoClrBundleRoot/bin/neoclr" --execution interpreter
rvnc neoclr --project NavigationDemo.rvnproj --run "$NeoClrBundleRoot/bin/neoclr" --execution jit
```

The application and the [Markdown sample](../../../samples/web/html) reference the
same [Raven macro project](../../../samples/web/html/macros/Navigation.rvn).
The current C# implementation of the Raven compiler hosts the macro on .NET. The macro uses Raven’s .NET compiler API to emit syntax that the compiler checks and compiles for neoCLR. The bootstrap project is porting the compiler to run natively on neoCLR. The inline `template! { … }` template compiles to a block of statements using the local
`html: HtmlWriter` and propagating writer errors with `?`. The enclosing function
must be able to propagate `StreamError`. The prototype accepts `h1`, `h2`, `ul`,
`li`, `a`, a bound `href`, literal text, `{name.member}` and
`{[for item in items => template! { … }]}`. The prototype streams each iteration to
the same writer. It accepts a named collection and a single iteration variable. Whitespace-only text between elements is ignored.
The macro checks matching tags and loops. Raven binds the generated identifiers
and checks member and argument types. See the [inline CMS template](../../../samples/web/html/Main.rvn).

The fixture compares every byte with a handwritten renderer and an independent
expected UTF-8 sequence for empty and populated lists, including quotes,
ampersands, angle brackets and non-ASCII text. Writing to a closed stream
propagates `StreamError.Closed`. For example, changing `</h1>` to `</h2>`
in the template produces a `VIEW001` diagnostic at the closing tag.

Run `python3 verify_editor.py` with the same development bundle selected to check the language server against the Markdown sample. It opens the document, requests template expansion, HTML and Raven completions, hovers and a loop-variable type hint, and edits the buffer without changing the source file. It waits for the semantic diagnostics pass after full-document inlay hints, then introduces an undefined local and repairs it.

On a local macOS interpreter run, six warm requests per route alternated between the original and cached apps. Median home page time fell from 1,144 ms to 381 ms and the post from 1,067 ms to 389 ms. The unchanged CSS path measured 450 ms and 343 ms respectively. The host was also running development workloads. Each request still performs file and HTTP work. Cold JIT startup for this sample takes minutes in closed-world method and dispatch selection before the listener opens.
