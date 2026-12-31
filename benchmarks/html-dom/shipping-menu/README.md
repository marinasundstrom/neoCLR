# Processing a Shipping form as HTML

Shipping reads `quote.html` at startup. The HTML DOM supplies the country options in source order. The sample rebuilds the select with localized text and the selected country, then passes that element to the HTML writer through `ToHtmlString()`. Three language catalogs and four selection states (including no selection) produce twelve reusable strings. The surrounding page keeps its existing renderer.

## Country binding cost

Median milliseconds to produce a page string with the country control bound. Each mode ran in the same process as its alternatives, once per engine on an Apple M1 running macOS 27.0.1. Times cover this binding step only.

| Strategy | JIT | Interpreter |
| --- | ---: | ---: |
| Six replacements over the original page | 0.094 | 2.156 |
| Parse the page, rebuild the menu, serialize and insert | 14.113 | 293.387 |
| Reuse the parsed template, rebuild, serialize and insert | 1.704 | 98.788 |
| Insert prepared menu markup | 0.009 | 0.354 |

Preparing the template and all four Spanish menu variants before measurement took 5.76 + 5.30 ms with JIT and 174.41 + 398.03 ms with the interpreter. These are single setup observations. Shipping pays the parse cost once and prepares the variants for all three languages.

Each process discarded one warm-up round, then measured five rounds in rotating strategy order. Each round exercised SE, FR, US and no selection using the same Spanish catalog. After each timed render, the benchmark parsed the result and verified option order, values, labels and selection. Input reads, application startup, HTTP, database access and those assertions are outside the timed interval. The legacy branch reproduces the six country substitutions from `9f70f7c49`. All strategies leave the other page bindings pending. [Individual measurements](measurements.csv)

Use a prepared fragment when many requests share a bounded set of results. For a one-off edit, the direct template path was cheaper in this form. These measurements do not separate the costs of attribute copying, element construction, writer validation and UTF-8 conversion.

## Run

From the repository root, set `NeoClrBundleRoot` to a development SDK containing the current System.Web and Shipping dependencies. The script compiles one benchmark and obtains the legacy template from the Git history.

```sh
python3 benchmarks/html-dom/shipping-menu/measure.py --execution jit
python3 benchmarks/html-dom/shipping-menu/measure.py --execution interpreter
```
