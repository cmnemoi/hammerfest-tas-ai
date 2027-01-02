from collections import Counter
from unittest import TestCase

from chain import Arrival, Chain, RouteRefusedByTheRealGame
from real_game import Hold, Played
from test_chain import as_in_the_speedrun


class RecordingGame:
    def __init__(self, wait):
        self.wait = wait
        self.frames = 0
        self.live = Counter([0])

    def play_all(self, continuations):
        return [self.play(one.start, sum(hold.frames for hold in one.holds)) for one in continuations]

    def play(self, start, duration):
        assert start in self.live
        self.frames += duration
        self.live[start + duration] += 1
        return Played([self.picture(frame) for frame in range(start + 1, start + duration + 1)], start + duration)

    def picture(self, frame):
        names = "igor_y igor_speed_x igor_speed_y igor_direction igor_fall_start igor_shield best_combo"
        names += " shake_left shake_power shake_total is_bomb_key_locked is_down_key_locked"
        return dict.fromkeys(names.split(), 0) | {
            "level": 12 if frame < 305 else 13,
            "is_locked": 305 <= frame <= 305 + self.wait,
            "igor_x": frame,
            "cycles_per_frame": frame,
            "dice": frame,
        }

    def forget(self, moment):
        assert self.live[moment] > 0
        self.live[moment] -= 1
        if not self.live[moment]:
            del self.live[moment]


def confirm(game, frames=305):
    chain = Chain(
        game, lambda level, entrance: [[Hold("L", frames)]], describe_entrance=as_in_the_speedrun, arrivals_kept=1
    )
    return chain.play_until(13, [Arrival(12, "", 0, 0, ())])[0]


class TestTransition(TestCase):
    def test_only_the_transition_is_replayed(self):
        for wait in (3, 66, 119):
            with self.subTest(wait=wait):
                game = RecordingGame(wait)
                arrival = confirm(game)
                self.assertEqual(set(game.live), {305 + wait})
                self.assertEqual(arrival.frames, 305 + wait)
                self.assertIn(f"dice {305 + wait} ", arrival.entrance)
                self.assertIn("friction 305 ", arrival.entrance)
                self.assertLessEqual(game.frames, 305 + 120 + wait)

    def test_wrong_exit_and_missing_entrance_release_temporary_saves(self):
        for frames, wait in ((304, 66), (305, 120)):
            game = RecordingGame(wait)
            with self.assertRaises(RouteRefusedByTheRealGame):
                confirm(game, frames)
            self.assertEqual(set(game.live), {0})
