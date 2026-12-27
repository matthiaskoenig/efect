# banerjee2008

Immunotherapy with interleukin-2: effector cells `x`, tumor cells `y` and interleukin-2 `z`,
the model of

> Banerjee S. Immunotherapy with interleukin-2: a study based on mathematical modeling.
> International Journal of Applied Mathematics and Computer Science 18(3):389-398, 2008.
> <https://doi.org/10.2478/v10006-008-0035-6>

## Source and licence

`model.xml` is the file `Banerjee2008.xml` of the model
[MODEL2001130001](https://www.ebi.ac.uk/biomodels/MODEL2001130001) of BioModels (version 1), downloaded from
<https://www.ebi.ac.uk/biomodels/model/download/MODEL2001130001?filename=Banerjee2008.xml> and not changed: its SHA-256
is `82accccf1f81110f2253fd2c2bbf864b94f9cd03f3f609b30bd7913d8687f117`, which
`examples/build.py` checks. The models of BioModels are in the public domain
([CC0 1.0](https://creativecommons.org/publicdomain/zero/1.0/), [terms of use of BioModels](https://www.ebi.ac.uk/biomodels/termsofuse)).

It is one of the three BioModels cases of
[Sego et al. 2026](https://doi.org/10.1038/s44260-026-00094-y)
([`notebooks/proto_bm_banerjee2008.ipynb`](https://github.com/tjsego/ssr_project_2024/blob/main/notebooks/proto_bm_banerjee2008.ipynb)).

## Setup

| | |
|---|---|
| method | `gillespie` |
| variables | `x`, `y`, `z`, as in the publication |
| times | 51 from 0 to 10, the end of the publication (which compares at 1000 times) |
| system size | 200 |
| negative propensity | `error`, the default |
| seed | 0 |

The model is one of rate equations with amounts on the scale of concentrations: it starts
from `y = 0.05` and `z = 0.005`. As a model of particles it does not run, since the first
loss of interleukin-2 takes one particle from 0.005. The system size says how many particles
one unit of the amounts is: a value `v` of the model stands for `200 * v` particles, the propensity of
a reaction is 200 times its kinetic law, and a firing changes an amount by the stoichiometry
over 200. The values of the report are in the units of the model.

**Why 200.** The initial amounts must be whole numbers of particles. 200 is the smallest
system size for which they are: `z = 0.005` is 1 particle and `y = 0.05` are 10. Every
multiple of 200 runs too (1000 and 10000 were run); a smaller size fails, for example 100
with `the reaction Removal_of_the_interleukin_production takes the amount of z from 0.005
to -0.005 (0.5 to -0.5 particles of the system size 100)`. The model does not state a system
size, and the size sets the noise: with 200 the tumor `y` is at most 200 particles, and at the
end the tumor is at zero in about 11 % of the replicates and the interleukin-2 in about
16 %. A larger size gives less noise, means which are closer to the solution of the rate
equations, and firings in proportion.

**What is simulated.** The simulation is the exact one of the process with these
propensities. It is no chemical master equation of particles: the kinetic laws are no mass
action (the saturation terms `x z / (g1 + z)`, `x y / (g2 + y)` and `x y / (g3 + y)`), and
the growth of the tumor is the net rate `r2 (1 - b y) y` of a logistic growth, of the second
order in `y`. This law is never negative here: it vanishes at `y = 1 / b = 1`, which is the
whole number of 200 particles, so the tumor stops growing exactly there.

## Result

| | |
|---|---|
| EFECT sample size | 11434 (the report holds 5717 replicates) |
| EFECT error | 0.055532 ± 0.005255 |
| sizes tested | 100, 200, 400, 3200, 11434 |
| firings | 26.8 million, about 2350 per replicate |
| time | 1.0 s with the command line on 20 threads, 3.0 s in the web application |
| curator, seed 1 | reproduced: EFECT error 0.057552 to the report, p-value 1 |

## Differences to the publication

The publication ran the model as it is written with the Gillespie integrator of
libRoadRunner, without a system size: there a firing changes an amount of 0.005 by one whole
unit, so the amounts leave the non-negative numbers. That run is not repeated here. The
variables and the end are the ones of the publication; the times are 51 instead of 1000,
as for every example.

## Reproduce

```bash
cargo build --release -p efect-cli
target/release/efect modeler examples/banerjee2008/model.xml --end 10 --steps 50 \
    --system-size 200 -v x -v y -v z --report efect_report.json
target/release/efect curator efect_report.json examples/banerjee2008/model.xml --system-size 200
```

`examples/reports.sh` runs both for every example; `uv run examples/build.py` holds that
`model.xml` is the file of BioModels (`--fetch` downloads it again).
