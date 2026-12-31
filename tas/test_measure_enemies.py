"""The table of sizes that the fast game reads."""

from measure_enemies import Animation, describe


def test_each_animation_of_each_enemy_is_a_line_of_rust():
    cherry = [Animation(sizes=((21.35, 22.1), (18.8, 21.45))), Animation(sizes=((25.5, 19.55),))]

    assert (
        "pub const CHERRY: [Sizes; 2] = [\n    &[(21.35, 22.1), (18.8, 21.45)],\n    &[(25.5, 19.55)],\n];"
        in describe({"cherry": cherry})
    )


def test_an_animation_that_never_changes_is_written_once():
    still = [Animation(sizes=((25.4, 28.2),) * 7)]

    assert "&[(25.4, 28.2); 7]," in describe({"cherry": still})
