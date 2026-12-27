# Methods beside EFECT: design

Status: implemented in the version 0.2.0. The design was written before the code and is kept
as the record of its decisions; where the implementation departed from it, the text states
the implemented form. The reader's documentation is `docs/methods.md` (the tests) and
`docs/validation.md` (the studies). Three additions to `efect`:

1. a faster search for the EFECT sample size (the schedule `pilot` of the EFECT modeler),
2. a second, independent test on empirical distribution functions (the test `ks`),
3. a joint test over all variables and times (the test `joint`).

The reader of this document knows `dev/efect.md` and `docs/efect.md`. Every formula here is
the one the code implements; every number which is measured and not derived is named as
such and comes from a script of `scripts/` with its data in `docs/data/`.

## Vocabulary

Three choices are independent and have one name each, the same in the command line, Python,
JavaScript, the page and the reports:

| name | values | what it chooses |
|---|---|---|
| `method` | `gillespie`, `deterministic` | how a replicate is simulated (unchanged) |
| `test` | `efect`, `ks`, `joint` | how samples are compared: the analysis |
| `schedule` | `pilot`, `doubling` | how the modeler of the test `efect` finds its sample size |

"Method" is never used for the analysis. A *cell* is a pair of a time and a variable; a
sample of the size `n` has `n` independent replicates and with them `n` values of each of
the `M = T V` cells.

## What the EFECT criterion measures (verification before the design)

The EFECT error of two random halves \(H\), \(S \setminus H\) of a sample of the even size
\(n\) is, at one value \(\tau\) of the transform variable of one cell,

\[
\hat\varphi^{H}(\tau) - \hat\varphi^{S \setminus H}(\tau)
= \frac{2}{n} \sum_{j=1}^{n} s_j \, e^{i \tau x^{(j)}} ,
\]

with signs \(s_j = \pm 1\), half of them \(+1\). Given the sample, the sum over the random
signs has the mean 0 and

\[
\operatorname{E} \left| \frac{2}{n} \sum_j s_j e^{i \tau x^{(j)}} \right|^2
= \frac{4}{n - 1} \left( 1 - \left| \hat\varphi^{S}(\tau) \right|^2 \right) \le \frac{4}{n - 1} ,
\]

(the variance of a sum under sampling without replacement), whatever the model. The
difference is of the size \(2 / \sqrt{n}\), and the EFECT error is the largest of its
moduli over the grid and the cells. For a complex normal difference the modulus has the
tail \(\exp(-x^2 n / 4)\), and the largest of \(m\) effectively independent ones is about

\[
\mu(n) \approx \frac{2}{\sqrt{n}} \sqrt{\ln m} .
\]

Two consequences to verify on data before anything is built on them:

- the mean and the standard deviation of the EFECT error fall as \(n^{-1/2}\), for every
  model;
- the EFECT sample size depends on the model only through \(\ln m\), the number of
  effective comparisons, which grows with the number of cells: it mostly reflects the
  sample size and the size of the grid, and not how variable the model is.

`scripts/scaling_study.py` measures both on the 17 examples (sizes 250 to 16000, 10 seeds
each, `docs/data/scaling.json`). The result is in the section *Measured* at the end of this
document and on the page *Validation* of the documentation. If the data had contradicted the
exponent, the schedule below would have kept the fitted exponent of the schedule `doubling`.

## 1. The schedule `pilot` of the EFECT modeler

**Definition.** With the statistic \(c(n) = \mu(n) + 3 s_e(n)\) of the convergence point
and \(c(n) \propto n^{-1/2}\):

1. Simulate the pilot sample of \(n_0\) replicates (`pilot_size`, 1000) and test it:
   \(c_0 = c(n_0)\). If \(c_0 < \theta\) (the threshold 0.075) the pilot is accepted.
2. Predict \(n_1 = \lceil g \, n_0 (c_0 / \theta)^2 \rceil\), made even, with the margin
   \(g\) (`margin`).
3. Simulate to \(n_1\) and test with the unchanged criterion. If \(c(n_1) < \theta\) the
   size is accepted. Otherwise predict again from the latest test alone,
   \(n_{k+1} = \lceil g \, n_k (c_k / \theta)^2 \rceil\), but at least \(1.05\, n_k\), and
   repeat up to the largest size.

**The margin.** \(c_0 \sqrt{n_0}\) and \(c_1 \sqrt{n_1}\) are two noisy measurements of
one constant: the statistic of a test depends on the sample, on the halves, and on the
standard deviation of a few hundred evaluations. With the relative scatter \(r\) of
\(c(n) \sqrt{n}\) between the pilot and the larger sample, a confirming test passes when
\(g \ge (c_1 \sqrt{n_1} / c_0 \sqrt{n_0})^2\). \(g\) is set to the square of the 95 %
quantile of that ratio over all examples and seeds of the study, to two decimals, so about
19 of 20 searches end with the first confirming test. A larger margin
costs replicates in proportion, a smaller one costs a third test. The value and the
measured ratio are in *Measured*.

**What stays the same.** The criterion, the test for reproducibility, the report and the
curator. The accepted sample is an ordinary EFECT result: its report is the report of
libSSR of the first half of the accepted sample with the mean and the standard deviation
of its own test. Only the path to the size differs: the tested sizes are other ones, so
the accepted size and the numbers of the report differ from the ones of the schedule
`doubling`, as they differ between two seeds.

**Default.** `pilot` becomes the default schedule if the verification holds (it does, see
*Measured*); `doubling` (the first size 100, doubling, then the fit of a power law) stays
as an option and is the documented schedule of the first release. The examples are
regenerated with the default.

**Options.** `schedule` (`pilot`), `pilot_size` (1000), `margin`; with `doubling`:
`initial_size` (100), `growth` (2). `Modeler` stays the state machine `next_size`, `test`,
`record`; the page drives it as before.

**Cost.** Two tests instead of five, and no replicate more than the accepted size.
Measured against `doubling` in *Measured*.

**Claimed.** The same as an EFECT result of any schedule. **Not claimed.** A smallest
size: the accepted size is the predicted one with its margin, about \(g\) times the size at
which the statistic meets the threshold.

## The empirical distribution function and its compressed form

Both new tests compare empirical distribution functions (EDFs)
\(F_n(x) = \frac{1}{n} \#\{ j : x^{(j)} \le x \}\).

**Form.** An EDF is stored as ascending *knots* \(q_1 < \dots < q_k\) with counts
\(a_1, \dots, a_k\), \(a_j = \#\{ x : q_{j-1} < x \le q_j \}\) (\(q_0 = -\infty\)),
\(\sum_j a_j = n\). Then \(F_n(q_j) = (a_1 + \dots + a_j) / n\) exactly, also with ties.

- **Exact** (`exact: true`): the knots are all distinct values and the counts their
  multiplicities. This is the EDF itself. It is used whenever the cell has at most `knots`
  (200) distinct values: the counts of a simulation of Gillespie, as a rule.
- **Compressed** (`exact: false`): for more distinct values the knots are the smallest value
  and the order statistics of the ranks \(\lceil j n / K \rceil\), \(j = 1, \dots, K\),
  \(K\) = `knots`, equal values taken once. The EDF is then known exactly at the knots and
  between two knots only within \([F_n(q_j), F_n(q_{j+1}) - 1/n]\).

**The error of the compressed form is bounded and enters conservatively.** Against a
sample \(B\) with the EDF \(G_m\):

- \(D^{-} = \max( \max_j |F_n(q_j) - G_m(q_j)|,\; G_m(q_1^-) ) \le D = \sup_x |F_n(x) - G_m(x)|\):
  the differences where the EDF is known, a lower bound, which the test uses. A p-value of
  a smaller statistic is larger, so the test stays valid (it rejects less often).
- \(D^{+} = \max(D^{-}, \max_j \max( F_n(q_{j+1}) - \tfrac{1}{n} - G_m(q_j),\;
  G_m(q_{j+1}^-) - F_n(q_j) )) \ge D\): an upper bound, which the statement on the tolerance
  uses.
- The *resolution* of a report is \(\max_{j \ge 1} (a_{j+1} - 1) / n\) over its compressed
  EDFs, about \(1/K\) without ties (0.005 for 200 knots, a tenth of the default
  tolerance) and larger with many equal values; it bounds \(D^{+} - D^{-}\) of a cell only
  loosely, and both bounds are computed for the actual samples. The report states `knots`
  and `resolution`.

A report with `knots: 0` stores every EDF exactly.

Considered and rejected: sorted values of every cell (exact, but \(n M\) numbers: 60 MB of
JSON for the 34 variables of `lo2005`); a fixed grid of quantile *levels* (not exact with
ties); histograms on a value grid (a bin width to choose per cell).

## 2. The test `ks`: Kolmogorov and Smirnov per cell

**Statistic.** For two samples \(A\) (size \(n\)) and \(B\) (size \(m\)) and a cell \(c\):
\(D_c = \sup_x |F^{A}_{c}(x) - G^{B}_{c}(x)|\), the two-sample statistic of Kolmogorov and
Smirnov. The statistic of a comparison is \(D = \max_c D_c\).

**Null distribution.** If both samples are independent draws of one continuous
distribution, the distribution of \(D_c\) does not depend on that distribution. For equal
sizes it is (Gnedenko and Korolyuk 1951), for \(k = 1, \dots, n\),

\[
P\left( D_{n,n} \ge \frac{k}{n} \right)
= 2 \sum_{j=1}^{\lfloor n/k \rfloor} (-1)^{j-1} \frac{\binom{2n}{n - jk}}{\binom{2n}{n}} ,
\]

which the code evaluates exactly (products of ratios, no approximation). For unequal sizes
the code uses the limit distribution of Kolmogorov with \(\lambda = \sqrt{nm/(n+m)}\, D\),
\(Q(\lambda) = 2 \sum_{j \ge 1} (-1)^{j-1} e^{-2 j^2 \lambda^2}\) (Smirnov 1939), and says
so in its result (`p_value_method: "asymptotic"`); the workflow of a curator always
compares equal sizes and is exact.

**Ties.** For a distribution with atoms (counts of molecules) the statistic is
stochastically smaller than for a continuous one: with \(X = F^{-1}(U)\) the EDFs of the
values are the EDFs of the uniform \(U\) read at the points of the range of \(F\) only, so
the supremum is taken over fewer points (Noether 1963). The p-value of the continuous
distribution is therefore an upper bound: the test is conservative with ties, never
liberal. No correction is applied.

**Modeler: the sample size follows from a tolerance, before any simulation.** For two
independent samples of the size \(n \ge 458\) of one distribution (Wei and Dudley 2012,
the two-sample form of the inequality of Dvoretzky, Kiefer and Wolfowitz with the constant
of Massart 1990),

\[
P( D_{n,n} > \varepsilon ) \le 2 e^{- n \varepsilon^2} .
\]

By the union bound over the \(M\) cells, which holds under any dependence of the cells,
\(P(\max_c D_c > \varepsilon) \le 2 M e^{-n \varepsilon^2}\). This is at most \(\alpha\)
for

\[
n(\varepsilon, \alpha, M) = \max\left( 458, \left\lceil \frac{\ln(2M/\alpha)}{\varepsilon^2} \right\rceil \right) ,
\]

made even. The modeler simulates exactly this many replicates. The size is conservative
three times: the inequality is a bound, the union bound ignores the dependence of the
cells, and ties make \(D\) smaller. It is the same for every model with the same number of
cells: the test makes explicit what the verification above shows for EFECT.

Defaults: \(\varepsilon = 0.05\) (`tolerance`), \(\alpha = 0.05\). With them two
independent samples agree, with a probability of 95 % at least, to 5 percentage points in
the probability of every event \(\{X_{v,t} \le x\}\). The sizes are 3050 for 51 cells and
4460 for the 1734 cells of `lo2005`: a third to a half of the replicates a modeler of the
test `efect` simulates, and for the curator, who simulates twice the size of an EFECT
report, the same share. The tolerance is the
quantity to choose: the size grows as \(1/\varepsilon^2\) and only with the logarithm of
\(M / \alpha\).

A one-sample alternative, \(P(\sup|F_n - F| > \varepsilon/2)\) for each sample with the
inequality of Massart and the triangle inequality, gives \(4 M e^{-n \varepsilon^2 / 2}\)
and twice the sample size; the two-sample inequality is used.

**The check on the halves.** The replicates are independent and identically distributed
by construction, so the size needs no empirical search. The modeler still compares the
first half of its sample with the second half (each \(n/2\) replicates, no random
splitting is needed for independent replicates): the largest \(D\) over the cells with
its exact p-value, adjusted as below. It shows the achieved \(D\), which for two samples
of the size \(n/2\) is about \(\sqrt{2}\) times the one of two samples of the size \(n\),
and it is a check of the simulator: replicates which depend on their index (a seed which
is reused, a state which leaks from one replicate to the next) fail it. For a correct
simulator it warns with a probability of at most \(\alpha\). It is a warning and no
verdict; the report is written either way.

**Report** (JSON, `"test": "ks"`, `"version": 1`):

| field | content |
|---|---|
| `test`, `version` | `"ks"`, 1 |
| `variableNames`, `simulationTimes` | as in an EFECT report |
| `sampleSize` | \(n\), the replicates the EDFs are of |
| `numberOfSigFigs` | the significant figures the results were rounded to |
| `tolerance`, `alpha` | \(\varepsilon\) and \(\alpha\) of the sample size |
| `knots`, `resolution` | the largest number of knots of an EDF, and the resolution above |
| `halves` | the check on the halves: `statistic`, `time`, `variable`, `pValue` |
| `distributions` | per cell, in the order of the times and within a time of the variables: `values`, `counts`, `exact` |

**Curator.** Simulates \(n\) = `sampleSize` replicates of the reported variables and
times (of a larger sample the first \(n\)), rounded to the figures of the report.

1. Per cell: \(D_c^{-}\) and \(D_c^{+}\) against the reported EDF (equal for an exact
   EDF), and the exact p-value \(p_c = P(D_{n,n} \ge D_c^{-})\).
2. The p-values of the \(M\) cells are adjusted by the procedure of Holm (1979), which
   controls the family-wise error rate under any dependence: with
   \(p_{(1)} \le \dots \le p_{(M)}\),
   \(\tilde p_{(i)} = \max_{j \le i} \min(1, (M - j + 1) p_{(j)})\).
3. **Decision.** Reproduced if and only if no cell is rejected: \(\min_c \tilde p_c \ge
   \alpha\) (0.05, and "not below the level" as for the EFECT curator). The smallest
   adjusted p-value is \(\min(1, M p_{(1)})\): the decision on the whole report is the one
   of Bonferroni, and the procedure of Holm adds which further cells differ.
4. **Tolerance.** The result also states the largest \(D^{+}\) and the tolerance in three
   values: kept for certain (`within_tolerance`, \(\max_c D_c^{+} \le \varepsilon\)),
   exceeded for certain (`exceeds_tolerance`, \(\max_c D_c^{-} > \varepsilon\)), or not
   resolved by the compressed EDFs of the report (neither). The third value was added with
   the implementation: with 200 knots and a difference close to the tolerance the two
   bounds can lie on both sides of it (the examples `liu2012` and `lo2005`), and a single
   flag would have read "not within the tolerance" there.

"No significant difference" and "within the tolerance" are two statements. The first is
the decision: a test at the level \(\alpha\), whose answer "reproduced" means "not shown to
differ". The second is descriptive: the observed difference of the two samples, which
includes the noise of both, against \(\varepsilon\). For samples of the reported size an
exceeded tolerance is always significant (\(D_c^{-} > \varepsilon\) gives
\(p_c \le 2 e^{-n \varepsilon^2} \le \alpha / M\), up to the case of equality); the converse
does not hold, a
difference can be significant and within the tolerance. Neither statement is a proof of
equivalence: that the true distributions differ by less than \(\varepsilon\) is not
claimed.

**Cost.** Sorting each cell once, \(O(n \log n)\) per cell, cells in parallel; the
comparison with a report is a binary search per knot. No resampling.

**Claimed.** Marginal distributions of every cell, at every value of the variable (not on
a grid of a transform variable), with an exact null distribution and a conservative
correction for the number of cells. **Not claimed.** Anything about the dependence between
cells: like EFECT, the test sees marginals only. And it is a test of distribution
functions: it is most sensitive near the median and least in the far tails.

## 3. The test `joint`: sliced distribution functions and the energy distance

The per-cell tests cannot see a difference in the dependence between times or variables.
The joint test compares the distribution of a whole replicate, a point of
\(\mathbb{R}^{M}\).

**Background.** (i) Cramér and Wold (1936): two distributions on \(\mathbb{R}^d\) are equal
if and only if the distributions of all projections \(u \cdot X\) are. (ii) The energy
distance of Székely and Rizzo (2013; the same statistic in Baringhaus and Franz 2004),

\[
\mathcal{E}(X, Y) = 2 \operatorname{E}|X - Y| - \operatorname{E}|X - X'| - \operatorname{E}|Y - Y'| \ge 0 ,
\]

is 0 if and only if the distributions are equal; in one dimension
\(\mathcal{E} = 2 \int (F - G)^2 \, dx\). (iii) For a fixed vector \(w \in \mathbb{R}^d\) and
a direction \(u\) uniform on the unit sphere,
\(\operatorname{E}_u |u \cdot w| = |w| \operatorname{E}|u_1|\) with
\(\operatorname{E}|u_1| = \Gamma(d/2) / (\sqrt{\pi}\, \Gamma((d+1)/2))\). So

\[
\mathcal{E}_d(X, Y) = \gamma_d \, \operatorname{E}_u \left[ \mathcal{E}_1(u \cdot X, u \cdot Y) \right],
\qquad \gamma_d = \frac{\sqrt{\pi}\, \Gamma\left(\frac{d+1}{2}\right)}{\Gamma\left(\frac{d}{2}\right)} ,
\]

with \(\gamma_1 = 1\), \(\gamma_2 = \pi/2\) and \(\gamma_{d+2} = \gamma_d (d+1)/d\), which is
how the code computes it. The convention is the one above (a squared distance, the
V-statistic of the samples); `scipy.stats.energy_distance` returns
\(\sqrt{2 \int (F-G)^2}\), the square root of \(\mathcal{E}_1\).

**Standardization from replicates of their own.** The cells have different units, so they
are standardized before the projection. If the constants were computed from the reported
sample, the function applied to both samples would depend on one of them, and the null
distribution of a statistic would hold only approximately. The modeler therefore simulates
`calibration` (1000) replicates first, which are in no sample: their mean \(m_c\) and
standard deviation \(s_c\) (of the population) of every cell are the constants. This
deviates from the recommended design (pooled or report mean and standard deviation) for
exactness: every function applied to the two samples is fixed before either is drawn.

A cell with \(s_c = 0\) (every initial value of a simulation of Gillespie) cannot be
standardized. Comparing it "exactly" is no valid test: a rare value which the modeler
did not see and the curator sees once would reject a correct model with a probability far
above \(\alpha\). Such a cell is left out of the projection and tested as in the test
`ks`, as one more hypothesis of the family. Which cells these are follows from the
calibration alone.

**Projection.** With the \(d\) cells of \(s_c > 0\), \(z_c = (x_c - m_c)/s_c\), and \(L\)
directions (`directions`, 64) \(u_1, \dots, u_L\), a replicate has the projections

\[
y_l = \sum_{t} R\left( \sum_{v} u_{l,(t,v)} \, z_{(t,v)} \right), \qquad l = 1, \dots, L .
\]

- A direction is a vector of \(d\) standard normal numbers divided by its norm, drawn from
  the stream of xoshiro256++ of the seed of the report and the index \(l\) (Box and
  Muller, with the logarithm and the cosine of the crate `libm`, so the directions are
  the same bits natively and in WebAssembly).
- \(R\) limits the sum of one time to \(\pm 2^{18}/T\) and rounds it to a multiple of
  \(2^{-32}\). Sums of such numbers are exact in a double, so the projection does
  not depend on the order in which the times are added: threads and the parts of the
  times of a page give the same bits. \(R\) changes a projection which is not limited by
  \(T \cdot 2^{-33}\) at most and is part of the fixed function, so it costs no validity.

**Statistics.** Per direction, between the EDFs of the projections of the two samples:
the statistic \(D_l\) of Kolmogorov and Smirnov and the energy distance
\(\mathcal{E}_1^{(l)}\). The joint energy distance is the estimate

\[
\hat{\mathcal{E}} = \gamma_d \, \frac{1}{L} \sum_{l=1}^{L} \mathcal{E}_1^{(l)}
\]

of the energy distance of the standardized replicates in \(\mathbb{R}^d\), in units of
standard deviations. It is the effect size of the test, and has no p-value of its own.

**Decision.** The family is the \(L\) directions and the \(M_0\) cells without variance.
Each has its exact p-value of Kolmogorov and Smirnov; the procedure of Holm adjusts them;
the report is reproduced if and only if no hypothesis is rejected at \(\alpha\). The
p-values are valid for any fixed set of directions; random directions are what makes the
test see, with enough of them, every difference (Cramér and Wold).

**A permutation test of the energy statistic** was the alternative: pool both samples,
permute the labels, compare \(\hat{\mathcal{E}}\) with its permutation distribution. It is
exact and pools the evidence of all directions, where the procedure of Holm asks one
direction to be convincing alone. It needs the projections of every replicate of the
modeler: \(n L\) numbers in the report (about 2 MB for 64 directions) where the compressed
EDFs take about 0.2 MB, and it costs some hundred evaluations of the statistic. The
validation study measures the power of both (`scripts/validation_study.py`); the choice is
recorded in *Measured*.

**The energy distance from a compressed EDF.** With a compressed EDF of the report the
code integrates \(2 \int (\tilde F - G)^2\) with \(\tilde F\) linear between the knots.
\(\sqrt{\mathcal{E}_1}\) is an \(L^2\) distance of distribution functions, so the triangle
inequality bounds the error exactly: with \(b_l^2 = 2 \sum_j (q_{j+1} - q_j)
(a_{j+1}/n)^2\) and \(B^2 = \gamma_d \frac{1}{L} \sum_l b_l^2\),

\[
\left| \sqrt{\hat{\mathcal{E}}} - \sqrt{\hat{\mathcal{E}}_{\text{exact}}} \right| \le B .
\]

The result states the estimate and the interval
\([\max(0, \sqrt{\hat{\mathcal{E}}} - B)^2, (\sqrt{\hat{\mathcal{E}}} + B)^2]\). The
decision does not use the energy distance.

**Modeler.** \(n(\varepsilon, \alpha, L + M_0)\) replicates after the calibration, by the
formula of the test `ks` with the tolerance on the \(D\) of the projections; the check on
the halves as there (exact, with the energy distance of the halves).

**Report** (JSON, `"test": "joint"`, `"version": 1`): `variableNames`, `simulationTimes`,
`sampleSize`, `numberOfSigFigs`, `tolerance`, `alpha`, `knots`, `resolution`, `halves` as
in the test `ks` (with `energy`), and `calibrationSize`, `directions`, `seed`, `means`
and `stdevs` (per cell, 0 for a cell without variance), `projections` (the \(L\) EDFs)
and `constants` (the EDFs of the cells without variance, in the order of the cells).

**Curator.** \(n\) replicates, standardized with the constants of the report, projected
on the directions of its seed, compared as above.

**Two samples without a report** (`compare`): the constants are the mean and the standard
deviation of the pooled sample. They are symmetric in the replicates of both samples, so
under the null hypothesis the labels are exchangeable given the pooled sample, and the
p-values of Kolmogorov and Smirnov hold.

**Cost.** The projection is \(n \, d \, L\) multiplications, in parallel over the
directions (in a page over the parts of the times); then \(L\) sorts.

**Claimed.** A valid test of the equality of the joint distribution of all reported
variables and times, which sees differences of the dependence between cells. **Not
claimed.** That it is as sensitive as the per-cell tests to a difference in one cell: a
random direction carries about \(1/d\) of the variance of one cell, so a difference of one
marginal is diluted. The joint test complements the per-cell tests and does not replace
them. And \(L\) directions are a finite sample of all directions.

## Layers

- `efect-core`: `edf` (the EDF, its compressed form, the statistics, the p-values, the
  procedure of Holm, the sample size), `ks` and `joint` (options, report, modeler, curator,
  the pieces of a partitioned evaluation), `modeler` (the schedule). Pure, deterministic,
  the same bits on every number of threads and in the parts of a page.
- Command line: `--test` on `modeler`, `curator`, `test` and `compare`; `--schedule` on
  `modeler`; `validate` and `curator` recognise a report by its content.
- Python: `modeler(..., test=, schedule=)` (the tolerance of the tests `ks` and `joint` is
  `ks_tolerance`, since `tolerance` is the one of the sampling of EFECT), `compare(report,
  sample)` for every report, `compare_samples(a, b, test=)` for two samples, `Edf`,
  `KsReport`, `JointReport`, `DistributionOutcome`, `read_report`, and the functions
  `ks_statistic`, `ks_p_value`, `energy_distance`, `holm`, `sample_size`.
- `efect-wasm`, `js/efect.mjs`: the same operations, with the pieces for the parts: the
  cells of the test `ks` per part of the times, and of the test `joint` the projections of
  a part (`joint::prepare_part`), which add up exactly to the ones of the whole sample.
- Page: the choice of the test with a short explanation, the results and plots of the
  test (the two distribution functions of the worst cell or direction), the curator
  recognises the report.

## Validation

`scripts/validation_study.py` (data `docs/data/validation.json`, figures by
`scripts/methods_doc.py`):

1. Agreement with scipy (also as tests of `python/tests`): `ks_2samp` (statistic, exact
   and asymptotic p-value, with ties), `energy_distance` in one dimension (its square),
   and the sliced estimate against the direct \(O(n^2)\) energy distance.
2. Calibration: the rejection rate of every curator under the null hypothesis (the same
   model, pairs of seeds) is at most \(\alpha\) within the error of the Monte Carlo study,
   for `efect`, `ks` and `joint`.
3. Power: the rejection rate against `immigration_death` with a changed rate constant, at
   the default sample size of each test; and against a sample with the same marginals and
   another dependence.
4. Cost: time and size of the report per test for the examples.

## References

<!-- references: baringhaus2004 cramer1936 dvoretzky1956 gnedenko1951 holm1979 kolmogorov1933 massart1990 noether1963 smirnov1939 szekely2013 wei2012 -->
- Baringhaus, L. and Franz, C. (2004). On a new multivariate two-sample test. *Journal of Multivariate Analysis* 88, 190-206. [doi:10.1016/S0047-259X(03)00079-4](https://doi.org/10.1016/S0047-259X(03)00079-4)
- Cramér, H. and Wold, H. (1936). Some theorems on distribution functions. *Journal of the London Mathematical Society* s1-11, 290-294. [doi:10.1112/jlms/s1-11.4.290](https://doi.org/10.1112/jlms/s1-11.4.290)
- Dvoretzky, A., Kiefer, J. and Wolfowitz, J. (1956). Asymptotic minimax character of the sample distribution function and of the classical multinomial estimator. *The Annals of Mathematical Statistics* 27, 642-669. [doi:10.1214/aoms/1177728174](https://doi.org/10.1214/aoms/1177728174)
- Gnedenko, B. V. and Korolyuk, V. S. (1951). On the maximum discrepancy between two empirical distributions. *Doklady Akademii Nauk SSSR* 80, 525-528. <https://zbmath.org/3068085>
- Holm, S. (1979). A simple sequentially rejective multiple test procedure. *Scandinavian Journal of Statistics* 6, 65-70. <https://zbmath.org/3624650>
- Kolmogorov, A. N. (1933). Sulla determinazione empirica di una legge di distribuzione. *Giornale dell'Istituto Italiano degli Attuari* 4, 83-91. <https://zbmath.org/3008134>
- Massart, P. (1990). The tight constant in the Dvoretzky-Kiefer-Wolfowitz inequality. *The Annals of Probability* 18, 1269-1283. [doi:10.1214/aop/1176990746](https://doi.org/10.1214/aop/1176990746)
- Noether, G. E. (1963). Note on the Kolmogorov statistic in the discrete case. *Metrika* 7, 115-116. [doi:10.1007/BF02613966](https://doi.org/10.1007/BF02613966)
- Smirnov, N. V. (1939). On the estimation of the discrepancy between empirical curves of distribution for two independent samples. *Bulletin Mathématique de l'Université de Moscou* 2(2). <https://zbmath.org/3037724>
- Székely, G. J. and Rizzo, M. L. (2013). Energy statistics: A class of statistics based on distances. *Journal of Statistical Planning and Inference* 143, 1249-1272. [doi:10.1016/j.jspi.2013.03.018](https://doi.org/10.1016/j.jspi.2013.03.018)
- Wei, F. and Dudley, R. M. (2012). Two-sample Dvoretzky-Kiefer-Wolfowitz inequalities. *Statistics & Probability Letters* 82, 636-644. [doi:10.1016/j.spl.2011.11.012](https://doi.org/10.1016/j.spl.2011.11.012)
<!-- /references -->

## Measured

The numbers are the ones of `docs/validation.md`, whose tables `scripts/methods_doc.py`
writes from `docs/data/scaling.json` and `docs/data/validation.json`. This section records
the decisions which were taken from them.

- **The exponent.** The mean and the statistic of the EFECT error fall with exponents
  within 0.006 of \(-1/2\) for all 17 examples, and \(c \sqrt{n}\) is between 7.0 and 8.0:
  the schedule `pilot` uses the fixed exponent, and it is the default.
- **The margin.** The square of the 95 % quantile of \(c_1 \sqrt{n_1} / (c_0 \sqrt{n_0})\)
  between the sizes 1000 and 16000 of the study is 1.06 (1.05 against the size 8000):
  `PILOT_MARGIN = 1.06`. How often the first confirming test accepted in the 1600 searches
  of the calibration study is in the table *pilot* of the page.
- **Permutation test against the procedure of Holm.** The decision of the test `joint` is
  the one of Kolmogorov and Smirnov per direction with the procedure of Holm. The
  permutation test of the energy statistic was measured beside it in the power study
  (table *power* of the page), and neither is better throughout. The permutation test pools
  the evidence of all directions and is the more powerful one where the difference is
  spread over them (`k1` +0.5 %: 82 % against 50.5 % of 200 runs; one of 20 independent
  cells shifted by 0.1: 58 % against 31.5 %). It is the less powerful one where few
  directions carry the difference (the last time of the Wiener process shifted by 0.15:
  30.5 % against 85.5 %). It is not implemented in the tools: it needs the \(n L\)
  projections of the sample in the report (3146 x 64 numbers) where the EDFs are compressed
  to 200 knots each; its p-value is a resampled one, with the smallest value \(1/(B+1)\)
  and a dependence on the seed of the permutations; and it names no direction which
  differs. This is a judgement and is open to revision: a test which takes the smaller of
  the two p-values, corrected for the choice, would have the power of both.
- **A report claims its tolerance.** A report of the tests `ks` and `joint` whose sample
  size is below the size of its tolerance, level and number of hypotheses is refused when it
  is written and read: otherwise "exceeded is always rejected" would not hold for every
  valid report.
- **A single flag for the tolerance** was replaced by the three values above.
