from unittest import TestCase

from real_game import Hold
from route_pair import Candidate, discover, diverse, variants
from run import LevelRoute
from test_transition import RecordingGame


class TestPair(TestCase):
    def test_slower_exit_can_survive_and_win(self):
        def candidate(frames, entrance):
            return Candidate(LevelRoute(12, "", (Hold("L", frames),), 66), entrance)

        fastest = candidate(305, "level 13 igor 20 0")
        slower = candidate(315, "level 13 igor 40 0")
        kept = diverse([slower, candidate(306, "level 13 igor 20 0"), fastest], limit=2)
        self.assertEqual(kept, [fastest, slower])
        self.assertLess(slower.total(234), fastest.total(357))

    def test_all_variants_share_the_prefix_and_include_original(self):
        original = (Hold("L", 4), Hold("S", 6))
        prefix, tails = variants(original, window=5, slack=2)
        self.assertEqual(prefix, [Hold("L", 4), Hold("S", 1)])
        self.assertEqual(tails[0], (Hold("S", 7),))
        self.assertEqual(len(tails), len(set(tails)))
        self.assertTrue(all(sum(hold.frames for hold in tail) == 7 for tail in tails))

    def test_exits_are_cut_at_the_crossing_and_deduplicated(self):
        game = RecordingGame(wait=66)
        route = LevelRoute(12, "level 12 options boost igor 10 0", (Hold("L", 305),), 66)
        found = discover(game, 0, route, window=4, slack=2)
        self.assertEqual(set(game.live), {0})
        self.assertEqual(len(found), 1)
        self.assertEqual(found[0].route.frames, 305)
        self.assertEqual(found[0].route.wait, 66)
        self.assertIn("dice 371 ", found[0].entrance)

    def test_confirmed_pair_includes_both_transitions_and_keeps_best_round(self):
        from route_pair import race

        first = Candidate(LevelRoute(12, "", (Hold("L", 305),), 66), "original")
        other = Candidate(LevelRoute(12, "", (Hold("R", 315),), 66), "alternative")
        second = LevelRoute(13, "original", (Hold("S", 357),), 66)

        def finish(candidate, rounds):
            if candidate == first:
                return None
            return LevelRoute(13, candidate.entrance, (Hold("S", 234),), 66 if rounds == 1 else 90)

        winner = race([first, other], (first.route, second), finish, finalists=1, rounds=3)
        self.assertEqual(winner[0], other.route)
        self.assertEqual(winner[1].wait, 66)
