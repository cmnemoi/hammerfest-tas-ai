import pytest
from plan import Condition, PlanError, Step, WhatHappens, WhatTheLevelHas, find_mistakes, read_plan

GOOD_PLAN = """
level = 12
idea = "Freeze the banana, then drop it with a blue bomb."
record_frame = 369
target_frame = 286

[[steps]]
name = "first bomb"
when = "bombs == 1"
columns = [13, 17]
rows = [4, 6]
before_frame = 84

[[steps]]
name = "way out"
when = "enemies == 0"
columns = [8, 9]
rows = [18, 27]
before_frame = 286
"""
LEVEL_12 = WhatTheLevelHas(enemies=3, bombs=frozenset({"classic", "blue"}))


def mistakes_after(old, new):
    changed = GOOD_PLAN.replace(old, new, 1)
    assert changed != GOOD_PLAN
    return find_mistakes(read_plan(changed), LEVEL_12)


def test_a_plan_is_read():
    plan = read_plan(GOOD_PLAN)

    assert (plan.level, plan.target_frame, len(plan.steps)) == (12, 286, 2)
    assert plan.steps[0] == Step("first bomb", (Condition("bombs", "==", 1),), (13, 17), (4, 6), 84)


def test_a_good_plan_has_no_mistake():
    assert find_mistakes(read_plan(GOOD_PLAN), LEVEL_12) == []


@pytest.mark.parametrize(
    ("old", "new", "complaint"),
    [
        ("record_frame = 369\n", "", "record_frame is missing"),
        ("target_frame = 286", "target_frame = 286\nluck = 3", "luck is not a field of a plan"),
        ("target_frame = 286", 'target_frame = "286"', "target_frame must be a whole number"),
        ("before_frame = 84\n", "", "step 1: before_frame is missing"),
        ("columns = [13, 17]", "columns = [13]", "step 1: columns must be two whole numbers"),
        ('when = "bombs == 1"', 'when = "bombs = 1"', "step 1: cannot read the condition 'bombs = 1'"),
        ('when = "bombs == 1"', 'when = "luck == 1"', "step 1: cannot read the condition 'luck == 1'"),
        ('when = "bombs == 1"', 'when = "bomb_kind == pink"', "step 1: cannot read the condition 'bomb_kind == pink'"),
        ("level = 12", "level = ", "this is not TOML"),
    ],
)
def test_a_plan_with_another_shape_is_refused(old, new, complaint):
    with pytest.raises(PlanError, match=complaint):
        read_plan(GOOD_PLAN.replace(old, new, 1))


def test_a_plan_without_steps_is_refused():
    with pytest.raises(PlanError, match="steps is missing"):
        read_plan(GOOD_PLAN.partition("[[steps]]")[0])


@pytest.mark.parametrize(
    ("old", "new", "mistake"),
    [
        ("record_frame = 369", "record_frame = 286", "the target is not quicker than the record"),
        ('idea = "Freeze the banana, then drop it with a blue bomb."', 'idea = " "', "the idea is empty"),
        ("before_frame = 84", "before_frame = 286", "step 'way out' is not after the step before it"),
        ("before_frame = 84", "before_frame = 0", "step 'first bomb': before the first frame"),
        ('name = "way out"', 'name = "first bomb"', "two steps are named 'first bomb'"),
        ("columns = [13, 17]", "columns = [17, 13]", "step 'first bomb': columns 17 to 13 are not in the level"),
        ("columns = [13, 17]", "columns = [13, 20]", "step 'first bomb': columns 13 to 20 are not in the level"),
        ("rows = [4, 6]", "rows = [-12, 6]", "step 'first bomb': rows -12 to 6 are not in the level"),
        ("rows = [4, 6]", "rows = [4, 28]", "step 'first bomb': rows 4 to 28 are not in the level"),
        ("bombs == 1", "bombs == 3", "step 'first bomb': there are never 3 bombs"),
        ("bombs == 1", "frozen >= 4", "step 'first bomb': there are never 4 frozen"),
        ("bombs == 1", "bomb_kind == green", "step 'first bomb': no ray of the level gives green bombs"),
        ("enemies == 0", "bombs == 0", "the last step does not wait for enemies == 0"),
        ("rows = [18, 27]", "rows = [18, 24]", "the last step does not reach the bottom of the level"),
        ("before_frame = 286", "before_frame = 285", "the last step ends at frame 285, not at the target"),
    ],
)
def test_a_plan_that_cannot_work_has_a_mistake(old, new, mistake):
    assert mistakes_after(old, new) == [mistake]


def test_the_limits_of_the_level_are_allowed():
    assert mistakes_after("columns = [13, 17]", "columns = [0, 19]") == []
    assert mistakes_after("rows = [4, 6]", "rows = [-11, 27]") == []
    assert mistakes_after("bombs == 1", "bombs == 2 and frozen == 3") == []


def igor_at(column, row, **seen):
    return WhatHappens(column=column, row=row, bomb_kind="classic", bombs=0, frozen=0, enemies=3) | seen


def test_a_step_is_reached_at_the_first_frame_where_all_is_as_planned():
    plan = read_plan(GOOD_PLAN)
    frames = [
        igor_at(14, 5),
        igor_at(2, 5, bombs=1),
        igor_at(14, 9, bombs=1),
        igor_at(14, 5, bombs=1),
        igor_at(8, 27, enemies=0),
    ]

    assert plan.reached_in(frames) == [4, 5]


def test_a_step_does_not_count_before_the_step_that_precedes_it():
    plan = read_plan(GOOD_PLAN)
    frames = [igor_at(8, 27, enemies=0), igor_at(14, 5, bombs=1), igor_at(8, 27, enemies=0)]

    assert plan.reached_in(frames) == [2, 3]


def test_a_missed_step_does_not_hide_the_next_ones():
    assert read_plan(GOOD_PLAN).reached_in([igor_at(2, 2), igor_at(8, 27, enemies=0)]) == [None, 2]


@pytest.mark.parametrize(
    ("condition", "is_met"),
    [
        ("bombs == 2", True),
        ("bombs != 2", False),
        ("bombs >= 2", True),
        ("bombs > 2", False),
        ("bombs <= 1", False),
        ("bombs < 3", True),
        ("bomb_kind == classic", True),
        ("bomb_kind != classic", False),
    ],
)
def test_conditions(condition, is_met):
    plan = read_plan(GOOD_PLAN.replace("bombs == 1", condition, 1))

    assert plan.reached_in([igor_at(14, 5, bombs=2)]) == [1 if is_met else None, None]
