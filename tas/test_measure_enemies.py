"""The table of sizes that the fast game reads."""

from measure_enemies import Animation, describe, longest_flight, until_it_repeats


def test_each_animation_of_each_enemy_is_a_line_of_rust():
    cherry = [Animation(sizes=((21.35, 22.1), (18.8, 21.45))), Animation(sizes=((25.5, 19.55),))]

    assert (
        "pub const CHERRY: [Sizes; 2] = [\n    &[(21.35, 22.1), (18.8, 21.45)],\n    &[(25.5, 19.55)],\n];"
        in describe({"cherry": cherry})
    )


def test_an_animation_that_never_changes_is_written_once():
    still = [Animation(sizes=((25.4, 28.2),) * 7)]

    assert "&[(25.4, 28.2); 7]," in describe({"cherry": still})


def test_a_loop_is_written_once():
    walking = [(23.8, 27.55), (23.8, 25.95), (24.5, 24.3)] * 3

    assert until_it_repeats(walking[:-1]) == walking[:3]


def test_an_animation_without_loop_is_kept_whole():
    shivering = [(33.6, 42.45), (31.8, 39.4), (34.15, 40.0)]

    assert until_it_repeats(shivering) == shivering


def test_only_the_longest_flight_is_measured():
    walking = {"gesture": 1.0, "width": 42.3, "height": 26.55}
    spinning = [{"gesture": 8.0, "width": width, "height": 24.8} for width in (24.8, 26.6, 28.9)]

    assert longest_flight([spinning[0], walking, *spinning, walking]) == [(24.8, 24.8), (26.6, 24.8), (28.9, 24.8)]
