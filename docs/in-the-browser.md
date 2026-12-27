# Web application

[**Open the web application**](https://matthiaskoenig.github.io/efect/){ .md-button .md-button--primary }

With the web application you test in a browser whether the stochastic simulation of an SBML
model is reproducible. The **Modeler** page tests a model and writes its report, the
**Curator** page tests whether a sample of your own reproduces a report. Both run each of the
[three tests](methods.md).

## Install

Nothing is installed and no account is needed. The page runs in a current browser: Chrome
91, Firefox 89, Safari 16.4 or newer.

There is no server: the page compiles, simulates and analyses the model on the cores of your
machine, and nothing you open leaves your browser. The same seed gives the same replicates,
sample sizes and report as the [command line](cli.md) (an EFECT report up to the last bits of
the sines and cosines of the two platforms).

This page walks through both roles with the example `seir`, a susceptible, exposed,
infectious and recovered population with a virus, simulated with the method `gillespie`. The
times and rates in the screenshots are the ones of the machine which took them.

## Modeler

### 1. Provide a model

Drop an SBML file on the page, choose one, or open one of the [examples](examples.md). The
card below the examples names the model and the number of its states. A link with
`?example=seir` opens an example directly.

![The first step of the modeler: a drop zone, the examples and the opened model](images/modeler-model.png)

### 2. Set up the simulation

An example opens with the setup its report was written with. For a model of your own:

- **Method.** *Gillespie* fires the reactions at random times ([Gillespie 1976](references.md#gillespie1976);
  [Gillespie 1977](references.md#gillespie1977)). *Deterministic with
  distributions* integrates differential equations and is for models whose initial values or
  parameters draw from distributions (SBML distrib). The page says so here when the method of
  Gillespie cannot simulate a model.
- **Fire a negative kinetic law in reverse.** Off by default: a kinetic law which becomes
  negative ends the run with an error. Switch it on for a model which writes a reversible
  reaction as one net rate ([Net rates](cli.md#net-rates)).
- **System size.** Empty by default: the amounts of the model are the particles. Set a
  system size &omega; for a model of rate equations, whose amounts are on the scale of
  concentrations: a value x then stands for &omega; &middot; x particles
  ([System size](cli.md#system-size)). The examples `banerjee2008`, `liu2012` and `lo2005`
  open with theirs.
- **Variables.** The species whose distributions are tested. Fewer variables need fewer
  replicates.
- **Simulation end** and **Steps.** The results are compared at the times from 0 to the end
  in equal steps (50 steps are 51 times).
- **Seed.** The seed of the replicates.
- **Test.** *EFECT* is the test `efect`, *Distribution functions* the test `ks` and *Joint
  distribution* the test `joint`. [The three tests](methods.md) says which one to choose.

The two settings of the method of Gillespie are part of the setup. A report does not hold
them, so a curator needs the ones of the modeler.

**Advanced: the test** holds the options of the chosen test. For the test
[EFECT](efect.md) these are the threshold and the standard deviations of the convergence
point, the schedule of the sample sizes (a pilot and the size it predicts, or doubling sizes)
with the pilot or the initial size, the largest size, and the evaluations and periods of the
ECFs.

![The setup of the simulation with the advanced options of the test](images/modeler-setup.png)

For the other two tests they are the tolerance and the level, from which the sample size
follows, and the knots of a distribution function in the report. The joint test adds the
number of directions and of calibration replicates.

![The advanced options of the test of distribution functions](images/modeler-setup-ks.png)

**Workers** is the number of CPU threads of the simulation and the analysis: *Maximum*,
the default, takes every logical core of the machine, and a number takes that many. The
results do not depend on it. The page keeps the choice for the next visit, and the curator
has the same setting.

**Test the reproducibility** starts the run.

### 3. While it runs

With the test EFECT the page simulates replicates up to a sample size, tests the sample, and
repeats with a larger size until a size is accepted. With the schedule `pilot` these are as a
rule two sizes: the pilot and the size its test predicts. The progress shows the size the
page simulates towards, the replicates simulated so far, their rate per second, the sizes
tested and the time. **Cancel** stops the run.

![The progress of a run while it simulates](images/modeler-running.png)

### 4. The verdict

![The verdict of a reproducible sample](images/modeler-verdict.png)

A green verdict means the sample is reproducible. Its numbers:

- **EFECT sample size**: the number of replicates at which two random halves of the sample
  agree. A curator simulates this number.
- **Reported half**: the report holds the characteristic functions of the first half of the
  sample.
- **EFECT error**: the mean and the standard deviation of the EFECT error of two random halves
  of the sample.
- **Mean + 3 sd**: the statistic of the [convergence point](efect.md#the-convergence-point),
  which is below the threshold (0.075 by default).

An amber verdict says that the largest size was tested and the error is still above the
threshold. Raise the largest size in the advanced options, or test fewer variables.

The buttons below the verdict download the results:

![The downloads of a run](images/modeler-downloads.png)

- **EFECT report (JSON)** is the file you publish with the model and a curator tests
  against, in the format of [libSSR](references.md#libssr) ([its fields](efect.md#the-efect-report)).
- **Size tests (JSON)** are the rows of the table of the tested sizes.
- **Sample (CSV)** is the accepted sample, one row per replicate and time.
- **Test it as a curator** hands the report and the model to the Curator page.

### 5. The error over the sample size

![The EFECT error of the tested sizes with the fit of a power law](images/modeler-error.png)

Every point is one tested sample size on logarithmic axes: the mean of the EFECT error of
random halves, with a bar of three standard deviations to each side. A size is accepted when
the upper end of its bar is below the dashed threshold. The error falls with the sample size
\(n\) as \(1/\sqrt{n}\), a straight line on these axes. The orange line is this law through
the latest test, and the page tests next the size at which it crosses the threshold
([the search for the sample size](efect.md#the-search-for-the-sample-size)). With the
schedule `doubling` the line is a fit through all tested sizes.

The table lists the same tests in numbers, with the evaluations each took to converge:

![The table of the tested sample sizes](images/modeler-tests.png)

### 6. Throughput

![The throughput of a run](images/modeler-throughput.png)

What the run computed and where its time went, measured in your browser:

- **Replicates simulated** and **Replicates per second** of simulation.
- **Values**: the numbers of the sample, one per replicate, time and variable.
- **Reaction firings** and **Firings per second**, with the method of Gillespie.
- **Simulation workers** and **Analysis workers**: the workers which the two kinds of work
  used, see the setting **Workers**. The analysis uses one worker per time at most.
- **Time**: *Compile* is the compilation of the model, *Load* the start of the workers,
  *Simulation* the replicates and *Analysis* the tests, the report and the statistics of the
  plots.

### 7. The distributions

![The distributions of the variables over time](images/modeler-trajectories.png)

For every variable the plot shows the median of the sample over time, the bands of the
central 50 % and 90 % of the replicates, and the first replicates as thin lines.

### 8. The characteristic functions

![The empirical characteristic function of a variable at a time](images/modeler-ecf.png)

The plot shows the
[empirical characteristic function](efect.md#the-empirical-characteristic-function) of one
variable at one time, real and imaginary part over the transform variable. Choose the variable
and the time above the plot. The report holds one such function for every variable and time.
The function of a spread out distribution starts at 1 and decays; the one of a narrow
distribution far from 0 oscillates. For whole numbers, as the counts of a stochastic
simulation, the function repeats with the period \(2\pi\): the plot shows the second peak of
`S` at 6.28.

### 9. The tests of distribution functions

The tests *Distribution functions* and *Joint distribution* do not search for a sample size.
The page states the size before it simulates, simulates it (for the joint test after the
calibration replicates) and writes the report. This is the example `bistable` with the test
*Distribution functions*:

![The verdict of the test of distribution functions](images/ks-verdict.png)

- **Sample size**: the replicates of the report, and the number a curator simulates. It
  follows from the tolerance and the number of distribution functions
  ([the formula](ks.md#the-sample-size-follows-from-a-tolerance)).
- **Distribution functions**: one per cell; for the joint test one per direction and one per
  cell without variance.
- **Difference of the halves**: the largest difference of the distribution functions of the
  first and the second half of the sample, with its p-value over all functions. It is a
  [check of the simulation](ks.md#the-check-on-the-halves): halves of independent
  replicates agree, and the verdict turns amber when they do not.

The plot below the verdict shows the two halves where they differ most:

![The distribution functions of the two halves where they differ most](images/ks-halves.png)

The last plot is a distribution function of the report, the share of the replicates up to a
value. Choose the variable and the time, or for the joint test the direction:

![An empirical distribution function of the report](images/ks-edf.png)

The [joint test](joint.md) reports the same for its projections. A projection is one number
per replicate, a weighted sum of all its variables and times:

![The verdict of the joint test](images/joint-verdict.png)

The downloads are the report of the test (`ks_report.json`, `joint_report.json`) and the
sample.

## Curator

A curator has a report and tests whether a sample of their own simulation reproduces it.

### 1. Provide the report

Drop the report of any of the three tests (or an EFECT report of libSSR), or choose the
report of an example. The page states its test, its variables, times and sample size.
**Test it as a curator** on the Modeler page arrives here with the report of that run.

![The first step of the curator: the report](images/curator-report.png)

A report of another test is named as such:

![A report of the test of distribution functions in the first step of the curator](images/curator-report-ks.png)

### 2. Provide your sample

With **Simulate the model here** the page simulates the model you drop, with the variables
and the times of the report. With **Sample of another simulator** you drop comma separated
values with the header `replicate,time,<variables>`, the times of the report and at least
the number of replicates the page states.

Use another seed than the modeler: the same seed repeats the replicates of the report, which
tests nothing. Set **Fire a negative kinetic law in reverse** and the **System size** as the
modeler did, because a report does not hold them. An example and **Test it as a curator**
set them.

![The second step of the curator: the model and its seed](images/curator-sample.png)

**Test the report** simulates twice the sample size of an EFECT report, or the sample size
of a report of the other tests, and tests it.

### 3. A report which is reproduced

![The results of a curator whose sample reproduces the report](images/curator-reproduced.png)

- **EFECT error**: the largest distance between the characteristic functions of a random half
  of your sample and the ones of the report.
- **Error of your halves**: the EFECT error of two random halves of your own sample. It is
  the scale the error above is measured against.
- **p-value**: the probability that an error as large as the first comes from the distribution
  of the second ([the formula](efect.md#the-test-of-a-curator)). The report is reproduced when
  it is 0.05 or larger. An error below the mean error of your halves has the p-value 1.
- **EFECT error of every variable**: the largest distance of every variable over the times,
  which shows where the samples differ.
- **Characteristic functions**: the function of the report (solid) and of your sample (dashed)
  for the variable and the time where they differ most.

**Comparison (JSON)** downloads these numbers.

### 4. A report which is not reproduced

This is the report of the example `immigration_death` tested against the same model with
another parameter: the rate of the production is 11 instead of 10.

![The results of a curator whose model is not the reported one](images/curator-not-reproduced.png)

The verdict is amber. The error of the halves of the curator's sample is 0.057, but its
distance to the report is 0.58, ten times as large, and the p-value 0.003 is below 0.05. The
dashed functions of the curator oscillate at another frequency than the solid ones of the
report, because the mean of the distribution differs.

Another method, other initial values or an error in a simulator also give a report which is
not reproduced.

### 5. Reports of the tests of distribution functions

For a report of the test *Distribution functions*:

![The results of a curator of the test of distribution functions](images/curator-ks-reproduced.png)

- **Largest difference**: the largest difference of a distribution function of your sample
  and of the report, a share of the replicates. Where the report holds a function in
  compressed form it is a range, the bounds which the knots of the report allow.
- **p-value**: the smallest p-value of the functions, adjusted for their number. The report is
  reproduced when it is 0.05 or larger.
- **Tolerance**: the tolerance of the report and whether the largest difference *kept* it,
  *exceeded* it, or is so close to it that the knots of the report leave it *not resolved*. This
  describes the two samples and is not the decision
  ([two statements](ks.md#two-statements-the-decision-and-the-tolerance)).
- **Largest difference of every variable** and the two **distribution functions** where they
  differ most: the report solid, your sample dashed.

For the joint test the bars are the directions which differ most, with their adjusted
p-values, and the verdict also states the energy distance, the effect size of the test:

![The results of a curator of the joint test](images/curator-joint-reproduced.png)

The report of the test *Distribution functions* of `immigration_death` against the model with
the rate of the production 11 instead of 10:

![The results of a curator of the test of distribution functions whose model is not the reported one](images/curator-ks-not-reproduced.png)

Nearly every function is rejected, the largest difference is far above the tolerance, and the
dashed function of the curator is shifted to larger values.
