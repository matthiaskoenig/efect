# Performance

This page says how long a run takes: a modeler and a curator of each of the three
[tests](methods.md), on the command line and in the web application, and the analysis of
efect against [libSSR](references.md#libssr), the reference implementation of EFECT
([Sego et al. 2026](references.md#sego2026)). All numbers are measured. They
are in [`performance.json`](data/performance.json), from which the tables and the figures of
this page are written.

## How it is measured

`scripts/performance_study.py` measures every number of this page
([Reproduce](#reproduce)). Each time is measured several times, and the tables show the
median with the smallest and the largest value in brackets. The machine is a desktop which
other work shares, so the spread says how far a single number can be trusted.

The numbers are from 2026-12-27, of a desktop with an Intel Core i7-12700 (8 performance and
4 efficiency cores, 20 threads) and Linux, with efect 0.2.0, libSSR 0.0.1, numba 0.68.1
([Lam et al. 2015](references.md#lam2015)), numpy 2.5.5 ([Harris et al. 2020](references.md#harris2020)), scipy 1.18.1
([Virtanen et al. 2020](references.md#virtanen2020)), Python 3.12 and the Chromium of Playwright.

Three examples are measured:

- `immigration_death`: the method `gillespie`, 1 variable at 51 times, counts with few
  distinct values.
- `seir`: the method `gillespie`, 5 variables at 51 times, with about a billion reaction
  firings in a sample of the test `efect`.
- `bistable`: the method `deterministic` with a random initial value, 2 variables at 51
  times, continuous values.

## The three tests

A modeler and a curator of each test with its defaults, with the command line on all
threads. A run is one process of `efect modeler` or `efect curator`.

- *Simulation* and *analysis* are the times the command line reports with `--json`. The
  analysis of a modeler is the test of the sample and the functions of the report, the
  analysis of a curator is the test of the report.
- *Whole run* is the time of the process. It adds the start of the process, the reading
  and the compilation of the model and the writing of the report.
- The curator has another seed than the modeler. The curator of the test `efect`
  simulates twice the sample size of the report, the curator of the tests `ks` and `joint`
  the sample size of the report.

![The time of the simulation and the analysis of a modeler and a curator of the tests efect, ks and joint for the three examples, on a logarithmic axis](images/performance/tests.svg){ .figure }

`immigration_death`:

<!-- table: tests-immigration_death -->
|  | `efect` | `ks` | `joint` |
|---|---:|---:|---:|
| replicates of the modeler | 10&#8239;176 | 3&#8239;050 | 4&#8239;146 |
| simulation [ms] | 44.7 (38.7 to 66.3) | 13.3 (9.16 to 20.5) | 15.3 (11.2 to 18.1) |
| analysis [ms] | 35.7 (31.6 to 48.5) | 1.77 (1.54 to 1.83) | 7.70 (6.17 to 9.06) |
| whole run [ms] | 86.4 (80.3 to 122) | 19.0 (14.8 to 26.5) | 24.6 (21.3 to 32.9) |
| report [kB] | 217 | 26 | 296 |
| replicates of the curator | 10&#8239;176 | 3&#8239;050 | 3&#8239;146 |
| simulation of the curator [ms] | 41.7 (26.6 to 53.6) | 16.3 (9.50 to 18.8) | 7.69 (7.61 to 11.7) |
| analysis of the curator [ms] | 40.9 (32.2 to 57.0) | 1.39 (1.29 to 1.48) | 3.84 (3.61 to 5.40) |
| whole run of the curator [ms] | 101 (74.5 to 110) | 21.3 (14.7 to 23.9) | 16.9 (16.3 to 23.6) |
<!-- /table -->

`seir`:

<!-- table: tests-seir -->
|  | `efect` | `ks` | `joint` |
|---|---:|---:|---:|
| replicates of the modeler | 11&#8239;304 | 3&#8239;694 | 4&#8239;170 |
| simulation [ms] | 4&#8239;046 (3&#8239;665 to 5&#8239;053) | 1&#8239;619 (1&#8239;599 to 1&#8239;626) | 1&#8239;841 (1&#8239;825 to 1&#8239;865) |
| analysis [ms] | 301 (282 to 375) | 9.06 (8.64 to 9.46) | 18.7 (16.8 to 20.1) |
| whole run [ms] | 4&#8239;370 (3&#8239;961 to 5&#8239;448) | 1&#8239;634 (1&#8239;614 to 1&#8239;641) | 1&#8239;867 (1&#8239;855 to 1&#8239;893) |
| report [kB] | 1076 | 226 | 302 |
| replicates of the curator | 11&#8239;304 | 3&#8239;694 | 3&#8239;170 |
| simulation of the curator [ms] | 4&#8239;983 (4&#8239;962 to 5&#8239;077) | 1&#8239;663 (1&#8239;601 to 1&#8239;728) | 1&#8239;387 (1&#8239;360 to 1&#8239;555) |
| analysis of the curator [ms] | 176 (171 to 177) | 12.2 (10.9 to 12.3) | 11.7 (9.17 to 12.7) |
| whole run of the curator [ms] | 5&#8239;196 (5&#8239;172 to 5&#8239;282) | 1&#8239;688 (1&#8239;626 to 1&#8239;756) | 1&#8239;414 (1&#8239;384 to 1&#8239;577) |
<!-- /table -->

`bistable`:

<!-- table: tests-bistable -->
|  | `efect` | `ks` | `joint` |
|---|---:|---:|---:|
| replicates of the modeler | 9&#8239;906 | 3&#8239;326 | 4&#8239;146 |
| simulation [ms] | 173 (169 to 182) | 55.2 (51.9 to 58.1) | 66.0 (64.8 to 69.6) |
| analysis [ms] | 324 (316 to 336) | 11.2 (10.7 to 12.3) | 14.8 (14.1 to 15.3) |
| whole run [ms] | 510 (499 to 520) | 73.3 (69.8 to 77.5) | 89.0 (85.4 to 91.3) |
| report [kB] | 410 | 261 | 300 |
| replicates of the curator | 9&#8239;906 | 3&#8239;326 | 3&#8239;146 |
| simulation of the curator [ms] | 171 (168 to 178) | 51.4 (50.7 to 59.4) | 50.2 (49.6 to 51.7) |
| analysis of the curator [ms] | 288 (283 to 293) | 9.40 (8.68 to 9.99) | 9.92 (9.36 to 10.9) |
| whole run of the curator [ms] | 473 (469 to 487) | 72.7 (69.3 to 78.1) | 69.7 (68.9 to 71.0) |
<!-- /table -->

- The analysis of the tests `ks` and `joint` takes 2 to 19 ms, the analysis of the test
  `efect` 36 to 324 ms. A distribution function is one sort of the values of a cell, where
  the test `efect` evaluates hundreds of random halves of the sample.
- A run of the tests `ks` and `joint` is its simulation, and that is shorter by the
  replicates: the test `ks` simulates 30 to 34 % of the replicates of the test `efect` for
  these examples, the test `joint` 37 to 42 % with its calibration replicates.
- For a model which fires often the simulation is most of a run of every test: 93 % of the
  modeler of the test `efect` for `seir`. For `bistable` the analysis is the larger part of
  the test `efect` (324 of 510 ms).
- The curator of the test `efect` costs about as much as its modeler, since it simulates
  the same number of replicates and tests them for reproducibility as well.
- The report of the test `joint` is about 0.3 MB for each of the three examples. The report
  of the test `ks` is small for counts with few distinct values (26 kB for
  `immigration_death`) and larger for continuous values (261 kB for `bistable`). The report
  of the test `efect` grows with the number of cells, to 1.1 MB for the 255 cells of `seir`.

## In the web application

A modeler of each test in the built page in Chromium, with the times the page shows under
*Throughput*. *Compile* is the compilation of the model to WebAssembly, *load* the start of
the workers with the compiled model. Every run starts in a new browser context, so nothing
is cached.

<!-- table: page -->
| run | replicates | compile [ms] | load [ms] | simulation [ms] | analysis [ms] | whole run [ms] |
|---|---:|---:|---:|---:|---:|---:|
| `immigration_death`, `efect` | 10&#8239;176 | 412 (325 to 621) | 207 (162 to 223) | 78.7 (76.0 to 81.1) | 177 (171 to 190) | 871 (782 to 1&#8239;113) |
| `immigration_death`, `ks` | 3&#8239;050 | 450 (298 to 604) | 204 (174 to 228) | 54.0 (50.5 to 76.0) | 18.7 (16.1 to 22.8) | 724 (580 to 872) |
| `immigration_death`, `joint` | 4&#8239;146 | 430 (317 to 608) | 197 (186 to 207) | 52.6 (52.1 to 54.6) | 246 (231 to 256) | 916 (817 to 1&#8239;114) |
| `seir`, `efect` | 11&#8239;304 | 367 (319 to 447) | 207 (187 to 230) | 6&#8239;272 (5&#8239;126 to 6&#8239;528) | 748 (629 to 762) | 7&#8239;623 (6&#8239;306 to 7&#8239;794) |
| `seir`, `ks` | 3&#8239;694 | 373 (357 to 522) | 213 (186 to 219) | 1&#8239;804 (1&#8239;776 to 2&#8239;058) | 51.7 (43.8 to 66.3) | 2&#8239;441 (2&#8239;370 to 2&#8239;828) |
| `seir`, `joint` | 4&#8239;170 | 419 (298 to 538) | 188 (171 to 228) | 2&#8239;066 (1&#8239;987 to 2&#8239;122) | 269 (256 to 285) | 2&#8239;944 (2&#8239;819 to 3&#8239;054) |
| `bistable`, `efect` | 9&#8239;906 | 439 (328 to 611) | 198 (165 to 226) | 239 (231 to 255) | 574 (563 to 607) | 1&#8239;462 (1&#8239;352 to 1&#8239;644) |
| `bistable`, `ks` | 3&#8239;326 | 492 (391 to 713) | 194 (165 to 231) | 132 (113 to 142) | 49.0 (43.7 to 54.4) | 857 (763 to 1&#8239;081) |
| `bistable`, `joint` | 4&#8239;146 | 446 (382 to 574) | 195 (188 to 236) | 133 (119 to 157) | 253 (252 to 292) | 1&#8239;041 (979 to 1&#8239;188) |
<!-- /table -->

- Compilation and loading take 0.6 to 0.7 s of every run, whatever the test. For a small
  model this is most of the run.
- The simulation in the page takes 1.1 to 2.4 times the time of the command line for the
  same replicates of `seir` and `bistable` (6.3 s against 4.0 s for the test `efect` of
  `seir`).
- The analysis of the test `efect` takes 0.2 to 0.7 s in the page, 1.8 to 5 times the
  time of the command line. The analysis of the test `joint` takes about 0.25 s for every
  example, more than the one of the test `ks` (0.02 to 0.05 s).

## efect and libSSR

[libSSR](https://github.com/tjsego/libSSR) is the Python library of the publication of
EFECT. It computes with numpy, and with [numba](https://numba.pydata.org) where numba is
installed. This section times the same analysis of the test `efect` on the same sample with
the Python package of efect and with libSSR.

- The sample is the one of a curator of the example `seir`: 11&#8239;304 replicates of 5 variables at 51 times, of which 250 cells have a variance. The simulation is not
  part of any number, since libSSR does not simulate models.
- efect runs on one thread and on all threads. libSSR runs with numpy and with numba, in
  one process and, where it has a pool of processes, with one worker per thread. One thread
  is compared with one worker.
- The first call of a function of libSSR with numba compiles it. The tables show later
  calls, and the compilation on its own [below](#the-first-call-with-numba).

The four operations:

- *ECFs of the cells of the sample*: the ECF of every cell with a variance at 100 values of
  the transform variable, one call per cell (`efect.ecf`; `libssr.eval_final`,
  `libssr.get_eval_info_times` and `libssr.ecf`). This is what a report holds.
- *EFECT error of two halves*: one evaluation of the test for reproducibility, for the same
  halves in both libraries (`efect.halves_error`; the kernel of the test of libSSR, in the
  process).
- *Test for reproducibility*: 20 evaluations of the EFECT error of random halves
  (`efect.test_reproducibility`; `libssr.sample_efect_error` with a pool which is started
  before). The time grows with the number of evaluations; a modeler of the examples needs
  200 to 600.
- *Test of a curator*: the test for reproducibility of the sample, the EFECT error of a
  half against the report and the p-value (`efect.compare`). libSSR has no function for
  it: the steps are composed of its functions as the publication describes them.

libSSR has no search for the sample size, so the workflow of a modeler has no counterpart.

![The time of the four operations with efect on one and on all threads and with libSSR with numpy and with numba, on a logarithmic axis](images/performance/libssr.svg){ .figure }

<!-- table: libssr -->
| time [ms] | efect, 1 thread | libSSR, numpy, 1 worker | libSSR, numba, 1 worker | efect, 20 threads | libSSR, numpy, 20 workers | libSSR, numba, 20 workers |
|---|---:|---:|---:|---:|---:|---:|
| ECFs of the cells of the sample | 216 (215 to 221) | 7&#8239;444 (7&#8239;420 to 7&#8239;486) | 7&#8239;247 (7&#8239;238 to 7&#8239;247) | 216 (215 to 223) |  |  |
| EFECT error of two halves, one evaluation | 53.7 (53.5 to 56.2) | 7&#8239;184 (7&#8239;116 to 7&#8239;341) | 7&#8239;297 (7&#8239;272 to 7&#8239;310) | 6.96 (6.47 to 8.78) |  |  |
| test for reproducibility, 20 evaluations | 132 (131 to 133) | 144&#8239;701 (143&#8239;881 to 146&#8239;093) | 142&#8239;626 (142&#8239;310 to 142&#8239;924) | 16.9 (15.4 to 22.0) | 29&#8239;854 (27&#8239;408 to 30&#8239;268) | 26&#8239;700 (25&#8239;246 to 27&#8239;497) |
| test of a curator, 20 evaluations | 275 (267 to 286) | 155&#8239;501 (155&#8239;429 to 155&#8239;515) | 146&#8239;768 (146&#8239;370 to 147&#8239;232) | 41.7 (41.3 to 56.5) | 40&#8239;931 (40&#8239;825 to 41&#8239;337) | 31&#8239;110 (30&#8239;491 to 31&#8239;806) |
<!-- /table -->

The same numbers as factors:

<!-- table: libssr-factors -->
| libSSR time / efect time | numpy, 1 thread each | numba, 1 thread each | numba, 20 threads each |
|---|---:|---:|---:|
| ECFs of the cells of the sample | 35 | 34 |  |
| EFECT error of two halves, one evaluation | 134 | 136 |  |
| test for reproducibility, 20 evaluations | 1096 | 1080 | 1578 |
| test of a curator, 20 evaluations | 566 | 534 | 746 |
<!-- /table -->

- efect is about 35 times faster than libSSR for the ECFs of a sample and about 135 times
  faster for one evaluation of the EFECT error of two halves, both on one thread.
- For a test for reproducibility the factor is about 1100 on one thread and 1600 to 1800
  on 20 threads. libSSR evaluates the ECFs of both halves anew for every evaluation: 20
  evaluations take 20 times the time of one. efect evaluates the terms of the ECFs once
  per sample and sums them for every half, so 20 evaluations take 2.5 times the time of
  one on one thread.
- On one worker numba changes the times of libSSR by 6 % at most: numpy already computes
  a whole cell in one call. On 20 workers libSSR is 11 to 24 % faster with numba.
- On 20 workers libSSR is about 5 times faster than on one. efect is about 8 times faster
  on 20 threads than on one for the test for reproducibility.

### The first call with numba

<!-- table: libssr-first-call -->
| libSSR with numba [ms] | first call | later call |
|---|---:|---:|
| ECFs of the cells of the sample | 7&#8239;945 | 7&#8239;247 |
| EFECT error of two halves | 8&#8239;102 | 7&#8239;297 |
| test for reproducibility, start of the pool of 20 workers | 25&#8239;255 | 26&#8239;700 |
<!-- /table -->

The first call with numba takes 0.7 to 0.8 s longer than a later one, the time of the
compilation. The pool of 20 workers costs nothing which the first test would show: its time
is within the spread of the later calls.

### The results agree

<!-- table: agreement -->
| result | reference | deviation |
|---|---:|---:|
| ECF, largest difference of a value | libSSR | \(1.3 \cdot 10^{-10}\) |
| EFECT error of two halves, largest difference | libSSR | \(1.1 \cdot 10^{-15}\) |
| mean EFECT error of the test for reproducibility, difference in standard errors | libSSR | 1.31 |
| statistic of Kolmogorov and Smirnov, largest difference | scipy | \(1.1 \cdot 10^{-16}\) |
| p-value of Kolmogorov and Smirnov, largest difference | scipy | \(5.6 \cdot 10^{-16}\) |
| energy distance, largest relative difference | scipy | \(8.8 \cdot 10^{-15}\) |
<!-- /table -->

The EFECT error of the same halves is the same number to rounding error. The values of the
ECFs differ by \(1.3 \cdot 10^{-10}\) at most from libSSR with numpy and by
\(7.8 \cdot 10^{-13}\) from libSSR with numba. The
two libraries draw their random halves from different generators, so the single evaluations
of a test for reproducibility differ and their distributions agree: the table has the
difference of the two means in units of its standard error. For the same reason the curators
compare different halves with the report: the EFECT error of the comparison
is 0.0708 with efect and 0.0698 with libSSR, and both curators reproduce the report. With
only 20 evaluations the p-value is coarse and depends on the halves drawn: 0.33 with efect,
and 0.14 to 0.33 in the four runs with libSSR.

### The tests `ks` and `joint`

libSSR has no test of distribution functions, so the tests `ks` and `joint` have no
counterpart there. Their two statistics have one in scipy: `scipy.stats.ks_2samp` with
`method="exact"` and `scipy.stats.energy_distance`, whose square is the energy distance of
efect. The table times one call per cell for two samples of 3694 replicates of the 250 cells, on one thread. The
deviations are in the table above.

<!-- table: scipy -->
| time [ms] | efect | scipy |
|---|---:|---:|
| statistic and exact p-value of Kolmogorov and Smirnov | 19.4 (19.3 to 20.4) | 237 (235 to 259) |
| energy distance | 18.6 (18.4 to 18.8) | 113 (113 to 117) |
<!-- /table -->

This compares the statistics only. A test of efect also adjusts the p-values over the
cells, builds the report and, for the test `joint`, projects the replicates.

## Reproduce

```bash
cargo build --release -p efect-cli
uv venv venv --python 3.12
uv pip install --python venv/bin/python ./ libssr numba scipy
# the three tests with the command line, efect and libSSR
venv/bin/python scripts/performance_study.py --efect target/release/efect tests libssr
# the page
(cd web && npm run build && npm run preview -- --port 4173 &)
venv/bin/python scripts/performance_study.py --page http://localhost:4173 page
# the tables and the figures of this page
uv run scripts/performance_doc.py
```

The comparison with libSSR takes about an hour, most of it for libSSR on one worker.
