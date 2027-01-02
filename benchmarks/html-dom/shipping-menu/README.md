# Processing a Shipping form as HTML

Shipping reads `assets/quote.html` at startup. The HTML DOM supplies the country options in source order. The sample rebuilds the select with localized text and the selected country, then passes that element to the HTML writer through `ToHtmlString()`. Three language catalogs and four selection states (including no selection) produce twelve reusable strings. The surrounding page keeps its existing renderer.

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

## Neo.Benchmarking runs

The current worker registers 16 cases covering four rendering strategies and
four country selections. Each case renders the same input during warmup,
calibration and measurement. After the measured batch, the worker reparses the
last rendered page and checks the same option shape, order, values, labels and
selected state as the original comparison. Template and cache preparation still
print as a separate `prepare` line. The table above describes the earlier
rotating, same-process experiment.

Use a development SDK containing Neo.Benchmarking. The host writes a new JSON
file with raw samples, control ticks and the actual operation counts. For example:

```sh
python3 benchmarks/html-dom/shipping-menu/measure.py --execution jit \
  --trait country=SE --output menu-se-jit.json
```

A three-process macOS ARM64 check of `prepared.SE` measured 0.737 ms/op median
with JIT (0.516–0.759) and 0.454 ms/op with the interpreter (0.375–0.818).
Both ranges exceeded 20% of the median. One or more interpreter batches fell
below the 10 ms target. These measurements include callback dispatch and
correctness-token handling. Compare future runs using the same worker protocol.
