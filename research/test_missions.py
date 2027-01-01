from unittest import TestCase

from missions import compare, plans


class TestColdStart(TestCase):
    def test_a_fast_failure_does_not_count_as_a_speedup(self):
        failure = compare((600, 100), (None, 1), 600)
        self.assertIsNone(failure["speedup"])
        self.assertFalse(failure["hit"])
        self.assertIsNone(compare((600, 100), (601, 1), 600)["speedup"])
        self.assertEqual(compare((600, 100), (599, 1), 600)["speedup"], 100)

    def test_a_baseline_failure_stays_visible(self):
        result = compare((None, 100), (599, 1), 600)
        self.assertTrue(result["hit"])
        self.assertIsNone(result["speedup"])

    def test_new_goals_never_use_the_exit_solver_as_reference(self):
        reference, adaptive = plans("level", 7, 300, ["freeze:2", "exit"])
        self.assertEqual(reference[-3:], ["200", "freeze:2", "exit"])
        self.assertEqual(adaptive[-3:], ["4,16,64,200", "freeze:2", "exit"])
