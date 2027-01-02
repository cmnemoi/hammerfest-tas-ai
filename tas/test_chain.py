from dataclasses import dataclass, field, replace

import pytest
from chain import (
    FRAMES_OF_THE_ELEVATOR,
    Arrival,
    Chain,
    RouteRefusedByTheRealGame,
    Scouting,
    arrive_after,
    arrive_from_the_menu,
    find_routes_with_the_fast_game,
    read_routes,
)
from entrance import describe_entrance
from levels import WITH_UMBRELLAS, WITHOUT_OBJECTS
from real_game import Hold, Played
from run import LevelRoute


def as_in_the_speedrun(entrance):
    return describe_entrance(entrance, options=("nightmare", "boost", "noeffect"))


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


def test_the_quickest_routes_of_several_searches_come_first(tmp_path):
    frames_by_seed = tmp_path / "find_routes"
    frames_by_seed.write_text('#!/bin/sh\nframes=$((9 - $4))\necho "0 $frames L*$frames"\n')
    frames_by_seed.chmod(0o755)

    find_routes = find_routes_with_the_fast_game(rounds=14, searches=3, program=frames_by_seed)

    assert find_routes(15, "level 15") == [[Hold("L", 7)], [Hold("L", 8)], [Hold("L", 9)]]


def test_each_level_starts_where_the_real_game_left_the_previous_one():
    asked = []

    def find_routes(level, entrance):
        asked.append((level, entrance.split()[:2]))
        return [[Hold("L", 5)]]

    chain = Chain(FakeRealGame(), find_routes, describe_entrance=as_in_the_speedrun, arrivals_kept=1)
    start = Arrival(level=10, entrance="level 10 …", moment=FakeMoment(10), frames=0, routes=())

    end = chain.play_until(12, [start])[0]

    assert asked == [(10, ["level", "10"]), (11, ["level", "11"])]
    assert [route.level for route in end.routes] == [10, 11]


def test_the_frames_between_two_levels_count():
    chain = Chain(
        FakeRealGame(), lambda level, entrance: [[Hold("L", 5)]], describe_entrance=as_in_the_speedrun, arrivals_kept=1
    )
    start = Arrival(level=10, entrance="", moment=FakeMoment(10), frames=100, routes=())

    end = chain.play_until(11, [start])[0]

    assert (end.frames, end.routes[0].wait) == (100 + 8, 3)


def test_a_route_that_does_not_leave_the_real_game_when_it_says_is_refused():
    chain = Chain(
        FakeRealGame(frames_added_to_leave=1),
        lambda level, entrance: [[Hold("L", 5)]],
        describe_entrance=as_in_the_speedrun,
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

    arrival = arrive_after(
        GameThatFollowsTheKeys(), known, describe_entrance=as_in_the_speedrun, itinerary=WITHOUT_OBJECTS
    )

    assert (arrival.level, arrival.frames, arrival.moment.frame) == (11, 8, 8)
    assert arrival.entrance.startswith("level 11 ")
    assert arrival.routes == tuple(known)


def test_known_levels_that_go_on_after_the_start_of_the_next_one_are_refused():
    known = [LevelRoute(level=10, entrance="level 10 …", holds=(Hold("L", 5),), wait=4)]

    with pytest.raises(RouteRefusedByTheRealGame):
        arrive_after(GameThatFollowsTheKeys(), known, describe_entrance=as_in_the_speedrun, itinerary=WITHOUT_OBJECTS)


def test_no_slower_route_is_played_once_enough_of_them_work():
    game = FakeRealGame()
    routes = [[Hold("L", 5)], [Hold("R", 5)], [Hold("D", 5)]]
    chain = Chain(game, lambda level, entrance: routes, describe_entrance=as_in_the_speedrun, arrivals_kept=2)
    start = Arrival(level=10, entrance="", moment=FakeMoment(10), frames=0, routes=())

    ends = chain.play_until(11, [start])

    assert [end.routes[0].holds for end in ends] == [(Hold("L", 5),), (Hold("R", 5),)]
    assert game.keys_played == ["L", "R"]


def test_the_next_route_is_played_when_the_quickest_one_is_refused():
    routes = [[Hold("L", 4)], [Hold("R", 5)]]
    chain = Chain(FakeRealGame(), lambda level, entrance: routes, describe_entrance=as_in_the_speedrun, arrivals_kept=1)
    start = Arrival(level=10, entrance="", moment=FakeMoment(10), frames=0, routes=())

    end = chain.play_until(11, [start])[0]

    assert end.routes[0].holds == (Hold("R", 5),)


def test_a_level_is_searched_again_when_the_real_game_refuses_everything():
    searches = iter([[], [[Hold("L", 4)]], [[Hold("R", 5)]]])
    chain = Chain(
        FakeRealGame(),
        lambda level, entrance: next(searches),
        describe_entrance=as_in_the_speedrun,
        arrivals_kept=1,
        attempts_at_a_level=3,
    )
    start = Arrival(level=10, entrance="", moment=FakeMoment(10), frames=0, routes=())

    end = chain.play_until(11, [start])[0]

    assert end.routes[0].holds == (Hold("R", 5),)


def test_the_quickest_route_is_told_when_the_real_game_refuses_it():
    refused = []
    routes = [[Hold("L", 3)], [Hold("U", 4)], [Hold("R", 5)]]
    chain = Chain(
        FakeRealGame(),
        lambda level, entrance: routes,
        describe_entrance=as_in_the_speedrun,
        arrivals_kept=1,
        on_refusal=lambda arrival, route: refused.append((arrival.level, route)),
    )
    start = Arrival(level=10, entrance="", moment=FakeMoment(10), frames=0, routes=())

    chain.play_until(11, [start])

    assert refused == [(10, [Hold("L", 3)])]


def test_nothing_is_told_when_the_quickest_route_works():
    chain = Chain(
        FakeRealGame(),
        lambda level, entrance: [[Hold("R", 5)], [Hold("L", 9)]],
        describe_entrance=as_in_the_speedrun,
        arrivals_kept=2,
        on_refusal=lambda arrival, route: pytest.fail("the quickest route works"),
    )
    start = Arrival(level=10, entrance="", moment=FakeMoment(10), frames=0, routes=())

    chain.play_until(11, [start])


class GameThatLoadsItsFirstLevel:
    """It is locked for 16 frames, then level 0 starts."""

    beginning = FakeMoment(0)

    def play(self, start, holds):
        frames = range(1, 1 + sum(hold.frames for hold in holds))
        return Played([picture(level=0, is_locked=frame <= 16) for frame in frames], FakeMoment(0, len(frames)))


def test_the_first_level_starts_once_the_game_lets_igor_move():
    arrival = arrive_from_the_menu(GameThatLoadsItsFirstLevel(), level=0, describe_entrance=lambda entrance: "level 0")

    assert (arrival.level, arrival.frames, arrival.moment.frame) == (0, 16, 16)
    assert arrival.entrance == "level 0 starts_the_game"
    assert arrival.routes == ()


class Portal(FakeRealGame):
    """It takes Igor away in level 97, and the cave starts 100 frames later."""

    def _play(self, start, frames):
        taken = {"level_behind_the_portal": 126.0, "dimension_behind_the_portal": 1.0}
        now = range(start.frame + 1, start.frame + frames + 1)
        pictures = [picture(level=97, is_locked=5 <= frame < 105) | (taken if frame >= 5 else {}) for frame in now]
        return Played(pictures, FakeMoment(97, start.frame + frames))


def test_a_portal_leads_from_level_97_to_the_cave_of_nausea():
    chain = Chain(
        Portal(), lambda level, entrance: [[Hold("L", 5)]], describe_entrance=as_in_the_speedrun, arrivals_kept=1
    )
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
    chain = Chain(
        LastLevel(), lambda level, entrance: [[Hold("L", 5)]], describe_entrance=as_in_the_speedrun, arrivals_kept=1
    )
    start = Arrival(level=103, entrance="level 103 …", moment=FakeMoment(103), frames=100, routes=())

    end = chain.play_until(104, [start])[0]

    assert (end.frames, end.routes[0].wait) == (100 + 5, FRAMES_OF_THE_ELEVATOR)


def frames_of_a_level_entered_at(x):
    return 5 if x >= 240 else 9


@dataclass(frozen=True)
class WalkingIgor:
    level: int = 10
    x: int = 200
    frames_left: int = 9
    frames_locked: int = 0

    def after(self, keys):
        """Igor one frame later, and whether the game is locked."""
        if self.frames_locked > 0:
            return replace(self, frames_locked=self.frames_locked - 1), True
        x = self.x + 20 * (("R" in keys) - ("L" in keys))
        if self.frames_left > 1:
            return replace(self, x=x, frames_left=self.frames_left - 1), False
        return WalkingIgor(self.level + 1, x, frames_of_a_level_entered_at(x), frames_locked=3), True


class LevelsQuickerFromTheRight:
    def __init__(self):
        self.saved = []

    def play_all(self, continuations):
        return [self._play(one.start, one.holds) for one in continuations]

    def forget(self, moment):
        self.saved.remove(moment)

    def _play(self, igor, holds):
        pictures = []
        for keys in (hold.keys for hold in holds for _ in range(hold.frames)):
            igor, is_locked = igor.after(keys)
            pictures.append(picture(level=igor.level, is_locked=is_locked) | {"igor_x": igor.x})
        self.saved.append(igor)
        return Played(pictures, igor)


class SearchThatRemembersTheEntrances:
    def __init__(self):
        self.places = {10: [], 11: []}

    def __call__(self, level, entrance):
        x = int(entrance.split(" igor ")[1].split()[0])
        self.places[level].append(x)
        return [[Hold("", frames_of_a_level_entered_at(x))]]


def end_on_the_right(route):
    """Igor walks to the right during the last frames only."""
    return [[Hold("", route.frames - frames), Hold("R", frames)] for frames in (1, 2, 3)]


def play_two_levels(**finish_otherwise):
    game, search, igor = LevelsQuickerFromTheRight(), SearchThatRemembersTheEntrances(), WalkingIgor()
    game.saved.append(igor)
    chain = Chain(game, search, describe_entrance=as_in_the_speedrun, arrivals_kept=1, **finish_otherwise)
    arrivals = chain.play_until(12, [Arrival(10, "level 10 igor 200 0", igor, frames=0, routes=())])
    return arrivals, search, game


def test_a_level_is_searched_from_other_entrances_too():
    _, search, _ = play_two_levels(finish_otherwise=end_on_the_right)

    assert search.places == {10: [200], 11: [200, 220, 240, 260]}


def test_the_end_of_a_level_changes_when_the_next_one_is_quicker_from_elsewhere():
    [without, *_], _, _ = play_two_levels()
    [quickest, *_], _, _ = play_two_levels(finish_otherwise=end_on_the_right)

    assert (without.frames, quickest.frames) == (9 + 3 + 9 + 3, 9 + 3 + 5 + 3)
    assert quickest.routes[0].holds == (Hold("", 7), Hold("R", 2))


def test_only_the_moments_of_the_arrivals_stay_in_memory():
    arrivals, _, game = play_two_levels(finish_otherwise=end_on_the_right)

    assert sorted(game.saved, key=str) == sorted((arrival.moment for arrival in arrivals), key=str)


def test_another_end_that_is_wrong_changes_nothing():
    [end], _, _ = play_two_levels(finish_otherwise=lambda route: [[Hold("R", route.frames + 1)]])

    assert end.routes[0].holds == (Hold("", 9),)


def test_as_many_arrivals_are_kept_as_asked():
    routes = [[Hold(keys, 5)] for keys in ["L", "R", "U", "D"] * 5]
    chain = Chain(
        FakeRealGame(), lambda level, entrance: routes, describe_entrance=as_in_the_speedrun, arrivals_kept=20
    )
    start = Arrival(level=10, entrance="", moment=FakeMoment(10), frames=0, routes=())

    assert len(chain.play_until(11, [start])) == 20


class LuckAtTheEntrance(FakeRealGame):
    """Each key leaves other dice."""

    def _play(self, start, frames):
        played = super()._play(start, frames)
        return Played([one | {"dice": start.frame} for one in played.pictures], played.end)

    def play_all(self, continuations):
        self.keys_played += [one.holds[0].keys for one in continuations if one.holds[0].keys]
        return [
            self._play(one.start, sum(hold.frames for hold in one.holds))
            if not one.holds[0].keys
            else self._with_the_dice_of(one.holds[0].keys, one)
            for one in continuations
        ]

    def _with_the_dice_of(self, keys, one):
        played = self._play(one.start, sum(hold.frames for hold in one.holds))
        return Played(played.pictures, FakeMoment(played.end.level, frame=ord(keys), transitioning=True))


def test_only_the_luckiest_arrivals_are_kept_after_a_quick_look_at_the_next_level():
    frames_expected = {ord("L"): 90, ord("R"): 70, ord("U"): 80}
    looked_at = []

    def scout(level, entrances):
        looked_at.append((level, len(entrances)))
        return [frames_expected[int(entrance.split(" dice ")[1].split()[0])] for entrance in entrances]

    chain = Chain(
        LuckAtTheEntrance(),
        lambda level, entrance: [[Hold(keys, 5)] for keys in "LRU"],
        describe_entrance=as_in_the_speedrun,
        arrivals_kept=2,
        scouting=Scouting(scout, arrivals=3),
    )
    start = Arrival(level=10, entrance="", moment=FakeMoment(10), frames=0, routes=())

    ends = chain.play_until(11, [start])

    assert looked_at == [(11, 3)]
    assert [end.routes[0].holds[0].keys for end in ends] == ["R", "U"]


def test_the_arrivals_looked_at_are_shared_between_the_ways_to_enter_the_level():
    """Each of them keeps a copy of the real game in memory."""
    looked_at = []

    def scout(level, entrances):
        looked_at.append(len(entrances))
        return [0 for _ in entrances]

    chain = Chain(
        LuckAtTheEntrance(),
        lambda level, entrance: [[Hold(keys, 5)] for keys in "LRUD"],
        describe_entrance=as_in_the_speedrun,
        arrivals_kept=2,
        scouting=Scouting(scout, arrivals=4),
    )
    starts = [Arrival(level=10, entrance="", moment=FakeMoment(10), frames=late, routes=()) for late in (0, 1)]

    chain.play_until(11, starts)

    assert looked_at == [4]


def test_igor_fetches_a_letter_in_the_chosen_levels_and_spares_the_last_one_elsewhere():
    asked = []

    def find_routes(level, entrance):
        asked.append((level, entrance.split()[-2:]))
        return [[Hold("L", 5)]]

    chain = Chain(
        FakeRealGame(), find_routes, describe_entrance=as_in_the_speedrun, arrivals_kept=1, levels_with_a_letter={11}
    )
    start = Arrival(level=10, entrance="level 10", moment=FakeMoment(10), frames=0, routes=())

    end = chain.play_until(13, [start])[0]

    assert asked == [(10, ["spares", "last_letter"]), (11, ["fetches", "letter"]), (12, ["spares", "last_letter"])]
    assert not any("fetches" in route.entrance for route in end.routes)


def test_the_quick_look_and_the_other_ends_also_fetch_the_letter():
    asked = []

    def scout(level, entrances):
        asked.extend(entrances)
        return [0 for _ in entrances]

    def finish_otherwise(route):
        asked.append(route.entrance)
        return []

    chain = Chain(
        FakeRealGame(),
        lambda level, entrance: [[Hold("L", 5)]],
        describe_entrance=as_in_the_speedrun,
        arrivals_kept=1,
        finish_otherwise=finish_otherwise,
        scouting=Scouting(scout, arrivals=1),
        levels_with_a_letter={10, 11},
    )
    start = Arrival(level=10, entrance="level 10", moment=FakeMoment(10), frames=0, routes=())

    chain.play_until(11, [start])

    assert [entrance.endswith(" fetches letter") for entrance in asked] == [True, True]


class Umbrella(FakeRealGame):
    """It takes Igor three levels further."""

    def _play(self, start, frames):
        now = range(start.frame + 1, start.frame + frames + 1)
        pictures = [picture(level=10 if frame < 5 else 13, is_locked=5 <= frame <= 8) for frame in now]
        return Played(pictures, FakeMoment(13, start.frame + frames))


def test_an_umbrella_leads_three_levels_further():
    chain = Chain(
        Umbrella(),
        lambda level, entrance: [[Hold("L", 5)]],
        describe_entrance=as_in_the_speedrun,
        arrivals_kept=1,
        itinerary=WITH_UMBRELLAS,
    )
    start = Arrival(level=10, entrance="", moment=FakeMoment(10), frames=0, routes=())

    end = chain.play_until(13, [start])[0]

    assert (end.level, end.frames) == (13, 8)
