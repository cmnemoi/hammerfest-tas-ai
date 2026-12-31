from unittest import TestCase

from prefixes import skipped, trials


class TestPrefixes(TestCase):
    def test_keep_one_frame_to_extend_a_shortened_route(self):
        self.assertEqual(skipped("abcd", "ab", 2), 0)
        self.assertEqual(skipped("abcd", "abc", 2), 2)

    def test_unchanged_route_or_extra_keys_after_the_exit_need_no_replay(self):
        self.assertEqual(skipped("abcd", "abcd", 2), 4)
        self.assertEqual(skipped("abcd", "abcdef", 2), 4)

    def test_each_of_four_mutations_has_the_same_weight(self):
        samples = list(trials(("L", "S"), ["L", "R"]))
        self.assertEqual(sum(weight for _, weight in samples), 2 * 12 * 4 * 2)
