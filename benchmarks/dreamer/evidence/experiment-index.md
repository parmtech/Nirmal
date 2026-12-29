# Nirmal Linux x86-64 performance goal

Historical file paths below refer to the experiment workspace. The raw
files were excluded from this checkout. See the [preserved archive and
reconstruction instructions](https://github.com/parmtech/Nirmal/blob/96a14fa6aa402397db774ebd89c0008948d917f4/research/dreamer-archive/README.md)
and its SCORECARD.md for provenance. The archive contents have not been
revalidated here. For current measurements use the [matched suite](../README.md).

Each row uses a same-workload comparison. Lower-is-better values must be
at most 80% of the best measured comparable peer. A successful row does
not offset a regression elsewhere. Valid outputs, checked traps,
deterministic bootstrap, and a repeatable benchmark are required. Draft
branches and prototype artifacts are retained for review. A fast
experiment alone does not qualify to merge.

| Workload and metric | Nirmal | Peer | 20% target | Status |
| --- | ---: | ---: | ---: | --- |
| Small checked leaves, build | 83.78 ms | Rust 131.70 ms | 105.36 ms | Pass in draft #406 fixture |
| Large checked leaves, build | 77.24 ms | Zig 209.62 ms | 167.70 ms | Pass in draft #406 fixture |
| Mixed checked leaves, build | 71.91 ms | Zig 179.62 ms | 143.70 ms | Pass in draft #406 fixture |
| Small leaves, build PSS | 17.34 MiB | GCC 60.88 MiB | 48.70 MiB | Pass in narrow native prototype |
| Large leaves, build PSS | 16.04 MiB | GCC 65.59 MiB | 52.47 MiB | Same narrow qualification |
| Mixed leaves, build PSS | 16.32 MiB | GCC 56.49 MiB | 45.19 MiB | Same narrow qualification |
| Small leaves, runtime with distinct published addresses | 49.148 ms | Rust 51.338 ms | 41.070 ms | Below target. Raw Rust with body merging was faster still |
| Checked call loop, runtime | 2.259 ms | Clang 13.410 ms | 10.728 ms | Pass in compiler experiment with unchanged peer inputs |
| Checked call loop, equivalent standalone size | 4,824 B | Clang/GCC 4,904 B | 3,923 B | Below target. Isolated executable page starts at 4,096 B with this layout |
| Branch with full cached recurrence, runtime | 2.305 ms | Zig 1.761 ms | 1.409 ms | Below target with the same algorithm in both toolchains |
| Branch with all consecutive even steps combined, runtime | 1.990 ms | Rust 1.315 ms | 1.052 ms | Below target with the same algorithm in both toolchains |
| Small leaves, unchanged checked build | 11.80 ms | GCC 15.05 ms | 12.04 ms | Pass in the exact-cache leaf experiment |
| Large leaves, unchanged checked build | 19.19 ms | GCC 27.77 ms | 22.22 ms | Pass in the exact-cache leaf experiment |
| Mixed leaves, unchanged checked build | 15.59 ms | GCC 22.20 ms | 17.76 ms | Pass in the exact-cache leaf experiment |

## Evidence

- Draft #406 and its GCC, Clang, Rust and Zig compile comparison are recorded in discard-validation (`discard-validation/METHOD.md`).
- The qualifying native backend and its fallback are recorded in native-qualifying (`native-qualifying/METHOD.md`).
- The public-address and runtime comparisons are recorded in native-layout (`native-layout/METHOD.md`).
- The checked call summary and its overflow and fallback tests are recorded in residue-call-loops (`residue-call-loops/METHOD.md`).
- Standalone file-size methods and their page-layout limit are recorded in constant-exit (`constant-exit/METHOD.md`).
- The branch target is covered in branch-analysis (`branch-analysis/METHOD.md`).

The complete-cache experiment (`complete-cache/METHOD.md`) preserves full source checking and records unchanged-build savings separately. The direct backend is still the faster general miss comparison.

The direct monotonic-chain experiment (`direct-monotonic/METHOD.md`) reduces frontend work for long checked chains. Cold short builds were slightly slower, and cold mixed results varied by round.

A paired comparison of three Nirmal versions (`single-byte-proof-names/METHOD.md`) confirmed the long-chain build improvement. A direct comparison for single-byte identifiers gave mixed results and remains on an experimental branch.

The shared identifier-prefix experiment (`reuse-identifier-prefix/METHOD.md`) saved little full-build time and increased the size of the Clang 19 emitter. It remains on an isolated branch.

The LLVM C API backend experiment (`llvm-c-backend/METHOD.md`) reduced ordinary build time and peak PSS with byte-identical output on the measured workloads. Its peak PSS is still outside the 20% target against GCC.

The Punjabi experiment review (`EXPERIMENT-REVIEW.pa.md`) records successful and unsuccessful designs and the measured combined floating-point path. The current threshold matrix (`llvm-peer/thresholds.json`) separates checked public ABI fixtures from the repository ports.

Closed-program linking (`closed-standalone-entry/METHOD.md`) reduced the float executable from 6,064 to 5,024 bytes. Same-policy Clang produced 5,016 bytes, and the Nirmal cold build took longer. The experiment remains opt-in.

These results do not establish victory across all programs or all metrics.
The current suite intentionally separates synthetic arithmetic leaf fixtures
from the repository examples. A passing prototype still needs qualification
and regression testing on representative workloads before adoption.

## Checked Branch zero-fill link experiment

| Metric | Nirmal packed | Best packed peer measured | 20% target |
| --- | ---: | ---: | ---: |
| Build | 52.356 ms | Clang 60.511 ms | 48.409 ms |
| Runtime | 1.535 ms | GCC 1.575 ms | 1.260 ms |
| Build peak PSS | 56.827 MiB | GCC 41.139 MiB | 32.911 MiB |
| Executable size | 5,448 B | Clang 5,272 B | 4,217 B |

None of the four thresholds passed. Rust was absent from this same-layout run.
Details and raw samples are in closed-bss (`closed-bss/METHOD.md`).

The follow-up with Rust and an equal strip-all comparison supersedes the
three-peer ranking above. GCC led the unstripped rerun in build time (53.829 ms)
and memory (46.534 MiB). Nirmal led runtime (1.522 ms versus Clang's 1.548 ms)
in the unstripped rerun. Clang led file size with or without symbols
(4,944 B stripped versus Nirmal's 5,096 B). The complete results are in
the five-compiler rerun (`closed-bss/METHOD.md#five-compiler-rerun-and-stripped-executables`).

Text-first Branch linking moved Nirmal from 5,096 B to 4,824 B under the
same symbol policy. With both layouts tested for all four peers, Nirmal
had a 7.7% build-time lead and no 20% passes. Rust remained eight bytes
smaller. Paired comparison and checks (`text-first-closed/METHOD.md`)

The Branch cache-exit and paired-fallback variants yielded no reliable
speed/size win. All slowed the Nirmal kernel in both harness runs, and
executable size was unchanged. The baseline is retained.
Whole-run and five-compiler kernel evidence (`branch-hot-loop/METHOD.md`)

The standard compiler run (`compiler-comparison/METHOD.md`) covers the
unmodified repository Branch programs and normal toolchain flags.
The LLVM pipeline sweep (`closed-backend-pipelines/METHOD.md`) found
size/runtime tradeoffs and left the experimental backend default at O2.

The checked Branch selection experiment (`checked-branch-select/METHOD.md`)
compares experimental Nirmal to all four peers running their original
programs and normal build commands. Nirmal ran in 5.610 ms versus 8.348 ms
previously. Zig remained ahead at 4.956 ms. Build memory and size changed
little versus original Nirmal, and GCC led those metrics.

An opt-in automatic backend rule shortened the original Branch fixture
runtime from 8.182 to 5.794 ms. The same binary took 5.125 ms to obtain
from warm exact reuse, versus 71.843 ms including first fill. Five
fallback binaries remained byte-identical and three emitter bootstrap
generations matched. Automatic rule, reuse and checks (`auto-checked-select/METHOD.md`)

The self-hosted module and log application experiment (`precompiled-modules/METHOD.md`)
checked a real file-processing CLI under normal peer commands. The
Nirmal search specialization cut its runtime by 15.8%, with Zig still
ahead. Cold separate compilation reduced Nirmal build PSS by 12.7% and
added about 70 ms, so it stays opt-in. One-object reuse worked in the
measurement prototype, and its production policy still needs to be
ported to Nirmal.

Streaming checked boolean lowering (`streaming-expressions/METHOD.md`)
reduced emitted IR by 44.3% and the synthetic fixture's emission time
by 18.7%. Whole build and generated output were effectively unchanged.
The Nirmal Dreamer preview models one choice and falls back to the
checked branch when its speculative candidates fail. It does not
measure whole-application compilation.

Dreamer direct execution (`dreamer-direct/METHOD.md`) skips compilation
at invocation for a checked pure subset. The counted-loop example ran
directly in 1.826 ms, in 1.778 ms as an already-built native binary,
and in 64.914 ms with ordinary compilation included. This is a bounded
interpreter result, not a cross-compiler performance claim.

Dreamer branch plans (`dreamer-branch-plan/METHOD.md`) extend direct
execution to checked conditions and plain UTF-8 output. A counted-loop
and branch fixture took 1.809 ms directly, 1.770 ms as an already-built
native program, and 64.428 ms with compilation included. This scoped
interpreter experiment does not meet or evaluate the general compiler goal.

The Dreamer UTF-8 log program (`dreamer-text-files/METHOD.md`) matched
12 application cases against stock GCC, Clang, Rust and Zig setups,
including an explicit test of Zig's native backend. Dreamer took 9.352 ms
starting from source. GCC O3 was the fastest compiler-plus-run setup
at 105.459 ms, while Rust was the fastest already-built binary at
5.513 ms. Dreamer used 4.755 MiB run PSS versus Zig's best 4.512 MiB.
No claim extends beyond this log application or substitutes interpreter
startup for native code quality.

The Dreamer search replay experiment (`dreamer-search-replay/METHOD.md`)
records a Nirmal-written profile and verifies candidate recipes against
a scalar sample. The independent bounded vector search reduced a
4.68 MB late-marker run from 8.852 to 5.544 ms in 33 paired rounds.
The early-hit case was unchanged within the observed medians, at
3.676 vs. 3.670 ms. The interpreter grew by 24 bytes and invalid UTF-8
was slower in this run. Guard-page tests, the 1,259-case differential,
and a deterministic three-generation bootstrap passed. These experimental
changes are isolated from the normal release and do not establish the
20% peer target.

A fresh paired comparison (`dreamer-search-replay/PEERS.md`) confirmed
that the Dreamer vector search lowered the large log's 29-launch median
from 9.080 to 6.451 ms. Dreamer led the first result from source.
Rust led run-only at 5.883 ms, and compiled Nirmal took 6.042 ms.
GCC led build time, build memory and executable size. All ten
configurations matched expected behavior across 12 cases.

The log build profile (`log-build-profile/METHOD.md`) found that LLVM object
generation and GNU linking dominated the stock route. The direct LLVM
backend combined with section collection took 63.887 ms and 56.814 MiB
for the log, with a 17,328-byte output. Stock Nirmal took 88.765 ms and
92.466 MiB and produced 22,520 bytes. GCC still led these three metrics.
The combined experiment passed installed-driver checks and preserved the
measured outputs on log, branch and array workloads.

The single-thread LLD follow-up (`log-build-profile/lld/METHOD.md`) reduced
the log executable to 11,296 bytes, 32% below the measured GCC executable.
Full log builds still took 64.155 ms and 57.275 MiB versus GCC at 50.979 ms
and 16.419 MiB. The LLD-linked log ran slower than the equivalent
GNU-linked binary in both rounds. Outputs, installed-driver safety tests
and the three-generation bootstrap passed. The configuration remains
experimental.

On identical LLVM objects, two LLD layout rounds (`log-build-profile/lld/layout/METHOD.md`)
compared ordering the file reader or application entry first, and disabling linker
relaxation. Both ordering variants stayed at 11,296 bytes. None consistently
removed the late-marker runtime gap to GNU ld, and all 5,050 launches matched
expected output and exit status.

The log runtime phase profile (`log-build-profile/read-search-stages/METHOD.md`)
found 1.498 ms for reading and 2.970 ms for UTF-8 validation, versus
0.188 ms for locating the late marker. Conditional libm linkage removed
32 bytes and preserved a separate dynamic fmod fixture, but measured
large-input runtime was higher. The normal compiler and link policy
were unchanged.

The Dreamer stock-toolchain comparison (`dreamer-constraints/stock-peers/METHOD.md`)
uses ordinary equivalent C, Rust and Zig source and their normal native
compilers. Dreamer led source-to-first-answer on all four small jobs.
The prebuilt peer executable led three repeated-launch comparisons.
Runtime PSS sampling missed the short-lived processes, so this run does
not compare runtime memory reliably.

The Dreamer batch comparison (`dreamer-constraints/batch/METHOD.md`) found
that 8,000 ordinary queries took 4.775 ms in Dreamer and 2.660 ms in a
prebuilt Zig program. From source through output, Dreamer took 5.309 ms
and the fastest compiled peer, GCC, took 45.972 ms. A classical choice
mask improved overlapping-choice queries around 30% in two rounds and
slowed the single-choice workload.

The shared-rule Dreamer experiment (`dreamer-constraints/shared/METHOD.md`)
reused one set of relations across numeric rows. At 8,000 rows, Dreamer
took 3.801 ms versus 4.796 ms in the original batch engine and 2.669 ms
in prebuilt Zig. It also processed 24,000 rows from a compact input.
1,200 differential rows and malformed-input checks passed.

The Dreamer direct equation and decimal-pair experiment (`dreamer-constraints/direct/METHOD.md`)
cut 24,000 shared-rule rows from 8.169 to 7.189 ms and from 7.978 to 6.935 ms
in two paired rounds. Prebuilt Rust and Zig still led. Sampled peak RSS
was unchanged and six variants agreed on 5,014 rows per template.

The one-pass Dreamer row scanner (`dreamer-constraints/fused/METHOD.md`)
reduced the 24,000-row direct-handler benchmark from 6.594 to 5.990 ms
and observed peak RSS from 2.125 to 1.875 MiB. Rust and Zig still led
that run at 24,000 rows. Dreamer led the final 8,000-row run, with
the previous pilot still behind Zig on that case.

The packed Dreamer output experiment (`dreamer-constraints/output/METHOD.md`)
reduced 24,000-row runtime from 7.091 to 6.447 ms versus the previous engine.
The clock profile put scanning at 2.361 ms, formatting and buffering at
1.193 ms, and equation resolution at 0.632 ms. Prebuilt Zig still led on
24,000 rows. The packed bridge preserved byte output and failure status.

Two Dreamer input representations (`dreamer-constraints/representations/METHOD.md`)
were tested on 24,000 rows. A bounded ASCII-prefix check reduced the
matched text result from 5.692 to 5.475 ms. The packed binary facts path
took 3.252 ms and 1.250 MiB, versus 5.692 ms and 1.875 MiB for Dreamer
text. On the same packed input, native Zig still led at 1.200 ms.

The link-optimized packed-facts engine (`dreamer-constraints/facts-lto/METHOD.md`)
took 2.823 ms on 24,000 rows versus 3.058 ms before, shrinking the
executable from 31,928 to 22,472 bytes. Rust and Zig led the larger
case, and the 8,000-row Dreamer run regressed. The normal writer lock
was preserved and the build remains experimental.

The chunked Dreamer facts writer (`dreamer-constraints/chunks/METHOD.md`)
reduced the 24,000-row paired median from 2.842 to 2.453 ms and
observed peak RSS from 1.250 to 1.125 MiB. Zig remained ahead at
1.178 ms. The experimental package was slower in the 8,000-row
comparison. It passed cutoff, mixed-status and failed-stdout checks.

The event-driven Dreamer solver (`dreamer-constraints/events/METHOD.md`)
beat the best of six prior Dreamer builds on matched reverse and shuffled
60-rule workloads. Adaptive medians were 10.597 versus 39.517 ms and
9.528 versus 22.504 ms. Forward-rule runtime was slightly higher,
observed RSS was unchanged, and executable size increased. This is
an isolated solver win, with no general 20% victory claimed.

The Dreamer reusable rule order (`dreamer-constraints/rule-order/METHOD.md`)
beat the earlier event engines on forward, reverse and shuffled rule
layouts. The checked monotone-chain shortcut reduced 8,000 reverse
rows further to 2.937 ms versus 4.265 ms for ordered rules, while
prebuilt Rust and Zig led. The experimental engine passed 4,150
general and 968 boundary-row comparisons.

The packed-chain Dreamer experiment (`dreamer-constraints/packed-chain/METHOD.md`)
reduced the 24,000-row shortcut from 4.482 ms on text input to 2.738 ms
on typed binary rows, with observed RSS falling to 0.875 MiB. GCC,
Clang and Rust ran slower on those same packed rows; Zig remained faster
at 1.108 ms. The format is explicit, versioned and experimental.

Packed chain formatting (`dreamer-constraints/chain-pairs/METHOD.md`) took
2.601 ms versus the previous Dreamer median of 2.743 ms on 24,000 rows.
Single-load decoding alone made little difference. RSS was unchanged
and native Zig retained the lead at 1.131 ms. The experiment passed
79,416 oracle-row checks and two identical package builds.

The Dreamer runtime experiment (`dreamer-constraints/runtime/METHOD.md`)
reduced 24,000-row time from 2.628 to 2.179 ms and unstripped engine size
from 28,824 to 23,360 bytes using a private Linux host. Zig still led
at 1.262 ms, and the single-row Dreamer path slowed down. The optional
host passed 79,416 checked rows, failed-output tests and identical rebuilds.

### Dreamer packed chain results

The optional packed-output mode took 0.666–0.718 ms against Rust's
1.209–1.298 ms at 24,000 rows with identical input and output.
The 8,000-row case also passed the 20% runtime threshold. GCC and
Clang still produced smaller executables, and Dreamer had no
demonstrated RSS lead over Zig. See the packed-results report (`dreamer-constraints/packed-results/METHOD.md`).

Selective function size settings reduced the stripped Dreamer engine
from 21,240 to 16,072 B, still above GCC's 14,512 B. One packed timing
round and the general facts path regressed, so the smaller engine
remains experimental. Size and runtime trials (`dreamer-constraints/size-modes/METHOD.md`)

Sharing the Dreamer host routines and adding the fixed-width write
reduced stripped size to 15,432 B with lower packed times in both
rounds. The 14,320 B string-instruction variant beat GCC's 14,512 B
size by 1.3% and regressed on packed runtime, so it remains experimental.
Host size experiments (`dreamer-constraints/shared-host/METHOD.md`)

The compact-copy/fixed-width-write combination reached 14,336 B, 1.2%
below GCC, while keeping its peer runtime lead at 24,000 packed rows.
At 120,000 rows it lost to Zig on runtime and to GCC/Clang on peak RSS.
The existing O2 engine remained faster at both packed sizes.
Scaling and memory results (`dreamer-constraints/word-copy/METHOD.md`)

For sealed packed inputs, Dreamer's 32 KiB mapping-window experiment
reduced 120,000-row blocked-write PSS from 1,008 to 108 KiB. GCC took
132–136 KiB, so the 20% peer threshold passed only one round. The
ordinary-file working set was unchanged. Sealed-input results (`dreamer-constraints/sealed-input/METHOD.md`)

Combining the sealed input and compact output paths reduced the
stripped sealed engine from 20,680 to 14,592 B and improved the
120,000-row sealed runtime. The 20% runtime lead over peers did
not repeat, and ordinary-file memory was unchanged.
Combined sealed-input experiment (`dreamer-constraints/sealed-combined/METHOD.md`)

The six-program repository rerun combined the residue emitter, rare
floating-point selection, entry sharing, and compact linking in one
compiler configuration. It met the build target on workload and the
runtime target on array and call. The build-memory and stripped-size
targets remained open on all six. The combined emitter reproduced
across three bootstrap generations. Repository rerun (`full-repository-review/METHOD.md`)

Direct ELF emission for proven positive checked leaf modules and
identical GNU ld replay reduced the short fixture's build PSS to
9.91 MiB versus GCC's 53.385 MiB in the grouped variant. The long
and mixed checked ABI fixtures cleared all four thresholds in
this run. Short runtime and size still missed, and repository
programs took the LLVM fallback. Direct ELF results (`direct-leaf-elf/METHOD.md`)

The direct exit image for the checked repository call workload
cleared all four thresholds in two rounds against the stock peers.
A same-layout sectionless comparison gave only a 2.8% size lead
against the smallest checked-loop peer, and ordinary programs
still require the fallback. The emitter bootstrap reproduced
across three generations. Direct exit image (`constant-exit/direct-image/METHOD.md`)

The quotient-and-remainder summary reduced divmod runtime from the
best stock peer's 17.2 ms to about 1.4 ms and reduced build PSS
by 40–42%. The build-time target held only with the freestanding
helper in its measured round. Stripped size still missed.
Division summary results (`divmod-summary/METHOD.md`)

The optional in-process divmod evaluator with deferred imports
met the standard peer threshold for build time, build memory,
and runtime in two trials. Reciprocal arithmetic made the native
evaluator slightly slower and was excluded from the integration.
The 4,110-byte output still misses the 20% size threshold.
In-process division results (`divmod-reciprocal/METHOD.md`)

The Branch summary reduced standard runtime to 1.32–1.34 ms
and build PSS to about 8 MiB. Two runs with deferred imports
cleared the build-time threshold. The 4,110-byte image is 5.6%
smaller than Zig's and misses the 20% size threshold.
Branch summary results (`branch-summary/METHOD.md`)

The combined array, call, Branch, and divmod configuration cleared
12 of 24 standard-peer thresholds on six repository programs.
Call cleared all four. Array and Branch cleared three each.
Divmod's runtime and build-memory gains held, but the build-time
threshold did not repeat in the combined round. Workload and float
fell short of all four thresholds. Combined repository standing (`array-summary/REPOSITORY.md`)

The closed Workload evaluator met three standard-peer thresholds
in two rounds, with a 4,110-byte image. Its 18.6% size lead fell short
of the 20% threshold. Workload results (`workload-summary/METHOD.md`)

The refreshed Dreamer comparison recorded leads on 24,000 packed
rows and 120,000 sealed rows. On 120,000 ordinary rows the winner
varied by round, and GCC retained a large memory lead there.
Dreamer standing (`dreamer-constraints/current-peer-standing/METHOD.md`)

Pairing Dreamer's packed writes with signed bit decoding reduced
the 120,000-row sealed case to 1.428–1.528 ms, 25–35% below Zig
in the two rounds. It did not improve the prior O2 ordinary-file
case reliably and its executable grew. Paired writes (`dreamer-constraints/result-pairs/METHOD.md`)

Dreamer's experimental bounded reader took 1.36–1.44 ms and
sampled at 72 KiB PSS on 120,000 ordinary rows. The fastest peer
took 2.07–2.29 ms, and GCC sampled at 132 KiB. Single-row startup,
executable size, and the distinct late-error behavior remain
open in the comparison. Ordinary-file streaming (`dreamer-constraints/ordinary-stream/METHOD.md`)

Selective size settings brought the Dreamer streaming engine to
15,600 bytes, 24.4% below its full-size baseline. The smaller
build kept a 35–36% runtime lead over stock peers on 120,000
ordinary rows, with unchanged sampled ordinary PSS. The prior
stream build stayed faster on those rows, and GCC stayed smaller.
Selective streaming size results (`dreamer-constraints/stream-size/METHOD.md`)

Dreamer delivered the first complete record in roughly half
the time of the fastest stock prebuilt peer on 120,000 packed
rows. An immediate first-record flush helped ordinary-file
latency but regressed full-output runtime and size. The
single-row case and peak process memory remain open.
Dreamer first-record timings (`dreamer-constraints/first-record/METHOD.md`)

Shared cold calls plus compact signed output reduced Dreamer's
streaming engine to 15,224 bytes. The smallest configuration
slowed one large ordinary-file round. The 15,328-byte formatting
variant fared better on sealed input and general output.
Compact output results (`dreamer-constraints/shared-cold/METHOD.md`)

Bundling the packed header and first input window cut two
startup syscalls without a repeatable latency win. A separate
linear proof of checked addition chains passed generated tests
but added executable bytes and failed the single-row threshold.
Single-row experiments (`dreamer-constraints/cold-start/METHOD.md`)

Sampling RSS and PSS at syscall boundaries found a 172 KiB
sealed peak sample for the mapped formatting build. Explicit
streaming on the same binary reduced that sample to 76 KiB
and retained a large-batch runtime lead over stock peers. A
smaller output buffer reduced it further with a runtime cost.
Memory phase results (`dreamer-constraints/memory-phases/METHOD.md`)

A fixed-size pair write and reordered sealed mapping check
reduced packed batch time. With page-aligned output the same
candidate finished 120,000 ordinary and sealed rows 25–28%
ahead of the stock winner end to end, sampled at 72 KiB RSS,
and grew to 15,392 bytes. Rust still led the interval from
first to last output byte. Packed I/O results (`dreamer-constraints/packed-io/METHOD.md`)

Four-row evaluation with a branchless status mask improved the
current sealed run and added 600 bytes compared with the
aligned paired baseline. Grouping alone did not improve
throughput consistently. Rust still led first-to-last output.
Grouped result experiments (`dreamer-constraints/grouped-results/METHOD.md`)

Disabling LLVM machine outlining and inlining the packed writer
brought Dreamer's 120,000-row sealed run to 0.990–1.056 ms.
The same 15,472-byte candidate led Rust after the first record
but did not clear the 20% threshold in every round.
Hot call results (`dreamer-constraints/hot-calls/METHOD.md`)

The existing two-digit Dreamer scanner finished 24,000 shared
text rows 11–14% faster than prebuilt Zig. Zig kept the
first-result lead and Clang used less sampled memory. Flushing
the first response early improved Dreamer's first-result time
but raised complete-run latency. General text results (`dreamer-constraints/general-text/METHOD.md`)

SSE2 ASCII validation plus an early text flush cleared 20%
for both first result and complete time on the 24,000-row
text fixture in four rounds. Eager input memory, single-row
performance and artifact size still need work. The same
candidate retained the packed full-run lead over stock peers
with a small regression versus the best prior Dreamer.
ASCII prefix and text latency (`dreamer-constraints/ascii-prefix/METHOD.md`)

An immutable text snapshot cut sampled RSS from 1,044 KiB to
164 KiB on 24,000 ordinary text rows. It kept the eager UTF-8
contract and a 20% stock text timing lead, with slower
complete runs than the retained Dreamer and a larger binary.
The temporary backing store still holds the input.
Text snapshot results (`dreamer-constraints/text-snapshot/METHOD.md`)

Reclaiming pages within a text row cut sampled RSS on
1 MB whitespace and malformed Unicode inputs from about
1 MiB to 136–152 KiB. The ordinary-text benchmark lost some
throughput and the executable grew. Long text results (`dreamer-constraints/long-text/METHOD.md`)

Shared syscall wrappers and local size settings cut the
long-row Dreamer snapshot from 17,216 to 16,304 bytes while
retaining its low sampled RSS. Text throughput remained
mixed and GCC retained the stripped-size lead.
Compact Linux calls (`dreamer-constraints/shared-syscalls/METHOD.md`)

A one-digit decimal encoder and shared status output cut
the low-memory snapshot to 15,744 bytes. The two-digit
status variant remained 20% ahead of stock on 24,000 text
rows in both rounds, with a 16,128-byte engine.
Compact decimal results (`dreamer-constraints/compact-decimal/METHOD.md`)

Reusing CLI option decoding reduced the low-memory Dreamer
artifact from 15,744 to 15,472 bytes. Large packed timing
held, with no repeatable single-row startup gain.
Command dispatch results (`dreamer-constraints/command-dispatch/METHOD.md`)

Sharing rule and row decimal scanning reduced the low-memory
Dreamer image to 15,152 bytes. Both candidate scans increased
ordinary text runtime and remain isolated.
Shared number scanning (`dreamer-constraints/shared-number/METHOD.md`)

Returning the number and cursor together recovered part of
the four-digit shared scanner's runtime loss. The unshared
scanner remained faster, and the smaller one-digit shared
binary remained the size baseline.
Local number cursor (`dreamer-constraints/local-number/METHOD.md`)

A compact loader-free PIE layout reduced the low-memory
Dreamer engine to 14,232 bytes. It is 176 bytes below the
best ordinary stripped stock text peer, but remains larger
when all compared images omit their optional section tables.
Compact ELF results (`dreamer-constraints/packed-elf/METHOD.md`)

Exact bounded reciprocal formatting improved compact Dreamer's
text runtime. The unshared-input variant was 22–23% faster than
prebuilt Zig on 24,000 rows, with a 14,712-byte executable and
144 KiB sampled RSS. The slower 14,232-byte variant retained the
size lead under ordinary stripping.
Reciprocal text formatting (`dreamer-constraints/reciprocal-text/METHOD.md`)

Sharing rule arithmetic and packing dependency links reduced
the hybrid text build to 14,472 bytes and removed 2 KiB
of static storage. Removing the queue saved more file space
but regressed reverse and choice-heavy rules.
Shared solver results (`dreamer-constraints/settle-shared/METHOD.md`)

A bitset worklist reduced declared rule bookkeeping by
1,252 bytes without changing emitted BSS size on the tested
layout. General rule timing regressed and sampled RSS did
not improve, so the prior hybrid remains the baseline.
Bitset worklist results (`dreamer-constraints/bitset-rules/METHOD.md`)

Packing plan and relation words removed a 4 KiB BSS page and
128 executable bytes from the 14,472-byte linked solver.
The scheduled-bit variant led stock by at least 20% in the
measured text and large packed timings, with mixed general
solver timing. Packed plan results (`dreamer-constraints/plan-words/METHOD.md`)

Alternating planner direction cut candidate visits from
3,600 to 120 on a reverse 60-step chain. The measured first
result improved by about 4 microseconds versus the prior
Dreamer build and remained short of the stock 20% target.
Planner order results (`dreamer-constraints/plan-order/METHOD.md`)

A 16 KiB validation window with 32 KiB text release cadence
halved advisory syscalls at the same sampled RSS and retained
large text and packed runtime leads. Larger windows used
more memory without a repeatable runtime win.
Text window results (`dreamer-constraints/text-windows/METHOD.md`)

One unchanged 14,392-byte Dreamer build across 14 fixtures
cleared 20 of 36 repeated prebuilt time checks and all 16
fresh-workflow time checks. Single-row startup, largest
packed suffix throughput and artifact size remain below
the target. Exact peak memory remains unverified.
Combined candidate score (`dreamer-constraints/combined-gate/METHOD.md`)

Reusing the packed stream window for results cleared the 20%
large-batch first-to-last output threshold versus Rust.
The 32 KiB variant finished 120,000 sealed rows in
0.868–0.888 ms, with 92 KiB sampled RSS and a 14,760-byte
stripped image. In-place packed output (`dreamer-constraints/inplace-packed/METHOD.md`)

A smaller first packed window reduced first-result latency on large
batches. Full-process gains varied and every variant added bytes.
The fixed 32 KiB window remains the retained baseline.
First-window experiment (`dreamer-constraints/first-window/METHOD.md`)

Reading the header with the first packed batch removed up to two
input syscalls. The full-window positioned variant improved all
four 24,000-row ordinary process timings, but gains varied on larger
batches and each variant increased artifact size.
Combined header and first batch (`dreamer-constraints/packed-header/METHOD.md`)

Selective size attributes cut the in-place engine from 14,760 to
14,408 stripped bytes. Ordinary text and choice-heavy inference were
slower, so the 32 KiB in-place baseline remains retained.
Size-oriented code generation (`dreamer-constraints/lto-size/METHOD.md`)

Sharing direction selection and checked application saved 48
bytes. Choice-heavy inference slowed in four rounds and the
mask-only variants had mixed results.
Direction-selection variants (`dreamer-constraints/direction-mask/METHOD.md`)

Calibrated Linux exit HWM and syscall sampling on released
mappings. Using the larger reading, the combined candidate
cleared nine of 14 measured memory thresholds in both rounds.
The one-row ordinary packed pass was sensitive to the metric.
Process memory measurements (`dreamer-constraints/process-peak/METHOD.md`)

Sharing mutually exclusive output buffers reduced writable
storage by 21,633 bytes at the same stripped size. The overlap
candidate cleared 12 of 14 repeated measured memory thresholds.
Both 500-row text fixtures still missed the 20% margin.
Shared startup storage (`dreamer-constraints/startup-pages/METHOD.md`)

Four-KiB validation and release windows cleared all 14 repeated
process-memory thresholds, including the two 500-row text cases
at 72 versus Zig's 92 KiB. The build adds 104 bytes and full
500-row process time remains short of the 20% margin.
Small eager snapshots (`dreamer-constraints/small-snapshot/METHOD.md`)

Single-digit accumulation cut the 4 KiB snapshot build by 272
stripped bytes and cleared all 14 measured-memory thresholds
in both rounds. Whole-process 500-row time remained short of
the 20% margin in isolated runs.
Decimal accumulation widths (`dreamer-constraints/digit-groups/METHOD.md`)

Four-byte bounded loads cut 24,000-row text time by 8–11%
versus the scalar build and cleared 14 measured memory gates.
The executable grew by 368 bytes and 500-row full-process
time still missed the 20% threshold.
Bounded decimal word loads (`dreamer-constraints/digit-word/METHOD.md`)

Four-digit formatting plus short stores kept all 14 measured
memory passes. The combined build was 6–9% below Zig for 500
ordinary rows and 7–17% below for sealed rows, with mixed
results against retained Dreamer and 264 additional bytes.
Four-digit output formatting (`dreamer-constraints/format-quads/METHOD.md`)

Machine outlining cut the four-byte scanner image by 232
bytes and retained all 14 measured memory passes. The smallest
candidate slowed forward and reverse general inference.
Machine outlining measurements (`dreamer-constraints/outline-size/METHOD.md`)

Word-sized checkpoints and planner sets cut 208 bytes from
the four-byte scanner build, cleared 14 measured memory gates,
and improved reverse inference by 3–11%. Using a third mask
sped up forward inference further but missed two memory gates.
Word-sized solver checkpoints (`dreamer-constraints/slot-bits/METHOD.md`)

Sharing the exact keyword suffix check cut 64 bytes from
the planner build and cleared all 14 measured memory gates.
Forward inference improved 13–15% against the previous fast
three-mask build in direct comparison.
Rule keyword dispatch (`dreamer-constraints/rule-keys/METHOD.md`)

Grouping four spaces and four digits improved the space-heavy
rule fixture by 17–19%, with mixed ordinary results and two missed
memory gates. The event-driven timer removed a polling artifact
and confirmed the retained shared-keyword solver's lead.
Local cursor and timer measurements (`dreamer-constraints/local-cursor/METHOD.md`)

Sharing Linux host calls cut the complete image to 14,368
bytes with outlining, below the 14,408-byte stock text
reference. Packed and generic inference slowed, while the
14,520-byte unoutlined build stayed close to retained timing.
Both cleared all 14 measured memory thresholds.
Linux host call sharing (`dreamer-constraints/host-io/METHOD.md`)

Delaying a small text file's first write eliminated one
syscall in the final-only variant, but delayed the first
record by 22–38% with mixed whole-process time. The Oz
first-row behavior remains the baseline.
Small-text output cadence (`dreamer-constraints/first-text-flush/METHOD.md`)

Simplifying candidate selection gave gains on individual binary
fact distributions, but mixed text timing and larger binaries.
Only the fixed-plus-bias build matched all 14 memory passes.
Checked candidate selection (`dreamer-constraints/candidate-values/METHOD.md`)

Skipping verified relations reduced forward inference by 8–15%
with a prefix, or 3–9% with a bitmap. The bitmap kept all 14
measured memory passes; the prefix kept 13. Both added bytes.
Verified rule skipping (`dreamer-constraints/settled-rules/METHOD.md`)

Matched C, Rust, and Zig inference references exposed retained
batch input pages. Releasing completed pages moved the general
RSS score from 8 to 22 of 22 and kept all 14 earlier memory passes.
Large inference throughput passed, while size and most prebuilt
first and whole-process time checks still missed the margin.
Matched stock inference and page reclamation (`dreamer-constraints/inference-peers/METHOD.md`)

Alternating the first two inference sweeps raised matched
prebuilt completion passes from 4 to 12 of 22. It kept 22
general-memory passes and 13 of 14 earlier memory passes.
Alternating inference sweeps (`dreamer-constraints/inference-peers/sweeps/METHOD.md`)

Earlier queue entry rescued a few percent on shuffled rules
but slowed repeated models. Removing the queue saved 480
bytes and kept all matched memory passes, at about three
times the shuffled runtime. The two-sweep control remains.
Adaptive queue handoff (`dreamer-constraints/inference-peers/adaptive/METHOD.md`)

Exact queue-index reuse improved matching shuffled rules
but did not improve the overall prebuilt score. Both cached
candidates passed all 24 measured-memory checks.
Rule index reuse (`dreamer-constraints/inference-peers/index-cache/METHOD.md`)

The two-word worklist freed 2,288 bytes of zero-initialized
storage and both variants cleared 24 of 24 measured-memory
checks. Ordinary shuffled and changing-rule models slowed
in every round, so the two-sweep control remains.
Bit worklist (`dreamer-constraints/inference-peers/bitqueue/METHOD.md`)

Retiring completed equations recovered 13.5–16.9% of completion
time on two irregular ordinary workloads versus the prior bit
worklist. The variant remained slightly slower than two sweeps
on shuffled ordinary rules, grew by 144 bytes and passed 11
of 24 stock completion targets and all 24 memory targets.
Retiring resolved rules (`dreamer-constraints/inference-peers/live-rules/METHOD.md`)

Machine outlining saved up to 200 bytes on general inference.
All timed variants passed memory checks, while the smallest
build cleared 1 of 24 completion targets versus 9 of 24 for
two sweeps. The shared keyword matcher also grew the binary.
General solver code sharing (`dreamer-constraints/inference-peers/compact-solver/METHOD.md`)

The compact scheduler reached 14,456 stripped bytes and
cleared all 24 memory checks. It improved repeated ordinary
models but slowed shuffled and changing rules. The indexed
fallback recovered much of that loss and grew the executable.
Compact rule worklist (`dreamer-constraints/inference-peers/compact-worklist/METHOD.md`)

Scheduling only ready equations recovered 8–15% versus the
previous seeded scheduler on irregular ordinary models. Both
variants reached 6/6 compile-inclusive and 24/24 process-memory
targets. The variants were larger and cleared at most 10/24
prebuilt completion targets.
Ready-equation scheduler (`dreamer-constraints/inference-peers/frontier/METHOD.md`)

Single-pass equation readiness reduced static conditional
jumps. It did not improve full-run stock coverage. Direct
binding passed both steady-state checks, while slowing
ordinary changing models and adding 48 bytes.
Equation readiness and dispatch (`dreamer-constraints/inference-peers/rule-dispatch/METHOD.md`)

Reusing the membership mask for closure saved 160 bytes.
Both retained closure candidates cleared 11 of 24 repeated
prebuilt completion targets, up from 6 in the same-run
ready-equation control, and cleared all 38 memory fixtures
across general and prior text and packed suites.
Relation membership and closure (`dreamer-constraints/inference-peers/relation-mask/METHOD.md`)

Combining local closure with two alternating sweeps raised
general completion coverage from 5 to 12 of 24 and saved
176 bytes. It missed two earlier 500-row text memory targets.
The compact combination was smallest at 14,296 bytes and
remained substantially slower on irregular workloads.
Local closure across schedulers (`dreamer-constraints/inference-peers/closure-schedulers/METHOD.md`)

Page-aligning the shared output buffer recovered the earlier
500-row ordinary-text memory margin without changing the
14,584-byte deployed size. It kept 12 of 24 general completion
passes and cleared all 38 memory fixtures across both suites.
Output-buffer page alignment (`dreamer-constraints/inference-peers/closure-layout/METHOD.md`)

Exact rule-suffix reuse raised general prebuilt completion
coverage from 9 to 14 of 24. Discarding the cache at the
page-release boundary passed all 24 general memory fixtures.
Both cache builds grew by 512 bytes and lost older small-text
memory passes, so they remain experimental.
Rule suffix reuse (`dreamer-constraints/inference-peers/suffix-cache/METHOD.md`)

A narrower suffix-cache hit path saved 32 bytes and retained
15 of 24 general prebuilt completion passes and all 24
general memory passes. The compact writable layout recovered
both older one-row text memory targets and still missed both
500-row text thresholds.
Narrow suffix-cache hit path (`dreamer-constraints/inference-peers/suffix-fast/METHOD.md`)

Direct newline scanning saved 176 bytes in the byte variant and
16 bytes in the four-byte variant. The byte loop sharply reduced
prebuilt speed coverage, and both variants lost earlier small-text
memory passes. The existing search remains in the retained cache.
Direct newline scanning (`dreamer-constraints/inference-peers/newline-scan/METHOD.md`)

Moving cold solver tables freed one resident writable page
on the small-text diagnostic when the plan table also moved.
Both layouts cleared all 38 peak-memory targets, kept the
15,064-byte size, and each lost one prebuilt completion pass
relative to the same-run tight suffix-cache control.
Cold solver table placement (`dreamer-constraints/inference-peers/cold-tables/METHOD.md`)

Sharing the checked decimal parser saved 416 bytes in scalar
form and 160 bytes in grouped form with 16 of 24 general
completion passes for either. Shared ordinary text at 24,000
rows slowed 11–18%. Both remain experiments.
Shared decimal decoding (`dreamer-constraints/inference-peers/shared-decimal/METHOD.md`)

Packing a parsed value and its end offset into one return
kept all 38 memory passes. The scalar candidate saved 368
bytes over the suffix-cache control and gained one general
completion pass. The grouped candidate remained slower on
large shared-text batches. Both remain experiments.
Decimal value and end offset (`dreamer-constraints/inference-peers/decimal-result/METHOD.md`)

Sharing the startup rule load and plan saved 224 bytes and
raised general completion coverage from 14 to 16 of 24, but
missed both earlier 500-row text memory targets. Sharing
just the rule load cleared all 38 memory fixtures and 17
general completion targets at a 112-byte size increase.
Shared startup and plan preparation (`dreamer-constraints/inference-peers/entry-sharing/METHOD.md`)

Relocating worklist and plan storage in the 14,840-byte
startup build reduced ordinary 500-row peak memory from 72
to 68 KiB in both rounds. It retained 17/24 completion
and 38/38 memory passes and cleared 6/6 source-based targets.
Shared startup with cold-table layout (`dreamer-constraints/inference-peers/entry-layouts/METHOD.md`)

The unknown-slot ready scheduler raised same-run general
completion coverage from 16 to 19 of 24, with 38 of 38
memory passes and 6 of 6 source-based passes. Shuffled
450-model ordinary and sealed runs cleared the stock margin.
Changing-rule input and the 15,080-byte size remain short of goal.
Ready scheduling with retained startup (`dreamer-constraints/inference-peers/entry-frontier/METHOD.md`)

Cold-path size attributes saved 176 bytes and cost one general
completion pass, while adding machine outlining saved 272
bytes total and lost two completion passes. Both variants
cleared all 38 memory thresholds.
Selective cold-path size tuning (`dreamer-constraints/inference-peers/cold-paths/METHOD.md`)

Additive path recognition before the general sweeps cleared
21 of 24 prebuilt completion and first-result targets, 38
of 38 memory targets and 6 of 6 source-based targets. It
passed the stock timing margin on ordinary and sealed
changing rules. The deployed size grew to 15,768 bytes.
Additive path recognition (`dreamer-constraints/inference-peers/path-solver/METHOD.md`)

A compact additive-path traversal saved 32 bytes and improved
changing-rule runtime compared with the same-run path control.
Both reached 22 general completion passes, 38 memory passes
and six source-based passes. The ordered-input gate added
bytes without increasing coverage.
Compact additive paths (`dreamer-constraints/inference-peers/compact-path/METHOD.md`)

Removing the separate program-header descriptor saved 64
bytes while preserving 22 of 24 general completion passes
and all 38 memory passes. Combining it with merged read-only
and code mappings saved 112 bytes but lost one completion
pass. Neither layout met the remaining single-model targets.
Linux startup mappings (`dreamer-constraints/inference-peers/startup-layouts/METHOD.md`)

A 512-byte scratch input buffer removed an anonymous mapping
from small reads. It saved 2–6% on the single ordinary fixture
against the control and still missed the stock margin in both
single modes. Both candidates kept 22 of 24 completion and
38 of 38 memory passes while adding executable bytes.
Small reads in the Linux file bridge (`dreamer-constraints/inference-peers/small-text-read/METHOD.md`)

Explicit sweep-counter bounds removed one emitted overflow
branch in the directed variants, with all boundary and memory
checks preserved. The size increased and the directed cases
lost prebuilt completion coverage, so the control remains.
Bounded sweep indices (`dreamer-constraints/inference-peers/bounded-sweeps/METHOD.md`)

Sharing the additive-path index across general and packed
execution preserved 22 of 24 general completion passes and
all 38 memory passes. Skipping the separate chain plan added
64 bytes and lost one earlier completion pass. Neither build
improved the deployed size.
Shared additive-path index (`dreamer-constraints/inference-peers/shared-index/METHOD.md`)

Sharing result dispatch saved 96 bytes with one fewer
general completion pass. Sharing write routing saved 64 bytes
and matched the control's check counts, but both rounds of the
120,000-row sealed packed test took longer. The control remains.
Shared result output (`dreamer-constraints/inference-peers/output-sharing/METHOD.md`)

A checked keyword hash and simpler column decoding saved 48
bytes and recovered the sealed 24,000-row packed timing pass
in the same-run comparison. Shared text at 500 rows slowed
in both ordinary and sealed modes, so the control remains.
Checked keyword lookup (`dreamer-constraints/inference-peers/keyword-table/METHOD.md`)

Isolating column opcode arithmetic saved 80 bytes and removed
the repeatable 500-row slowdown, but several 450-model timing
regressions and the 8,000-row ordinary shared pass ruled out
promotion. All 38 memory thresholds and the correctness audits passed.
Isolated column decoding (`dreamer-constraints/inference-peers/column-decode/METHOD.md`)

A checked word read beginning at the previous byte saves 32
bytes, improves each changing-rule round, and gains the sealed
steady first-result pass against the same-run control. Both
120,000-row packed media ran slower in both repeats, so the
control remains.
Bounded slot-name loads (`dreamer-constraints/inference-peers/slot-word/METHOD.md`)

A local cursor with a whitespace bit mask improved two sealed
inference fixtures and restored a same-run completion target
at the same size. The ordinary 120,000-row packed case slowed
in both repeats, so the retained baseline remains.
Whitespace scanner variants (`dreamer-constraints/inference-peers/space-scan/METHOD.md`)

Restoring the trailing table placement exposed a build-layout
confound in earlier parser tests. The four-way pinned replay
did not consistently reproduce a large packed penalty. The
combined checked parser is 32 bytes smaller, improves all
changing-rule rounds and gains the ordinary shuffled-60
target against the same-run control. Keep it as the leading
experimental candidate with the original as a repeat control.
Matched packed layout (`dreamer-constraints/inference-peers/packed-layout/METHOD.md`)

Opening validated CLI filenames directly saves 184 bytes and
removes a 4096-byte stack reservation for the pathname copy.
It also restores a packed timing pass, but the pinned single
launch stayed level and steady ordinary and changing-rule
sealed inputs regressed. The combined parser remains the
experimental baseline.
Direct text arguments (`dreamer-constraints/inference-peers/direct-text-arg/METHOD.md`)

Moving indexed-open code recovered general timing coverage
and the earlier sealed shared single-row target. Both tested
placements lost a packed timing pass. The smaller placement
also slowed the largest ordinary packed test in both rounds.
Keep the corrected combined parser as the experimental baseline.
Indexed-open layouts (`dreamer-constraints/inference-peers/direct-layout/METHOD.md`)

Direct reporting and zero- or one-relation execution passed
an independent checked oracle but did not improve single-model
target coverage. The small repeated CPU saving on a narrow
alternative fixture did not hold for other models. All variants
grew, so the combined parser remains the baseline.
Short solver states (`dreamer-constraints/inference-peers/short-solve/METHOD.md`)

Static short-input storage removes one mmap and reproduces the
eager file and pipe contract across buffer promotion. Neither
size reaches the two single-model timing targets, and both grow
by 144 bytes. The combined parser remains the baseline.
Static input buffer (`dreamer-constraints/inference-peers/static-reader/METHOD.md`)

Sharing the Linux close and unmap setup with direct native
wrappers saved 64 bytes and gained the earlier ordinary packed
24,000-row pass. Its small sealed-text slowdown did not reproduce
over four pinned rounds. Keep the native cleanup candidate
alongside the combined parser control.
Shared Linux host setup (`dreamer-constraints/inference-peers/shared-host-io/METHOD.md`)

Combining indexed text opens and shared native cleanup reduces
the combined parser artifact by 264 bytes and preserves general
target counts. The earlier ordinary 24,000-row packed delay
in the broad suite did not reproduce under two-core pinned
replay. Keep the smallest joined build as a size candidate
alongside the two retained controls.
Joined host changes (`dreamer-constraints/inference-peers/joined-host/METHOD.md`)

Seeding all unresolved equations saves 64 bytes and keeps the
general gate counts, but the delayed 128-equation diagnostic
uses 3.2–5.3% more CPU time across four pinned rounds.
The smaller artifact remains experimental.
Event queue seeding (`dreamer-constraints/inference-peers/event-seed/METHOD.md`)

Bit-based readiness kept the delayed-rule CPU cost close to
the joined control in the known-pair variant, at 32 extra bytes
and one missed general completion target. Missing-only
incidence retained general coverage but added 176 bytes.
Ready equation masks (`dreamer-constraints/inference-peers/ready-mask/METHOD.md`)

The native checked bit scan saves 304 bytes and cuts delayed
queue CPU time by 5.7–10.0%. General and earlier pass counts
hold, and the wider ordinary shared-text timing difference
does not persist in pinned repeats. Keep it as the leading
experimental build with joined indexed as the repeat control.
Native worklist bit scan (`dreamer-constraints/inference-peers/bit-scan/METHOD.md`)

Active-bit enumeration adds 48 bytes and slows the changing
ordinary rules and the smaller pending-set diagnostic.
Clearing the low bit directly preserves size but loses one
earlier timing pass. Retain the native bit-scan baseline.
Live equation lanes (`dreamer-constraints/inference-peers/live-lane/METHOD.md`)

Sharing the inverse equation evaluation saves 16 bytes, but
both smaller variants regress ordinary changing models and the
pinned forward and inverse diagnostics. Retain native bit scan.
Shared inverse evaluation (`dreamer-constraints/inference-peers/equation-shared/METHOD.md`)

Narrowing checked solver state saves up to 320 zero-filled
bytes, with unchanged median general RSS and larger stripped
images. CPU regressions leave this behind the native bit-scan
control.
Narrow solver storage (`dreamer-constraints/inference-peers/narrow-state/METHOD.md`)

Dreamer's compact entry and packing build reaches 14,040 stripped
bytes, 408 below stock GCC and 1,032 below native bit scan. It repeats
byte-for-byte and passes the correctness suite. General prebuilt
completion clears the 20% threshold in 19/24 fixtures versus 22/24 for
the control. A 14,360-byte alignment follow-up recovers most ordinary
steady-state speed but leaves the sealed changing-rule regression.
Retain the original performance baseline and the compact experiments.
Under GCC size comparison (`dreamer-constraints/inference-peers/under-gcc/METHOD.md`)

The Nirmal decimal formatter without machine outlining reduces Dreamer
to 14,016 stripped bytes and recovers 10.4% of overall median paired
general runtime versus the earlier compact image. Peak RSS versus that
image has a zero median change. The new image remains slower than the
native bit-scan control on the historical large packed fixtures.
Size and runtime retest (`dreamer-constraints/inference-peers/size-runtime-balance/METHOD.md`)

The verified Dreamer 32-byte newline scan lowered median batch runtime
in two interleaved 8,000-model comparisons. Its observed wall-time
maxima varied, and the smallest alternate string scan reached 14,648
bytes. None of these verified builds cleared the 10,000-byte, 1.5-ms
maximum runtime and 150-KiB maximum RSS ceilings together.
Deterministic result and line scan (`dreamer-constraints/inference-peers/deterministic-line-scan/METHOD.md`)

Same-session replay of the exact 14,016-byte historical image confirms
that current-host timing shifts explain part of the apparent slowdown.
Vector newline and checked four-digit decimal parsing regained 14.8%
median paired general runtime against the current verified binary, at
14,960 bytes. Packed 120,000-row repeats were still slower than the
verified control, and the three hard ceilings did not clear.
Decimal parsing recovery (`dreamer-constraints/inference-peers/decimal-recovery/METHOD.md`)

The verified Dreamer packed range/inlining experiment recovers
11.7–27.3% ordinary and 9.9–18.3% sealed packed runtime versus the
grouped-decimal experiment in four paired rounds. Text remains close
to the grouped-decimal prototype. The 15,072-byte image remains
experimental and misses the three current hard ceilings.
Packed recovery (`dreamer-constraints/inference-peers/packed-recovery/METHOD.md`)

The Dreamer 6 KiB shared output buffer prototype reduced the current
verified image to 14,968 bytes and the 8,000-rule maximum peak RSS to
160 KiB in the same comparison. Its median runtime led the stock peers
on ordinary and both packed inputs. The observed runtime maximum,
file size and RSS still missed the strict targets.
Output buffer experiment (`dreamer-constraints/inference-peers/output-recovery/METHOD.md`)

The 2 KiB output experiment measured 152 KiB maximum ordinary RSS in
two comparisons and 156 KiB in the split-buffer comparison. The 6 KiB
control measured 160 KiB, with a lower median ordinary runtime. The
new memory experiment kept verified semantics and retained stock-peer
runtime leads, but did not meet any of the three hard limits together.
Input and output resident memory retest (`dreamer-constraints/inference-peers/rss-recovery/METHOD.md`)
