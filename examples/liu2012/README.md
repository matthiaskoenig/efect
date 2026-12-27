# liu2012

The eukaryotic cell cycle in a growing cell: the proteins `X`, `Y` (with its total `YT`) and
`Z`, their mRNAs `Mx`, `My` and `Mz` and the volume `V`, the model of

> Liu Z, Pu Y, Li F, Shaffer CA, Hoops S, Tyson JJ, Cao Y. Hybrid modeling and simulation of
> stochastic effects on progression through the eukaryotic cell cycle. The Journal of
> Chemical Physics 136(3):034105, 2012. <https://doi.org/10.1063/1.3677190>

## Source and licence

`model.xml` is the file `Liu2012.xml` of the model
[MODEL2004140002](https://www.ebi.ac.uk/biomodels/MODEL2004140002) of BioModels (version 1), downloaded from
<https://www.ebi.ac.uk/biomodels/model/download/MODEL2004140002?filename=Liu2012.xml> and not changed: its SHA-256 is
`6e92b34addb0fab2367fd30a43a9b274d79fa25d2d7cf63e90f7c8d8f7222c1f`, which
`examples/build.py` checks. The models of BioModels are in the public domain
([CC0 1.0](https://creativecommons.org/publicdomain/zero/1.0/), [terms of use of BioModels](https://www.ebi.ac.uk/biomodels/termsofuse)).

It is one of the three BioModels cases of
[Sego et al. 2026](https://doi.org/10.1038/s44260-026-00094-y)
([`notebooks/proto_bm_liu2012.ipynb`](https://github.com/tjsego/ssr_project_2024/blob/main/notebooks/proto_bm_liu2012.ipynb)).

## Setup

| | |
|---|---|
| method | `gillespie` |
| variables | `X`, `V`, `Y`, `Z`, `YT`, `Mx`, `My`, `Mz`, as in the publication |
| times | 51 from 0 to 100 (the publication: 1800 times to 1800) |
| system size | 10 |
| negative propensity | `reverse` |
| seed | 0 |

The file encodes the rate equations of the model: `X`, `V`, `Y`, `Z` and `YT` have one
reaction each, whose kinetic law is the whole right side of the equation, and the mRNAs a
production and a consumption. The amounts are on the scale of concentrations (`Mx = 6.4`,
`Mz = 0.5`). Two settings run it as a model of particles.

**The system size 10.** An amount `x` stands for `10 * x` particles, the propensity of a
reaction is 10 times its kinetic law, and a firing changes an amount by the stoichiometry
over 10. The values of the report are in the units of the model. 10 is the smallest system
size for which the initial amounts are whole numbers of particles: `Mx = 6.4` are 64 and
`Mz = 0.5` are 5. Every multiple of 10 runs too (100 was run, with ten times the firings); a
smaller size fails, for example 5 with `the reaction reaction_for_Mz_consumption takes the
amount of Mz from 0.1 to -0.1 (0.5 to -0.5 particles of the system size 5)`. The model does
not state a system size, and the size sets the noise.

**Firing in reverse is an interpretation, and it is not exact here.** The laws of
`reaction_for_X`, `reaction_for_Y`, `reaction_for_Z` and `reaction_for_YT` are net rates: a
synthesis minus a degradation and, for `Y`, an activation minus an inactivation too. A net rate is negative where
the losses dominate, which is no propensity, so by default the run ends
(`the propensity of the reaction reaction_for_Y is -1.01...` at the time 2.9). With
`negative_propensity: reverse` such a reaction fires in its reverse direction with the
absolute value of its law as its propensity. This is an interpretation of the model, which
does not say which part of a net law is which channel. It is the exact simulation of the
process with one channel per net rate. It is the process of the separate productions and
losses only where one of them vanishes, which is not the case here: the synthesis and the
degradation of a protein are both active all the time. Their firings which cancel are left
out, so the noise of `X`, `Y`, `Z` and `YT` is smaller than the one of a model with one
reaction per process, and the report is a report of this process only. The kinetic laws are
no mass action either (`Kdxy * Y * X / V`, the saturation and Hill terms), so the simulation
makes no claim on the particles behind them. The volume `V` is a species of the file with
the reaction `-> V; Muo * V` and is counted like the others, in steps of 0.1.

**The end 100.** The file has no cell division: the volume grows as `exp(0.006 t)` and the
amounts with it, to `X = 2e12` at the end 1800 of the publication. The firings grow in the
same way, so the end of the publication is out of reach for a simulation of every firing
with any system size which gives whole particles. The example ends at 100, before the volume
has doubled (at 115.5): about 98000 firings per replicate.

## Result

| | |
|---|---|
| EFECT sample size | 12824 (the report holds 6412 replicates) |
| EFECT error | 0.056778 ± 0.004375 |
| sizes tested | 100, 200, 400, 3200, 12824 |
| firings | 1.26 billion, about 98000 per replicate |
| time | 7.8 s with the command line on 20 threads, 16 s in the web application |
| curator, seed 1 | reproduced: EFECT error 0.053181 to the report, p-value 1 |

A curator needs both settings of the modeler, which a report does not hold: without
`reverse` the curator fails with the negative propensity, without the system size with the
first loss of a part of a particle.

## Differences to the publication

The publication ran the model as it is written with the Gillespie integrator of
libRoadRunner to the end 1800, without a system size, so with firings of one whole unit of
amounts like 0.5. That run is not repeated here: the example has a system size, fires the
net rates in reverse as a named setting, ends at 100 and compares at 51 times.

## Reproduce

```bash
cargo build --release -p efect-cli
target/release/efect modeler examples/liu2012/model.xml --end 100 --steps 50 \
    --system-size 10 --negative-propensity reverse \
    -v X -v V -v Y -v Z -v YT -v Mx -v My -v Mz --report efect_report.json
target/release/efect curator efect_report.json examples/liu2012/model.xml \
    --system-size 10 --negative-propensity reverse
```

`examples/reports.sh` runs both for every example; `uv run examples/build.py` holds that
`model.xml` is the file of BioModels (`--fetch` downloads it again).
