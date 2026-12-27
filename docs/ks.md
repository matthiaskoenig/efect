# Distribution functions: the test `ks`

The test `ks` compares the empirical distribution function (EDF) of every cell of two
samples with the two-sample test of Kolmogorov and Smirnov. This page defines its statistic,
the sample size of the modeler, the report and the test of a curator.

The modeler chooses a tolerance, and the sample size follows from it before any simulation.
The curator gets an exact p-value per cell, and a rejection names the variable and the time
which differ. Take the test for a statement on every cell with a stated tolerance; with the defaults its
modeler simulated a third of the replicates of the test [`efect`](efect.md) in the
[validation](validation.md). Like `efect` it sees one cell at a time; a difference in the
dependence between the cells needs the test [`joint`](joint.md). The page
[The three tests](methods.md) compares the three.

## Statistic and null distribution

For two samples \(A\) and \(B\) of the sizes \(n\) and \(m\) with the EDFs \(F^{A}_{c}\) and
\(G^{B}_{c}\) of a cell \(c\), the statistic of the cell is the two-sample statistic of
Kolmogorov and Smirnov,

\[
D_c = \sup_x \left| F^{A}_{c}(x) - G^{B}_{c}(x) \right| ,
\]

the largest difference of the shares of replicates which are at most a value. The statistic
of a comparison is \(D = \max_c D_c\).

If both samples are independent draws of one continuous distribution, the distribution of
\(D_c\) does not depend on that distribution. For equal sizes it is known in closed form
(Gnedenko and Korolyuk 1951): for \(k = 1, \dots, n\),

\[
P\left( D_{n,n} \ge \frac{k}{n} \right)
= 2 \sum_{j=1}^{\lfloor n/k \rfloor} (-1)^{j-1} \, \frac{\binom{2n}{n - jk}}{\binom{2n}{n}} ,
\]

which efect evaluates without an approximation. A curator always compares equal sizes, so
its p-values are exact. For unequal sizes (two samples of your own, `efect compare`) efect
uses the
limit distribution of Kolmogorov (1933) and Smirnov (1939),
\(Q(\lambda) = 2 \sum_{j \ge 1} (-1)^{j-1} e^{-2 j^2 \lambda^2}\) with
\(\lambda = \sqrt{nm/(n+m)} \, D\).

The amounts of a simulation of Gillespie are counts, so a cell has many equal values and its
distribution is not continuous. The statistic is then stochastically smaller than for a
continuous distribution (Noether 1963), and the p-value above is an upper bound of the true
one: with equal values the test is conservative. efect applies no correction.

## The sample size follows from a tolerance

The modeler of the test `ks` computes its sample size and does not search for it. For two
independent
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
of the number of cells, so the tolerance is the quantity to choose. The size is the same for
every model with the same number of cells. It is conservative for three reasons: the
inequality is a bound, the union bound ignores the dependence of the cells, and equal values
make \(D\) smaller.

## The check on the halves

The replicates of a simulation are independent and identically distributed by
construction, which is why the size needs no search. The modeler still compares the first
half of its sample with the second half, \(n/2\) replicates each: the largest \(D_c\) over
the cells and its exact p-value, adjusted over the cells as in
[the test of a curator](#the-test-of-a-curator).

The check shows the difference which was reached, which for two samples of the size \(n/2\)
is about \(\sqrt{2}\) times the one of two samples of the size \(n\). It also checks the
simulator: replicates which depend on their index, such as a seed which is used twice or a
state which leaks from one replicate to the next, fail it. For a correct simulator it warns
with a probability of \(\alpha\) at most. A failed check is a warning: the report is written
either way and carries the result (`halves`).

## The report

The report is a JSON object, which `efect validate` checks. A report claims its tolerance:
efect refuses one whose sample size is below \(n(\varepsilon, \alpha, M)\) of its own
tolerance, level and number of functions, when it is written and when it is read. A sample
of another simulator which is smaller than the size of the default tolerance is reported
with a larger tolerance.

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

[Distribution functions in a report](#distribution-functions-in-a-report) defines how an EDF
is stored, the knots, the resolution and the bounds \(D^{-}\) and \(D^{+}\) of the statistic.

## The test of a curator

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

3. The report is *reproduced* if no cell is rejected:
   \(\min_c \tilde p_c \ge \alpha\), with \(\alpha = 0.05\) (`--alpha`). The smallest adjusted
   p-value is \(\min(1, M p_{(1)})\), so the decision on the whole report is the one of
   Bonferroni; the procedure of Holm adds which cells differ.

## Two statements: the decision and the tolerance

A result of a curator makes two statements.

- *Reproduced* or *not reproduced* is the decision of the test at the level \(\alpha\).
  "Reproduced" means that the samples were not shown to differ.
- The tolerance is descriptive: the largest observed difference of the two samples,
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
Neither statement proves equivalence, that is, that the true distributions differ by less
than \(\varepsilon\).

## What the test claims

The test compares the distribution of every cell at every value of the variable, with an
exact null distribution and a correction for the number of cells which holds under any
dependence. It claims nothing about the dependence between cells, because like the test
`efect` it sees one cell at a time. As a test of distribution functions it is most sensitive
near the median of a cell and least in its far tails.

## Distribution functions in a report

The tests `ks` and `joint` compare empirical distribution functions (EDFs),

\[
F_n(x) = \frac{1}{n} \, \#\left\{ j : x^{(j)} \le x \right\} .
\]

A report stores an EDF as ascending *knots* \(q_1 < \dots < q_k\) (`values`) with the counts
\(a_j = \#\{ j : q_{j-1} < x \le q_j \}\) (`counts`, \(q_0 = -\infty\)), so
\(F_n(q_j) = (a_1 + \dots + a_j) / n\) exactly, also with equal values.

- *Exact* (`exact: true`). The knots are all distinct values and the counts their
  multiplicities: this is the EDF itself. A cell with at most `knots` (200) distinct values
  is stored this way, as a rule the counts of molecules of a simulation of Gillespie.
- *Compressed* (`exact: false`). Of a cell with more distinct values the knots are the
  smallest value and the order statistics of the ranks \(\lceil j n / K \rceil\),
  \(j = 1, \dots, K\), with \(K\) = `knots`, equal values taken once. The EDF is then known
  exactly at the knots, and between two knots within
  \([F_n(q_j), \, F_n(q_{j+1}) - 1/n]\).

What a compressed EDF does not know enters every result on the safe side. Against the EDF
\(G_m\) of a sample which is at hand,

- \(D^{-}\) is the largest difference where the EDF is known: the largest of
  \(|F_n(q_j) - G_m(q_j)|\) over the knots and of \(G_m(q_1^{-})\), the share of the sample
  below the smallest knot. It is a lower bound of the statistic
  \(D = \sup_x |F_n(x) - G_m(x)|\). The test uses it: the p-value of a smaller statistic is
  larger, so a compressed report makes a test reject less often.
- \(D^{+} \ge D\) is the upper bound which the knots allow: the largest of \(D^{-}\) and,
  over the pairs of neighbouring knots, of \(F_n(q_{j+1}) - 1/n - G_m(q_j)\) and
  \(G_m(q_{j+1}^{-}) - F_n(q_j)\).

A result states both, and they are equal for an exact EDF. The *resolution* of a report is
the largest \((a_j - 1)/n\), \(j \ge 2\), of its compressed EDFs, the share of replicates
between two knots of which the report keeps no value. It is about \(1/K\), 0.005 for 200
knots, unless many values are equal. `knots: 0` stores every EDF exactly, which makes the
report larger.

## References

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
- Wei F, Dudley RM (2012). Two-sample Dvoretzky-Kiefer-Wolfowitz inequalities. Statist
  Probab Lett 82(3):636-644. [doi:10.1016/j.spl.2011.11.012](https://doi.org/10.1016/j.spl.2011.11.012)
