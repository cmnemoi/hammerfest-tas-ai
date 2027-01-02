"""A superplay: a hard contrée of the players, finished from the menu. Each one tells here what only it needs."""

from collections.abc import Callable, Sequence
from dataclasses import dataclass
from pathlib import Path

from contree import Place, tell_contree
from entrance import Entrance, describe_arrival
from game_files import Contree
from levels import Itinerary, Level
from real_game import Picture
from run import Run, read_run


@dataclass(frozen=True)
class Superplay:
    route: Path
    contree: Contree
    itinerary: Itinerary
    places: Sequence[Place]
    """Where Igor has to go to finish the contrée."""
    level_file: Callable[[Level], Path | None]
    describe_entrance: Callable[[Entrance, Sequence[str]], str]
    """Empty for a level that the fast game cannot play."""
    options: tuple[str, ...] = ("boost",)
    levels_that_need_an_ambush: tuple[Level, ...] = ()
    """A fruit that stays out of reach only dies there when another one comes near it."""

    def read_route(self) -> Run:
        return read_run(self.route)

    def tell(self, _: Run, pictures: Sequence[Picture]) -> None:
        """It fails if Igor does not finish the contrée."""
        tell_contree(pictures, self.places)


def describe_arrival_in_a_contree(entrance: Entrance, options: Sequence[str], *, level: str, rules: str) -> str:
    """The contrées of the players give no item, and choose how many lives Igor has. `rules` are their own ones."""
    arrival = describe_arrival(entrance, options, level=level, letters=0, rolls=0)
    return f"{arrival} lives {entrance.just_before_the_level['lives']:.0f} {rules}"
