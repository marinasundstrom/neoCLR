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
Raven compiles and loads the plugin on .NET. The inline `html! { … }` template compiles to a block of statements using the local
`html: HtmlWriter` and propagating writer errors with `?`. The enclosing function
must be able to propagate `StreamError`. The prototype accepts `h1`, `h2`, `ul`,
`li`, `a`, a bound `href`, literal text, `@name.member` and
`@for item in items { … }`. Whitespace-only text between elements is ignored.
The macro checks matching tags and loops. Raven binds the generated identifiers
and checks member and argument types. See the [inline CMS template](../../../samples/web/html/Main.rvn).

The fixture compares every byte with a handwritten renderer and an independent
expected UTF-8 sequence for empty and populated lists, including quotes,
ampersands, angle brackets and non-ASCII text. Writing to a closed stream
propagates `StreamError.Closed`. For example, changing `</h1>` to `</h2>`
in the template produces a `VIEW001` diagnostic at the closing tag.
