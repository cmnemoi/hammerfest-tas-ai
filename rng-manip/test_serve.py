"""The small server of the tool only asks Eternalfest for profiles."""

import pytest
from serve import address_of_the_items

PLAYER = "01234567-89ab-cdef-0123-456789abcdef"


def test_a_profile_comes_from_eternalfest():
    address = address_of_the_items(f"/profile/{PLAYER}")
    assert address is not None
    assert address.startswith(f"https://eternalfest.net/api/v1/users/{PLAYER}/profiles/")


@pytest.mark.parametrize("path", ["/", "/page.js", "/profile/", f"/profile/{PLAYER}/../other", "/profile/someone"])
def test_everything_else_is_a_file_of_the_tool(path):
    assert address_of_the_items(path) is None
