# lo2005

The initiation of blood coagulation by tissue factor: 34 species, from the factors VII, X,
IX, II, VIII and V to thrombin (`IIa`) and its inhibition by TFPI and antithrombin, the
model of

> Lo K, Denney WS, Diamond SL. Stochastic modeling of blood coagulation initiation.
> Pathophysiology of Haemostasis and Thrombosis 34(2-3):80-90, 2005.
> <https://doi.org/10.1159/000089929>

## Source and licence

`model.xml` is the file `Lo2005.xml` of the model
[MODEL1805160001](https://www.ebi.ac.uk/biomodels/MODEL1805160001) of BioModels (version 2), downloaded from
<https://www.ebi.ac.uk/biomodels/model/download/MODEL1805160001?filename=Lo2005.xml> and not changed: its SHA-256 is
`8f272975da8e79a94d5cba228221b303175e199c1f287e976011adc55a80ff46`, which
`examples/build.py` checks. The models of BioModels are in the public domain
([CC0 1.0](https://creativecommons.org/publicdomain/zero/1.0/), [terms of use of BioModels](https://www.ebi.ac.uk/biomodels/termsofuse)).

It is one of the three BioModels cases of
[Sego et al. 2026](https://doi.org/10.1038/s44260-026-00094-y)
([`notebooks/proto_bm_lo2005.ipynb`](https://github.com/tjsego/ssr_project_2024/blob/main/notebooks/proto_bm_lo2005.ipynb)).

## Setup

| | |
|---|---|
| method | `gillespie` |
| variables | the 34 species of the model, as in the publication |
| times | 51 from 0 to 1200, the end of the publication (which compares at 1200 times) |
| system size | 1e10 |
| negative propensity | `error`, the default |
| seed | 0 |

The model has its amounts in moles per litre in a compartment of the size 1: factor VIIa
starts at 1e-10 and factor VIII at 7e-10. As a model of particles it does not run, since the
first firing takes one particle from 1e-10. With the system size an amount `x` stands for
`1e10 * x` particles, the propensity of a reaction is 1e10 times its kinetic law, and a
firing changes an amount by the stoichiometry over 1e10. The values of the report are in
the units of the model.

**Why 1e10.** It is the smallest system size for which the initial amounts are whole numbers
of particles: 1 particle of VIIa, 7 of VIII, 25 of TFPI, 100 of VII, 200 of V, 900 of IX,
1600 of X, 14000 of II and 34000 of ATIII. Every multiple runs too (1e11 was run, with ten
times the firings); a smaller size fails, for example 5e9 with `the reaction R02_forward
takes the amount of VIIa from 0.0000000001 to -0.0000000001 (0.5 to -0.5 particles of the
system size 5000000000)`. The model does not state a system size, and the size sets the
noise. 1e10 particles per mole per litre are a volume of 1e10 / 6.022e23 litres, about
1.7e-14 litres or 17 cubic micrometres. With the one particle of VIIa the initiation is
a matter of chance, which the bands of the figure show: in about 6 % of the replicates no
prothrombin (`II`) is converted by the end.

**What is simulated.** Every kinetic law of the file is mass action of the first order, or
of the second order in two different species, and the reversible steps are two reactions
each. For such laws the scaled process is the process of the particles: the simulation
samples the chemical master equation of the model in this volume. Nothing is negative, so
the negative propensity stays at its default.

**A value of the file.** The tissue factor `TF` starts at 5, with every other species
between 1e-10 and 3.4e-6. The file is simulated as BioModels serves it, so `TF` is 5e10
particles and changes by 1.01e-8 at most.

## Result

| | |
|---|---|
| EFECT sample size | 12044 (the report holds 6022 replicates) |
| EFECT error | 0.054961 ± 0.005243 |
| sizes tested | 100, 200, 400, 3200, 12044 |
| firings | 1.75 billion, about 145000 per replicate |
| time | 20 s with the command line on 20 threads, 35 s in the web application |
| curator, seed 1 | reproduced: EFECT error 0.056151 to the report, p-value 1 |

With 34 variables at 51 times the report is 6.4 MB, where the reports of the other examples
are 0.2 to 1.7 MB.

## Differences to the publication

The publication ran the model as it is written with the Gillespie integrator of
libRoadRunner, without a system size, so with firings of one whole unit of amounts like
1e-10. That run is not repeated here. The variables and the end are the ones of the
publication; the times are 51 instead of 1200, as for every example.

## Reproduce

```bash
cargo build --release -p efect-cli
target/release/efect modeler examples/lo2005/model.xml --end 1200 --steps 50 \
    --system-size 1e10 \
    -v TF -v TF_VII -v VII -v TF_VIIa -v VIIa -v Xa -v IIa -v TF_VIIa_X -v X \
    -v TF_VIIa_Xa -v IX -v TF_VIIa_IX -v IXa -v II -v VIII -v VIIIa -v IXa_VIIIa \
    -v IXa_VIIIa_X -v VIIIa_1_L -v VIIIa_2 -v V -v Va -v Xa_Va -v Xa_Va_II -v mIIa \
    -v TFPI -v Xa_TFPI -v TF_VIIa_Xa_TFPI -v ATIII -v Xa_ATIII -v mIIa_ATIII \
    -v IXa_ATIII -v IIa_ATIII -v TF_VIIa_ATIII \
    --report efect_report.json
target/release/efect curator efect_report.json examples/lo2005/model.xml --system-size 1e10
```

`examples/reports.sh` runs both for every example; `uv run examples/build.py` holds that
`model.xml` is the file of BioModels (`--fetch` downloads it again).
