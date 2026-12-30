# Local startup measurements

Elapsed seconds from process launch through verified exit (console) or first verified response (HTTP). Each cell is the median of two measured processes.

| Case | default | no-r2r | no-tier | quick | no-quick | lazy | eager |
| --- | --- | --- | --- | --- | --- | --- | --- |
| entry | 0.031 | 0.048 | 0.029 | 0.030 | 0.031 | 1.523 | 1.477 |
| hello | 0.037 | 0.065 | 0.037 | 0.036 | 0.041 | 1.707 | 1.759 |
| collections | 0.043 | 0.107 | 0.057 | 0.044 | 0.043 | 3.214 | 4.981 |
| reflection | 0.038 | 0.077 | 0.039 | 0.040 | 0.041 | 1.832 | 1.981 |
| di | 0.049 | 0.121 | 0.063 | 0.047 | 0.061 | 2.894 | 3.242 |
| http | 0.215 | 0.672 | 0.282 | 0.192 | 0.341 | 285.674 | 364.657 |
| database | 0.259 | 0.650 | 0.473 | 0.260 | 0.530 | 217.291 | 275.828 |

## Process cost

Median process CPU seconds (user + system), followed by process peak RSS in MiB, through exit. Server CPU includes both requests and shutdown. Raw rows preserve both repetitions and every policy.

| Case | CoreCLR default | neoCLR lazy | neoCLR eager |
| --- | --- | --- | --- |
| entry | 0.029 / 43 | 1.458 / 514 | 1.444 / 513 |
| hello | 0.035 / 43 | 1.630 / 516 | 1.653 / 512 |
| collections | 0.038 / 43 | 2.015 / 520 | 2.050 / 509 |
| reflection | 0.035 / 43 | 1.772 / 519 | 1.899 / 494 |
| di | 0.046 / 43 | 2.797 / 552 | 3.151 / 578 |
| http | 0.225 / 90 | 256.917 / 1524 | 324.108 / 1561 |
| database | 0.268 / 110 | 214.162 / 2135 | 272.367 / 2319 |

## Request milestones

Median seconds for each observed interval. The two request intervals include one local process sample taken after the preceding marker.

| Case | Policy | Launch to listener | Listener to first verified response | First to second verified response |
| --- | --- | --- | --- | --- |
| http | default | 0.147 | 0.068 | 0.008 |
| http | no-r2r | 0.459 | 0.213 | 0.010 |
| http | lazy | 276.543 | 9.131 | 0.314 |
| http | eager | 364.629 | 0.029 | 0.009 |
| database | default | 0.108 | 0.151 | 0.010 |
| database | no-r2r | 0.337 | 0.313 | 0.011 |
| database | lazy | 206.446 | 10.845 | 0.160 |
| database | eager | 275.782 | 0.046 | 0.029 |

## Compilation work

Separate diagnostic launches. CoreCLR cells show JIT method-load count and KiB of generated code. neoCLR cells show managed body count, emitted KiB including helpers and trampolines, and Cranelift thread CPU seconds. Server totals include both requests.

| Case | CoreCLR default | CoreCLR without R2R | neoCLR lazy | neoCLR eager |
| --- | --- | --- | --- | --- |
| entry | 18 / 1.6 | 2,013 / 566.1 | 1 / 1.3 / 0.001 | 1 / 1.2 / 0.001 |
| hello | 18 / 1.6 | 2,014 / 566.2 | 3 / 4.5 / 0.002 | 4 / 8.8 / 0.003 |
| collections | 18 / 2.0 | 2,036 / 569.3 | 11 / 24.9 / 0.009 | 15 / 30.8 / 0.011 |
| reflection | 18 / 2.0 | 2,020 / 567.6 | 39 / 103.0 / 0.035 | 57 / 122.9 / 0.040 |
| di | 69 / 19.5 | 2,237 / 629.1 | 168 / 691.6 / 0.269 | 484 / 1356.1 / 0.577 |
| http | 580 / 156.7 | 9,343 / 2488.1 | 2,037 / 14352.2 / 5.911 | 9,196 / 60263.8 / 28.651 |
| database | 2,381 / 694.9 | 11,956 / 3222.0 | 2,590 / 17957.9 / 8.574 | 9,999 / 65269.0 / 29.180 |

## Linking and first-use work

Seconds elapsed in the diagnostic build. Specialization is included in linking. Queue plus reply is measured handoff time. Caller wait also includes lowering, compilation, import checks and publication.

| Case (lazy) | Metadata load | Link and verify | Specialize | IL lowering | Publish | Handoff | Caller wait |
| --- | --- | --- | --- | --- | --- | --- | --- |
| entry | 0.080 | 1.279 | 0.028 | 0.000 | 0.000 | 0.000 | 0.001 |
| hello | 0.071 | 1.367 | 0.035 | 0.000 | 0.000 | 0.000 | 0.002 |
| collections | 0.073 | 1.427 | 0.032 | 0.001 | 0.000 | 0.000 | 0.011 |
| reflection | 0.073 | 1.449 | 0.050 | 0.003 | 0.000 | 0.000 | 0.040 |
| di | 0.082 | 1.833 | 0.122 | 0.026 | 0.001 | 0.002 | 0.295 |
| http | 0.221 | 137.201 | 48.509 | 11.658 | 0.018 | 0.032 | 17.659 |
| database | 0.240 | 157.041 | 55.266 | 16.688 | 0.027 | 0.054 | 26.665 |
