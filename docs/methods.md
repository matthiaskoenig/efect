# The three tests

efect compares two samples of a model in three ways. Each of them is a *test*: a modeler
runs it and publishes a report, a curator simulates the model again and tests the report.
The tests `ks` and `joint` are part of efect since the version 0.2.0.

| test | compares | name |
|---|---|---|
| `efect` | the empirical characteristic function of every variable at every time | [The EFECT method](efect.md), the default |
| `ks` | the empirical distribution function of every variable at every time | Kolmogorov and Smirnov, [below](#the-test-ks) |
| `joint` | the distribution of whole replicates, through random projections | the joint test, [below](#the-test-joint) |

The test is one of three independent choices, and each has one name everywhere - in the
command line, in Python, in JavaScript, in the web application and in the reports:

| name | values | what it chooses |
|---|---|---|
| `method` | `gillespie`, `deterministic` | how a replicate is simulated |
| `test` | `efect`, `ks`, `joint` | how two samples are compared |
| `schedule` | `pilot`, `doubling` | how the modeler of the test `efect` finds its sample size |

A *cell* is a pair of a time and a variable. A sample of the size \(n\) has \(n\) independent
replicates, and with them \(n\) values of each of the \(M = T V\) cells of \(T\) times and
\(V\) variables.

## Which test

| | `efect` | `ks` | `joint` |
|---|---|---|---|
| question | do two samples have the same characteristic functions, cell by cell? | do two samples have the same distribution functions, cell by cell? | do two samples have the same distribution of whole trajectories? |
| sees a difference of one cell | yes | yes, at every value of the variable | yes, more or less well than `ks` by the dependence of the cells |
| sees a difference of the dependence between times or variables | no | no | yes |
| sample size of the modeler | searched: the size at which two halves agree | from the tolerance and the number of cells, before any simulation | as `ks`, plus the calibration replicates |
| p-value of the curator | a bound of the inequality of Chebyshev, conservative | exact, per cell, adjusted over the cells | exact, per direction, adjusted over the directions |
| report | the one of libSSR, which other tools read | of efect | of efect |
| size of the report | grows with the cells | grows with the cells, smaller | nearly the same for every model |

Measured numbers of every row - replicates, size of the report, how often a curator of the
same model is rejected, how often a curator of a changed model is - are on the page
[Validation](validation.md).

- Take `efect` to publish a report which libSSR and the tools built on it read, and for
  the criterion of the publication of EFECT.
- Take `ks` for a second, independent statement on the same question with a third of the
  replicates: its sample size follows from a tolerance you choose, its p-values are exact,
  a rejection names the variable and the time, and in the validation it rejected a slightly
  changed parameter far more often than the test `efect`.
- Take `joint` when the dependence matters: the per-cell tests accept a sample whose cells
  have the right distributions and whose trajectories are wrong. In the validation it was as
  sensitive to a changed parameter as the test `ks`, and weaker or stronger than it for a
  difference in a single cell, depending on the dependence of the cells. A rejection names
  directions and no variable, so it complements a per-cell test and does not replace it.

The tests are independent of each other. A modeler who wants more than one report runs the
modeler once per test; the replicates of a seed are the same in every run.

## Empirical distribution functions in a report

The tests `ks` and `joint` compare empirical distribution functions (EDFs),

\[
F_n(x) = \frac{1}{n} \, \#\left\{ j : x^{(j)} \le x \right\} .
\]

A report stores an EDF as ascending *knots* \(q_1 < \dots < q_k\) (`values`) with the counts
\(a_j = \#\{ j : q_{j-1} < x \le q_j \}\) (`counts`, \(q_0 = -\infty\)), so
\(F_n(q_j) = (a_1 + \dots + a_j) / n\) exactly, also with equal values.

- **Exact** (`exact: true`). The knots are all distinct values and the counts their
  multiplicities: this is the EDF itself. A cell with at most `knots` (200) distinct values
  is stored this way - the counts of molecules of a simulation of Gillespie, as a rule.
- **Compressed** (`exact: false`). Of a cell with more distinct values the knots are the
  smallest value and the order statistics of the ranks \(\lceil j n / K \rceil\),
  \(j = 1, \dots, K\), with \(K\) = `knots`, equal values taken once. The EDF is then known
  exactly at the knots, and between two knots within
  \([F_n(q_j), \, F_n(q_{j+1}) - 1/n]\).

What a compressed EDF does not know enters every result on the safe side. Against the EDF
\(G_m\) of a sample which is at hand,

- \(D^{-}\), the largest difference where the EDF is known - the largest of
  \(|F_n(q_j) - G_m(q_j)|\) over the knots and of \(G_m(q_1^{-})\), the share of the sample
  below the smallest knot - is a lower bound of the statistic
  \(D = \sup_x |F_n(x) - G_m(x)|\). The test uses it: the p-value of a smaller statistic is
  larger, so a compressed report makes a test reject less often, never more often.
- \(D^{+} \ge D\) is the upper bound which the knots allow: the largest of \(D^{-}\) and,
  over the pairs of neighbouring knots, of \(F_n(q_{j+1}) - 1/n - G_m(q_j)\) and
  \(G_m(q_{j+1}^{-}) - F_n(q_j)\).

A result states both, and they are equal for an exact EDF. The *resolution* of a report is
the largest \((a_j - 1)/n\), \(j \ge 2\), of its compressed EDFs, the share of replicates
between two knots of which the report keeps no value; it is about \(1/K\), 0.005 for 200 knots, unless many
values are equal. `knots: 0` stores every EDF exactly, at the price of the size of the
report.

## The test `ks`

### Statistic and null distribution

For two samples \(A\) and \(B\) of the sizes \(n\) and \(m\) the statistic of a cell \(c\) is
the two-sample statistic of Kolmogorov and Smirnov,

\[
D_c = \sup_x \left| F^{A}_{c}(x) - G^{B}_{c}(x) \right| ,
\]

the largest difference of the shares of replicates below a value, and the statistic of a
comparison is \(D = \max_c D_c\).

If both samples are independent draws of one continuous distribution, the distribution of
\(D_c\) does not depend on that distribution. For equal sizes it is known in closed form
(Gnedenko and Korolyuk 1951): for \(k = 1, \dots, n\),

\[
P\left( D_{n,n} \ge \frac{k}{n} \right)
= 2 \sum_{j=1}^{\lfloor n/k \rfloor} (-1)^{j-1} \, \frac{\binom{2n}{n - jk}}{\binom{2n}{n}} ,
\]

which efect evaluates without an approximation. A curator always compares equal sizes, so
its p-values are exact. For unequal sizes (two samples of your own, `compare`) efect uses the
limit distribution of Kolmogorov (1933) and Smirnov (1939),
\(Q(\lambda) = 2 \sum_{j \ge 1} (-1)^{j-1} e^{-2 j^2 \lambda^2}\) with
\(\lambda = \sqrt{nm/(n+m)} \, D\).

**Equal values.** The amounts of a simulation of Gillespie are counts, so a cell has many
equal values and its distribution is not continuous. The statistic is then stochastically
smaller than for a continuous distribution (Noether 1963), and the p-value above is an upper
bound of the true one: with equal values the test is conservative, never liberal. No
correction is applied.

### The sample size follows from a tolerance

The modeler of the test `ks` does not search for its sample size. For two independent
samples of the size \(n \ge 458\) of one distribution (Wei and Dudley 2012: the two-sample
form of the inequality of Dvoretzky, Kiefer and Wolfowitz 1956 with the constant of Massart
1990),

\[
P\left( D_{n,n} > \varepsilon \right) \le 2 \, e^{-n \varepsilon^2} .
\]

By the union bound over the \(M\) cells, which holds whatever the dependence of the cells,
\(P(\max_c D_c > \varepsilon) \le 2 M e^{-n \varepsilon^2}\), and this is at most \(\alpha\)
for

\[
n(\varepsilon, \alpha, M) = \max\left( 458, \; \left\lceil \frac{\ln(2M/\alpha)}{\varepsilon^2} \right\rceil \right) ,
\]

made even. The modeler simulates exactly this many replicates. With the defaults, the
*tolerance* \(\varepsilon = 0.05\) and the *level* \(\alpha = 0.05\):

> Two independent samples of this size agree, with a probability of 95 % at least, to 5
> percentage points in the probability of every event "the variable \(v\) at the time \(t\)
> is at most \(x\)".

<!-- table: sizes -->
| tolerance \(\varepsilon\) | \(M = 1\) | \(M = 51\) | \(M = 65\) | \(M = 102\) | \(M = 255\) | \(M = 1734\) |
|---|---:|---:|---:|---:|---:|---:|
| 0.1 | 458 | 764 | 788 | 832 | 924 | 1&#8239;116 |
| 0.05 | 1&#8239;476 | 3&#8239;050 | 3&#8239;146 | 3&#8239;326 | 3&#8239;694 | 4&#8239;460 |
| 0.02 | 9&#8239;224 | 19&#8239;052 | 19&#8239;660 | 20&#8239;786 | 23&#8239;076 | 27&#8239;868 |
| 0.01 | 36&#8239;890 | 76&#8239;208 | 78&#8239;634 | 83&#8239;140 | 92&#8239;302 | 111&#8239;472 |
<!-- /table -->

The columns are a single cell, the 51 cells of one variable at 51 times, the 65 hypotheses
of a test `joint` with 64 directions and one constant cell, and the cells of the examples
with 2, 5 and 34 variables. The size grows as \(1/\varepsilon^2\) and only with the logarithm
of the number of cells: the tolerance is the quantity to choose. The size is conservative
three times - the inequality is a bound, the union bound ignores the dependence of the cells,
and equal values make \(D\) smaller - and it is the same for every model with the same number
of cells.

### The check on the halves

The replicates of a simulation are independent and identically distributed by
construction, which is why the size needs no search. The modeler still compares the first
half of its sample with the second half, \(n/2\) replicates each: the largest \(D_c\) over
the cells and its exact p-value, adjusted over the cells as below. It shows the difference
which was reached - for two samples of the size \(n/2\) about \(\sqrt{2}\) times the one of
two samples of the size \(n\) - and it checks the simulator: replicates which depend on
their index, such as a seed which is used twice or a state which leaks from one replicate
to the next, fail it. For a correct simulator it warns with a probability of \(\alpha\) at
most. It is a warning and no verdict: the report is written either way and carries the
result (`halves`).

### The report

A JSON object, which `efect validate` checks. A report claims its tolerance: one whose
sample size is below \(n(\varepsilon, \alpha, M)\) of its own tolerance, level and number of
functions is refused, when it is written and when it is read. A sample of another simulator
which is smaller than the size of the default tolerance is reported with a larger tolerance.

| field | content |
|---|---|
| `test`, `version` | `"ks"`, `1` |
| `variableNames`, `simulationTimes` | as in an EFECT report |
| `sampleSize` | \(n\), the number of replicates the EDFs are of |
| `numberOfSigFigs` | the significant figures the results were rounded to |
| `tolerance`, `alpha` | \(\varepsilon\) and \(\alpha\) of the sample size |
| `knots`, `resolution` | the largest number of knots of an EDF, and the resolution |
| `halves` | the check on the halves: `statistic`, `time`, `variable`, `pValue` |
| `distributions` | one EDF per cell, in the order of the times and within a time of the variables: `values`, `counts`, `exact` |

### The test of a curator

The curator simulates \(n\) = `sampleSize` replicates of the reported variables and times
with a seed of its own (of a larger sample the first \(n\) are used), rounded to the figures
of the report.

1. For every cell: \(D_c^{-}\) and \(D_c^{+}\) against the reported EDF, and the exact
   p-value \(p_c = P(D_{n,n} \ge D_c^{-})\).
2. The p-values are adjusted by the procedure of Holm (1979), which controls the probability
   of one false rejection or more under any dependence of the cells: with
   \(p_{(1)} \le \dots \le p_{(M)}\),

    \[
    \tilde p_{(i)} = \max_{j \le i} \, \min\left( 1, \; (M - j + 1) \, p_{(j)} \right) .
    \]

3. **The decision.** The report is *reproduced* if no cell is rejected:
   \(\min_c \tilde p_c \ge \alpha\), with \(\alpha = 0.05\) (`--alpha`). The smallest adjusted
   p-value is \(\min(1, M p_{(1)})\), so the decision on the whole report is the one of
   Bonferroni; the procedure of Holm adds which cells differ.

### Two statements: the decision and the tolerance

A result of a curator makes two statements, which are not the same.

- **Reproduced / not reproduced** is the decision of the test at the level \(\alpha\).
  "Reproduced" means that the samples were not shown to differ.
- **The tolerance** is descriptive: the largest observed difference of the two samples,
  which includes the noise of both, against the \(\varepsilon\) of the report. It has three
  values. *Kept* (`within_tolerance`): the upper bound \(\max_c D_c^{+}\) is at most
  \(\varepsilon\). *Exceeded* (`exceeds_tolerance`): the lower bound \(\max_c D_c^{-}\) is
  above \(\varepsilon\). *Not resolved*: \(\varepsilon\) is between the two bounds, which
  happens only with compressed EDFs and a difference close to the tolerance; a report with
  more knots resolves it.

An exceeded tolerance is always a rejection at the level of the report:
\(D_c^{-} > \varepsilon\) gives \(p_c \le 2 e^{-n (D_c^{-})^2} < 2 e^{-n \varepsilon^2} \le
\alpha / M\) by the choice of \(n\). The converse does not hold: a difference can be
significant and within the tolerance, because the bound of the sample size is conservative.
Neither statement is a proof of equivalence: that the true distributions differ by less than
\(\varepsilon\) is not claimed.

### What the test claims

The distribution of every cell, at every value of the variable and not on the grid of a
transform variable, with an exact null distribution and a correction for the number of cells
which holds under any dependence. It does **not** claim anything about the dependence
between cells - like EFECT it sees one cell at a time - and as a test of distribution
functions it is most sensitive near the median of a cell and least in its far tails.

## The test `joint`

A replicate is a point of \(\mathbb{R}^{M}\): the values of all variables at all times. The
per-cell tests compare the \(M\) coordinates one by one. Two models can agree in every
coordinate and differ in how the coordinates depend on each other - how long a species
stays high once it is high, whether two species rise together. The joint test compares the
distribution of the whole point.

### Background

1. Two distributions on \(\mathbb{R}^d\) are equal if and only if the distributions of all
   their projections \(u \cdot X\) on a direction \(u\) are (Cramer and Wold 1936).
2. The energy distance (Szekely and Rizzo 2013; the same statistic in Baringhaus and Franz
   2004)

    \[
    \mathcal{E}(X, Y) = 2 \operatorname{E}|X - Y| - \operatorname{E}|X - X'| - \operatorname{E}|Y - Y'| \ge 0
    \]

    with independent copies \(X'\), \(Y'\) is 0 if and only if the distributions are equal.
    In one dimension \(\mathcal{E}_1 = 2 \int (F - G)^2 \, dx\).
3. For a fixed vector \(w \in \mathbb{R}^d\) and a direction \(u\) which is uniform on the
   unit sphere, \(\operatorname{E}_u |u \cdot w| = |w| \operatorname{E}|u_1|\) with
   \(\operatorname{E}|u_1| = \Gamma(d/2) / (\sqrt{\pi} \, \Gamma((d+1)/2))\). Applied to the
   three terms of the energy distance,

    \[
    \mathcal{E}_d(X, Y) = \gamma_d \, \operatorname{E}_u \left[ \mathcal{E}_1(u \cdot X, \, u \cdot Y) \right],
    \qquad
    \gamma_d = \frac{\sqrt{\pi} \, \Gamma\left( \frac{d+1}{2} \right)}{\Gamma\left( \frac{d}{2} \right)} ,
    \]

    with \(\gamma_1 = 1\), \(\gamma_2 = \pi/2\) and \(\gamma_{d+2} = \gamma_d \, (d+1)/d\),
    which is how efect computes the constant.

The energy distance of efect is the one above, a squared distance.
`scipy.stats.energy_distance` returns its square root in one dimension,
\(\sqrt{2 \int (F-G)^2 \, dx}\).

### Calibration replicates

The cells have different units and scales, so they are standardized before they are
projected. The constants of the standardization must not depend on one of the two samples
which are compared, or the null distribution of a statistic would hold only approximately.
The modeler therefore simulates `calibration` (1000) replicates first, which are in no
sample: the mean \(m_c\) and the standard deviation \(s_c\) of every cell over them are the
constants, and the report carries them. Every function which is applied to the two samples
is fixed before either is drawn.

A cell with \(s_c = 0\) - every initial value of a simulation of Gillespie - cannot be
standardized. It is left out of the projection and tested as in the test `ks`, as one more
hypothesis. Comparing it "exactly" would be no valid test: a rare value which the
calibration did not see would reject a correct model.

### Projection

With the \(d\) cells of \(s_c > 0\), \(z_c = (x_c - m_c) / s_c\), and \(L\) directions
\(u_1, \dots, u_L\) (`directions`, 64), a replicate has the \(L\) projections

\[
y_l = \sum_{t} R\left( \sum_{v} u_{l,(t,v)} \, z_{(t,v)} \right) .
\]

A direction is a vector of \(d\) standard normal numbers divided by its length, drawn from
the stream of xoshiro256++ of the seed of the report (`seed`) and the index \(l\). \(R\)
rounds the sum of one time to a multiple of \(2^{-32}\) and limits it to \(\pm 2^{18}/T\).
Sums of such numbers are exact in double precision, so a projection does not depend on the
order in which the times are added: every number of threads and the workers of a web page
give the same bits. \(R\) is part of the fixed function and costs no validity.

### Statistics and decision

For every direction, between the EDFs of the projections of the two samples: the statistic
\(D_l\) of Kolmogorov and Smirnov and the energy distance \(\mathcal{E}_1^{(l)}\). The
hypotheses of the test are the \(L\) directions and the \(M_0\) cells without variance.
Each has its exact p-value of Kolmogorov and Smirnov, the procedure of Holm adjusts them
over the \(L + M_0\) hypotheses, and the report is *reproduced* if none is rejected at the
level \(\alpha\). The p-values hold for any fixed set of directions; that the directions are
random is what makes the test see, with enough of them, any difference of two distributions.

The *joint energy distance*

\[
\hat{\mathcal{E}} = \gamma_d \, \frac{1}{L} \sum_{l=1}^{L} \mathcal{E}_1^{(l)}
\]

estimates the energy distance of the standardized replicates in \(\mathbb{R}^d\), in units
of standard deviations. It is the effect size of the test and has no p-value of its own.
With a compressed EDF of the report it is computed with the reported function taken as
linear between its knots; \(\sqrt{\mathcal{E}_1}\) is an \(L^2\) distance of distribution
functions, so the triangle inequality bounds what the compression can change, and a result
states the estimate with this interval (`energy_low`, `energy_high`).

The modeler simulates \(n(\varepsilon, \alpha, L + M_0)\) replicates after the calibration,
by the formula of the test `ks` with the tolerance on the \(D\) of the projections, and
checks the halves as there. The curator simulates \(n\) replicates, standardizes them with
the constants of the report, projects them on the directions of its seed and decides as
above. The tolerance has the three values of the test `ks`.

### The report

`"test": "joint"`, `"version": 1`, the fields `variableNames`, `simulationTimes`,
`sampleSize`, `numberOfSigFigs`, `tolerance`, `alpha`, `knots`, `resolution` and `halves`
(with `direction` and `energy`) as in the test `ks`, and

| field | content |
|---|---|
| `calibrationSize` | the number of calibration replicates |
| `directions`, `seed` | \(L\) and the seed of the directions |
| `means`, `stdevs` | \(m_c\) and \(s_c\) of every cell, in the order of the times and within a time of the variables |
| `projections` | the \(L\) EDFs of the projections |
| `constants` | the EDFs of the cells with \(s_c = 0\), in the order of the cells |

The size of the report depends on the number of directions and knots. Of the cells it holds
two numbers each, and a function for one without variance: 0.30 to 0.36 MB for the examples,
from 51 to 1734 cells.

### Two samples without a report

`compare` with the test `joint` standardizes with the mean and the standard deviation of the
two samples taken together. These are symmetric in the replicates of both samples, so under
the null hypothesis the two samples stay exchangeable and the p-values hold.

### What the test claims

A valid test of the equality of the joint distribution of all reported variables and times,
which sees a difference in the dependence between cells. It does **not** claim to be as
sensitive as a per-cell test to a difference in one cell: a random direction gives a cell
the squared weight \(1/d\) on average, so with independent cells such a difference is
diluted. With dependent cells a direction can also cancel their common variation and show
the difference more clearly than the cell itself. And \(L\) directions are a finite sample
of all directions: a difference which no drawn direction shows is not seen. The
[validation](validation.md#a-curator-of-a-changed-model) has all three cases measured.

## References

- Baringhaus L, Franz C (2004). On a new multivariate two-sample test. J Multivariate Anal
  88(1):190-206. [doi:10.1016/S0047-259X(03)00079-4](https://doi.org/10.1016/S0047-259X(03)00079-4)
- Cramer H, Wold H (1936). Some theorems on distribution functions. J London Math Soc
  s1-11(4):290-294. [doi:10.1112/jlms/s1-11.4.290](https://doi.org/10.1112/jlms/s1-11.4.290)
- Dvoretzky A, Kiefer J, Wolfowitz J (1956). Asymptotic minimax character of the sample
  distribution function and of the classical multinomial estimator. Ann Math Statist
  27(3):642-669. [doi:10.1214/aoms/1177728174](https://doi.org/10.1214/aoms/1177728174)
- Gnedenko BV, Korolyuk VS (1951). On the maximum discrepancy between two empirical
  distributions. Dokl Akad Nauk SSSR 80:525-528.
- Holm S (1979). A simple sequentially rejective multiple test procedure. Scand J Statist
  6(2):65-70.
- Kolmogorov A (1933). Sulla determinazione empirica di una legge di distribuzione. G Ist
  Ital Attuari 4:83-91.
- Massart P (1990). The tight constant in the Dvoretzky-Kiefer-Wolfowitz inequality. Ann
  Probab 18(3):1269-1283. [doi:10.1214/aop/1176990746](https://doi.org/10.1214/aop/1176990746)
- Noether GE (1963). Note on the Kolmogorov statistic in the discrete case. Metrika
  7:115-116. [doi:10.1007/BF02613966](https://doi.org/10.1007/BF02613966)
- Smirnov NV (1939). On the estimation of the discrepancy between empirical curves of
  distribution for two independent samples. Bull Math Univ Moscou 2(2):3-14.
- Szekely GJ, Rizzo ML (2013). Energy statistics: a class of statistics based on distances.
  J Statist Plann Inference 143(8):1249-1272. [doi:10.1016/j.jspi.2013.03.018](https://doi.org/10.1016/j.jspi.2013.03.018)
- Wei F, Dudley RM (2012). Two-sample Dvoretzky-Kiefer-Wolfowitz inequalities. Statist
  Probab Lett 82(3):636-644. [doi:10.1016/j.spl.2011.11.012](https://doi.org/10.1016/j.spl.2011.11.012)
