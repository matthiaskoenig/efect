# The web application

[**Open the web application**](https://matthiaskoenig.github.io/efect/){ .md-button .md-button--primary }

The web application runs the two roles of EFECT in a browser: the **Modeler** tests whether the
stochastic simulation of an SBML model is reproducible and writes its EFECT report, the
**Curator** tests whether a sample of your own reproduces a report. Both also run the two
[tests of distribution functions](methods.md). There is no server.
The model is compiled, simulated and analysed in the page, on all cores of your machine, and
nothing you open leaves your browser.

This page walks through both with the example `seir` (a susceptible, exposed, infectious and
recovered population with a virus, simulated with the method of Gillespie). The screenshots
are taken from the application by `web/scripts/doc-screenshots.mjs`; their times and rates
are the ones of the machine which took them.

## The modeler

### 1. Provide a model

Drop an SBML file on the page, choose one, or open one of the
[examples](examples.md). The model is compiled in the page; the card below the examples names
it and the number of its states. A link with `?example=seir` opens an example directly.

![The first step of the modeler: a drop zone, the examples and the opened model](images/modeler-model.png)

### 2. Set up the simulation

An example opens with the setup its report was written with. For a model of your own:

- **Method.** *Gillespie* fires the reactions at random times. *Deterministic with
  distributions* integrates differential equations and is for models whose initial values or
  parameters draw from distributions (SBML distrib). A model the method of Gillespie cannot
  simulate (rate rules, delays, kinetic laws which depend on the time) says so here. The
  events of a model execute with both methods (the example `dosing`).
- **Fire a negative kinetic law in reverse.** Shown for the method of Gillespie, and off by
  default: a kinetic law which becomes negative then ends the run with an error which names
  the reaction. Switched on, the reaction fires in its reverse direction with the absolute
  value of the law as its propensity, which runs a model that writes a reversible reaction as
  one net rate. This is exact only when the net law is forward minus backward mass action and
  one of the two directions vanishes; where both are active, the firings which cancel are left
  out, so the noise is smaller than the one of the two reactions and nothing fires at an
  equilibrium ([Net rates](cli.md#net-rates)). The setting is part of the setup: a curator
  needs the one of the modeler.
- **System size.** Shown for the method of Gillespie, and empty by default: the amounts of
  the model are then the particles. With a system size &omega;, a value x of the model stands
  for &omega; &middot; x particles: the propensity of a reaction is &omega; times its kinetic
  law, and a firing changes x by the stoichiometry over &omega;. This runs a model of rate
  equations, whose amounts are on the scale of concentrations and which ends with an error
  otherwise. The results stay in the units of the model. The initial amounts must be whole
  numbers of particles. The simulation is the exact one of the particles for kinetic laws of
  the order 0 and 1; a law of a higher order in one species differs from it by terms of the
  order 1/&omega; ([System size](cli.md#system-size)). The system size sets the noise and is
  part of the setup: a curator needs the one of the modeler. The examples `banerjee2008`,
  `liu2012` and `lo2005` open with theirs.
- **Variables.** The species whose distributions are tested. Fewer variables need fewer
  replicates.
- **Simulation end and steps.** The results are compared at the times from 0 to the end in
  equal steps (50 steps are 51 times).
- **Seed.** The seed of the replicates. The same seed gives the same replicates and the same
  report, in the page and on the command line.

- **Test.** How samples are compared, one of the [three tests](methods.md). *EFECT* compares
  the characteristic function of every variable and time and writes the report of libSSR.
  *Distribution functions* compares the distribution function of every variable and time
  with the test of Kolmogorov and Smirnov, with about a third of the replicates.
  *Joint distribution* compares whole trajectories through random projections and also sees
  how times and variables depend on each other.

*Advanced: the test* holds the options of the chosen test. For [EFECT](efect.md): the
threshold and the standard deviations of the convergence point, how the sample sizes are
chosen (a pilot and the size it predicts, or the doubling sizes of the first release) with
the pilot or the first size, the largest sample size, the evaluations and periods of the ECFs
and the significant figures. The defaults of the criterion are the ones of the publication and
of libSSR.

![The setup of the simulation with the advanced options of the test](images/modeler-setup.png)

For the tests of distribution functions: the tolerance and the level, from which the sample
size follows, the knots of a distribution function in the report, and for the joint test the
number of directions and of calibration replicates.

![The advanced options of the test of distribution functions](images/modeler-setup-ks.png)

**Test the reproducibility** starts the run.

### 3. While it runs

With the test EFECT the page simulates replicates up to a sample size, tests the sample, and
repeats with a larger size until a size is accepted: as a rule the pilot of 1000 replicates
and the size its test predicts. The progress shows the size it simulates towards, the
replicates simulated so far, their rate per second, the sizes tested and the time. During a
test it shows the number of evaluations of the EFECT error. **Cancel** stops the run at once.

![The progress of a run while it simulates](images/modeler-running.png)

### 4. The verdict

![The verdict of a reproducible sample](images/modeler-verdict.png)

A green verdict means the sample is reproducible. Its numbers:

- **EFECT sample size**: the number of replicates at which two random halves of the sample
  agree. This is the number of replicates a simulation of this model needs for reproducible
  results, and the number a curator simulates.
- **Reported half**: the report holds the characteristic functions of the first half of the
  sample.
- **EFECT error**: the mean and the standard deviation of the EFECT error of two random halves
  of the sample.
- **Mean + 3 sd**: the statistic of the [convergence point](efect.md#the-convergence-point),
  which is below the threshold 0.075.

An amber verdict says that the largest size was tested and the error is still above the
threshold. Raise the largest size in the advanced options, or test fewer variables.

The buttons below the verdict download the results:

![The downloads of a run](images/modeler-downloads.png)

- **EFECT report (JSON)** is what you publish with the model: the file a curator tests
  against, in the format of libSSR ([its fields](efect.md#the-efect-report)).
- **Size tests (JSON)** are the rows of the table below.
- **Sample (CSV)** is the accepted sample, one row per replicate and time.
- **Test it as a curator** hands the report and the model to the Curator page.

### 5. The error over the sample size

![The EFECT error of the tested sizes with the fit of a power law](images/modeler-error.png)

Every point is one tested sample size on logarithmic axes: the mean of the EFECT error of
random halves, with a bar of three standard deviations to each side. The upper end of the bar
is the statistic which has to be below the dashed threshold. The error of a sample falls with
its size as \(1/\sqrt{n}\), a straight line on these axes. The orange line is this
[law](efect.md#the-search-for-the-sample-size) through the statistic of the latest test; where
the line through the pilot crosses the threshold is the size the page tests next, with a
margin of 6 %. The last point is the first one whose bar ends below the threshold. With the
doubling sizes the line is a fit through all tested sizes.

The table lists the same tests in numbers, with the evaluations each took to converge:

![The table of the tested sample sizes](images/modeler-tests.png)

### 6. Throughput

![The throughput of a run](images/modeler-throughput.png)

What the run computed and where its time went, counted and measured in your browser:

- **Replicates simulated** and **replicates per second** of simulation.
- **Values**: the numbers of the sample, one per replicate, time and variable.
- **Reaction firings** and **firings per second**, with the method of Gillespie: the firings
  of reactions in all replicates, as the engine counted them.
- **Simulation workers** and **analysis workers**: the threads of the two kinds of work. The
  page uses one worker less than the logical cores for the simulations, and every core for the
  analysis; the two take turns.
- **Time**: *compile* is the compilation of the model when it was opened, *load* the start of
  the workers and their engines, *simulation* the replicates and *analysis* the tests of all
  sizes, the report and the statistics of the plots.

### 7. The distributions

![The distributions of the variables over time](images/modeler-trajectories.png)

For every variable the median of the sample over time, the bands of the central 50 % and 90 %
of the replicates, and the first replicates as thin lines. This is what the simulation looks
like; EFECT compares the distribution at every time of this plot.

### 8. The characteristic functions

![The empirical characteristic function of a variable at a time](images/modeler-ecf.png)

The [empirical characteristic function](efect.md#the-empirical-characteristic-function) of one
variable at one time, real and imaginary part over the transform variable. Choose the variable
and the time above the plot. The report holds one such function for every variable and time. A
function which starts at 1 and decays is the one of a spread out distribution; a narrow
distribution far from 0 oscillates. For whole numbers, as the counts of a stochastic
simulation, the function repeats with the period \(2\pi\): the plot shows the second peak of
`S` at 6.28. When a function decays early, the plot opens on that part of its domain and
offers *Show the whole domain*.

### 9. The tests of distribution functions

With the test *Distribution functions* or *Joint distribution* there is no search: the page
states the sample size before it simulates, simulates it (for the joint test after the
calibration replicates) and writes the report. This is the example `bistable` with the test
*Distribution functions*:

![The verdict of the test of distribution functions](images/ks-verdict.png)

- **Sample size**: the replicates of the report, and the number a curator simulates. It
  follows from the tolerance and the number of distribution functions
  ([the formula](methods.md#the-sample-size-follows-from-a-tolerance)).
- **Distribution functions**: one per variable and time; for the joint test one per direction
  and one per cell without variance.
- **Difference of the halves**: the largest difference of the distribution functions of the
  first and the second half of the sample, with its p-value over all functions. It is a
  [check of the simulation](methods.md#the-check-on-the-halves): halves of independent
  replicates agree, and the verdict turns amber when they do not.

The plot below the verdict shows the two halves where they differ most:

![The distribution functions of the two halves where they differ most](images/ks-halves.png)

The last plot is a distribution function of the report, the share of the replicates up to a
value. Choose the variable and the time, or for the joint test the direction:

![An empirical distribution function of the report](images/ks-edf.png)

The joint test reports the same for its projections. A projection is one number per
replicate, a weighted sum of all its variables and times, each scaled by the calibration
replicates:

![The verdict of the joint test](images/joint-verdict.png)

The downloads are the report of the test (`ks_report.json`, `joint_report.json`) and the
sample.

## The curator

A curator has a report and wants to know whether their simulation reproduces it.

### 1. Provide the report

Drop the report (the JSON of the modeler of any test, or an EFECT report of libSSR), or choose
the report of an example. The page checks it and states its test, its variables, times and
sample size, and how many replicates it will simulate. *Test it as a
curator* on the Modeler page arrives here with the report of that run.

![The first step of the curator: the report](images/curator-report.png)

A report of another test is named as such:

![A report of the test of distribution functions in the first step of the curator](images/curator-report-ks.png)

### 2. Provide your sample

Either *Simulate the model here*: the page simulates the model you drop with the variables and
the times of the report. Or *Sample of another simulator*: comma separated values with the
header `replicate,time,<variables>` and twice the reported sample size of replicates at least.

The seed of a model is not the seed of the report. With the same seed the page would repeat
the replicates of the report, which tests nothing, so it proposes another one. A report does
not hold the settings of the method of Gillespie: set *Fire a negative kinetic law in reverse*
and the *System size* as the modeler did. An example and *Test it as a curator* set them.

![The second step of the curator: the model and its seed](images/curator-sample.png)

**Test the report** simulates twice the sample size of an EFECT report, or the sample size
of a report of the other tests, and tests it.

### 3. A report which is reproduced

![The results of a curator whose sample reproduces the report](images/curator-reproduced.png)

- **EFECT error**: the largest distance between the characteristic functions of a random half
  of your sample and the ones of the report.
- **Error of your halves**: the EFECT error of two random halves of your own sample, from your
  own test for reproducibility. It is the scale the error above is measured against.
- **p-value**: the probability that an error as large as the first comes from the distribution
  of the second ([the formula](efect.md#the-test-of-a-curator)). The report is reproduced when
  it is 0.05 or larger. An error below the mean error of your halves has the p-value 1.
- **EFECT error of every variable**: the largest distance of every variable over the times,
  which shows where the samples differ.
- **Characteristic functions**: the function of the report (solid) and of your sample (dashed)
  for the variable and the time where they differ most. For a reproduced report the two lie on
  each other.

**Comparison (JSON)** downloads these numbers.

### 4. A report which is not reproduced

This is the report of the example `immigration_death` tested against the same model with
another parameter: the rate of the production is 11 instead of 10.

![The results of a curator whose model is not the reported one](images/curator-not-reproduced.png)

The verdict is amber. The curator's own sample is as reproducible as the one of the modeler
(the error of its halves is 0.057), but its distance to the report is 0.58, ten times as
large, and the p-value 0.003 is below 0.05. The characteristic functions show the difference
directly: the dashed functions of the curator oscillate at another frequency than the solid
ones of the report, because the mean of the distribution is another one.

A report is also not reproduced by another method, other initial values or a simulator with an
error. It is *not* a sign of a difference when the curator uses the same seed as the modeler
and gets an error of exactly 0: that sample is the reported one.

### 5. Reports of the tests of distribution functions

The page recognises the test of a report and shows its results. For the test *Distribution
functions*:

![The results of a curator of the test of distribution functions](images/curator-ks-reproduced.png)

- **Largest difference**: the largest difference of a distribution function of your sample
  and of the report, a share of the replicates. Where the report holds a function in
  compressed form it is a range, the bounds which the knots of the report allow.
- **p-value**: the smallest p-value of the functions, adjusted for their number. The report is
  reproduced when it is 0.05 or larger, which means that no function differs by more than
  chance explains.
- **Tolerance**: the tolerance of the report and whether the largest difference *kept* it,
  *exceeded* it, or is so close to it that the knots of the report do *not resolve* it. This
  describes the two samples and is not the decision
  ([two statements](methods.md#two-statements-the-decision-and-the-tolerance)).
- **Largest difference of every variable** and the two **distribution functions** where they
  differ most: the report solid, your sample dashed.

For the joint test the bars are the directions which differ most, with their adjusted
p-values, and the verdict also states the joint energy distance, the effect size of the test:

![The results of a curator of the joint test](images/curator-joint-reproduced.png)

The report of the test *Distribution functions* of `immigration_death` against the model with
the rate of the production 11 instead of 10:

![The results of a curator of the test of distribution functions whose model is not the reported one](images/curator-ks-not-reproduced.png)

Nearly every function is rejected, the largest difference is far above the tolerance, and the
two functions lie apart: the dashed one of the curator is shifted to larger values.

## What runs where

The page loads three WebAssembly modules: the compiler and the simulation engine of
[sbmlsim-core](https://github.com/matthiaskoenig/sbmlsim-core), and the analysis of `efect`
([JavaScript](javascript.md)). They run in workers, so the page stays responsive. The numbers
are the ones of the command line: the same seed gives the same replicates, the same halves,
the same sample sizes and the same report, to the last bits of the sines and cosines of the
two platforms. The reports of the tests of distribution functions are the same to the last
bit. [The notes on its development](https://github.com/matthiaskoenig/efect/blob/main/dev/web.md) describe the data flow.
