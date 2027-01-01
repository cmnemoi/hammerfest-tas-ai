"""What stays true for any keys, not only for those that we thought of."""

from hypothesis import given
from hypothesis import strategies as st
from real_game import Hold
from run import LevelRoute, Run, first_frames, keys_of, read_run, write_run

KEYS = st.sets(st.sampled_from("LRUDSXCP")).map(lambda keys: "".join(sorted(keys)))
HOLDS = st.lists(st.builds(Hold, keys=KEYS, frames=st.integers(1, 50)), max_size=20)
ROUTES = st.builds(
    LevelRoute,
    level=st.integers(0, 103),
    entrance=st.text("igor 0123.-", max_size=20),
    holds=HOLDS.map(tuple),
    wait=st.integers(1, 80),
)
SINCE_1970, UNTIL_2100 = 0, 4_102_444_800_000_000
RUNS = st.builds(
    Run,
    options=st.lists(st.sampled_from(["boost", "nightmare"]), unique=True).map(tuple),
    time_of_the_first_roll=st.integers(SINCE_1970, UNTIL_2100),
    levels=st.tuples(ROUTES),
)


def frame_by_frame(holds):
    return [hold.keys for hold in holds for _ in range(hold.frames)]


@given(HOLDS, st.integers(0, 1200))
def test_the_first_frames_are_the_beginning_of_the_same_game(holds, frames):
    assert frame_by_frame(first_frames(holds, frames)) == frame_by_frame(holds)[:frames]


@given(st.lists(ROUTES, max_size=5))
def test_the_run_lasts_as_long_as_its_levels_and_the_waits_between_them(levels):
    assert len(frame_by_frame(keys_of(levels))) == sum(route.frames + route.wait for route in levels)


@given(run=RUNS)
def test_any_run_is_the_same_once_written_and_read(run, tmp_path_factory):
    file = tmp_path_factory.mktemp("run") / "route.json"
    write_run(run, file)

    assert read_run(file) == run
