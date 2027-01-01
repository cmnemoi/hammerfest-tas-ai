import pytest
from convert_inputs import has_the_same_keys, inputs_of, measured
from entrance import NeverEntered
from inputs import read_inputs
from play import RUNS
from real_game import Hold, Moment, Played
from run import LevelRoute, Run, read_run


class Corridor:
    """Each level is 3 steps to the right, then the game is locked for 4 frames: 3 of them are the transition."""

    STEPS = 3

    def __init__(self, first_level=10, locked_frames=4):
        self._first_level, self._locked_frames = first_level, locked_frames

    @property
    def beginning(self):
        return self._moment(())

    def play(self, start, holds):
        before = start.picture["past"]
        added = tuple(hold.keys for hold in holds for _ in range(hold.frames))
        moments = [self._moment(before + added[:count]) for count in range(1, len(added) + 1)]
        return Played([moment.picture for moment in moments], moments[-1] if moments else start)

    def _moment(self, past):
        level, steps, locked = self._first_level, 0, 0
        for keys in past:
            locked = max(0, locked - 1)
            if not locked and "R" in keys:
                steps += 1
                if steps == self.STEPS:
                    level, steps, locked = level + 1, 0, self._locked_frames
        return Moment({"past": past, "level": level, "is_locked": locked > 0, "frame": len(past)}, orders=None)


class Portal(Corridor):
    """It leads from level 97 to the cave of nausea."""

    def _moment(self, past):
        moment = super()._moment(past)
        place = {97: (0, 97), 98: (1, 126)}[moment.picture["level"]]
        return Moment(moment.picture | dict(zip(("dimension", "level"), place, strict=True)), orders=None)


class Umbrella(Corridor):
    """It leads from level 10 to level 13."""

    def _moment(self, past):
        moment = super()._moment(past)
        return Moment(moment.picture | {"level": {10: 10, 11: 13}[moment.picture["level"]]}, orders=None)


def run_of(*levels, first_level=10, options=("noeffect",)):
    routes = [LevelRoute(number, "", tuple(holds), wait=99) for number, holds in enumerate(levels, start=first_level)]
    return Run(options, 0, tuple(routes))


def describe(entrance):
    return f"level {entrance.level} at frame {entrance.just_before_the_level['frame']}"


def test_the_real_game_tells_how_long_a_transition_lasts_and_where_the_next_level_starts():
    run = measured(run_of([Hold("", 2), Hold("R", 3)], [Hold("R", 3)], [Hold("R", 1)]), Corridor(), describe)

    assert [route.wait for route in run.levels] == [3, 3, 99]
    assert [route.entrance for route in run.levels] == ["", "level 11 at frame 8", "level 12 at frame 14"]


def test_the_last_level_leads_to_the_next_one_when_igor_leaves_it():
    run = measured(run_of([Hold("R", 3)], [Hold("R", 3)]), Corridor(), describe)

    assert [route.wait for route in run.levels] == [3, 3]


def test_an_umbrella_leads_further():
    run = measured(run_of([Hold("R", 3)], options=()), Umbrella(), describe)

    assert run.levels[0].wait == 3


def test_an_order_leads_nowhere():
    run = measured(run_of([Hold("R", 2)], first_level=26, options=()), Corridor(first_level=26), describe)

    assert run.levels[0].wait == 99


def test_a_portal_is_slower_than_a_fall():
    slow = 200

    run = measured(run_of([Hold("R", 3)], first_level=97), Portal(first_level=97, locked_frames=slow), describe)

    assert run.levels[0].wait == slow - 1


def test_the_elevator_of_the_last_level_keeps_its_time():
    run = measured(run_of([Hold("R", 3)], first_level=103), Corridor(first_level=103), describe)

    assert run.levels[0].wait == 99


def test_a_level_that_igor_does_not_leave_is_refused():
    with pytest.raises(NeverEntered, match="level 11 has not started"):
        measured(run_of([Hold("R", 2)], [Hold("R", 3)]), Corridor(), describe)


def test_keys_that_go_on_in_the_next_level_are_refused():
    with pytest.raises(NeverEntered, match="Igor leaves level 10 long before its last key"):
        measured(run_of([Hold("R", 9)], [Hold("R", 3)]), Corridor(), describe)


def test_the_way_to_write_the_same_keys_does_not_count():
    assert has_the_same_keys(run_of([Hold("UR", 2), Hold("RU", 1)]), run_of([Hold("RU", 3)]))
    assert not has_the_same_keys(run_of([Hold("R", 3)]), run_of([Hold("R", 2)]))


@pytest.mark.parametrize("kept", RUNS.values(), ids=RUNS)
def test_the_text_in_the_repository_is_the_one_of_the_current_route(kept):
    """To write it again: mise run inputs RUN"""
    assert has_the_same_keys(read_inputs(inputs_of(kept.route).read_text()), read_run(kept.route))
