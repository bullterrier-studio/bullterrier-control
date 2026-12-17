import numpy as np
import pytest

from bullterrier_control import ParameterError, lib
from bullterrier_control.signal import Constant


def wrapped(value: float, period: float) -> float:
    return float(lib.wrap(Constant(value), period=period).sample(0.0))


@pytest.mark.parametrize(
    ("value", "period", "expected"),
    [
        pytest.param(0.3, 1.0, 0.3, id="inside the period: unchanged"),
        pytest.param(1.25, 1.0, 0.25, id="1.25 mod 1"),
        pytest.param(7.5, 2.0, 1.5, id="7.5 mod 2: three periods away"),
        pytest.param(1.0, 1.0, 0.0, id="a whole period is 0, never the period itself"),
        pytest.param(-0.25, 1.0, 0.75, id="a negative input wraps from the top"),
        pytest.param(-5.0, 2.0, 1.0, id="-5 mod 2 is 1, not -1"),
        pytest.param(-1e-20, 1.0, 0.0, id="a tiny negative rounds to the period in floats: it is the next start"),
    ],
)
def test_it_gives_the_remainder_from_0_up_to_the_period(value, period, expected):
    assert wrapped(value, period) == pytest.approx(expected, abs=1e-12)


def test_an_integral_wrapped_by_one_cycle_is_a_phase():
    # a speed of 0.75 cycles a second integrates to 0.75 t; at t = 2 that is 1.5 cycles, a phase of 0.5
    position = lib.integrate(Constant(0.75))
    assert lib.wrap(position, period=1.0).sample([0.0, 1.0, 2.0]).tolist() == pytest.approx([0.0, 0.75, 0.5], abs=1e-3)


def test_the_output_stays_in_0_to_the_period_whatever_the_input():
    out = lib.wrap(lib.lfo(low=-9.0, high=9.0, rate=0.7), period=2.5).sample(np.linspace(0, 30, 3001))
    assert out.min() >= 0.0
    assert out.max() < 2.5


@pytest.mark.parametrize("period", [0.0, -1.0, 2e6, "1"])
def test_a_period_outside_its_range_is_refused_naming_the_field(period):
    with pytest.raises(ParameterError, match="period"):
        lib.wrap(Constant(0.5), period=period)
