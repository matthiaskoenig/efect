# Validation

What the [three tests](methods.md) do is measured here: what the EFECT criterion depends on,
whether the statistics agree with a reference implementation, how often a curator of the same
model is rejected, how often a curator of a changed model is, and what a test costs. The
numbers are in [`scaling.json`](data/scaling.json) and
[`validation.json`](data/validation.json); the tables and the figures of this page are written
from them by `scripts/methods_doc.py`, and the last section has the commands.

## What the EFECT criterion measures

The EFECT error of two random halves \(H\) and \(S \setminus H\) of a sample \(S\) of the
size \(n\) is, at one value \(\tau\) of the transform variable of one cell, the modulus of

\[
\hat\varphi^{H}(\tau) - \hat\varphi^{S \setminus H}(\tau)
= \frac{2}{n} \sum_{j=1}^{n} s_j \, e^{i \tau x^{(j)}}
\]

with signs \(s_j = \pm 1\), half of them \(+1\). Over the random halves this sum has the
mean 0 and

\[
\operatorname{E} \left| \frac{2}{n} \sum_j s_j \, e^{i \tau x^{(j)}} \right|^2
= \frac{4}{n - 1} \left( 1 - \left| \hat\varphi^{S}(\tau) \right|^2 \right) \le \frac{4}{n - 1} ,
\]

the variance of a sum drawn without replacement, whatever the model. A single difference is
of the size \(2/\sqrt{n}\), and the EFECT error is the largest of these moduli over the grid
and the cells. If the differences were \(m\) independent complex normal numbers, the largest
would be about \((2/\sqrt{n}) \sqrt{\ln m}\). This is an argument and no theorem, since the
differences of a grid are dependent, but it predicts two things which can be measured:

- the mean and the standard deviation of the EFECT error fall as \(n^{-1/2}\), for every
  model;
- a model enters only through the number of effective comparisons, and only through its
  logarithm.

`scripts/scaling_study.py` runs the test for reproducibility of all 17 examples at seven
sample sizes with ten seeds each. The exponents are the slopes of the least squares lines of
the logarithms; \(\mu \sqrt{n}\) and \(c \sqrt{n}\) are geometric means over the sizes and
the seeds, with \(c = \mu + 3 s_e\) the statistic of the convergence point; \(n^{*} =
(c \sqrt{n} / 0.075)^2\) is the size at which the statistic meets the threshold; *accepted* is
the EFECT sample size of the example in the repository.

![The statistic of the convergence point of all 17 examples over the sample size on logarithmic axes: parallel lines of the slope -1/2 which reach the threshold 0.075 near 10 000 replicates](images/methods/scaling.svg){ .figure }
![The size at which the statistic meets the threshold and the accepted sample size of every example, all between 8 000 and 13 000 replicates, with the one size for all models](images/methods/sizes.svg){ .figure }

<!-- table: scaling -->
| example | cells | exponent of the mean | exponent of \(c\) | \(\mu \sqrt{n}\) | \(c \sqrt{n}\) | \(n^{*}\) | accepted |
|---|---:|---:|---:|---:|---:|---:|---:|
| `immigration_death` | 51 | -0.497 | -0.498 | 5.83 | 7.40 | 9&#8239;727 | 10&#8239;176 |
| `seir` | 255 | -0.500 | -0.502 | 6.30 | 7.77 | 10&#8239;730 | 11&#8239;304 |
| `chain` | 204 | -0.500 | -0.500 | 6.11 | 7.99 | 11&#8239;352 | 11&#8239;684 |
| `dosing` | 102 | -0.500 | -0.505 | 5.86 | 7.64 | 10&#8239;365 | 11&#8239;236 |
| `banerjee2008` | 153 | -0.501 | -0.503 | 5.96 | 7.61 | 10&#8239;305 | 11&#8239;026 |
| `liu2012` | 408 | -0.501 | -0.503 | 6.42 | 7.91 | 11&#8239;121 | 12&#8239;058 |
| `lo2005` | 1734 | -0.499 | -0.500 | 6.02 | 7.88 | 11&#8239;049 | 12&#8239;144 |
| `chain_parameter` | 204 | -0.498 | -0.496 | 5.09 | 7.01 | 8&#8239;747 | 9&#8239;148 |
| `sir` | 204 | -0.499 | -0.499 | 5.27 | 7.18 | 9&#8239;168 | 9&#8239;928 |
| `bistable` | 102 | -0.499 | -0.499 | 5.41 | 7.18 | 9&#8239;165 | 9&#8239;906 |
| `bistable_threshold` | 102 | -0.500 | -0.502 | 5.61 | 7.23 | 9&#8239;296 | 9&#8239;872 |
| `oscillator` | 102 | -0.499 | -0.498 | 5.84 | 7.37 | 9&#8239;665 | 10&#8239;160 |
| `pendulum_speed` | 102 | -0.500 | -0.495 | 5.17 | 7.11 | 8&#8239;978 | 9&#8239;078 |
| `pendulum_angle` | 102 | -0.499 | -0.497 | 5.44 | 7.28 | 9&#8239;418 | 9&#8239;850 |
| `pendulum_parameter` | 102 | -0.499 | -0.501 | 5.49 | 7.35 | 9&#8239;595 | 10&#8239;498 |
| `lorenz` | 153 | -0.498 | -0.495 | 5.90 | 7.27 | 9&#8239;400 | 9&#8239;420 |
| `coinfection` | 255 | -0.500 | -0.504 | 5.21 | 7.15 | 9&#8239;087 | 9&#8239;790 |
<!-- /table -->

<!-- table: scaling-summary -->
- 17 examples, 10 seeds each, the sizes 250, 500, 1000, 2000, 4000, 8000, 16000.
- Exponent of the mean: -0.501 to -0.497; of the statistic \(c\): -0.505 to -0.495.
- \(c \sqrt{n}\): 7.01 to 7.99, the median 7.35. The size \(n^{*}\) at which \(c\) meets the threshold 0.075: 8&#8239;747 to 11&#8239;352.
- One size for every model, from the median constant and the margin 1.06: 10&#8239;172. The accepted sizes of the examples are 9&#8239;078 to 12&#8239;144, which is 0.89 to 1.19 times this size.
- 17 of the 17 examples are accepted by the first test after the pilot.
- The square of the 95 % quantile of \(c \sqrt{n}\) of a larger sample over the one of the pilot of 1000 replicates, over all examples and seeds: 1.049 for the size 8000 and 1.060 for the size 16000.
<!-- /table -->

**The reading.** The EFECT sample size of these examples is nearly a constant. It does not
measure how variable a model is: a model with one variable and a model with 34, a simulation
of Gillespie and differential equations with a random parameter, all meet the criterion
between 9 000 and 13 000 replicates. The criterion "mean plus three standard deviations of
the EFECT error below 0.075" is mostly a statement on the sample size itself and on the
number of comparisons - the cells and the 100 points of the grid of each - and the weak
dependence on the model goes with that number: among the examples of Gillespie the ones
with more cells tend to have the larger constants, and the deterministic examples have smaller ones
than the examples of Gillespie with as many cells. What an EFECT report is good for does not change by this: its
characteristic functions are what a curator is tested against, and the size is one at which
two samples agree to the stated precision. But the search for the size finds little which is
not known before, which is what the schedule `pilot` uses, and what the tests `ks` and
`joint` make explicit: their sample size is a formula of the tolerance and the number of
cells.

### The schedule `pilot`

The [schedule `pilot`](efect.md#the-schedule-pilot) tests 1000 replicates and then the size
which the law \(n^{-1/2}\) predicts, times a margin. The margin covers the scatter of
\(c \sqrt{n}\) between the pilot and the larger sample; its default 1.06 is the square of
the 95 % quantile of the ratio of the two in the study above (last line of the list). How the
schedule did in the searches of the calibration study below, which are other seeds and
partly other models:

<!-- table: pilot -->
| model | searches | 1 test | 2 tests | 3 tests | more |
|---|---:|---:|---:|---:|---:|
| `immigration_death` | 400 | 0 (0.0 %) | 374 (93.5 %) | 26 (6.5 %) | 0 |
| Wiener process | 400 | 0 (0.0 %) | 386 (96.5 %) | 14 (3.5 %) | 0 |
| `chain` | 400 | 0 (0.0 %) | 371 (92.8 %) | 29 (7.2 %) | 0 |
| `dosing` | 400 | 0 (0.0 %) | 369 (92.2 %) | 31 (7.8 %) | 0 |
<!-- /table -->

A search which is not confirmed by its second test costs a third test and no replicates
which are thrown away: the sample grows.

## Agreement with scipy

The statistic of Kolmogorov and Smirnov, its exact and asymptotic p-values and the energy
distance in one dimension are compared with `scipy.stats` on random samples with and without
equal values, of sizes from 10 to 5000 (`validation_study.py agreement`; the same comparison
is a test of the package, `python/tests/test_methods.py`).

<!-- table: agreement -->
| quantity | scipy | cases | largest deviation |
|---|---|---:|---:|
| statistic of Kolmogorov and Smirnov | `ks_2samp(a, b).statistic` | 112 | 1.4e-16 (absolute) |
| exact p-value, equal sizes | `ks_2samp(a, b, method="exact").pvalue` | 56 | 1.0e-13 (relative) |
| asymptotic p-value, unequal sizes | `kstwobign.sf(sqrt(n m / (n + m)) * d)` | 56 | 1.1e-15 (relative) |
| energy distance in one dimension | `energy_distance(a, b) ** 2` | 112 | 3.9e-15 (relative) |
<!-- /table -->

The exact p-values agree down to the smallest one of the cases, which is below
\(10^{-100}\). The asymptotic p-value is compared with the distribution of Kolmogorov of
scipy (`kstwobign`) and not with `ks_2samp(method="asymp")`, which evaluates the distribution
of the one-sample statistic at the rounded effective sample size instead of the limit. The joint energy distance of random projections is tested against the energy
distance of the definition, the mean of the distances of all pairs of points, in
`python/tests/test_methods.py`: for two samples of 300 replicates in six dimensions and 4000
directions the two agree within 3 %.

## A curator of the same model

A test at the level 0.05 may reject a correct model in 5 % of the cases at most. For every
test and four models, 400 modelers with different seeds each wrote a report with the
defaults, and a curator with another seed tested it. The models are `immigration_death`
(counts, many equal values), `chain` (four variables), `dosing` (two variables, with events)
and a Wiener process sampled with numpy (continuous values, strongly dependent times).

![The share of rejected reports of a curator of the same model for the tests efect, ks and joint and four models, with intervals of the confidence 95 %, all below the level of 5 %](images/methods/calibration.svg){ .figure }

<!-- table: calibration -->
| model | test | replicates of the modeler | rejected | rate | 95 % interval | above the tolerance | halves differ |
|---|---|---:|---:|---:|---:|---:|---:|
| `immigration_death` | `efect` | 9&#8239;550 to 11&#8239;342 | 0 of 400 | 0.0 % | 0.0 to 0.9 % |  |  |
| `immigration_death` | `ks` | 3&#8239;050 | 6 of 400 | 1.5 % | 0.6 to 3.2 % | 6 of 400 | 9 of 400 |
| `immigration_death` | `joint` | 4&#8239;146 | 8 of 400 | 2.0 % | 0.9 to 3.9 % | 8 of 400 | 20 of 400 |
| Wiener process | `efect` | 8&#8239;374 to 9&#8239;528 | 0 of 400 | 0.0 % | 0.0 to 0.9 % |  |  |
| Wiener process | `ks` | 2&#8239;694 | 10 of 400 | 2.5 % | 1.2 to 4.5 % | 10 of 400 | 14 of 400 |
| Wiener process | `joint` | 4&#8239;146 | 8 of 400 | 2.0 % | 0.9 to 3.9 % | 8 of 400 | 14 of 400 |
| `chain` | `efect` | 11&#8239;052 to 13&#8239;568 | 0 of 400 | 0.0 % | 0.0 to 0.9 % |  |  |
| `chain` | `ks` | 3&#8239;604 | 3 of 400 | 0.8 % | 0.2 to 2.2 % | 3 of 400 | 2 of 400 |
| `chain` | `joint` | 4&#8239;164 | 11 of 400 | 2.8 % | 1.4 to 4.9 % | 11 of 400 | 18 of 400 |
| `dosing` | `efect` | 10&#8239;212 to 12&#8239;166 | 2 of 400 | 0.5 % | 0.1 to 1.8 % |  |  |
| `dosing` | `ks` | 3&#8239;326 | 4 of 400 | 1.0 % | 0.3 to 2.5 % | 4 of 400 | 4 of 400 |
| `dosing` | `joint` | 4&#8239;152 | 11 of 400 | 2.8 % | 1.4 to 4.9 % | 11 of 400 | 20 of 400 |
<!-- /table -->

- **All three tests keep their level.** No interval lies above 5 %.
- **The test `efect` rejected 2 of 1600 reports.** Its p-value is a bound of the inequality
  of Chebyshev, which holds for every distribution and is far from tight: the level of the
  curator is well below the nominal 5 %. This is safe, and it costs power (next section).
- **The tests `ks` and `joint` reject 1 to 3 %**, below the 5 % they are allowed. The
  correction for the number of cells or directions ignores their dependence, equal values
  make the statistic smaller, and a compressed function of the report enters with the lower
  bound of its difference: each of the three makes a test reject less often.
- **Above the tolerance** counts the runs in which the largest difference of two samples of
  the same model exceeded the tolerance 0.05. The sample size is chosen so that this happens
  with a probability of 5 % at most, and it happened in 1 to 3 % of the runs. These runs are
  the rejected ones: with the sample size of the report, a difference above the tolerance and
  a rejection were the same event in every run of this study.
- **Halves differ** counts the modelers whose [check on the halves](methods.md#the-check-on-the-halves)
  warned, which a correct simulator may cause in 5 % of the cases at most. The test `joint`
  is close to that bound, which is plausible: its halves are compared without compression,
  and directions in many dimensions are nearly orthogonal, so the correction for their
  number gives little away.

A rejection of a correct model is rare and not impossible, and one is among the examples: the
reports of the tests `ks` and `joint` of the example `dosing` with the seed 0 are not
reproduced by the curator with the seed 1 (the numbers are in the [list of the cost](#cost)).
The 400 pairs of other seeds of `dosing` in the table above show the level of the tests for
this model. The 5 % are a probability over both samples: a report whose own sample is an
unusual one can be rejected by more than 5 % of its curators, and a typical one by fewer.

## A curator of a changed model

The power of a test is how often it rejects a model which differs. 200 modelers of
`immigration_death` wrote the three reports; the curator simulated the model with the rate
of the production `k1` changed by 0.5 to 10 %, which shifts the mean of the species by that
share (the stationary mean is 100 and the standard deviation 10, so a change of 1 % shifts
the mean by a tenth of a standard deviation). The two other models differ in one cell out of
20: the curator's values of the last time are shifted, by 0.15 and 0.25 for the Wiener
process (its standard deviation there is 1.41, and its times depend strongly on each other),
and by 0.1 and 0.15 for independent standard normal values at 20 times. *Times shuffled* is
a sample of the same model whose times are shuffled against each other, replicate by
replicate: every cell keeps its distribution, and the trajectories are destroyed.

![The share of rejected reports over the change of the rate constant for the tests efect, ks and joint and the permutation test of the energy distance: all reject always from 2 % on](images/methods/power.svg){ .figure }

<!-- table: power -->
| model | curator simulates | `efect` | `ks` | `joint` | permutation of the energy |
|---|---|---:|---:|---:|---:|
| `immigration_death` | the same model | 0.0 % | 2.0 % | 3.0 % | 3.0 % |
| `immigration_death` | `k1` +0.5 % | 0.0 % | 37.5 % | 50.5 % | 82.0 % |
| `immigration_death` | `k1` +1 % | 43.0 % | 97.0 % | 97.5 % | 100.0 % |
| `immigration_death` | `k1` +2 % | 100.0 % | 100.0 % | 100.0 % | 100.0 % |
| `immigration_death` | `k1` +5 % | 100.0 % | 100.0 % | 100.0 % | 100.0 % |
| `immigration_death` | `k1` +10 % | 100.0 % | 100.0 % | 100.0 % | 100.0 % |
| `immigration_death` | times shuffled | 0.0 % | 2.5 % | 100.0 % | 100.0 % |
| Wiener process | the same model | 0.5 % | 3.5 % | 2.5 % | 4.0 % |
| Wiener process | the last time shifted by 0.15 | 14.0 % | 61.0 % | 85.5 % | 30.5 % |
| Wiener process | the last time shifted by 0.25 | 98.5 % | 99.0 % | 100.0 % | 99.5 % |
| Wiener process | times shuffled | 0.0 % | 3.0 % | 100.0 % | 100.0 % |
| independent values | the same model | 0.0 % | 3.5 % | 4.5 % | 5.0 % |
| independent values | the last time shifted by 0.1 | 7.0 % | 44.5 % | 31.5 % | 58.0 % |
| independent values | the last time shifted by 0.15 | 76.0 % | 94.0 % | 68.0 % | 93.0 % |
| independent values | times shuffled | 0.0 % | 3.0 % | 4.0 % | 4.5 % |
<!-- /table -->

- **Every test rejects a rate changed by 2 % or more in all runs.** Below that the tests
  differ: a change of 1 % is rejected in 43 % of the runs by the test `efect` and in 97 and
  97.5 % by the tests `ks` and `joint`, which simulate a third and four tenths of its
  replicates. The p-value of the test `efect`, a bound which is far from tight, is the
  likely reason.
- **A change of 0.5 %** shifts the mean by a twentieth of a standard deviation, which is
  below the tolerance of the tests `ks` and `joint`: they reject it in 37.5 and 50.5 % of
  the runs, the test `efect` never.
- **A difference in one cell** is seen by all three tests. Which of the tests `ks` and
  `joint` sees it better depends on how the cells depend on each other. With independent
  cells the joint test is the weaker one (31.5 against 44.5 %, 68 against 94 %): a random
  direction gives the one cell which differs a small weight. With the strongly dependent
  times of the Wiener process it is the stronger one (85.5 against 61 %). A plausible
  reason is that a direction in which the common variation of neighbouring times cancels
  shows a shift of one of them more clearly than the cell itself does.
- **Shuffled times** are rejected by the joint test in every run, and by the tests `efect`
  and `ks` as often as the same model is: they do not see the dependence. For the
  independent values, shuffled times are the same model, and the joint test rejects them
  as rarely.

### Another dependence between the times

One pair of samples of the row *times shuffled* of `immigration_death` in detail: the report
of a modeler (seed 0) and the sample of a curator (seed 1) whose times are shuffled.

![The distribution function of X at the time 50 of the report and of the shuffled sample, which lie on each other, and the distribution functions of the projection on the direction which differs most, which do not](images/methods/dependence.svg){ .figure }

<!-- table: dependence -->
| sample of the curator | test | EFECT error or largest \(D\) | p-value |  |
|---|---|---:|---:|---|
| the model | `efect` | 0.0534 | 1.000 | reproduced |
| the model | `ks` | 0.0361 | 1.000 | reproduced |
| the model | `joint` | 0.0410 | 0.655 | reproduced |
| the model, times shuffled | `efect` | 0.0534 | 1.000 | reproduced |
| the model, times shuffled | `ks` | 0.0377 | 1.000 | reproduced |
| the model, times shuffled | `joint` | 0.1879 | < 0.001 | not reproduced |
<!-- /table -->

The upper panel is one cell: the two distribution functions lie on each other, as they do in
every cell, and the tests `efect` and `ks` have nothing to find. The lower panel is one
projection, a weighted sum over all times of a replicate. In the model a replicate which is
high at one time is still high a little later, so the terms of the sum add up and the
projection spreads widely; in the shuffled sample the terms are independent and the
projection is narrow. The test `joint` rejects.

### A permutation test of the energy distance

The decision of the test `joint` asks one direction to be convincing on its own: a p-value
of Kolmogorov and Smirnov per direction, adjusted over the directions. The alternative is a
permutation test of the joint energy distance, which pools the evidence of all directions:
the labels of the two samples are permuted, and the p-value is the share of permutations
with an energy distance as large as the observed one. It is exact as well. The last column of
the table above is this test, with 199 permutations.

It is the more powerful test where the difference is spread over all directions - the
changed rate, which shifts every time (82 against 50.5 % for the change of 0.5 %), and the
independent values (58 against 31.5 %) - and the less powerful one where few directions
carry it: for the shift of the last time of the Wiener process by 0.15 it rejects 30.5 % of
the runs, where the decision per direction rejects 85.5 %. Neither decision is better throughout. The tools
keep the decision per direction for three reasons. A report then holds 64 distribution
functions of at most 200 values instead of the 64 projections of every replicate. The
p-value is exact and needs no resampling, whose smallest value is one over the number of
permutations. And a rejection names the directions which differ. The permutation test is
not part of the tools; `scripts/validation_study.py` has the one of this table.

## Cost

The replicates a modeler simulates and the size of the report it writes, for every example
and test with the defaults (`validation_study.py cost`); the number of cells of an example is
in the [first table](#what-the-efect-criterion-measures) of this page. The curator of the test `efect`
simulates as many replicates as the modeler, the curator of the tests `ks` and `joint` the
sample size of the report, which for `joint` is the number of the table less the 1000
calibration replicates.

![The replicates a modeler simulates for every example with the tests efect, ks and joint: about 10 000 for efect, 3 000 to 4 500 for ks, 4 100 to 4 900 for joint](images/methods/replicates.svg){ .figure }
![The size of the report of every example for the tests efect, ks and joint on a logarithmic axis](images/methods/report-size.svg){ .figure }

<!-- table: cost -->
| example | replicates: `efect`, `doubling` | `efect`, `pilot` | `ks` | `joint` | report in kB: `efect` | `ks` | `joint` |
|---|---:|---:|---:|---:|---:|---:|---:|
| `immigration_death` | 10&#8239;320 | 10&#8239;176 | 3&#8239;050 | 4&#8239;146 | 217 | 26 | 296 |
| `seir` | 11&#8239;294 | 11&#8239;304 | 3&#8239;694 | 4&#8239;170 | 1&#8239;076 | 226 | 302 |
| `chain` | 15&#8239;240 | 11&#8239;684 | 3&#8239;604 | 4&#8239;164 | 841 | 36 | 300 |
| `dosing` | 11&#8239;952 | 11&#8239;236 | 3&#8239;326 | 4&#8239;152 | 427 | 25 | 297 |
| `banerjee2008` | 11&#8239;434 | 11&#8239;026 | 3&#8239;488 | 4&#8239;146 | 624 | 71 | 301 |
| `liu2012` | 12&#8239;824 | 12&#8239;058 | 3&#8239;882 | 4&#8239;182 | 1&#8239;709 | 396 | 310 |
| `lo2005` | 12&#8239;044 | 12&#8239;144 | 4&#8239;460 | 4&#8239;846 | 6&#8239;408 | 972 | 363 |
| `chain_parameter` | 9&#8239;662 | 9&#8239;148 | 3&#8239;604 | 4&#8239;164 | 860 | 450 | 304 |
| `sir` | 10&#8239;148 | 9&#8239;928 | 3&#8239;604 | 4&#8239;164 | 851 | 460 | 306 |
| `bistable` | 10&#8239;110 | 9&#8239;906 | 3&#8239;326 | 4&#8239;146 | 410 | 261 | 300 |
| `bistable_threshold` | 10&#8239;392 | 9&#8239;872 | 3&#8239;326 | 4&#8239;152 | 417 | 246 | 298 |
| `oscillator` | 10&#8239;634 | 10&#8239;160 | 3&#8239;326 | 4&#8239;152 | 424 | 253 | 298 |
| `pendulum_speed` | 9&#8239;928 | 9&#8239;078 | 3&#8239;326 | 4&#8239;140 | 434 | 259 | 301 |
| `pendulum_angle` | 10&#8239;682 | 9&#8239;850 | 3&#8239;326 | 4&#8239;146 | 429 | 258 | 301 |
| `pendulum_parameter` | 10&#8239;364 | 10&#8239;498 | 3&#8239;326 | 4&#8239;146 | 421 | 256 | 299 |
| `lorenz` | 10&#8239;492 | 9&#8239;420 | 3&#8239;488 | 4&#8239;140 | 658 | 360 | 302 |
| `coinfection` | 9&#8239;932 | 9&#8239;790 | 3&#8239;694 | 4&#8239;268 | 971 | 559 | 308 |
<!-- /table -->

<!-- table: cost-summary -->
- Schedule `pilot` against `doubling`, all 17 examples: 177&#8239;278 against 187&#8239;452 replicates (-5.4 %), and 2 tests of a sample against 5 to 6.
- The test `ks` simulates 30 to 39 % of the replicates of the test `efect`, the test `joint` with its calibration 35 to 46 %.
- The run of the modeler with the schedule `pilot` takes 16 to 155 % of the time of the schedule `doubling`, and less in 9 of the 17 examples (one run each, three for the examples of the performance page).
- The report of the test `ks` of `dosing` is not reproduced by the curator of the next seed (p-value 0.013), and is rejected by 0 of the 20 curators of the seeds which follow.
- The report of the test `joint` of `dosing` is not reproduced by the curator of the next seed (p-value 0.006), and is rejected by 2 of the 20 curators of the seeds which follow.
<!-- /table -->

The report of the test `efect` holds 100 complex numbers per cell. The report of the test
`ks` holds up to 201 values and counts per cell, and far fewer for a cell of counts with
few distinct values: it is small for the examples of Gillespie with few molecules and
approaches the size of an EFECT report for continuous values. The report of the test
`joint` holds 64 functions whatever the model. The time of the tests is on the page
[Performance](performance.md#the-three-tests).

## Reproduce

```bash
# the EFECT error over the sample size: docs/data/scaling.json
python scripts/scaling_study.py
# agreement, calibration, power, dependence and cost: docs/data/validation.json
python scripts/validation_study.py
# the tables and the figures of this page
uv run scripts/methods_doc.py
```

The studies need the Python package of the repository with scipy
([Install](install.md)). They are deterministic: every model, seed and permutation is fixed
in the scripts. `validation_study.py` takes the names of its parts as arguments
(`agreement`, `calibration`, `power`, `cost`, `dependence`); the calibration takes about
half an hour on a desktop with 20 threads, the power as well.
