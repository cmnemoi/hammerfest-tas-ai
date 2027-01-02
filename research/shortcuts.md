# Raccourcir un run sans tout rechercher

Étude du 1er janvier 2027, sur 4 cœurs. Elle part de la branche `recherche/raccourcir-10-103`.

## Ce que fait la branche

Elle enlève de 1 à 12 frames de suite dans un niveau de la speedrun. Elle garde la coupe si le niveau suivant commence avec les mêmes dés et Igor au même endroit. Ruffle vérifie chaque niveau.

L'idée fonctionne : 4 frames de moins en 927 secondes. Mais 198 819 coupes ne donnent une sortie plus rapide que dans 13 niveaux sur 94. Enlever des frames décale presque toujours les dés, et rien ne permet de les rattraper.

## Ce qui change dans `mise run shorten`

- Les touches changent au hasard, au lieu de seulement disparaître. La recherche peut donc rattraper les dés : elle compte les tirages qui manquent.
- Le niveau suivant peut commencer un peu autrement, si ses touches enregistrées ramènent au run.
- Le jeu rapide fait tout seul. Ruffle ne joue le run entier qu'à la fin.
- Cela marche pour tous les runs. Un ordre que le jeu rapide ne connaît pas perd des touches directement dans Ruffle.

## Résultats

| Run | Avant | Après | Gain |
|---|---:|---:|---:|
| Speedrun | 36370 | 36336 | 34 |
| Speedrun avec objets | 14550 | 14549 | 1 |
| Le Cénotaphe de Byakuren | 19134 | 19127 | 7 |
| 54.6 | 797 | 794 | 3 |
| 82.2 | 1030 | 1027 | 3 |
| 82.3 | 1305 | 1304 | 1 |
| 54.12.1G.8 | 1906 | 1905 | 1 |
| 15.11.1 | 632 | 632 | 0 |
| 82.1 | 1948 | 1948 | 0 |

La speedrun a pris deux lancements : 15 frames en 27 minutes (`--passes 3 --seed 1`), puis 4 en 33 minutes (`--passes 3 --seed 20`). Les 15 autres viennent du niveau 81, trouvées par un prototype du même programme. Un ordre connu du jeu rapide prend environ une minute, sauf le 54.12.1G.8 : 8 minutes. L'ordre 82.1, joué dans Ruffle seulement, en prend 11.

Les durées comprennent la validation par Ruffle. Plusieurs runs tournaient en même temps.

## Ce qui n'a pas marché

- Chercher à nouveau le niveau suivant depuis sa nouvelle entrée, pour revenir au run : aucun succès en 40 essais.
- Ruffle refuse parfois un raccourci : niveaux 83, 86 et 97.0 de la speedrun, niveau 100 de la speedrun avec objets, salle 3 du Cénotaphe. Le jeu rapide se trompe donc encore, loin des touches enregistrées. Chaque refus coûte un run entier dans Ruffle. Ces cas sont de bons exemples pour corriger le jeu rapide.

## Cinq machines pour la speedrun

Essai du 2 janvier 2027, à partir de la speedrun de 36336 frames. Chaque machine a 4 cœurs et sa graine, de 101 à 105, avec `--passes 3 --searches 14` : 39 millions de changements de touches par machine, en 15 à 29 minutes.

| Graine | Niveaux raccourcis | Frames gagnées dans le jeu rapide |
|---|---:|---:|
| 101 | 8 | 38 |
| 102 | 9 | 12 |
| 103 | 10 | 36 |
| 104 | 7 | 18 |
| 105 | 9 | 36 |
| Les cinq ensemble | 14 | 47 |

Ruffle accepte 43 de ces 47 frames : la speedrun passe à 36293. Il refuse la route la plus rapide du niveau 83, puis accepte celle d'une autre machine. Il refuse aussi celles des niveaux 97 et 97.0.

Cinq fois plus de calcul donne donc environ un quart de frames en plus que la meilleure machine seule. Les gains sont concentrés : 14 niveaux sur 95, et le niveau 83 fait plus de la moitié du total. Mieux choisir les niveaux semble plus utile que d'ajouter des machines. Ce n'est pas encore essayé.
