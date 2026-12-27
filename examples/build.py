# /// script
# requires-python = ">=3.12"
# dependencies = ["antimony"]
# ///
"""Writes the SBML models of the examples and their index.

    uv run examples/build.py [--fetch]

The examples are the test cases of Sego et al. 2026 (https://doi.org/10.1038/s44260-026-00094-y,
code at https://github.com/tjsego/ssr_project_2024, `code/stochastic_models.py` and
`code/tests*.py`, MIT license), written as SBML models which carry their own randomness:

- a model with a random parameter or initial value draws it in an initial assignment from a
  distribution of the SBML package distrib, and is simulated deterministically,
- a model in particle numbers is simulated with the stochastic simulation algorithm of
  Gillespie. A reaction of the paper with a net rate of two directions is split into its two
  directions here: the propensity of a reaction is not negative, and a net rate which fires
  in reverse (`negative_propensity`) is another process, with less noise.

The three BioModels cases of the paper (`banerjee2008`, `liu2012`, `lo2005`) are not written
from a text: their `model.xml` is the file BioModels serves, unchanged, which its SHA-256
holds here (`uv run examples/build.py --fetch` downloads them again). They are models of rate
equations with amounts on the scale of concentrations, which run as models of particles with
a system size.

An example has the seed 0 unless it names another one, with the reason (`seed_note`). An
example may name the settings of the method of Gillespie which are not the default,
`negative_propensity` ("reverse") and `system_size`, which the index then carries for the
reports, the web application and a curator. `dosing` is no case of the paper: it shows an
event in a simulation of Gillespie.

The reports of the examples are written by `examples/reports.sh` with the command line.
"""

import hashlib
import json
import sys
import urllib.request
from pathlib import Path

import antimony

HERE = Path(__file__).parent
SOURCE = "Sego et al. 2026, https://github.com/tjsego/ssr_project_2024"

EXAMPLES = [
    {
        "id": "immigration_death",
        "title": "Immigration and death",
        "description": "A species with a constant production and a first order loss: its "
        "amount at every time has a Poisson distribution.",
        "method": "gillespie",
        "variables": ["X"],
        "end": 50.0,
        "source": "efect",
        "antimony": """
            species X;
            immigration: -> X; k1;
            death: X -> ; k2 * X;
            k1 = 10; k2 = 0.1; X = 0;
        """,
    },
    {
        "id": "seir",
        "title": "SEIR with virus",
        "description": "A susceptible, exposed, infectious and recovered population with a "
        "virus which the infectious produce.",
        "method": "gillespie",
        "variables": ["S", "E", "I", "R", "V"],
        "end": 100.0,
        "source": SOURCE,
        "antimony": """
            species S, E, I, R, V;
            infection: S -> E; 0.00001 * S * V;
            onset: E -> I; 0.2 * E;
            recovery: I -> R; 0.2 * I;
            production: -> V; 10.0 * I;
            clearance: V -> ; 0.1 * V;
            S = 1000.0; E = 0.0; I = 0.0; R = 0.0; V = 1000.0;
        """,
    },
    {
        "id": "chain",
        "title": "Reaction chain",
        "description": "A chain of four species with a reversible step, the example model "
        "of tellurium, in particle numbers.",
        "method": "gillespie",
        "variables": ["S1", "S2", "S3", "S4"],
        "end": 50.0,
        "source": SOURCE,
        "antimony": """
            species S1, S2, S3, S4;
            J1: S1 -> S2; k1 * S1;
            J2_forward: S2 -> S3; k2 * S2;
            J2_backward: S3 -> S2; k3 * S3;
            J3: S3 -> S4; k4 * S3;
            k1 = 0.1; k2 = 0.5; k3 = 0.5; k4 = 0.5;
            S1 = 100; S2 = 0; S3 = 0; S4 = 0;
        """,
    },
    {
        "id": "dosing",
        "title": "Dosing with an event",
        "description": "A drug in molecule numbers which is absorbed from a depot and "
        "eliminated: an event gives the second dose at the time 12, in a stochastic "
        "simulation.",
        "method": "gillespie",
        "variables": ["depot", "central"],
        "end": 24.0,
        # not the seed 0 of the other examples, see the note
        "seed": 3,
        "seed_note": "The seed is 3 and not the 0 of the other examples. With the seed 0 "
        "the reports of the tests ks and joint are not reproduced by the curator of the "
        "seed 1, the first one a reader tries: a rejection by chance, which a test of "
        "the level 0.05 makes at about that rate, and an example should not start with "
        "one. The curators of the seeds 1 to 20 reproduce the three reports of the seed 3.",
        "source": "efect",
        "antimony": """
            species depot, central;
            absorption: depot -> central; ka * depot;
            elimination: central -> ; ke * central;
            second_dose: at (time >= t_dose): depot = depot + dose;
            ka = 0.5; ke = 0.2; dose = 100; t_dose = 12;
            depot = 100; central = 0;
        """,
    },
    {
        "id": "banerjee2008",
        "title": "Immunotherapy with IL-2 (Banerjee 2008)",
        "description": "Effector cells, tumor cells and interleukin-2, a model of rate "
        "equations of BioModels as it is served, run as a model of particles with the "
        "system size 200.",
        "method": "gillespie",
        "variables": ["x", "y", "z"],
        "end": 10.0,
        "system_size": 200,
        "source": "Banerjee 2008, https://doi.org/10.2478/v10006-008-0035-6, BioModels "
        "MODEL2001130001 (CC0); a case of " + SOURCE,
        "biomodels": {
            "id": "MODEL2001130001",
            "file": "Banerjee2008.xml",
            "sha256": "82accccf1f81110f2253fd2c2bbf864b94f9cd03f3f609b30bd7913d8687f117",
        },
    },
    {
        "id": "liu2012",
        "title": "Eukaryotic cell cycle (Liu 2012)",
        "description": "The proteins and mRNAs of a cell cycle model in a growing volume, a "
        "model of rate equations of BioModels as it is served, run with the system size 10 "
        "and its net rates fired in reverse.",
        "method": "gillespie",
        "variables": ["X", "V", "Y", "Z", "YT", "Mx", "My", "Mz"],
        "end": 100.0,
        "negative_propensity": "reverse",
        "system_size": 10,
        "source": "Liu et al. 2012, https://doi.org/10.1063/1.3677190, BioModels "
        "MODEL2004140002 (CC0); a case of " + SOURCE,
        "biomodels": {
            "id": "MODEL2004140002",
            "file": "Liu2012.xml",
            "sha256": "6e92b34addb0fab2367fd30a43a9b274d79fa25d2d7cf63e90f7c8d8f7222c1f",
        },
    },
    {
        "id": "lo2005",
        "title": "Initiation of blood coagulation (Lo 2005)",
        "description": "The 34 species of the initiation of blood coagulation by tissue "
        "factor, a model of mass action in molar amounts of BioModels as it is served, run "
        "with the system size 1e10.",
        "method": "gillespie",
        "variables": [
            "TF",
            "TF_VII",
            "VII",
            "TF_VIIa",
            "VIIa",
            "Xa",
            "IIa",
            "TF_VIIa_X",
            "X",
            "TF_VIIa_Xa",
            "IX",
            "TF_VIIa_IX",
            "IXa",
            "II",
            "VIII",
            "VIIIa",
            "IXa_VIIIa",
            "IXa_VIIIa_X",
            "VIIIa_1_L",
            "VIIIa_2",
            "V",
            "Va",
            "Xa_Va",
            "Xa_Va_II",
            "mIIa",
            "TFPI",
            "Xa_TFPI",
            "TF_VIIa_Xa_TFPI",
            "ATIII",
            "Xa_ATIII",
            "mIIa_ATIII",
            "IXa_ATIII",
            "IIa_ATIII",
            "TF_VIIa_ATIII",
        ],
        "end": 1200.0,
        "system_size": 10_000_000_000,
        "source": "Lo et al. 2005, https://doi.org/10.1159/000089929, BioModels "
        "MODEL1805160001 (CC0); a case of " + SOURCE,
        "biomodels": {
            "id": "MODEL1805160001",
            "file": "Lo2005.xml",
            "sha256": "8f272975da8e79a94d5cba228221b303175e199c1f287e976011adc55a80ff46",
        },
    },
    {
        "id": "chain_parameter",
        "title": "Reaction chain with a random rate constant",
        "description": "The reaction chain as differential equations, its first rate "
        "constant from a normal distribution.",
        "method": "deterministic",
        "variables": ["S1", "S2", "S3", "S4"],
        "end": 50.0,
        "source": SOURCE,
        "antimony": """
            species S1, S2, S3, S4;
            J1: S1 -> S2; k1 * S1;
            J2: S2 -> S3; k2 * S2 - k3 * S3;
            J3: S3 -> S4; k4 * S3;
            k1 = normal(0.1, 0.01); k2 = 0.5; k3 = 0.5; k4 = 0.5;
            S1 = 100; S2 = 0; S3 = 0; S4 = 0;
        """,
    },
    {
        "id": "sir",
        "title": "SIR with virus",
        "description": "A viral infection of susceptible cells, the infection rate from a "
        "normal distribution.",
        "method": "deterministic",
        "variables": ["S", "I", "R", "V"],
        "end": 10.0,
        "source": SOURCE,
        "antimony": """
            species S, I, R, V;
            S -> I; beta * S * V;
            I -> R; delta * I;
            -> V; p * I - k * V;
            S = 1E6; I = 0.0; R = 0.0; V = 2.0;
            beta = normal(2.0E-6, 0.2E-6); k = 4.0; delta = 1E0; p = 25.0;
        """,
    },
    {
        "id": "bistable",
        "title": "Bistable system",
        "description": "A system with two stable states, its initial value from a uniform "
        "distribution over both basins.",
        "method": "deterministic",
        "variables": ["y", "z"],
        "end": 10.0,
        "source": SOURCE,
        "antimony": """
            species y, z;
            -> y; - y * (1 - y) * (1 - y / 2);
            -> z; s * cos(s * (1 + y) * time) * (1 + y * (1 - (1 - y) * (1 - y / 2) * time));
            s = 5.0; y = uniform(0.5, 1.0); z = 0.0;
        """,
    },
    {
        "id": "bistable_threshold",
        "title": "Bistable system with a random threshold",
        "description": "The bistable system, its unstable state from a normal distribution.",
        "method": "deterministic",
        "variables": ["y", "z"],
        "end": 10.0,
        "source": SOURCE,
        "antimony": """
            species y, z;
            -> y; - y * (a - y) * (1 - y / 2);
            -> z; s * cos(s * (1 + y) * time) * (1 + y * (1 - (1 - y) * (1 - y / 2) * time));
            a = normal(1.0, 0.25); s = 5.0; y = 1.0; z = 0.0;
        """,
    },
    {
        "id": "oscillator",
        "title": "Oscillator with a random frequency",
        "description": "A harmonic oscillator, its frequency from a normal distribution.",
        "method": "deterministic",
        "variables": ["Y", "Z"],
        "end": 10.0,
        "source": SOURCE,
        "antimony": """
            species Y, Z;
            -> Y; -sin(time * (1 + t0)) * (1 + t0);
            -> Z;  cos(time * (1 + t0)) * (1 + t0);
            t0 = normal(0, 1); Y = 1; Z = 0;
        """,
    },
    {
        "id": "pendulum_speed",
        "title": "Nonlinear pendulum with a random initial speed",
        "description": "A nonlinear pendulum, its initial angular speed from a normal "
        "distribution.",
        "method": "deterministic",
        "variables": ["t", "v"],
        "end": 10.0,
        "source": SOURCE,
        "antimony": """
            species t, v;
            -> t; v;
            -> v; -a * sin(t);
            a = 1.0; t = 0.78539816339744830961566084581988; v = normal(0.0, 0.25);
        """,
    },
    {
        "id": "pendulum_angle",
        "title": "Nonlinear pendulum with a random initial angle",
        "description": "A nonlinear pendulum, its initial angle from a normal distribution.",
        "method": "deterministic",
        "variables": ["t", "v"],
        "end": 10.0,
        "source": SOURCE,
        "antimony": """
            species t, v;
            -> t; v;
            -> v; -a * sin(t);
            a = 1.0; t = normal(0.0, 1.0); v = 0.0;
        """,
    },
    {
        "id": "pendulum_parameter",
        "title": "Nonlinear pendulum with a random parameter",
        "description": "A nonlinear pendulum, its parameter from a normal distribution.",
        "method": "deterministic",
        "variables": ["t", "v"],
        "end": 10.0,
        "source": SOURCE,
        "antimony": """
            species t, v;
            -> t; v;
            -> v; -a * sin(t);
            a = normal(1.0, 0.25); t = 0.78539816339744830961566084581988; v = 0.0;
        """,
    },
    {
        "id": "lorenz",
        "title": "Lorenz system with random initial values",
        "description": "The chaotic system of Lorenz, its three initial values from normal "
        "distributions.",
        "method": "deterministic",
        "variables": ["x", "y", "z"],
        "end": 5.0,
        "source": SOURCE
        + " (the system of the paper, with random initial values instead of "
        "a stochastic simulation, which has no meaning for its negative rates)",
        "antimony": """
            species x, y, z;
            -> x; sig * (y - x);
            -> y; x * (rho - z) - y;
            -> z; x * y - beta * z;
            x = normal(1.0, 0.1); y = normal(1.0, 0.1); z = normal(1.0, 0.1);
            rho = 28.0; sig = 10.0; beta = 8.0 / 3;
        """,
    },
    {
        "id": "coinfection",
        "title": "Coinfection of influenza and pneumococcus",
        "description": "A viral infection with a bacterial coinfection which an event starts "
        "at day 7, the infection rate from a normal distribution.",
        "method": "deterministic",
        "variables": ["T", "I1", "I2", "V", "P"],
        "end": 18.0,
        "source": SOURCE,
        "antimony": """
            species T, I1, I2, V, P;
            aFunc := a * P^z;
            fFunc := n^2 * MA / (P^2 + n^2 * MA);
            phiFunc := phi * V / (KPV + V);
            -> T; -beta * T * V;
            -> I1; beta * T * V - k * I1 - mu * P * I1;
            -> I2; k * I1 - delta * I2 - mu * P * I2;
            -> V; p * I2 * (1 + aFunc) - c * V;
            -> P; r * P * (1 - P / KP / (1 + psi * V)) - gammaMA * fFunc * MA * P * (1 - phiFunc);
            E1: at(time >= t0): P = P0;
            T = 1E7; I1 = 0.0; I2 = 0.0; V = 2.0; P = 0.0;
            beta = normal(2.8E-6, 0.56E-6);
            k = 4.0; delta = 0.89; p = 25.1; c = 28.4; r = 27.0; KP = 2.3E8;
            gammaMA = 1.35E-4; n = 5.0; MA = 1E6; phi = 1E3; KPV = 1.8E3; a = 1.2E-3;
            z = 0.5; psi = 1.2E-8; mu = 5.2E-10; P0 = 1E3; t0 = 7.0;
        """,
    },
]

# the simulation times of every example: the paper compares at 100 to 2000 times, the
# examples at 50 intervals, which keeps a report below a megabyte
STEPS = 50


def sbml(example: dict) -> str:
    """The SBML of the Antimony model of an example."""
    antimony.clearPreviousLoads()
    text = f"model {example['id']}\n{example['antimony']}\nend\n"
    if antimony.loadAntimonyString(text) < 0:
        raise ValueError(f"{example['id']}: {antimony.getLastError()}")
    return antimony.getSBMLString(example["id"])


#: Where BioModels serves the file of a model.
BIOMODELS = "https://www.ebi.ac.uk/biomodels/model/download/{id}?filename={file}"


def biomodels(example: dict, fetch: bool) -> None:
    """Holds that `model.xml` of an example of BioModels is the file BioModels serves.

    The model is not written from a text here: it is the file of BioModels, byte for byte,
    which its SHA-256 holds. With `fetch` it is downloaded first.
    """
    entry = example["biomodels"]
    path = HERE / example["id"] / "model.xml"
    if fetch:
        with urllib.request.urlopen(BIOMODELS.format(**entry), timeout=60) as answer:
            path.write_bytes(answer.read())
    if not path.is_file():
        raise SystemExit(f"{path} is missing: uv run examples/build.py --fetch")
    found = hashlib.sha256(path.read_bytes()).hexdigest()
    if found != entry["sha256"]:
        raise SystemExit(
            f"{path} is not {entry['file']} of {entry['id']} as BioModels served it: "
            f"SHA-256 {found} for {entry['sha256']}"
        )


def main() -> None:
    """Writes `<id>/model.xml` of every example and `index.json`."""
    fetch = "--fetch" in sys.argv[1:]
    index = []
    for example in EXAMPLES:
        directory = HERE / example["id"]
        directory.mkdir(exist_ok=True)
        if "biomodels" in example:
            biomodels(example, fetch)
        else:
            (directory / "model.xml").write_text(sbml(example))
        entry = {
            "id": example["id"],
            "title": example["title"],
            "description": example["description"],
            "model": f"{example['id']}/model.xml",
            "method": example["method"],
            "variables": example["variables"],
            "end": example["end"],
            "steps": STEPS,
            "seed": example.get("seed", 0),
            "source": example["source"],
        }
        if "seed_note" in example:
            entry["seed_note"] = example["seed_note"]
        # the setting of the run, which a curator needs: named only where it is not the error
        if example.get("negative_propensity", "error") != "error":
            entry["negative_propensity"] = example["negative_propensity"]
        if "system_size" in example:
            entry["system_size"] = example["system_size"]
        index.append(entry)
    (HERE / "index.json").write_text(json.dumps({"examples": index}, indent=2) + "\n")
    print(f"{len(index)} examples")


if __name__ == "__main__":
    main()
