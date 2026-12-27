# Whole trajectories: the test `joint`

The test `joint` compares the distribution of whole replicates of two samples. This page
defines its projections, its statistics, the report and the test of a curator.

A replicate is a point of \(\mathbb{R}^{M}\): the values of all variables at all times. The
tests [`efect`](efect.md) and [`ks`](ks.md) compare the \(M\) coordinates one by one. Two
models can agree in every coordinate and differ in how the coordinates depend on each other,
for example in how long a species stays high once it is high, or in whether two species rise
together. The test `joint` compares the distribution of the whole point.

The modeler gets a sample size from a tolerance, as with the test `ks`, and a report of
nearly the same size for every model. The curator gets exact p-values and a rejection which
names directions and no variable. Take the test when the dependence between times
or variables matters, and run it in addition to a per-cell test. The page
[The three tests](methods.md) compares the three.

The test builds on the page of the test `ks`: the empirical distribution function (EDF),
its storage in a report and the bounds of a compressed EDF are defined in
[Distribution functions in a report](ks.md#distribution-functions-in-a-report).

## Background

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

    with \(\gamma_1 = 1\), \(\gamma_2 = \pi/2\) and \(\gamma_{d+2} = \gamma_d \, (d+1)/d\).

The energy distance of efect is the one above, a squared distance.
`scipy.stats.energy_distance` returns its square root in one dimension,
\(\sqrt{2 \int (F-G)^2 \, dx}\).

## Calibration replicates

The cells have different units and scales, so they are standardized before they are
projected. The constants of the standardization must not depend on one of the two samples
which are compared, or the null distribution of a statistic would hold only approximately.
The modeler therefore simulates `calibration` (1000) replicates first, which are in no
sample. The mean \(m_c\) and the standard deviation \(s_c\) of every cell over them are the
constants, and the report carries them. Every function which is applied to the two samples
is fixed before either is drawn.

A cell with \(s_c = 0\), such as every initial value of a simulation of Gillespie, cannot be
standardized. It is left out of the projection and tested as in the test `ks`, as one more
hypothesis. A comparison for exact equality would be no valid test: a rare value which the
calibration did not see would reject a correct model.

## Projection

With the \(d\) cells of \(s_c > 0\), \(z_c = (x_c - m_c) / s_c\), and \(L\) directions
\(u_1, \dots, u_L\) (`directions`, 64), a replicate has the \(L\) projections

\[
y_l = \sum_{t} R\left( \sum_{v} u_{l,(t,v)} \, z_{(t,v)} \right) .
\]

A direction is a vector of \(d\) standard normal numbers divided by its length, drawn from
the seed of the report (`seed`) and the index \(l\). \(R\) rounds the sum of one time to a
multiple of \(2^{-32}\) and limits it to \(\pm 2^{18}/T\). Sums of such numbers are exact in
double precision, so a projection does not depend on the order in which the times are added
and is the same on every number of threads and in a browser. \(R\) is part of the fixed
function and costs no validity.

## Statistics and decision

For every direction, the test computes two numbers between the EDFs of the projections of
the two samples: the statistic \(D_l\) of Kolmogorov and Smirnov and the energy distance
\(\mathcal{E}_1^{(l)}\). The hypotheses of the test are the \(L\) directions and the \(M_0\)
cells without variance. Each has its exact p-value of Kolmogorov and Smirnov, the procedure
of Holm adjusts them over the \(L + M_0\) hypotheses, and the report is *reproduced* if none
is rejected at the level \(\alpha\). The p-values hold for any fixed set of directions.
Because the directions are random, the test sees, with enough of them, any difference of two
distributions.

The *joint energy distance*

\[
\hat{\mathcal{E}} = \gamma_d \, \frac{1}{L} \sum_{l=1}^{L} \mathcal{E}_1^{(l)}
\]

estimates the energy distance of the standardized replicates in \(\mathbb{R}^d\), in units
of standard deviations. It is the effect size of the test and has no p-value of its own.
With a compressed EDF of the report it is computed with the reported function taken as
linear between its knots. \(\sqrt{\mathcal{E}_1}\) is an \(L^2\) distance of distribution
functions, so the triangle inequality bounds what the compression can change, and a result
states the estimate with this interval (`energy_low`, `energy_high`).

The modeler simulates \(n(\varepsilon, \alpha, L + M_0)\) replicates after the calibration,
by the [formula of the test `ks`](ks.md#the-sample-size-follows-from-a-tolerance) with the
tolerance on the \(D\) of the projections, and makes the
[check on the halves](ks.md#the-check-on-the-halves). The curator simulates \(n\)
replicates, standardizes them with the constants of the report, projects them on the
directions of its seed and decides as above. The tolerance has the
[three values](ks.md#two-statements-the-decision-and-the-tolerance) of the test `ks`.

## The report

The report has `"test": "joint"`, `"version": 1` and the fields `variableNames`,
`simulationTimes`, `sampleSize`, `numberOfSigFigs`, `tolerance`, `alpha`, `knots`,
`resolution` and `halves` (with `direction` and `energy`) as in
[the report of the test `ks`](ks.md#the-report). It adds:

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

## Two samples without a report

`efect compare` with the test `joint` standardizes with the mean and the standard deviation
of the two samples taken together. These are symmetric in the replicates of both samples, so
under the null hypothesis the two samples stay exchangeable and the p-values hold.

## What the test claims

The test is a valid test of the equality of the joint distribution of all reported variables
and times, and it sees a difference in the dependence between cells.

For a difference in one cell it can be less sensitive than a per-cell test. A random
direction gives a cell the squared weight \(1/d\) on average, so with independent cells
such a difference is diluted. With dependent cells a direction can also cancel their common
variation and show the difference more clearly than the cell itself. And \(L\) directions
are a finite sample of all directions: a difference which no drawn direction shows is not
seen. The [validation](validation.md#a-curator-of-a-changed-model) has all three cases
measured.

## References

- Baringhaus L, Franz C (2004). On a new multivariate two-sample test. J Multivariate Anal
  88(1):190-206. [doi:10.1016/S0047-259X(03)00079-4](https://doi.org/10.1016/S0047-259X(03)00079-4)
- Cramer H, Wold H (1936). Some theorems on distribution functions. J London Math Soc
  s1-11(4):290-294. [doi:10.1112/jlms/s1-11.4.290](https://doi.org/10.1112/jlms/s1-11.4.290)
- Holm S (1979). A simple sequentially rejective multiple test procedure. Scand J Statist
  6(2):65-70.
- Szekely GJ, Rizzo ML (2013). Energy statistics: a class of statistics based on distances.
  J Statist Plann Inference 143(8):1249-1272. [doi:10.1016/j.jspi.2013.03.018](https://doi.org/10.1016/j.jspi.2013.03.018)
