# efect

[![ci](https://github.com/matthiaskoenig/efect/actions/workflows/ci.yml/badge.svg)](https://github.com/matthiaskoenig/efect/actions/workflows/ci.yml)
[![documentation](https://img.shields.io/badge/documentation-efect-blue.svg)](https://matthiaskoenig.github.io/efect/docs/)
[![PyPI](https://img.shields.io/pypi/v/efect.svg?logo=pypi&logoColor=white&label=PyPI)](https://pypi.org/project/efect/)
[![python](https://img.shields.io/pypi/pyversions/efect.svg?logo=python&logoColor=white&label=python)](https://pypi.org/project/efect/)
[![npm](https://img.shields.io/npm/v/efect-core.svg?logo=npm&logoColor=white&label=npm)](https://www.npmjs.com/package/efect-core)
[![web application](https://img.shields.io/badge/web%20application-run%20in%20the%20browser-brightgreen.svg)](https://matthiaskoenig.github.io/efect/)
[![license](https://img.shields.io/badge/license-MIT-blue.svg)](https://github.com/matthiaskoenig/efect/blob/main/LICENSE)
[![DOI](https://img.shields.io/badge/DOI-10.1038%2Fs44260--026--00094--y-blue.svg)](https://doi.org/10.1038/s44260-026-00094-y)

`efect` tests whether the results of a stochastic simulation of an SBML model are
reproducible. A stochastic simulation gives other numbers on every run, so its results are
reproducible when their distributions are. A modeler simulates replicates of a model until
their distribution is settled and publishes a report of it. A curator simulates the model
again and tests whether the new sample reproduces the report.

Two samples are compared by one of three tests: `efect`, the Empirical Characteristic
Function Equality Convergence Test of
[Sego et al. 2026](https://doi.org/10.1038/s44260-026-00094-y), `ks`, the test of Kolmogorov
and Smirnov of the distribution function of every variable at every time, and `joint`, a
test of whole trajectories which also sees how times and variables depend on each other.

- Web application: <https://matthiaskoenig.github.io/efect/>
- Documentation: <https://matthiaskoenig.github.io/efect/docs/>
- Publication: <https://doi.org/10.1038/s44260-026-00094-y>

## Install

```bash
pip install efect          # Python package
npm install efect-core     # JavaScript module (WebAssembly)
```

The command line `efect` is a single binary on the
[releases](https://github.com/matthiaskoenig/efect/releases) page. The web application needs
no installation. Each page of
[Run EFECT](https://matthiaskoenig.github.io/efect/docs/in-the-browser/) in the documentation
starts with the details, and [CONTRIBUTING.md](CONTRIBUTING.md) has the build from the
repository.

## Command line

```console
$ efect modeler model.xml --end 50 --steps 50
$ efect curator efect_report.json model.xml
```

The first command writes the report `efect_report.json`, the second tests it with a sample of
another seed. See
[Command line](https://matthiaskoenig.github.io/efect/docs/cli/).

## Python

```python
import efect

simulator = efect.Simulator("model.xml", times=[0, 10, 20, 50])
outcome = efect.modeler(simulator)
outcome.report.write("efect_report.json")
```

See [Python](https://matthiaskoenig.github.io/efect/docs/python/). The same tests run on the
trajectories of any other simulator, see
[External simulators](https://matthiaskoenig.github.io/efect/docs/external/).

## License

MIT, see [LICENSE](https://github.com/matthiaskoenig/efect/blob/main/LICENSE). The notices of the third-party code are in
[THIRD_PARTY.md](https://github.com/matthiaskoenig/efect/blob/main/THIRD_PARTY.md), the sources of the examples in
[Examples](https://matthiaskoenig.github.io/efect/docs/examples/).
[CONTRIBUTING.md](https://github.com/matthiaskoenig/efect/blob/main/CONTRIBUTING.md) describes the repository and a release.

## Citation

Sego TJ, König M, Fonseca LL, et al. EFECT enables reliable and reproducible stochastic
simulations across disciplines. npj Complexity 3, 33 (2026).
<https://doi.org/10.1038/s44260-026-00094-y>

[CITATION.cff](https://github.com/matthiaskoenig/efect/blob/main/CITATION.cff) has the citation of the software.
