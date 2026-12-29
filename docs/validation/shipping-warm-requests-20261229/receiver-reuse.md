# Receiver reuse during shipping app specialization

The two passes built **15,168 receiver lists**. Each pass produced only 27 distinct ordered lists. All 27 second-pass lists had a first-pass counterpart with exactly the same members, but **none matched in order**. Conformance showed complete overlap across passes.

| Operation | Initial roots | With task-queue root | Distinct keys shared across passes |
| --- | ---: | ---: | ---: |
| Receiver list builds (distinct) | 7,584 (27) | 7,584 (27) | 0 ordered lists |
| Positive conformance checks | 37,794 | 37,794 | 2,297 positive pairs |
| Negative conformance checks | 14,156,699 | 14,156,699 | 884,723 negative pairs |

**Receiver lists.** Each pass repeated 7,557 builds. The 39 Object display builds used 13 lists and the other 7,545 builds used 14. Within each of the 14 waves, successive builds in the same mode always agreed. Reusing an inventory in the current wave and mode is the first optimization to test. Its inputs still need to be tracked as new shapes are discovered. Substituting a first-pass list based only on membership would change visit order in the second pass.

**Conformance.** Of 14,194,493 checks per pass, 13,307,473 repeated a pair already checked in that pass. There were 35,497 repeated positives and 13,271,976 repeated negatives. Every pair seen in pass two had already been answered in pass one, with zero conflicting answers within or between passes. An unbounded cache shared by the two passes would avoid an additional 887,020 first checks compared with resetting it each pass. Most of its entries would hold negative answers. Measure memory and lookup cost against elapsed time before adopting that cache, and scope any reuse to the same immutable metadata inputs.

## Measurement

Two private lazy JIT processes at `c1ac4fc0d` linked the same shipping assembly with the same dependencies and host roots. The second specialization pass adds the task-queue root. These counts describe the linker shared by both JIT modes. The probe observes the original decisions after each receiver list is built and after each conformance check returns. It adds no cache.

An inventory matches only when every receiver has the same metadata type in the same position, including generic arguments. The probe records whether the contract uses the constructed receivers alone (Object display) or extends them with record shapes. For conformance, it records the receiver, target and actual Boolean returned by `implements_interface`, including class targets and the separate string and scalar paths. A negative is the existing check’s answer for this joined module. During analysis, full serialized types reconcile pass-local IDs.

The probe and control processed 11,392 and 11,395 methods in their respective first and second passes. Their selected module and full linker report matched byte for byte (119,800,075 bytes, SHA-256 `e5ac1aadd124d34c5741b3d0406e8cf2b88582fc30b61af70d3ddde9aba2d148`), also matching the [previous baseline](specialization-phases.json). Both private processes served the English parcel quote page and returned the expected 120.00 quote for 2.5 kg to Sweden. The counts measure repeated work; a startup speedup has yet to be measured.

## Reproduction

1. In a private checkout of the measured revision, apply [the control patch](specialization-control.patch) using `git apply --unidiff-zero`. Build a release `neoclr-codegen` and save the control binary.
2. Apply [the receiver probe](receiver-reuse.patch) on top with the same command. Rebuild and save the probe binary.
3. Run each binary against the [shipping sample](../../../samples/web/shipping/README.md) with the same assemblies and roots, separate private ports, `NEOCLR_JIT_LAZY=1` and distinct `SPEC_OUTPUT` files. For the probe, set `SPEC_COUNTS` to an existing writable directory.
4. Use `cmp` on the two output files, which contain the selected module and full linker report. Run `python3 analyze-receiver-reuse.py receivers-1.json receivers-2.json` with paths to the probe files. The [summary](receiver-reuse.json) records the resulting counts.
