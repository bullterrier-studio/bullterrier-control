import itertools

import pytest

from bullterrier_control import Event, ParameterError, lib

BARS = [Event(t=float(bar)) for bar in range(1, 6)]
BETWEEN = [0.5, 1.5, 2.5, 3.5, 4.5, 99.0]  # before the first bar, then inside each bar


def test_it_is_0_before_the_first_event_and_changes_at_each_event():
    held = lib.choose(events=BARS, options=3, seed=1).sample(BETWEEN).tolist()
    assert held[0] == 0.0
    assert all(a != b for a, b in itertools.pairwise(held))  # a change at every bar
    assert set(held) <= {0.0, 1.0, 2.0}


def test_a_read_exactly_at_an_event_already_has_its_choice():
    signal = lib.choose(events=BARS, options=4, seed=2)
    assert signal.sample(1.0) == signal.sample(1.5) != signal.sample(0.999)


def test_the_choice_is_held_between_events():
    signal = lib.choose(events=BARS, options=4, seed=2)
    assert signal.sample([2.0, 2.4, 2.999]).tolist() == [signal.sample(2.5).item()] * 3


@pytest.mark.parametrize("options", [2, 3, 5, 12])
def test_over_10000_events_it_never_repeats_and_every_option_appears(options):
    events = [Event(t=float(i + 1)) for i in range(10_000)]
    held = lib.choose(events=events, options=options, seed=3).sample([i + 1.5 for i in range(-1, 10_000)]).tolist()
    assert all(a != b for a, b in itertools.pairwise(held))
    assert set(held) == {float(k) for k in range(options)}


def test_two_options_alternate():
    held = lib.choose(events=BARS, options=2).sample(BETWEEN).tolist()
    assert held == [0.0, 1.0, 0.0, 1.0, 0.0, 1.0]


def test_one_option_is_always_0():
    assert lib.choose(events=BARS, options=1).sample(BETWEEN).tolist() == [0.0] * 6


def test_the_same_seed_gives_the_same_choices_and_another_seed_other_ones():
    def read(seed):
        return (
            lib.choose(events=[Event(t=float(i + 1)) for i in range(50)], options=6, seed=seed)
            .sample([i + 0.5 for i in range(51)])
            .tolist()
        )

    assert read(5) == read(5)
    assert read(5) != read(6)


def test_a_draw_depends_on_the_events_before_it_not_after():
    short = lib.choose(events=BARS[:3], options=5, seed=4).sample([0.5, 1.5, 2.5, 3.5]).tolist()
    long = lib.choose(events=BARS, options=5, seed=4).sample([0.5, 1.5, 2.5, 3.5]).tolist()
    assert short == long


def test_events_in_any_order_and_at_one_time_count_once():
    shuffled = [BARS[3], BARS[0], BARS[1], BARS[1], BARS[4], BARS[2]]
    assert (
        lib.choose(events=shuffled, options=4, seed=9).sample(BETWEEN).tolist()
        == lib.choose(events=BARS, options=4, seed=9).sample(BETWEEN).tolist()
    )


def test_label_chooses_the_events_that_draw():
    events = [Event(t=1.0, label="bar"), Event(t=2.0, label="kick"), Event(t=3.0, label="bar")]
    held = lib.choose(events=events, options=2, label="bar").sample([0.5, 1.5, 2.5, 3.5]).tolist()
    assert held == [0.0, 1.0, 1.0, 0.0]  # the kick at 2 s changes nothing


def test_no_events_give_0_always():
    assert lib.choose(events=[], options=4).sample([0.0, 50.0]).tolist() == [0.0, 0.0]


@pytest.mark.parametrize(
    ("field", "value"),
    [("options", 0), ("options", 1001), ("options", 2.5), ("seed", -1), ("seed", 2**32)],
)
def test_a_value_outside_its_range_is_refused_naming_the_field(field, value):
    with pytest.raises(ParameterError, match=field):
        lib.choose(events=BARS, **{field: value})
