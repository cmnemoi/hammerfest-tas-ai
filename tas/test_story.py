import pytest
from real_game import Hold
from scene import MOST_BOMBS, MOST_ENEMIES
from story import tell_story

NAMES = {(6, 14): "litchi 1", (16, 11): "litchi 2", (18, 17): "kiwi"}
LITCHI_1, LITCHI_2, KIWI = 2.0, 3.0, 4.0
SPAWNS = {LITCHI_1: (130.0, 300.0), LITCHI_2: (330.0, 240.0), KIWI: (370.0, 360.0)}


def seen(*, bombs=(), points=0.0, dropped=0.0, kicked=0.0, lives=12.0, gone=(), others=None, **states):
    """A picture of the game. The states are those of the enemies that are not healthy: frozen=[KIWI]"""
    picture = {"score": points, "bombs_dropped": dropped, "bombs_kicked": kicked, "lives": lives}
    enemies = {number: place for number, place in SPAWNS.items() if number not in gone} | (others or {})
    enemies = dict(enumerate(enemies.items()))
    for place in range(MOST_ENEMIES):
        number, (x, y) = enemies.get(place, (None, (None, None)))
        picture |= {f"enemy_{place}_number": number, f"enemy_{place}_x": x, f"enemy_{place}_y": y}
        for state in ("frozen", "knocked", "dying"):
            picture[f"enemy_{place}_is_{state}"] = number in states.get(state, ())
    bombs = dict(enumerate(bombs))
    for place in range(MOST_BOMBS):
        x, y, is_exploding = bombs.get(place, (None, None, None))
        picture |= {f"bomb_{place}_x": x, f"bomb_{place}_y": y, f"bomb_{place}_is_exploding": is_exploding}
    return picture


BOMB = (75.0, 100.0, False)
EXPLODING = (75.0, 100.0, True)
QUIET = seen()


def story_of(*pictures, keys="S"):
    return tell_story(QUIET, pictures, [Hold(keys, len(pictures))], NAMES)


def test_nothing_is_told_when_nothing_happens():
    assert story_of(seen(), seen()) == {}


def test_a_bomb_dropped_tells_where():
    assert story_of(seen(), seen(bombs=[BOMB], dropped=1.0)) == {1: ["drops a bomb at (3, 4)"]}


def test_a_bomb_dropped_in_the_air_flies_away():
    assert story_of(seen(bombs=[BOMB], dropped=1.0, kicked=1.0)) == {0: ["throws a bomb from (3, 4)"]}


@pytest.mark.parametrize(("keys", "event"), [("LS", "kicks a bomb"), ("D", "kicks a bomb up")])
def test_the_down_key_kicks_upwards(keys, event):
    assert story_of(seen(kicked=1.0), keys=keys) == {0: [event]}


def test_an_explosion_is_told_once():
    assert story_of(seen(bombs=[BOMB, EXPLODING]), seen(bombs=[EXPLODING, EXPLODING]), seen(bombs=[EXPLODING])) == {
        0: ["a bomb explodes"],
        1: ["a bomb explodes"],
    }


def test_bombs_that_explode_together():
    assert story_of(seen(bombs=[EXPLODING, EXPLODING])) == {0: ["2 bombs explode"]}


def test_enemies_are_told_by_their_names_when_their_state_changes():
    assert story_of(
        seen(frozen=[KIWI]),
        seen(frozen=[KIWI], knocked=[LITCHI_1, LITCHI_2]),
        seen(knocked=[LITCHI_1]),
        seen(),
    ) == {
        0: ["frozen: kiwi"],
        1: ["knocked: litchi 1, litchi 2"],
        2: ["awake: litchi 2", "thawed: kiwi"],
        3: ["awake: litchi 1"],
    }


def test_an_enemy_dies_once():
    assert story_of(seen(dying=[KIWI]), seen(gone=[KIWI]), seen(gone=[KIWI, LITCHI_1])) == {
        0: ["dead: kiwi"],
        2: ["dead: litchi 1"],
    }


def test_a_litchi_out_of_its_shell_keeps_its_name():
    out_of_the_shell = {9.0: (131.0, 299.0)}

    assert story_of(
        seen(gone=[LITCHI_1], others=out_of_the_shell),
        seen(gone=[LITCHI_1], others=out_of_the_shell, frozen=[9.0]),
    ) == {0: ["without its shell: litchi 1"], 1: ["frozen: litchi 1"]}


def test_enemies_get_their_names_when_the_level_starts():
    empty_level = seen(gone=SPAWNS)

    assert tell_story(empty_level, [seen(), seen(frozen=[KIWI])], [Hold("", 2)], NAMES) == {1: ["frozen: kiwi"]}


def test_an_enemy_that_comes_later_has_no_name():
    newcomer = {9.0: (200.0, 100.0)}

    assert story_of(seen(others=newcomer), seen(others=newcomer, frozen=[9.0])) == {1: ["frozen: another enemy"]}


def test_only_a_lot_of_points_are_told():
    assert story_of(seen(points=500.0), seen(points=63_000.0)) == {1: ["earns 62,500 points"]}


def test_igor_loses_a_life():
    assert story_of(seen(lives=11.0)) == {0: ["Igor loses a life"]}
