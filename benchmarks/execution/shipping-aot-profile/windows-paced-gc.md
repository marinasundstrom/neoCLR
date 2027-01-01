# Windows x64 native HTTP collection pacing

The full Shipping app ran against a private, loopback PostgreSQL instance on a Windows Server 2022 x64 runner. The workflow built the framework and sample from source with Raven `bd4fd2812`, staged a Windows HTTP SDK and used its compiler and packaged host archives. MSVC linked two executables to the same COFF object with a 1 MiB managed heap. The second host enabled `NEOCLR_GC_PACED`. A separate clean SDK install served both Neo Web greetings. [Shipping run](https://github.com/marinasundstrom/neoCLR/actions/runs/53172386379) · [Installed greeting](https://github.com/marinasundstrom/neoCLR/actions/runs/53172628582)

Every measured request opened a new connection, posted 2.5 kg to Sweden and read the complete English quote. All 48 stress and 1,748 paced measurements returned HTTP 200, **SEK 120.00** and the same page digest. Each fresh process also served one verified quote before measurement.

| Outstanding clients | Stress median | Paced median | Quotes per policy |
| ---: | ---: | ---: | ---: |
| 1 | 1,591 ms | 72 ms | 4 |
| 4 | 8,463 ms | 247 ms | 12 |
| 8 | 13,807 ms | 426 ms | 8 |
| 4, after eight clients | 8,441 ms | 258 ms | 12 |

Three paced windows of 400 requests at four clients sustained 14.85–15.03 verified quotes/s, with p95 of 300–304 ms. At eight clients another 400 quotes succeeded at 13.89/s and p95 of 617 ms. The final 100 serial requests had a median of 74 ms. Fresh processes in reverse policy order reproduced the four-client improvement, from 7,631 ms to 239 ms. Peak process working set was 23.25 MiB under stress and 23.27 MiB over the longer paced run. These figures exclude PostgreSQL. [Per-window measurements and binary hashes](windows-paced-gc.json)

On the managed HTTP fixtures, median uninstrumented throughput rose from 57.1 to 211.2 requests/s for plain text and from 24.5 to 103.8 for JSON. Separate diagnostic runs reclaimed all 6,585 plain and 19,038 JSON allocations under each policy. [Fixture run](https://github.com/marinasundstrom/neoCLR/actions/runs/53173599259)

The Shipping assembly has the same SHA-256 as the macOS and Linux qualification input. Converting the archived Linux English response’s 33 LF line endings to CRLF reproduces the Windows page digest exactly. The prior macOS load test also used a different locale, and the Linux test used x64 emulation. Use the [shared release benchmark](../shipping-release/README.md) with one byte-preserved asset archive for comparisons across targets.
