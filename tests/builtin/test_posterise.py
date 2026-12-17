import numpy as np
import pytest

from bullterrier_control import ParameterError, lib
from bullterrier_control.signal import Constant


def posterised(value: float, levels: int) -> float:
    return float(lib.posterise(Constant(value), levels=levels).sample(0.0))


@pytest.mark.parametrize(
    ("value", "levels", "expected"),
    [
        pytest.param(0.6, 5, 0.5, id="five levels are 0, 0.25, 0.5, 0.75, 1: 0.6 is nearest 0.5"),
        pytest.param(0.64, 5, 0.75, id="0.64 is nearer 0.75 than 0.5"),
        pytest.param(0.5, 2, 1.0, id="halfway rounds up"),
        pytest.param(0.49, 2, 0.0, id="two levels are 0 and 1"),
        pytest.param(0.0, 7, 0.0, id="0 is a level"),
        pytest.param(1.0, 7, 1.0, id="1 is a level"),
        pytest.param(0.4, 4, 1 / 3, id="four levels: 0, 1/3, 2/3, 1; 0.4 is nearest 1/3"),
        pytest.param(1.7, 5, 1.0, id="above 1 is clipped first"),
        pytest.param(-3.0, 5, 0.0, id="below 0 is clipped first"),
    ],
)
def test_it_rounds_to_the_nearest_of_n_evenly_spaced_levels(value, levels, expected):
    assert posterised(value, levels) == pytest.approx(expected, abs=1e-12)


@pytest.mark.parametrize("levels", [2, 3, 5, 12])
def test_it_takes_only_n_values_and_every_one_of_them(levels):
    ramp = lib.lfo(shape="saw", rate=1.0, low=-0.2, high=1.2)
    out = lib.posterise(ramp, levels=levels).sample(np.linspace(0.0, 0.999, 2001))
    assert sorted(set(out.tolist())) == pytest.approx([k / (levels - 1) for k in range(levels)], abs=1e-12)


@pytest.mark.parametrize("levels", [1, 1001, 2.5, True])
def test_a_levels_outside_2_to_1000_is_refused_naming_the_field(levels):
    with pytest.raises(ParameterError, match="levels"):
        lib.posterise(Constant(0.5), levels=levels)
