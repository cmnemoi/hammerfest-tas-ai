"""The superplays of the project. A new one goes here, and in the matrix of .github/workflows/ci-cd.yaml."""

from cenotaph import CENOTAPHE_DE_BYAKUREN
from grotte import GROTTE_DES_HEROS

SUPERPLAYS = {superplay.route.stem: superplay for superplay in (CENOTAPHE_DE_BYAKUREN, GROTTE_DES_HEROS)}
