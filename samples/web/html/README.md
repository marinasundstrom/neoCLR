# Markdown pages in VS Code

Open this folder (`samples/web/html`) in VS Code. Install the Raven extension from
your neoCLR development bundle and set **Raven: Sdk Path** (`raven.sdkPath`) in
**User Settings** to that bundle’s `sdk` directory. The bundle must include
`System.Data.Yaml` and `MarkdownDocument`. The tasks use Python 3 and `dotnet`
from your PATH.

Press **Cmd+Shift+B** on macOS or **Ctrl+Shift+B** on Windows to build and serve
with the interpreter. Once the terminal prints `LISTENING`, open
[the home page](http://127.0.0.1:5080/). Edit `pages/index.md`, save and
refresh. Its YAML title supplies the browser title and the visible H1. Follow **A walk before breakfast** to read the post,
then **Field Notes** in the header to return home. Edit `pages/public/site.css` to change
the colors and typography.

**Terminal → Run Task** also offers **Build Markdown sample**, **Serve Markdown
pages (JIT)**, **Open home page in browser** and **Verify Markdown pages**. Verification uses a disposable
directory and an ephemeral port. Stop the serving task before switching engines
on port 5080.

For an environment-based setup, launch VS Code with `RAVEN_SDK_ROOT` pointing
to the bundle’s `sdk` directory. The tasks also accept `NeoClrBundleRoot`
pointing to the bundle root. An explicit Raven SDK setting takes precedence.

The current Raven compiler is written in C# and runs on .NET. It loads the sample’s Raven macro at build time. The macro uses Raven’s .NET compiler API to generate a loop and calls to `HtmlWriter`. Raven’s bootstrap project is porting the compiler to run natively on neoCLR.

At request time, the generated code runs on neoCLR. The home page takes its post order and link labels from the `posts` mapping in `pages/index.md`. Change an entry and refresh to see it. The app reuses rendered bytes for up to eight pages and checks the Markdown source before each reuse.

Open `Main.rvn` at the `html!` block. Hover over `post.Title`, or invoke completion after `post.` to explore the model. **Show Macro Expansion** displays the generated writer calls.
