from cuts import FRAMES_THAT_MAY_BE_CUT, Cut, cut_keys, distinct_cuts, first_frame_that_may_be_cut, quickest_end
from real_game import Continuation, Hold, Moment, Played

FRAMES = [Hold(keys, 1) for keys in "LLLLRRSSSS"]


def test_each_way_to_remove_keys_in_a_row_is_tried_once():
    for length in range(1, 5):
        every_cut = [Cut(start, length) for start in range(len(FRAMES) - length + 1)]
        expected = {tuple(cut_keys(FRAMES, cut)) for cut in every_cut}

        actual = [tuple(cut_keys(FRAMES, cut)) for cut in distinct_cuts(FRAMES, first=0, longest=length)]

        of_this_length = [keys for keys in actual if len(keys) == len(FRAMES) - length]
        assert sorted(of_this_length, key=str) == sorted(expected, key=str)


def test_the_first_keys_are_never_removed():
    assert min(cut.start for cut in distinct_cuts(FRAMES, first=5, longest=3)) == 5


def test_nothing_is_removed_before_the_last_frame_that_has_its_own_duration():
    a_wait_of_days = Hold("", 1, milliseconds=400_000_000)

    assert first_frame_that_may_be_cut([*FRAMES, a_wait_of_days, *FRAMES]) == len(FRAMES) + 1
    assert first_frame_that_may_be_cut(FRAMES) == 0
    assert first_frame_that_may_be_cut(FRAMES * 100) == len(FRAMES) * 100 - FRAMES_THAT_MAY_BE_CUT


BOTTOM = Moment({"past": ()}, orders=None)


class Staircase:
    """Igor reaches the top after 5 jumps. He falls as soon as he goes to the left."""

    def __init__(self):
        self.frames_played = 0

    def play(self, start, holds):
        return self.play_all([Continuation(start, holds)])[0]

    def play_all(self, continuations):
        return [self._play_on(continuation) for continuation in continuations]

    def forget(self, moment):
        pass

    def _play_on(self, continuation):
        past, pictures = continuation.start.picture["past"], []
        for hold in continuation.holds:
            for _ in range(hold.frames):
                past += (hold.keys,)
                pictures.append({"past": past})
                self.frames_played += 1
        return Played(pictures, Moment({"past": past}, orders=None))


class Fallen(Exception):
    pass


def frames_until_the_top(pictures):
    past = pictures[-1]["past"]
    if "L" in past or past.count("U") < 5:
        raise Fallen
    return [frame for frame, keys in enumerate(past, start=1) if keys == "U"][4]


def climb(keys):
    return quickest_end(Staircase(), BOTTOM, [Hold(key, 1) for key in keys], frames_until_the_top, refusals=(Fallen,))


def test_the_useless_keys_are_removed():
    assert climb("UU--U--UU") == (Hold("U", 3), Hold("", 2), Hold("U", 2))


def test_nothing_is_quicker_than_five_jumps():
    assert climb("UUUUU") is None


def test_a_cut_is_played_from_a_moment_that_is_already_known():
    stairs = Staircase()
    keys = [Hold("", 1)] * 300 + [Hold("U", 1)] * 5 + [Hold("", 1)] * 3

    quickest_end(stairs, BOTTOM, keys, frames_until_the_top, refusals=(Fallen,))

    assert stairs.frames_played < 20 * len(keys)
