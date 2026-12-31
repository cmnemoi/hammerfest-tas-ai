from find_order import keep_the_quickest_order
from order import OrderDone, OrderMissed
from real_game import Hold
from run import LevelRoute, Run

CURRENT_FRAMES = 632
RUN = Run(
    options=("boost",),
    time_of_the_first_roll=0,
    levels=(
        LevelRoute(level=25, entrance="", holds=(Hold("R", 5),), wait=101),
        LevelRoute(level=26, entrance="level 15.11.1", holds=(Hold("L", CURRENT_FRAMES),), wait=80),
    ),
)


def the_real_game_where(frames_of_each_route):
    """A route is told by its first hold. The ones that are not here miss the order."""

    def play(run):
        first_keys = run.levels[-1].holds[0].keys
        if first_keys not in frames_of_each_route:
            raise OrderMissed("the strawberry stays in her room")
        return OrderDone(deaths=[], frames_until_the_crystal=frames_of_each_route[first_keys])

    return play


def test_a_quicker_order_replaces_the_current_one():
    play = the_real_game_where({"L": CURRENT_FRAMES, "U": 610, "S": 600})

    quickest = keep_the_quickest_order(RUN, [[Hold("U", 610)], [Hold("S", 600)]], play)

    assert quickest.levels[-1].holds == (Hold("S", 600),)
    assert quickest.levels[-1].entrance == RUN.levels[-1].entrance
    assert quickest.levels[0] == RUN.levels[0]


def test_a_slower_order_changes_nothing():
    play = the_real_game_where({"L": CURRENT_FRAMES, "U": 700})

    assert keep_the_quickest_order(RUN, [[Hold("U", 700)]], play) == RUN


def test_a_route_that_the_real_game_refuses_changes_nothing():
    play = the_real_game_where({"L": CURRENT_FRAMES})

    assert keep_the_quickest_order(RUN, [[Hold("U", 500)]], play) == RUN


def test_nothing_found_changes_nothing():
    assert keep_the_quickest_order(RUN, [], the_real_game_where({"L": CURRENT_FRAMES})) == RUN
