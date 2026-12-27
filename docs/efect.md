# The EFECT method

EFECT, the Empirical Characteristic Function Equality Convergence Test, answers one question:
when are the results of a stochastic simulation reproducible? It was introduced by
[Sego et al. 2026](https://doi.org/10.1038/s44260-026-00094-y), whose reference
implementation is the Python library [libSSR](https://github.com/tjsego/libSSR); the code and
the test cases of the publication are in
[tjsego/ssr_project_2024](https://github.com/tjsego/ssr_project_2024).

EFECT is the default of the [three tests](methods.md) of `efect`. This page states the
method as `efect` computes it. Every formula is the one of the code in
[`crates/core/src`](https://github.com/matthiaskoenig/efect/tree/main/crates/core/src), and
the last section lists where `efect` differs from libSSR and the publication.

## Results as random variables

A stochastic simulation gives other numbers on every run. One run, a *replicate*, gives a
value \(x_v(t)\) for every variable \(v\) of \(V\) variables at every simulation time \(t\) of
\(T\) times. For a fixed variable and time the value is a draw of a real random variable
\(X_{v,t}\). A *sample* of the size \(n\) holds \(n\) independent replicates, and with them
\(n\) draws

\[
x_{v,t}^{(1)}, \dots, x_{v,t}^{(n)}
\]

of each of the \(V \cdot T\) random variables. A pair of a time and a variable is called a
*cell* below. "The same result" cannot mean the same numbers; it means the same distribution
of every \(X_{v,t}\).

## The characteristic function

The characteristic function of a real random variable \(X\) is

\[
\varphi_X(\tau) = \operatorname{E}\left[ e^{i \tau X} \right]
= \operatorname{E}[\cos(\tau X)] + i \operatorname{E}[\sin(\tau X)],
\qquad \tau \in \mathbb{R} .
\]

Three of its properties make it the right object to compare:

- It exists for every distribution, also for one without a density or without moments,
  because \(|e^{i \tau X}| = 1\). Therefore \(|\varphi_X(\tau)| \le 1\) and
  \(\varphi_X(0) = 1\).
- It identifies the distribution: two random variables have the same distribution if and only
  if their characteristic functions are equal for every \(\tau\) (the uniqueness theorem; the
  distribution follows from \(\varphi_X\) by the inversion formula).
- It is bounded and has no unit of its own, so the distance of two characteristic functions
  has the same meaning for a count of molecules, a concentration or an angle.

## The empirical characteristic function

The empirical characteristic function (ECF) of the values \(x^{(1)}, \dots, x^{(n)}\) of a
cell replaces the expectation by the mean of the sample:

\[
\hat\varphi_n(\tau) = \frac{1}{n} \sum_{j=1}^{n} e^{i \tau x^{(j)}}
= \frac{1}{n} \sum_{j=1}^{n} \cos\left(\tau x^{(j)}\right)
+ \frac{i}{n} \sum_{j=1}^{n} \sin\left(\tau x^{(j)}\right) .
\]

By the law of large numbers \(\hat\varphi_n(\tau)\) converges to \(\varphi_X(\tau)\) for every
\(\tau\), with an error of the order \(n^{-1/2}\). Two samples of the same distribution
therefore have ECFs which approach each other as the samples grow, and two samples of
different distributions have ECFs which stay apart.

## The transform grid

The ECF is evaluated at \(K\) evenly spaced values of the transform variable,

\[
\tau_k = k \, \frac{\tau_{\max}}{K - 1}, \qquad k = 0, \dots, K - 1,
\qquad \tau_{\max} = \frac{2 \pi p}{\sigma} ,
\]

with \(K = 100\) evaluations and \(p = 5\) periods by default. \(\sigma\) is the standard
deviation of the values of the cell (of the population, with the divisor \(n\)):

\[
\sigma = \sqrt{ \frac{1}{n} \sum_{j=1}^{n} \left( x^{(j)} - \bar x \right)^2 },
\qquad \bar x = \frac{1}{n} \sum_{j=1}^{n} x^{(j)} .
\]

A characteristic function varies on the scale \(1/\sigma\) of the transform variable, so the
grid covers the same \(p\) periods of every cell whatever the scale of its variable. A cell
without variance (\(\sigma = 0\), for example every initial value of a model which starts at a
fixed state) has \(\tau_{\max} = 1\).

The values \(e^{i \tau_k x}\) of one value \(x\) are the powers of one complex number,
\(e^{i \tau_k x} = \left(e^{i x \Delta\tau}\right)^k\) with \(\Delta\tau = \tau_{\max} / (K - 1)\).
`efect` computes one sine and cosine per value and one complex product per evaluation. The
rounding of the products grows to a few units of \(K \cdot 10^{-16}\), far below any distance
the test resolves.

## The EFECT error

The distance of the ECFs of two samples \(A\) and \(B\) of one cell is their largest distance
over the grid, as complex numbers:

\[
d_{v,t}(A, B) = \max_{k} \left| \hat\varphi^{A}_{v,t}(\tau_k) - \hat\varphi^{B}_{v,t}(\tau_k) \right| .
\]

The EFECT error of the two samples is the largest distance over all cells:

\[
E(A, B) = \max_{v, t} \; d_{v,t}(A, B) .
\]

Both ECFs of a cell are evaluated on one grid. For two samples (`efect compare`) it is the
grid of the standard deviation of the first sample. The error is 0 for equal samples and at
most 2. It is a supremum distance over the grid, the times and the variables: one variable at
one time whose distributions differ is enough for a large error.

## The test for reproducibility

A sample is *reproducible* when a second sample of the same size would give the same ECFs. The
test estimates this from the sample itself. The sample \(S\) of the size \(n\) is split at
random into a half \(H\) of \(\lfloor n/2 \rfloor\) replicates and the rest, and the EFECT
error of the two halves is one evaluation:

\[
e = E(H, S \setminus H)
= \max_{v, t} \max_{k} \left| \hat\varphi^{H}_{v,t}(\tau_k) - \hat\varphi^{S \setminus H}_{v,t}(\tau_k) \right| .
\]

The grid of a cell is the one of the standard deviation of *all* \(n\) values of the cell, so
it is the same for every split.

The evaluation is repeated with new random halves in increments of \(m = 100\) evaluations.
After the increment \(r\) the mean of all \(r m\) evaluations so far is \(\mu_r\). The sampling
ends after the increment \(r \ge 2\) at which the mean changed by less than the tolerance
relative to the mean,

\[
\frac{\left| \mu_r - \mu_{r-1} \right|}{\mu_{r-1}} < \varepsilon, \qquad \varepsilon = 10^{-3} ,
\]

or after 10 000 evaluations, which counts as not converged. A sample whose evaluations are all
0 (every cell without variance) ends after its first increment. The result of the test is the
mean and the standard deviation (of the population) of the \(N\) evaluations:

\[
\mu = \frac{1}{N} \sum_{s=1}^{N} e_s, \qquad
s_e = \sqrt{ \frac{1}{N} \sum_{s=1}^{N} (e_s - \mu)^2 } .
\]

The halves are drawn from a seed (`--sampling-seed`, 0 by default): the halves of the
increment \(r\) are the first \(\lfloor n/2 \rfloor\) indices of a shuffle of Fisher and Yates
by a stream of xoshiro256++ which is seeded from the seed and \(r\). A test therefore gives the
same numbers in every run and on every number of threads. It also means that a sample can be
tested in parts: the evaluation \(s\) of the whole sample is the largest evaluation \(s\) of
samples which hold the same replicates with a part of the times each. The web application
tests a sample this way, one part of the times per worker.

## The convergence point

The EFECT error of the halves decreases with the size of the sample. A size \(n\) is accepted,
and the sample is called reproducible, at the EFECT convergence point: the mean of the error
plus three standard deviations is below the threshold,

\[
c(n) = \mu(n) + 3 \, s_e(n) < 0.075 .
\]

The accepted \(n\) is the *EFECT sample size*. The number of standard deviations and the
threshold are options (`--deviations`, `--threshold`).

## The search for the sample size

The modeler tests the sample at increasing sizes and simulates only the replicates which are
missing: the replicate \(i\) of a seed has the same values in every sample. The sizes are even.
The search ends with the first accepted size, or at the largest size (100 000 by default,
`--max-size`) with the answer "not reproducible at this size". Which sizes are tested is the
*schedule* (`--schedule`). It changes the path to the EFECT sample size and nothing else: the
criterion, the test, the report and the curator are the same.

### The schedule `pilot`

The EFECT error of two halves is the largest modulus of means of \(n\) terms with random
signs, so the statistic falls as \(c(n) \approx a / \sqrt{n}\), with nearly the same \(a\) for every model
([measured](validation.md#what-the-efect-criterion-measures) on all examples). One test
therefore predicts the size. This is the default.

1. The first size is the *pilot*, \(n_0 = 1000\) (`--pilot-size`). Its test gives
   \(c_0 = c(n_0)\); a pilot below the threshold is accepted.
2. The law through the pilot reaches the threshold at \(n^{*} = n_0 \, (c_0 / 0.075)^2\).
   The next size is \(n_1 = \lceil g \, n^{*} \rceil\) with the *margin* \(g = 1.06\)
   (`--margin`), for the scatter of the statistic between the pilot and the larger sample.
3. The test of \(n_1\) confirms the size, as a rule. If it does not, the size is predicted
   again from the latest test alone, and is at least 1.05 times the last one:

    \[
    n_{k+1} = \left\lceil \max\left( g \, n_k \left( \frac{c_k}{0.075} \right)^2 ,\; 1.05 \, n_k \right) \right\rceil .
    \]

The accepted size is the predicted one with its margin, about \(g\) times the size at which
the statistic meets the threshold. It is not claimed to be the smallest reproducible size.

### The schedule `doubling`

The schedule of the first release, which assumes no exponent.

1. The first size is \(n_1 = 100\) (`--initial-size`); while fewer than three sizes are
   tested, the next size is twice the last one (100, 200, 400).
2. From three sizes on, the statistic is fitted by a power law \(c(n) \approx a \, n^{b}\): the
   least squares line \(\ln c = \ln a + b \ln n\) through all sizes tested so far.
3. The law predicts the size at which the statistic reaches the threshold,
   \(n^{*} = (0.075 / a)^{1/b}\). The next size is \(1.1 \, n^{*}\), a margin of 10 % for the
   scatter of the statistic, but at least 1.25 times and at most 8 times the last size:

    \[
    n_{\text{next}} = \left\lceil \min\left( \max\left( 1.1 \, n^{*},\; 1.25 \, n_{\text{last}} \right),\; 8 \, n_{\text{last}} \right) \right\rceil .
    \]

    Without a usable law (\(b \ge 0\)) the size doubles.

The results are rounded to 6 significant figures before the analysis (`--sig-figs`), the
precision a simulator writes its results with, so a report does not depend on the last bits of
a platform.

## The EFECT report

The modeler publishes the ECFs of the *first half* of the accepted sample, the replicates
\(0, \dots, n/2 - 1\), with the statistics of the test. The report is a JSON object, the one
libSSR writes and reads (`EFECTReport`):

| field | content |
|---|---|
| `level`, `version` | the EFECT level and version of the report, both 0 |
| `variableNames` | the names of the \(V\) variables |
| `simulationTimes` | the \(T\) simulation times |
| `sampleSize` | the size of the reported sample: \(n/2\), half the EFECT sample size |
| `ecfNumberOfEvaluations` | \(K\), the number of evaluations of every ECF |
| `ecfEvaluations` | for every time and variable the \(2K\) numbers \(\operatorname{Re} \hat\varphi(\tau_0), \operatorname{Im} \hat\varphi(\tau_0), \operatorname{Re} \hat\varphi(\tau_1), \dots\) of the ECF of the reported sample |
| `ecfFinalTransformVarVals` | for every time and variable \(\tau_{\max}\) of that ECF, from the standard deviation of the reported sample |
| `errorMetricMean` | \(\mu\), the mean of the EFECT error of the test for reproducibility of the accepted sample |
| `errorMetricStDev` | \(s_e\), its standard deviation |
| `numberOfSigFigs` | the significant figures the results were rounded to |

`ecfEvaluations` and `ecfFinalTransformVarVals` are objects by time and, within a time, by
variable. A time is named by the text Python prints for its double (`"0.0"`, `"2.5"`,
`"1e-05"`), as libSSR writes it; `efect` reads a report whose times are printed in any other
way as well. A report is checked when it is read (`efect validate`): its fields are
complete and consistent in their sizes, every number is finite, every final value is positive
and the statistics are not negative.

## The test of a curator

A curator tests whether results of their own reproduce a report. The report states the sample
size \(N_R\) (`sampleSize`), and the curator simulates a sample \(C\) of \(2 N_R\) replicates of
the reported variables and times, with their own simulator or with another seed. The sample is
rounded to the significant figures of the report.

1. **The curator's own test for reproducibility.** \(C\) is tested as above, with the \(K\) of
   the report. It gives \(M\) evaluations with the mean \(\mu_C\) and the standard deviation
   \(s_C\), here the estimate with the divisor \(M - 1\). This is the distribution of the EFECT
   error of two samples of the size \(N_R\) which come from the curator's simulation.
2. **The comparison with the report.** A random half \(H\) of \(C\) (\(N_R\) replicates, drawn
   from the seed) is compared with the report: the ECF of every cell of \(H\) is evaluated on
   the grid of the report (its \(\tau_{\max}\) and \(K\)), and

    \[
    E_{\text{cmp}} = \max_{v,t} \max_k \left| \hat\varphi^{H}_{v,t}(\tau_k) - \hat\varphi^{\text{report}}_{v,t}(\tau_k) \right| .
    \]

3. **The p-value.** The null hypothesis is that \(E_{\text{cmp}}\) is one more draw of the
   distribution of step 1. Nothing is assumed about that distribution, so the p-value is the
   bound of the inequality of Chebyshev for a mean and a variance which are estimated from
   \(M\) draws (Saw, Yang and Mo 1984). It is 1 for \(E_{\text{cmp}} < \mu_C\), and otherwise

    \[
    p = \min\left( 1,\; \frac{1}{M + 1} \left\lfloor \frac{M + 1}{M} \left( \frac{M - 1}{\lambda^2} + 1 \right) \right\rfloor \right),
    \qquad \lambda^2 = \frac{\left( E_{\text{cmp}} - \mu_C \right)^2}{\frac{M + 1}{M} \, s_C^2} .
    \]

4. **The decision.** The report is *reproduced* if and only if \(p \ge 0.05\) (`--alpha`).

The smallest p-value of \(M\) evaluations is \(1/(M + 1)\); a test has 200 evaluations at
least, so a clear difference is always below the level. The bound of Chebyshev is conservative:
the test rejects only an error which is far outside of what two halves of the curator's own
sample show.

A curator who uses the seed of the modeler with the same simulator repeats the replicates of
the report, which tests nothing. The tools therefore default to another seed for the curator.

## The seeds of the replicates

`efect` simulates the replicates with
[sbmlsim-core](https://github.com/matthiaskoenig/sbmlsim-core). The replicate \(i\) of a
simulator of the seed \(s\) is simulated with the seed \(\operatorname{child}(s, i)\), a mix of
SplitMix64 of \(s\) and \(i\) (and \(s\) itself for \(i = 0\)). This one seed drives everything
random in a replicate:

- with the method `gillespie`, the firings of the stochastic simulation algorithm of Gillespie
  (the direct method): the waiting time to the next firing and the reaction which fires, drawn
  from a stream of xoshiro256++;
- with either method, the draws of the distributions in the initial assignments and in the
  event assignments of the model (the SBML package distrib), for example a parameter drawn
  from a normal distribution, and the order of simultaneous events of equal priority.

The events of a model execute with either method. With the method `gillespie` a kinetic law
is a propensity and must not be negative: a negative one ends the replicate with an error,
unless the setup asks to fire it in reverse ([Net rates](cli.md#net-rates)), which simulates
the net rate of a reversible reaction and not its two directions. An amount is a number of
particles, which a firing changes by the stoichiometry of its reaction: a model of rate
equations with amounts on the scale of concentrations runs with a system size
([System size](cli.md#system-size)), the particles which one unit of its amounts stands for,
which sets the noise of the simulation. A report holds no setup, so the method and these two
settings belong to what a modeler publishes with the model.

A replicate is a function of the seed and its index alone. It does not depend on the number of
threads or workers, on the replicates simulated before it, or on whether it runs natively or
in a browser, so the command line, the Python package and the web application grow the same
sample from the same seed.

## What "reproducible" claims

An accepted sample says: at this sample size, two independent samples of this simulation
agree in the distribution of every reported variable at every reported time, to an EFECT error
of about \(\mu\). A reproduced report says: the curator's sample is no further from the
reported ECFs than two halves of the curator's own sample are from each other.

It does not say more than that:

- EFECT compares the *marginal* distribution of every cell. Two simulations with the same
  marginals and different correlations between times or between variables are not told apart.
- It compares at the reported times and variables only, and on a grid of \(K\) values of the
  transform variable up to \(\tau_{\max}\), not for every \(\tau\).
- It tests whether two simulations agree, not whether either is correct. A wrong model
  implemented twice in the same way is reproduced.
- The sample size is the one of the reported setup. More variables or times, a tighter
  threshold or another seed can need more replicates.
- The p-value is a bound, not an exact probability, and "reproduced" means "not shown to
  differ at the level 0.05".

## Differences to libSSR and the publication

`efect` is validated against libSSR (`python/tests/test_libssr.py`): ECFs, final values,
distances, p-values and reports agree to the rounding of doubles. It differs where stated here.

- **The halves are drawn from a seed.** libSSR shuffles with the global generator of numpy, so
  its test gives other evaluations in every run. `efect` derives the halves of every increment
  from the seed and the index of the increment. The evaluations of the two tools are
  therefore other draws of the same distribution: their means and quantiles agree, their single
  values do not.
- **The tolerance of the sampling.** `efect` ends the sampling at a relative change of the mean
  below \(10^{-3}\), the criterion of the publication; the default of `sample_efect_error` of
  libSSR is \(10^{-4}\).
- **The periods of the grid.** The default is \(p = 5\), as in libSSR; the publication names 3.
- **A test in parts.** The evaluations of a sample are the largest ones of its parts, which
  `efect` uses to test a sample on all cores and in the workers of a page. The numbers are the
  ones of the test of the whole sample.
- **An error exactly at the mean.** For \(E_{\text{cmp}} = \mu_C\) the formula of the
  p-value divides by \(\lambda^2 = 0\). libSSR raises a `ZeroDivisionError` there; `efect`
  gives \(p = 1\), the limit of the formula and the value for an error which is not above the
  mean.
- **Phases far above 1.** A double holds a phase \(\tau x\) to a relative rounding of about
  \(10^{-16}\). For a cell whose values are much larger than their standard deviation the phase
  is large, and two correct evaluations of the ECF differ by about \(10^{-16} \, \tau x\). This
  bounds the agreement of any two implementations, also of `efect` and libSSR, and of a native
  build and the WebAssembly module, whose sines and cosines differ in their last bit.
- **The size schedule.** The search for the sample size, by a pilot or by the fit of a power
  law, is the one of `efect`. libSSR tests the sample a user gives it.
- **Other tests.** The tests of distribution functions, `ks` and `joint`, are the ones of
  `efect`; see [The three tests](methods.md).
- **The examples.** They are compared at 51 times instead of the 1001 of the publication, and
  some models are written differently; see [Examples](examples.md).
