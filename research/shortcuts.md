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

Cinq fois plus de calcul donne donc environ un quart de frames en plus que la meilleure machine seule. Les gains sont concentrés : 14 niveaux sur 95, et le niveau 83 fait plus de la moitié du total. Mieux choisir les niveaux semble plus utile que d'ajouter des machines : voir la suite.

## Insister sur les niveaux prometteurs

### Où passe le temps

24 recherches de 10 000 changements dans chaque niveau, sur la speedrun de 36336 frames :

- Dans 55 niveaux sur 94, aucune sortie plus rapide. Ces niveaux prennent 59 % du temps.
- Presque tous les raccourcis viennent de niveaux où une sortie plus rapide passe à moins de deux tirages de dés de la bonne.
- Un raccourci trouvé en annonce d'autres. Le niveau 83 gagne 2 ou 3 frames à la fois, mais 28 au total.

La recherche fait maintenant un essai par niveau, puis insiste sur les sorties proches et sur les niveaux qui viennent de payer. Elle apprend après chaque tour de 64 recherches, au lieu d'attendre la fin d'une passe.

### À budget égal

12 recherches par niveau en moyenne, sur 2 cœurs. Frames gagnées dans le jeu rapide, sur la speedrun de 36336 frames :

| Graine | Même effort partout | Niveaux prometteurs |
|---|---:|---:|
| 201 | 2 | 32 |
| 202 | 6 | 21 |
| 203 | 34 | 31 |
| Total | 42 | 84 |

Le résultat dépend beaucoup de la graine : trois graines ne donnent qu'un ordre de grandeur. Les deux méthodes essaient le même nombre de changements. La nouvelle prend à peu près le même temps.

### Combien insister

6 recherches par niveau en moyenne, 4 graines (204 à 207), environ 4 minutes chacune sur 2 cœurs. Un niveau sans aucun signe a une promesse de 1 :

| Promesse d'une sortie proche | Promesse d'un raccourci récent | Frames gagnées en tout |
|---:|---:|---:|
| 10 | 0 | 90 |
| 3 | 10 | 84 |
| 10 | 10 | 108 |
| 30 | 10 | 105 |
| 10 | 40 | 141 |

Le programme garde 10 et 40. Insister sur ce qui vient de payer aide le plus. Le reste de l'écart peut venir du hasard.

### Sur la speedrun de 36293 frames

Deux graines, 301 et 302, avec `--searches 20` : 17 minutes de recherche sur 4 cœurs. Avec les raccourcis des essais précédents, le jeu rapide gagne 34 frames, sans compter les niveaux 97 et 97.0, déjà refusés par Ruffle.

Ruffle en accepte 24, dans les niveaux 40, 50, 56, 71, 75 et 83 : la speedrun passe à 36269. Il refuse la route la plus rapide du niveau 83, en 522 frames, mais accepte celle en 529. Il refuse aussi le raccourci du niveau 86.

### Pourquoi Ruffle refusait ces raccourcis

Chaque refus venait d'une règle que le jeu rapide ne connaissait pas. Le premier écart était presque toujours dans les dés, à la fin du niveau ou juste après la sortie.

- **Niveau 83** : deux fraises sortent de l'écran sur la même frame. Celle qui a le ballon peut encore choisir l'autre, donc elle relance les dés.
- **Niveau 86** : après la chute d'Igor, les torches du niveau quitté lancent encore des dés pendant 16 frames. La même règle explique les dés des niveaux 32, 33, 39 et 54.
- **Niveau 97** : le niveau continue pendant 24 frames après l'entrée d'Igor dans le portail. Igor y touche le gros cristal, qui lance 91 dés.
- **Niveau 97.0** : le portail attire Igor vers son milieu. Il garde cette vitesse et son orientation dans le niveau 99.

Une fois ces règles ajoutées, le jeu rapide écarte lui-même les raccourcis refusés. Il l'a aussi prédit pour un essai nouveau : sur la speedrun de 36269 frames, il gardait la route en 205 frames du niveau 64 et écartait celle en 386 du niveau 86. Ruffle a fait le même choix.

Deux nouvelles graines, 501 et 502, ont donné cinq raccourcis au jeu rapide corrigé. Ruffle en accepte quatre, dans les niveaux 33, 46, 53 et 97 : la speedrun passe de 36259 à 36251 frames. Il refuse celui en 387 frames du niveau 86, que le jeu rapide acceptait encore : les torches et le reflet du niveau quitté ont droit à une image de plus, la 17e. Une torche lance parfois un dé sur cette image. Le jeu rapide connaît maintenant cette règle et écarte ce raccourci.

Une variante du niveau 86 en 403 frames s'écartait encore à la frame 400, quand arrive la première lettre de CRYSTAL. Une lettre lance toujours trois dés, mais le vrai jeu n'en donnait pas : le niveau était déjà vide. Le niveau 86 commence sans ennemis, puis un script les amène. Le jeu rapide croyait donc qu'il pouvait encore donner des objets. Il connaît maintenant ces règles :

- **Lettre** : toutes les 400 frames, seulement si un ennemi est en vie. Une lettre manquée ne vient pas plus tard.
- **Objet à effet** : à la frame 320, si un ennemi est en vie ou si aucun n'est encore venu.

Sur 90 parties au hasard qui durent au moins 400 frames, dans les niveaux 62, 71, 83, 86 et 95, le jeu rapide lance maintenant les mêmes dés que Ruffle dans toutes. Avant, il se trompait dans 46, toutes au niveau 86.
