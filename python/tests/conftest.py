from __future__ import annotations

import numpy as np
import pytest

import efect

#: The immigration and death of `X`: from 0 particles its number at the time `t` follows
#: the Poisson distribution of the mean `k1 / k2 * (1 - exp(-k2 t))`.
IMMIGRATION_DEATH = """<?xml version="1.0" encoding="UTF-8"?>
<sbml xmlns="http://www.sbml.org/sbml/level3/version2/core" level="3" version="2">
<model id="immigration_death">
<listOfCompartments><compartment id="c" size="1" constant="true"/></listOfCompartments>
<listOfSpecies>
  <species id="X" compartment="c" initialAmount="0" hasOnlySubstanceUnits="true"
    boundaryCondition="false" constant="false"/>
</listOfSpecies>
<listOfParameters>
  <parameter id="k1" value="10" constant="true"/>
  <parameter id="k2" value="0.1" constant="true"/>
</listOfParameters>
<listOfReactions>
  <reaction id="immigration" reversible="false">
    <listOfProducts>
      <speciesReference species="X" stoichiometry="1" constant="true"/>
    </listOfProducts>
    <kineticLaw><math xmlns="http://www.w3.org/1998/Math/MathML">
      <ci>k1</ci>
    </math></kineticLaw>
  </reaction>
  <reaction id="death" reversible="false">
    <listOfReactants>
      <speciesReference species="X" stoichiometry="1" constant="true"/>
    </listOfReactants>
    <kineticLaw><math xmlns="http://www.w3.org/1998/Math/MathML">
      <apply><times/><ci>k2</ci><ci>X</ci></apply>
    </math></kineticLaw>
  </reaction>
</listOfReactions>
</model>
</sbml>
"""

VARIABLES = ["a", "b"]
TIMES = [0.0, 1.0, 2.5]


def normal_values(size: int, seed: int = 0, shift: float = 0.0) -> np.ndarray:
    """Values of the shape (size, 3, 2): normal ones whose scale grows with the time."""
    rng = np.random.default_rng(seed)
    values = rng.normal(size=(size, len(TIMES), len(VARIABLES)))
    values *= np.array([1.0, 2.0, 30.0])[None, :, None]
    values[:, :, 1] += 100.0
    return values + shift


@pytest.fixture
def values() -> np.ndarray:
    return normal_values(400)


@pytest.fixture
def sample(values: np.ndarray) -> efect.Sample:
    return efect.Sample.from_array(values, VARIABLES, TIMES)


@pytest.fixture(scope="session")
def sbml() -> str:
    return IMMIGRATION_DEATH
