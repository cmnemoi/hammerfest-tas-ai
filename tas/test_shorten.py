from unittest import TestCase

from real_game import Hold
from run import LevelRoute
from shorten import splice, windows


def part(level, entrance, frames=100, wait=66):
    return LevelRoute(level, entrance, (Hold("L", frames),), wait)


class TestShorten(TestCase):
    def setUp(self):
        self.original = [part(12, "start"), part(13, "middle"), part(14, "end")]

    def test_keep_the_rest_only_after_rejoining_it(self):
        faster = [part(12, "start", 90), part(13, "other")]
        self.assertIsNone(splice(self.original, faster, "different dice"))
        self.assertEqual(splice(self.original, faster, "end"), faster + self.original[2:])

    def test_a_longer_transition_cancels_the_gain(self):
        self.assertIsNone(splice(self.original, [part(12, "start", 95, 71)], "middle"))

    def test_last_level_needs_no_next_entrance(self):
        end = [part(103, "last", wait=540)]
        faster = [part(103, "last", 99, 540)]
        self.assertEqual(splice(end, faster, ""), faster)

    def test_try_each_distinct_deletion_once(self):
        keys = "LLLLRRSSSS"
        for length in range(1, 5):
            expected = {keys[:start] + keys[start + length:] for start in range(len(keys) - length + 1)}
            actual = [keys[:start] + keys[start + length:] for start in windows(keys, length)]
            self.assertEqual(sorted(actual), sorted(expected))

    def test_only_the_faster_elevator_reaches_the_credits_on_time(self):
        from real_game import Played
        from shorten import try_cut

        class Elevator:
            def play(self, moment, holds):
                pictures = [
                    {"level": 103, "igor_x": 10, "cycles_before_the_credits": frame >= 99}
                    for frame in range(1, 650)
                ]
                return Played(pictures, 1)

            def forget(self, moment):
                pass

        original = [part(103, "last", wait=540)]
        faster = part(103, "last", 99, 540)
        early = part(103, "last", 98, 540)
        self.assertEqual(try_cut(Elevator(), 0, (), original, faster), [faster])
        self.assertIsNone(try_cut(Elevator(), 0, (), original, early))

    def test_prefetch_preserves_order_and_stops_at_deadline(self):
        from math import inf
        from shorten import proposals_for

        levels = [part(10, "a"), part(11, "b"), part(12, "c")]

        def search(route):
            return route.level

        self.assertEqual(list(proposals_for(levels, search, 2, inf)), [10, 11, 12])
        self.assertEqual(list(proposals_for(levels, search, 2, 0)), [])
