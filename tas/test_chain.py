from dataclasses import dataclass, field

import pytest
from chain import FRAMES_OF_THE_ELEVATOR, Arrival, Chain, RouteRefusedByTheRealGame, arrive_after, read_routes
from real_game import Hold, Played
from run import LevelRoute

OPTIONS = ("nightmare", "boost")
KEYS_RELEASED = {"is_bomb_key_locked": False, "is_down_key_locked": False}


@dataclass(eq=False)
class FakeMoment:
    level: int
    frame: int = 0
    transitioning: bool = False
    picture: dict = field(default_factory=dict)


class FakeRealGame:
    """Leaves a level after as many frames as the route lasts, then takes 3 frames to enter the next one."""

    def __init__(self, frames_added_to_leave=0):
        self.frames_added_to_leave = frames_added_to_leave
        self.forgotten = []
        self.keys_played = []

    def play_all(self, continuations):
        self.keys_played += [one.holds[0].keys for one in continuations if one.holds[0].keys]
        return [self._play(one.start, sum(hold.frames for hold in one.holds)) for one in continuations]

    def forget(self, moment):
        self.forgotten.append(moment)

    def _play(self, start, frames):
        if start.transitioning:
            pictures = [picture(level=start.level, is_locked=frame <= 3) for frame in range(1, frames + 1)]
            return Played(pictures, FakeMoment(start.level))
        leaves_at = self.leaving_frame + self.frames_added_to_leave
        enters_at = self.leaving_frame + 3
        pictures = [
            picture(level=start.level + (frame >= leaves_at), is_locked=leaves_at <= frame <= enters_at)
            for frame in range(1, frames + 1)
        ]
        return Played(pictures, FakeMoment(start.level + 1, transitioning=True))

    leaving_frame = 5


def picture(*, level, is_locked):
    numbers = [
        "igor_x",
        "igor_y",
        "igor_speed_x",
        "igor_speed_y",
        "igor_direction",
        "igor_fall_start",
        "igor_shield",
        "best_combo",
    ]
    shaking = ["shake_left", "shake_power", "shake_total"]
    return dict.fromkeys([*numbers, *shaking, "cycles_per_frame", "dice"], 0) | {
        "level": level,
        "is_locked": is_locked,
        **KEYS_RELEASED,
    }


def test_a_route_is_read_with_its_holds():
    assert read_routes("0 5 L*3 -*2\n0 6 RUS*6\n") == [[Hold("L", 3), Hold("", 2)], [Hold("RUS", 6)]]


def test_each_level_starts_where_the_real_game_left_the_previous_one():
    asked = []

    def find_routes(level, entrance):
        asked.append((level, entrance.split()[:2]))
        return [[Hold("L", 5)]]

    chain = Chain(FakeRealGame(), find_routes, options=OPTIONS, arrivals_kept=1)
    start = Arrival(level=10, entrance="level 10 …", moment=FakeMoment(10), frames=0, routes=())

    end = chain.play_until(12, [start])[0]

    assert asked == [(10, ["level", "10"]), (11, ["level", "11"])]
    assert [route.level for route in end.routes] == [10, 11]


def test_the_frames_between_two_levels_count():
    chain = Chain(FakeRealGame(), lambda level, entrance: [[Hold("L", 5)]], options=OPTIONS, arrivals_kept=1)
    start = Arrival(level=10, entrance="", moment=FakeMoment(10), frames=100, routes=())

    end = chain.play_until(11, [start])[0]

    assert (end.frames, end.routes[0].wait) == (100 + 8, 3)


def test_a_route_that_does_not_leave_the_real_game_when_it_says_is_refused():
    chain = Chain(
        FakeRealGame(frames_added_to_leave=1),
        lambda level, entrance: [[Hold("L", 5)]],
        options=OPTIONS,
        arrivals_kept=1,
    )
    start = Arrival(level=10, entrance="", moment=FakeMoment(10), frames=0, routes=())

    with pytest.raises(RouteRefusedByTheRealGame):
        chain.play_until(11, [start])


class GameThatFollowsTheKeys:
    """It leaves level 10 after 5 frames, and level 11 starts 3 frames later."""

    beginning = FakeMoment(10)

    def play(self, start, holds):
        frames = range(start.frame + 1, start.frame + 1 + sum(hold.frames for hold in holds))
        pictures = [picture(level=10 + (frame >= 5), is_locked=5 <= frame <= 8) for frame in frames]
        return Played(pictures, FakeMoment(11, start.frame + len(pictures)))


def test_the_levels_already_known_are_played_in_one_go():
    known = [LevelRoute(level=10, entrance="level 10 …", holds=(Hold("L", 5),), wait=3)]

    arrival = arrive_after(GameThatFollowsTheKeys(), known, OPTIONS)

    assert (arrival.level, arrival.frames, arrival.moment.frame) == (11, 8, 8)
    assert arrival.entrance.startswith("level 11 ")
    assert arrival.routes == tuple(known)


def test_known_levels_that_go_on_after_the_start_of_the_next_one_are_refused():
    known = [LevelRoute(level=10, entrance="level 10 …", holds=(Hold("L", 5),), wait=4)]

    with pytest.raises(RouteRefusedByTheRealGame):
        arrive_after(GameThatFollowsTheKeys(), known, OPTIONS)


def test_no_slower_route_is_played_once_enough_of_them_work():
    game = FakeRealGame()
    routes = [[Hold("L", 5)], [Hold("R", 5)], [Hold("D", 5)]]
    chain = Chain(game, lambda level, entrance: routes, options=OPTIONS, arrivals_kept=2)
    start = Arrival(level=10, entrance="", moment=FakeMoment(10), frames=0, routes=())

    ends = chain.play_until(11, [start])

    assert [end.routes[0].holds for end in ends] == [(Hold("L", 5),), (Hold("R", 5),)]
    assert game.keys_played == ["L", "R"]


def test_the_next_route_is_played_when_the_quickest_one_is_refused():
    routes = [[Hold("L", 4)], [Hold("R", 5)]]
    chain = Chain(FakeRealGame(), lambda level, entrance: routes, options=OPTIONS, arrivals_kept=1)
    start = Arrival(level=10, entrance="", moment=FakeMoment(10), frames=0, routes=())

    end = chain.play_until(11, [start])[0]

    assert end.routes[0].holds == (Hold("R", 5),)


class Portal(FakeRealGame):
    """It takes Igor away in level 97, and the cave starts 100 frames later."""

    def _play(self, start, frames):
        taken = {"level_behind_the_portal": 126.0, "dimension_behind_the_portal": 1.0}
        now = range(start.frame + 1, start.frame + frames + 1)
        pictures = [picture(level=97, is_locked=5 <= frame < 105) | (taken if frame >= 5 else {}) for frame in now]
        return Played(pictures, FakeMoment(97, start.frame + frames))


def test_a_portal_leads_from_level_97_to_the_cave_of_nausea():
    chain = Chain(Portal(), lambda level, entrance: [[Hold("L", 5)]], options=OPTIONS, arrivals_kept=1)
    start = Arrival(level=97, entrance="level 97 …", moment=FakeMoment(97), frames=0, routes=())

    end = chain.play_until("97.0", [start])[0]

    assert (end.level, end.frames, end.entrance.split()[:2]) == ("97.0", 104, ["level", "97.0"])


class LastLevel(FakeRealGame):
    """The elevator comes after 5 frames, and nothing follows."""

    def _play(self, start, frames):
        still_there = picture(level=103, is_locked=False)
        pictures = [still_there | {"cycles_before_the_credits": 448 * (frame >= 5)} for frame in range(1, frames + 1)]
        return Played(pictures, FakeMoment(103))


def test_the_chain_ends_in_the_elevator_of_the_last_level():
    chain = Chain(LastLevel(), lambda level, entrance: [[Hold("L", 5)]], options=OPTIONS, arrivals_kept=1)
    start = Arrival(level=103, entrance="level 103 …", moment=FakeMoment(103), frames=100, routes=())

    end = chain.play_until(104, [start])[0]

    assert (end.frames, end.routes[0].wait) == (100 + 5, FRAMES_OF_THE_ELEVATOR)
