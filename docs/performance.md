# Performance

Where the time of a run goes, how it is measured, and what was done about it. All numbers are
measured; none is estimated. They are the file
[`performance.json`](data/performance.json), from which the tables and the figures of this
page are written.

## The result

- **The analysis is 3 to 5 times faster than in the first version**: 2.8 to 4.4 times
  natively on all threads, 3.5 to 4.2 times on one thread, 4.6 to 5.4 times as WebAssembly in
  Node and 2.5 to 3.7 times in the page.
- **A modeler run takes 0.1 to 4 s natively** on 20 threads for the three benchmark examples
  (117, 3823 and 793 ms) **and 0.9 to 7 s in the page** (852, 6859 and 2210 ms).
- **What is left is the simulation, where a model fires often**: 87 % of the native run of
  `seir` is its stochastic simulation, which is the work of sbmlsim-core. For the other two
  examples the analysis is still the larger part.
- **The stochastic engine of sbmlsim-core 0.107.0** is 5 to 16 % faster for the examples,
  which have 2 and 5 reactions, and 25 to 30 times faster for a model of 1000 reactions.

![The time of a modeler run of the three examples natively on 20 threads and on one thread, in the page and for the analysis alone in Node, for the first version and now, on a logarithmic axis](images/performance/whole-run.svg){ .figure }
![The time of the stages of a native run on 20 threads for the baseline, the bit preserving optimizations, the bucket sums and the current code, for the three examples](images/performance/stages.svg){ .figure }

First figure: a whole modeler run in every environment, the first version against the current
code. The run of `seir` on one thread was not measured with the first version. Second figure:
the stages of the native run on 20 threads through the [optimizations](#what-was-done); "now"
is the code "with bucket sums" with the engine of sbmlsim-core 0.107.0.

## The stages of a run

A modeler run (`efect modeler`, the Modeler page) repeats two steps for every sample size it
tests: it simulates the missing replicates, and it tests the sample for reproducibility.
At the end it writes the report.

| stage | what it does |
|---|---|
| compile the model | SBML to the compiled model of sbmlsim-core |
| simulate the replicates | the simulations of sbmlsim-core, on all threads |
| append and round the sample | the values of the new replicates are added to the sample and rounded to the significant figures |
| draw the halves | the random halves of every increment of 100 evaluations |
| evaluate the ECF rows | for every cell (variable and time) and replicate the powers of \(e^{i x \Delta\tau}\): the 100 evaluations of its term of the ECF |
| sum the halves, distances | for every half the sum of the rows of its replicates, and the distance of the ECFs of the two halves |
| fit, next size | the power law and the size to test next (below 0.05 ms, not listed further) |
| ECFs of the report | the ECF of every cell of the first half of the accepted sample |
| write the report | the JSON text and the file |

The test for reproducibility is the three stages from the halves to the distances. Its cost
grows with the replicates, the cells, and the evaluations the mean of the EFECT error needs to
converge (1800 to 3000 for the three examples below).

## How it is measured

Three benchmarks are part of the repository. Each runs the code of the product, with a clock
around its stages.

```bash
# native: the stages of the workflow of the modeler, the fastest of r runs
cargo run --release -p efect-sim --example stages -- --repeat 4 examples immigration_death seir bistable
cargo run --release -p efect-sim --example stages -- --threads 1 --repeat 2 examples immigration_death bistable

# WebAssembly in Node, one thread, for a sample of the command line
efect simulate examples/seir/model.xml --end 100 --steps 50 -n 11304 -s seir.csv
node js/bench/stages.mjs seir.csv examples/seir/efect_report.json

# the built page in Chromium: the times the page measures of its own run
(cd web && npm run build && npm run preview -- --port 4173 &)
node web/scripts/page-timings.mjs http://localhost:4173 immigration_death seir bistable
```

The native benchmark fails if the report it computes is not the committed one of the example,
bit for bit (`--unchecked` measures a change which is meant to change bits). The benchmark of
the module compares its report to the committed one to \(10^{-12}\).

The numbers are from a desktop with an Intel Core i7-12700 (8 performance and 4
efficiency cores, 20 threads), Linux, Rust 1.100, Node 24 and the Chromium of Playwright. The
machine was shared with other work, so every number is the smallest one of several rounds
(three rounds of the fastest of four runs on all threads, of two runs on one thread; two rounds
in Node; 8 to 10 rounds of three runs in the page). `perf` could not be used on the machine, so
the profile is the clock around the stages and, for the inner loops, temporary clocks around
their parts.

The three examples, with the schedule `doubling` of the numbers below: `immigration_death`
(Gillespie, 1 variable, 51 cells, 10320 replicates, 2100 evaluations), `seir` (Gillespie, 5 variables, 255 cells, 11294 replicates, 1800
evaluations) and `bistable` (differential equations with a random initial value, 2 variables,
102 cells, 10110 replicates, 3000 evaluations).

## Current numbers

These numbers and the history below are the ones of a modeler run with the schedule
`doubling`, the default until the version 0.2.0: five tests of a sample, of the sizes 100,
200, 400, 3200 and the accepted one. They are kept as the record of the optimizations, which
are measured on one workload. The benchmarks run the default schedule `pilot` today and take
`--schedule doubling` to repeat these numbers. The cost of the default schedule and of the
other tests is in [The three tests](#the-three-tests).

The current code with the stochastic engine of sbmlsim-core 0.107.0 (its commit `088da301`,
see [what changed](#the-engine-of-sbmlsim-core-01070)), measured on 2026-12-26 on the same
desktop with the same benchmarks: the smallest numbers of seven rounds of four runs on all
threads, four rounds of two runs on one thread, six rounds in Node and eight rounds of three
runs in the page. The machine carried the builds of other projects in most rounds (a load of
2 to 20 on its 20 threads), which the smallest number of many rounds removes for the short
stages and not fully for the long ones.

Native, all 20 threads:

<!-- table: current-native-all-threads -->
| stage [ms] | `immigration_death` | `seir` | `bistable` |
|---|---:|---:|---:|
| compile the model | 1.1 | 1.5 | 1.4 |
| simulate the replicates | 22.0 | 3332 | 122 |
| append and round the sample | 1.5 | 12.3 | 12.5 |
| draw the halves | 4.7 | 5.5 | 22.1 |
| evaluate the ECF rows | 12.8 | 59.4 | 94.0 |
| sum the halves, distances | 71.4 | 395 | 534 |
| ECFs of the report | 2.0 | 12.2 | 4.1 |
| write the report | 0.5 | 3.7 | 1.0 |
| fastest whole run | 117 | 3823 | 793 |
<!-- /table -->

Native, one thread:

<!-- table: current-native-one-thread -->
| stage [ms] | `immigration_death` | `seir` | `bistable` |
|---|---:|---:|---:|
| compile the model | 0.8 | 1.1 | 1.1 |
| simulate the replicates | 229 | 37384 | 1139 |
| append and round the sample | 4.2 | 25.5 | 93.2 |
| draw the halves | 4.5 | 5.1 | 18.0 |
| evaluate the ECF rows | 133 | 721 | 1032 |
| sum the halves, distances | 570 | 2953 | 3700 |
| ECFs of the report | 20.7 | 110 | 38.2 |
| write the report | 0.4 | 2.4 | 0.9 |
| fastest whole run | 964 | 41294 | 6059 |
<!-- /table -->

![The share of the simulation, the analysis and the compilation and loading in a modeler run of the three examples, natively on 20 threads and on one thread and in the page](images/performance/shares.svg){ .figure }

The simulation is most of a run of `seir` everywhere, and the analysis most of a run of
`bistable`.

The simulation stage against the engine before, measured in the same session with a build
of the commit before the change (`ade1c24`): the smallest numbers of seven rounds of each
build on all threads and of two rounds on one thread, most of them in turns:

<!-- table: current-simulation-engine -->
| simulate the replicates [ms] | engine before | engine of 0.107.0 | change |
|---|---:|---:|---:|
| `immigration_death`, all threads | 25.1 | 22.0 | -12 % |
| `seir`, all threads | 3781 | 3332 | -12 % |
| `bistable`, all threads (deterministic) | 134 | 122 | within the noise |
| `immigration_death`, one thread | 272 | 229 | -16 % |
| `seir`, one thread | 39340 | 37384 | -5 % |
| `bistable`, one thread (deterministic) | 1156 | 1139 | -1 % |
<!-- /table -->

The examples have 2 and 5 reactions, where the propensities of a firing and the tree of sums
save little: the stochastic simulations are 5 to 16 % faster, and `seir` runs 1.16 billion
firings at 349 million per second on all threads (3332 ms; 31 million per second on one
thread). The gain of the engine grows with the number of reactions (30 times for a ring of
1000 reactions in the measurements of sbmlsim-core). The deterministic simulation is not
changed. The analysis is the same code: its numbers above are the ones of the last column of
the history but for `bistable` on all threads, which was measured under more load then (987
against 668 ms now).

WebAssembly in Node, one thread (the analysis of a sample of the command line, no
simulation):

<!-- table: current-node -->
| stage [ms] | `immigration_death` | `seir` | `bistable` |
|---|---:|---:|---:|
| append and round the sample | 4.5 | 22.8 | 126 |
| test for reproducibility | 1066 | 5634 | 7420 |
| ECFs of the report | 33.3 | 170 | 59.9 |
| total | 1107 | 5827 | 7615 |
<!-- /table -->

The page, modeler runs in Chromium (19 simulation workers, 20 analysis workers), the
smallest number of each stage and the fastest whole run:

<!-- table: current-page -->
| stage [ms] | `immigration_death` | `seir` | `bistable` |
|---|---:|---:|---:|
| compile | 284 | 297 | 289 |
| load | 155 | 174 | 158 |
| simulation | 73 | 5215 | 286 |
| analysis | 312 | 1002 | 1351 |
| fastest whole run | 852 | 6859 | 2210 |
<!-- /table -->

The simulation of the page is the engine as WebAssembly: 73, 5215 and 286 ms against 79, 5261
and 291 ms with the engine before (the numbers of the history, of another day), a gain within
the noise of the measurement. "Compile" and "load" are higher than in the history (61 and
about 120 ms). The cause was not separated: in Node the instantiation of the compiler of
sbmlsim-core (10.5 MB of WebAssembly) takes 15 ms and the compilation of the model 1 ms, so
the time is the start of the module in the browser, which the load of the machine slowed
down. It is to be measured again on a quiet machine.

## The three tests

A modeler run of every [test](methods.md) with its defaults, and of the test `efect` with
both schedules, through the Python package on all 20 threads: the fastest of three runs
(`scripts/validation_study.py cost`, measured on 2026-12-27 on the same desktop). *Whole run*
is the call of `efect.modeler`, the simulation and the analysis without the compilation of
the model. The curator of the test `efect` simulates twice the size of the report, the
curator of the tests `ks` and `joint` the size of the report.

`immigration_death`:

<!-- table: tests-immigration_death -->
|  | `efect`, `doubling` | `efect`, `pilot` | `ks` | `joint` |
|---|---:|---:|---:|---:|
| replicates of the modeler | 10320 | 10176 | 3050 | 4146 |
| simulation [ms] | 29.5 | 27.1 | 6.7 | 9.4 |
| analysis [ms] | 112 | 130 | 1.0 | 3.8 |
| whole run [ms] | 142 | 157 | 7.6 | 13.2 |
| report [kB] | 217 | 217 | 26 | 296 |
| replicates of the curator | 10320 | 10176 | 3050 | 3146 |
| analysis of the curator [ms] | 114 | 165 | 0.8 | 2.7 |
<!-- /table -->

`seir`:

<!-- table: tests-seir -->
|  | `efect`, `doubling` | `efect`, `pilot` | `ks` | `joint` |
|---|---:|---:|---:|---:|
| replicates of the modeler | 11294 | 11304 | 3694 | 4170 |
| simulation [ms] | 4049 | 4388 | 1625 | 1832 |
| analysis [ms] | 543 | 1246 | 7.3 | 12.2 |
| whole run [ms] | 4592 | 5633 | 1632 | 1844 |
| report [kB] | 1076 | 1076 | 226 | 302 |
| replicates of the curator | 11294 | 11304 | 3694 | 3170 |
| analysis of the curator [ms] | 744 | 552 | 8.5 | 9.6 |
<!-- /table -->

`bistable`:

<!-- table: tests-bistable -->
|  | `efect`, `doubling` | `efect`, `pilot` | `ks` | `joint` |
|---|---:|---:|---:|---:|
| replicates of the modeler | 10110 | 9906 | 3326 | 4146 |
| simulation [ms] | 169 | 164 | 51.9 | 64.3 |
| analysis [ms] | 948 | 324 | 7.9 | 12.0 |
| whole run [ms] | 1117 | 487 | 59.9 | 76.3 |
| report [kB] | 410 | 410 | 261 | 300 |
| replicates of the curator | 10110 | 9906 | 3326 | 3146 |
| analysis of the curator [ms] | 365 | 285 | 8.1 | 9.8 |
<!-- /table -->

- **The analysis of the tests `ks` and `joint` takes 1 to 12 ms**, the one of the test
  `efect` 0.1 to 1.2 s. A distribution function is one sort of the values of a cell, where
  the test `efect` evaluates hundreds of random halves of the sample. A run of the tests
  `ks` and `joint` is its simulation.
- **Their simulation is shorter by the replicates**: the test `ks` simulates about a third
  of the replicates of the test `efect`, the test `joint` about 40 % with its calibration.
- **The two schedules of the test `efect` simulate nearly the same sample.** The schedule
  `pilot` tests two sizes instead of five, but the time of the analysis is mostly the test
  of the accepted size, and that test ends when the mean of its EFECT errors has converged,
  after a number of evaluations which varies from run to run. For `seir` the accepted size
  took 600 evaluations with the schedule `pilot` and 200 with `doubling`, for `bistable` 400
  and 1100, and the times follow. Of all 17 examples the schedule `pilot` was the faster one
  for 9 ([Validation](validation.md#cost)).
- **The report of the test `joint` is 0.3 to 0.4 MB whatever the model**, the one of the test
  `ks` is small for counts with few distinct values (`immigration_death`) and grows towards
  200 values per cell for continuous values (`bistable`).

## History: the optimizations of the analysis

The tables of this section are the measurements of the work on the analysis, with the engine
of sbmlsim-core before 0.107.0. They are kept as they were measured.

Each table has three columns:

- **baseline**: the first version (commit `9a25f16`),
- **bit preserving**: with the optimizations which change no bit of a result,
- **with bucket sums**: the code since then, which sums the halves through buckets and changes
  the last bits of the EFECT errors.

### Native

`immigration_death`, all 20 threads:

<!-- table: history-native-all-threads-immigration_death -->
| stage [ms] | baseline | bit preserving | with bucket sums |
|---|---:|---:|---:|
| compile the model | 1.0 | 1.0 | 1.0 |
| simulate the replicates | 25.3 | 24.9 | 25.6 |
| append and round the sample | 69.2 | 1.5 | 1.4 |
| draw the halves | 15.3 | 4.7 | 4.8 |
| evaluate the ECF rows | 28.2 | 13.7 | 12.8 |
| sum the halves, distances | 237 | 132 | 71.7 |
| ECFs of the report | 56.0 | 2.1 | 2.0 |
| write the report | 0.5 | 0.5 | 0.5 |
| **analysis** (all but the first two) | **406** | **155** | **93** |
| speedup of the analysis | 1 | 2.6 | 4.4 |
| fastest whole run | 435 | 181 | 121 |
<!-- /table -->

`seir`, all 20 threads:

<!-- table: history-native-all-threads-seir -->
| stage [ms] | baseline | bit preserving | with bucket sums |
|---|---:|---:|---:|
| compile the model | 1.3 | 1.4 | 1.2 |
| simulate the replicates | 3942 | 3862 | 3860 |
| append and round the sample | 313 | 12.8 | 13.8 |
| draw the halves | 18.7 | 5.9 | 6.1 |
| evaluate the ECF rows | 146 | 64.0 | 61.5 |
| sum the halves, distances | 1337 | 755 | 403 |
| ECFs of the report | 320 | 12.3 | 13.2 |
| write the report | 2.2 | 2.0 | 3.7 |
| **analysis** (all but the first two) | **2138** | **852** | **501** |
| speedup of the analysis | 1 | 2.5 | 4.3 |
| fastest whole run | 6082 | 4718 | 4373 |
<!-- /table -->

`bistable`, all 20 threads:

<!-- table: history-native-all-threads-bistable -->
| stage [ms] | baseline | bit preserving | with bucket sums |
|---|---:|---:|---:|
| compile the model | 1.4 | 2.0 | 2.0 |
| simulate the replicates | 138 | 177 | 176 |
| append and round the sample | 97.4 | 17.0 | 18.2 |
| draw the halves | 75.0 | 32.0 | 31.4 |
| evaluate the ECF rows | 235 | 133 | 138 |
| sum the halves, distances | 2202 | 1513 | 793 |
| ECFs of the report | 111 | 5.3 | 5.8 |
| write the report | 0.9 | 1.3 | 1.5 |
| **analysis** (all but the first two) | **2722** | **1701** | **987** |
| speedup of the analysis | 1 | 1.6 | 2.8 |
| fastest whole run | 2861 | 1884 | 1166 |
<!-- /table -->

`immigration_death`, one thread:

<!-- table: history-native-one-thread-immigration_death -->
| stage [ms] | baseline | bit preserving | with bucket sums |
|---|---:|---:|---:|
| compile the model | 0.7 | 0.7 | 0.7 |
| simulate the replicates | 264 | 270 | 279 |
| append and round the sample | 67.4 | 3.3 | 3.5 |
| draw the halves | 14.9 | 4.4 | 4.6 |
| evaluate the ECF rows | 345 | 123 | 134 |
| sum the halves, distances | 2159 | 1014 | 592 |
| ECFs of the report | 55.5 | 21.0 | 21.3 |
| write the report | 0.5 | 0.5 | 0.5 |
| **analysis** (all but the first two) | **2643** | **1167** | **756** |
| speedup of the analysis | 1 | 2.3 | 3.5 |
| fastest whole run | 2910 | 1438 | 1035 |
<!-- /table -->

`bistable`, one thread:

<!-- table: history-native-one-thread-bistable -->
| stage [ms] | baseline | bit preserving | with bucket sums |
|---|---:|---:|---:|
| compile the model | 1.1 | 1.1 | 1.2 |
| simulate the replicates | 1154 | 1158 | 1164 |
| append and round the sample | 89.9 | 92.1 | 95.3 |
| draw the halves | 62.3 | 17.6 | 18.3 |
| evaluate the ECF rows | 2777 | 931 | 940 |
| sum the halves, distances | 17785 | 6880 | 3847 |
| ECFs of the report | 106 | 37.5 | 38.8 |
| write the report | 0.9 | 0.8 | 0.8 |
| **analysis** (all but the first two) | **20821** | **7959** | **4940** |
| speedup of the analysis | 1 | 2.6 | 4.2 |
| fastest whole run | 21984 | 9122 | 6136 |
<!-- /table -->

The analysis of a run is 2.8 to 4.4 times faster on all threads and 3.5 to 4.2 times on one.
What is left of a run of `seir` is its stochastic simulation (3.9 of 4.4 s), which is the
work of sbmlsim-core. The simulations are not changed by this work. The 40 ms more of the
simulation of `bistable` in the last two columns are not a slower simulation:
`efect simulate` of 40000 replicates of it takes the same 1.26 to 1.29 s with the baseline and
the current build.

"Evaluate the ECF rows" is measured by evaluating the rows once more on their own, and the sums
are the rest of the test. With the bucket sums the rows are evaluated tile by tile inside the
sums, so the split of the two is less exact there than their sum.

### WebAssembly in Node

One thread; baseline / bit preserving / with bucket sums:

<!-- table: history-node -->
| stage [ms] | `immigration_death` | `seir` | `bistable` |
|---|---:|---:|---:|
| append and round the sample | 112 / 5 / 4 | 455 / 24 / 24 | 126 / 129 / 134 |
| test for reproducibility | 4767 / 1855 / 1037 | 26960 / 10706 / 5654 | 40579 / 15168 / 7380 |
| ECFs of the report | 52 / 35 / 34 | 270 / 166 / 170 | 100 / 62 / 59 |
| total | 4930 / 1895 / 1075 | 27688 / 10897 / 5855 | 40805 / 15361 / 7572 |
| speedup | 1 / 2.6 / 4.6 | 1 / 2.5 / 4.7 | 1 / 2.7 / 5.4 |
<!-- /table -->

### The page

Modeler runs of the built page in Chromium (19 simulation workers, 20 analysis workers), the
fastest run of each; baseline / bit preserving / with bucket sums. The page is the current
one in all three columns, with the analysis module of the column, so the columns differ in
the analysis only:

<!-- table: history-page -->
| stage [ms] | `immigration_death` | `seir` | `bistable` |
|---|---:|---:|---:|
| compile | 60 / 61 / 61 | 67 / 55 / 66 | 62 / 69 / 64 |
| load | 98 / 92 / 113 | 131 / 144 / 130 | 151 / 132 / 127 |
| simulation | 76 / 73 / 79 | 4918 / 5084 / 5261 | 356 / 310 / 291 |
| analysis | 755 / 406 / 301 | 3605 / 1569 / 1068 | 5353 / 2450 / 1440 |
| total | 989 / 632 / 553 | 8720 / 6852 / 6524 | 5922 / 2961 / 1922 |
<!-- /table -->

"Compile" is the compilation of the model in the page, "load" the start of the workers with
their engines. The analysis of the page runs in one worker per part of the times, each on one
thread, and merges their evaluations. It is 2.5 to 3.7 times faster than with the baseline
module, and takes 1.4 to 3.2 times as long as the native analysis on all threads.

## What was done

### Without a change of a bit

1. **Rows of four replicates at once, wide vectors.** The powers of one replicate are a chain
   in which every product waits for the one before. The chains of four replicates advance
   together, in the lanes of a vector: AVX2 on x86-64, chosen at run time, and simd128 in
   WebAssembly. The sums of the rows of a half took four rows in one pass over the sum (item 5
   replaced this pass). Every
   number is computed by the same operations in the same order as before. Rows: 1.8 to 2.3
   times faster on all threads, 2.8 to 3 times on one. Sums: 1.5 to 1.8 times on all threads,
   2.1 to 2.6 times on one. The test in WebAssembly: 2.5 to 2.7 times.
2. **All cores for the rounding, the ECFs of a report and the distance of a curator.** They
   ran on one thread, cell after cell. The ECFs of the report: 56, 320 and 111 ms to 2, 12 and
   5 ms.
3. **Rounding of whole numbers.** A stochastic simulation gives counts. A whole number below
   \(10^{6}\) has no more than six significant figures and is its own rounding, which is
   decided without a logarithm. Rounding of `immigration_death` on one thread: 67 to 3.3 ms;
   no gain for values which are not whole (`bistable`: 90 and 92 ms on one thread, 97 to 17 ms
   on all threads by item 2).
4. **A half without a sort.** The replicates of a half are marked and read in ascending order
   in one pass, in place of a sort of their indices. Drawing the halves: 2.3 to 3.5 times
   faster.

### With a change of the last bits

**5. Bucket sums.** A replicate is in about half of the halves of an increment, so the sums
of 100 halves add its row 50 times. The halves are now summed in groups of eight. Which
halves of a group hold a replicate is one byte, one of 256 cases, and the row is added once
to the sum of its case, a bucket: 13 additions per replicate instead of 50. The sum of a
half is the sum of the 128 buckets with its bit, the sum of the other half the total minus
that; bucket by bucket the group is folded to seven halves, six and so on, which takes 510
additions of a row per group. The 100 evaluations of a row are summed in tiles of 4
evaluations (8 numbers, one cache line), so that the buckets of the 13 groups of an
increment (13 x 256 x 64 bytes, 208 KiB) stay in the second cache of a core; the rows of a
tile continue the powers of the tile before. The last group of an increment of 100 halves
has 4 halves and 16 buckets.

The test for reproducibility (halves, rows and sums) against items 1 to 4: 1.7 to 1.8
times faster on all threads, 1.6 times on one, and 1.8 to 2.1 times in WebAssembly.

The order of the additions is another one, so the EFECT errors differ from the ones before
in their last bits. The reports of the examples were written again: their ECFs, sample
sizes, tested sizes and numbers of evaluations are the same, and the mean and the standard
deviation of the EFECT error changed by a relative \(2 \cdot 10^{-15}\) to \(1.3 \cdot 10^{-13}\).
The results stay deterministic: they do not depend on the number of threads, on the vectors
of the CPU or on the parts of the times a page evaluates in its workers, which tests of
`efect-core` hold.

### The engine of sbmlsim-core 0.107.0

**6. The stochastic engine of sbmlsim-core 0.107.0.** The model code has a function for the
kinetic law of one reaction. After a firing the engine evaluates the laws which read a
changed state only, keeps the propensities in a binary tree of sums and finds the reaction
which fires by a descent of the tree, where it evaluated every law and summed every
propensity before. `efect` takes this over with its dependency and changes no code of its
own for it. The simulation stage of the examples with 2 and 5 reactions: 5 to 16 % faster
([Current numbers](#current-numbers)).

The release notes of sbmlsim-core say that the numbers of a seed differ from the ones
before. For the examples they do not: the reports of all 13 examples, written again with the
new engine, are the same files to the bit, the firings of a run are the same count
(1,161,334,310 for the modeler run of `seir`), and the native benchmark, which fails on a
report which is not the committed one, passes.

With the same version the engine executes the events of a model in a stochastic simulation
(the example `dosing`) and fires a negative kinetic law in reverse on request
(`negative_propensity`). Neither is in the path of a model which does not use it.

The gain grows with the number of reactions. sbmlsim-core measured the firings per second of
rings of 10, 100 and 1000 reactions and of `immigration_death` (2 reactions) with the engine
before and the one of 0.107.0:

![The firings per second of the stochastic engine of sbmlsim-core over the number of reactions of a model, before and with the version 0.107.0, natively on 32 threads and on one thread and as WebAssembly, on logarithmic axes](images/performance/engine.svg){ .figure }

<!-- table: engine-firings -->
| million firings per second | engine before | engine of 0.107.0 | factor |
|---|---:|---:|---:|
| native, one thread, 2 reactions | 15.92 | 19.60 | 1.2 |
| native, one thread, 10 reactions | 9.63 | 11.71 | 1.2 |
| native, one thread, 100 reactions | 1.48 | 7.35 | 5.0 |
| native, one thread, 1000 reactions | 0.14 | 4.33 | 30.8 |
| native, 32 threads, 2 reactions | 272.92 | 304.43 | 1.1 |
| native, 32 threads, 10 reactions | 140.41 | 165.69 | 1.2 |
| native, 32 threads, 100 reactions | 23.58 | 127.72 | 5.4 |
| native, 32 threads, 1000 reactions | 2.00 | 50.82 | 25.4 |
| WebAssembly, one thread, 2 reactions | 9.30 | 9.00 | 1.0 |
| WebAssembly, one thread, 10 reactions | 5.42 | 5.21 | 1.0 |
| WebAssembly, one thread, 100 reactions | 0.95 | 3.82 | 4.0 |
| WebAssembly, one thread, 1000 reactions | 0.10 | 2.59 | 26.2 |
<!-- /table -->

The numbers are the ones of
[`bench/stochastic/replicates.json`](https://github.com/matthiaskoenig/sbmlsim-core/blob/088da301/bench/stochastic/replicates.json)
of sbmlsim-core, the fastest of five rounds of each run on its machine with 32 threads, which
is not the desktop of the other numbers of this page.

### Measured and not kept

- **AVX2 alone** for the first loop: 12 to 15 %. The gain came with the four lanes and the pass
  of four rows.
- **A pass of eight rows** in place of four: no gain.
- **Blocks of replicates** of 8, 16, 24, 64 and 128 in place of 32 for item 1: 32 was fastest.
- **Groups of four halves** (16 buckets, 25 additions per replicate): the test of
  `immigration_death` and `bistable` on all threads took 166 and 1263 ms with tiles of 16
  numbers and 244 and 1927 ms with whole rows, against 98 and 681 ms for groups of eight with
  tiles of 8 numbers (and 148 and 1745 ms without buckets).
- **Other tiles** for groups of eight, same measurement: 16 numbers 112 and 723 ms, 32 numbers
  236 and 1664 ms, 64 numbers 459 and 2938 ms, whole rows of 200 numbers 1889 and 12608 ms. With
  32 numbers and more the buckets leave the second cache of a core. Tiles of 4 numbers were 1.5
  times slower than tiles of 8.
- **Larger chunks of replicates** between the evaluation of the rows of a tile and their
  addition, with the buckets of one group at a time in the first cache: chunks of 256 and 2048
  replicates were within 10 % of chunks of 32 on one thread and slower on all threads (test of
  the three examples: 94, 510, 754 ms and 112, 519, 734 ms against 88, 452, 673 ms).
- **The replicate as the outer loop** of the additions to the buckets (in place of the group):
  6 % on the additions on one thread, not measured on all threads and not kept.
- **Not measured, because it would change the method**: to end the tests of the sizes before
  the accepted one early, or another schedule of the sizes. No replicate is simulated beyond
  the accepted size.

Two things the measurements showed and the code now states: the numbers of a tile are added in
the lanes of a vector only if both tiles are read as a whole before the sum is written, and
the rows are advanced by a function of its own. Without either the compiler cannot know that
the rows and the sums are apart in the memory and adds number by number, which made the
additions to the buckets 2.6 times slower (10.2 s against 4.0 s on one thread for the two
examples).

## Where the time goes now

Parts of the test on one thread (`immigration_death` and `bistable` together, with temporary
clocks): the additions to the buckets 65 %, the rows 20 %, the folding of the buckets to the
sums of the halves 13 %, the sines and cosines 2 %. The additions move about 90 GB per
second through the buckets of one core.

Open, in the order of what they promise:

- **The stochastic simulation** is the larger part of a run of a model like `seir` (87 % of
  the native run, 5.2 of 6.9 s in the page). It is the work of sbmlsim-core. Its engine of
  0.107.0 evaluates only the propensities a firing changes (item 6), which gains 5 to 16 %
  for the examples; what is left for a model of few reactions is the cost of a firing itself
  (32 ns on one thread for `seir`), and a method which does not simulate every firing (tau
  leaping) is the next step there.
- **The start of the compiler in the page** (284 to 297 ms where 61 ms were measured before)
  is to be measured on a quiet machine, see [Current numbers](#current-numbers).
- **Cells of counts.** In a stochastic simulation many replicates have the same value in a
  cell (the 10320 values of a cell of `immigration_death` are about 30 different counts). Their
  rows are equal, so the sum of a half is the sum of the different rows with the number of its
  replicates of each value. This is not implemented and not measured.
- **The rows** could be advanced a tile at a time by the fourth power of the rotation, without
  the chain of products. It would change the rows of the test against the ones of the report
  by their rounding, and the rows are a fifth of the test. Not implemented and not measured.
