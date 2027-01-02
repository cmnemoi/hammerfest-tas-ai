# Quatre pistes pour une recherche cent fois plus rapide

Étude du 2 janvier 2027, sur 4 cœurs Xeon à 2,3 GHz, sans GPU. Le but est de trouver vite une bonne route pour un objectif nouveau, sans TAS de départ.

La répartition du temps entre petites et grandes explorations n'est pas traitée ici : [une autre étude](first-results.md) l'a mesurée et ajoutée à la recherche. Sauf indication contraire, les mesures ci-dessous datent d'avant ce changement.

## Protocole

- 30 niveaux de la speedrun, du 11 au 99, un sur trois.
- Une recherche par niveau et par graine, chacune sur un seul cœur.
- La qualité est la durée de notre route divisée par celle de la route trouvée. Elle vaut 0 sans route, et 1 à égalité.
- Le témoin répartit son temps à égalité entre des explorations de 3, 12, 50 et 200 parties.

Trois répétitions du témoin donnent de 0,75 à 0,76 après 8 s. Deux paires de graines donnent 0,76 et 0,73. Un écart de moins de 0,03 ne prouve donc rien.

## Ce que rapporte plus de calcul

Qualité moyenne sur 4 graines, quand des recherches indépendantes partagent leur meilleure route :

| Temps | 1 cœur | 2 cœurs | 4 cœurs |
|---|---:|---:|---:|
| 0,5 s | 0,46 | 0,52 | 0,59 |
| 1 s | 0,53 | 0,60 | 0,66 |
| 2 s | 0,60 | 0,66 | 0,72 |
| 4 s | 0,67 | 0,73 | 0,78 |
| 8 s | 0,75 | 0,80 | 0,85 |

Doubler les cœurs rapporte autant que doubler le temps, soit 0,06 environ. Jusqu'à 4 cœurs, le calcul parallèle n'est donc pas perdu. Au-delà, rien n'est mesuré.

64 fois plus de calcul fait passer de 0,46 à 0,85. Une machine plus rapide aide, mais ne remplace pas de meilleures idées.

## Ordre appris : pas de gain

Un modèle a appris, sur 60 autres niveaux, à reconnaître les parties qui mènent à la meilleure sortie, à partir de 45 mesures.

Hors de la recherche, il semblait utile. La bonne partie est 12e sur 200 en médiane avec l'estimation actuelle, et 6e avec les deux ensemble.

Dans la recherche, chaque partie a donc reçu la somme de ses deux rangs. Cela ne rapporte rien :

| Ordre | Graines 1 et 2, 8 s | Graines 3 et 4, 8 s |
|---|---:|---:|
| Actuel | 0,76 | 0,73 |
| Les deux ensemble, dans toutes les explorations | 0,72 | 0,76 |
| Les deux ensemble, dans une exploration sur deux | 0,72 | |

Le modèle n'a vu que des parties gardées par l'estimation actuelle. Une recherche complète ne perd pas la bonne partie en médiane, mais à son pire moment : elle y est 134e, et encore 97e avec les deux ordres ensemble.

L'autre étude a essayé un modèle appris seul : il classe les parties aussi bien que l'estimation actuelle, pas mieux.

Mettre du hasard dans l'ordre ne rapporte rien non plus : 0,76 et 0,73 avec un peu de hasard, 0,74 avec beaucoup.

## SIMD : au mieux 3 à 6 fois

Le SIMD joue plusieurs parties à la fois, si elles exécutent le même code. Le compilateur a compté les passages dans chaque bloc de code :

| Parties jouées ensemble | Voies utiles |
|---|---:|
| 14 suites d'une même partie | 92 % |
| 16 parties d'une même exploration | 85 % |
| 16 parties qui regardent 57 frames plus loin | 82 % |
| 16 parties de niveaux différents | 61 % |

Les parties d'un même niveau divergent peu. Avec des nombres de 64 bits, le plafond est donc de 3,3 fois en AVX2 (4 voies) et de 6,6 fois en AVX-512 (8 voies). C'est un plafond : il suppose un ordre parfait des blocs et ignore les accès mémoire dispersés. Le gain réel n'est pas mesuré.

Le prix est une seconde version du jeu, qui doit garder les arrondis de Flash.

## GPU : pas maintenant

Aucun GPU n'est disponible ici. Ces chiffres ne sont donc pas des mesures de notre jeu sur GPU.

- Notre jeu joue une frame en 0,9 µs, soit 1,1 million de frames par seconde et par cœur. Une partie pèse 1 472 octets.
- [CuLE](https://arxiv.org/abs/1907.08467) joue des jeux Atari sur GPU. Il atteint de 41 000 à 155 000 frames par seconde, contre 18 000 au plus pour OpenAI Gym sur CPU. Cela fait de 2 à 9 fois plus.
- CuLE ne dépasse le CPU qu'au-delà de 128 parties. La divergence lui coûte jusqu'à 30 %.

Un gain de 100 fois n'est donc pas attesté pour ce type de jeu. Il faudrait réécrire tout le jeu rapide pour le savoir.

## Petits objectifs sans route : ça marche, mais rien ne s'en sert

La branche `recherche/objectifs-sans-route` cherche des objectifs composables : atteindre une case, geler des ennemis, ouvrir un portail, sortir. Ce prototype a été mesuré et corrigé, puis retiré : ces objectifs sont trop petits. Aucune recherche de speedrun, d'ordre ou de niveau difficile ne s'en sert. Le code corrigé est resté hors de `main`, sur la branche `claude/kind-ramanujan-xxkizy` (commit `ba7a6ac`).

### Commencer étroit

Mesure du prototype sur 60 cases prises sur nos routes, donc atteignables. La recherche s'arrête quand elle fait aussi bien que notre route, et joue 4 graines sur 4 cœurs :

| Parties gardées | Cases atteintes | Aussi vite que notre route | Temps médian | Temps total |
|---|---:|---:|---:|---:|
| 4, 16, 64 | 59 sur 60 | 55 sur 60 | 27 ms | 2,6 s |
| 200 | 59 sur 60 | 54 sur 60 | 121 ms | 9,6 s |

Commencer étroit va environ 4 fois plus vite, sans rien perdre. Nos routes ne cherchaient pas à passer par ces cases au plus tôt : faire mieux qu'elles n'a rien d'un record.

### Pourquoi le prototype échouait

- **`portal`** ne trouvait jamais rien. Il ne calculait le chemin vers le portail que si Igor voulait sortir par là. Et au niveau 74, le portail s'ouvre après le dernier ennemi, pas près d'une case.
- **`freeze`** ne comptait que l'ennemi le plus proche. Il ne voyait pas une bombe posée avant son explosion, donc rien ne la distinguait d'une bombe inutile. Il ignorait aussi que les bombes bleues et noires ne gèlent pas.

L'estimation compte maintenant tous les ennemis à geler. Elle regarde 57 frames plus loin, et cherche le rayon qui rend les bonnes bombes.

### Avant et après

Nos routes gèlent deux ennemis à la fois dans 21 des 30 niveaux, puis sortent : `freeze:2 exit` y est donc possible. Le niveau 59 n'a aucun ennemi. Pour les 8 autres, rien n'est prouvé. Parties gardées : 4, 16 puis 64, avec 4 graines et 1 000 frames au plus.

| Objectif | Prototype | Estimation corrigée |
|---|---:|---:|
| `freeze:2`, graines 1 à 4 | 19 sur 21 | 21 sur 21 |
| `freeze:2`, graines 11 à 14 | 19 sur 21 | 21 sur 21 |
| `freeze:2 exit`, graines 1 à 4 | 14 sur 21 | 20 sur 21 |
| `freeze:2 exit`, graines 11 à 14 | 13 sur 21 | 16 sur 21 |
| `visit` | 59 sur 60 | 60 sur 60 |
| `portal` | 0 sur 2 | 2 sur 2 |

Les routes sont aussi le plus souvent plus courtes, par exemple 272 frames au lieu de 384 au niveau 11.

### Touches tenues plus longtemps, moitié des choix

La nouvelle recherche de routes tient les touches de 6 à 16 frames au lieu de 3 à 8, et essaie chaque choix une fois sur deux. Ces deux idées aident aussi ici. Mesure de `freeze:2 exit` sur 4 groupes de 4 graines, dont deux neufs :

| | Routes trouvées | Temps, 30 niveaux, 4 groupes |
|---|---:|---:|
| Avant | 72 sur 84 | 141 s |
| Avec les deux idées | 78 sur 84 | 80 s |

`freeze:2`, `visit` et `portal` réussissent toujours partout.

Les 6 échecs sont aux niveaux 47 et 92. C'est la sortie qui bloque : `exit` seul y échouait déjà avec le prototype.

Aucune de ces routes n'a été jouée dans le vrai jeu.

## Objectifs macro : niveaux difficiles et ordres

### Finir un niveau difficile

`finish_level` tue les fruits un par un. Mesure sur La Grotte des Héros, en partant de zéro, sur un seul cœur, sans ruse. Le niveau 10 n'est pas compté : Igor ne fait qu'y tomber. Graines neuves, 120 s au plus par niveau :

| | Graine 10 | Graine 11 | Temps total, 2 graines |
|---|---:|---:|---:|
| Avant | 7 sur 20 | 7 sur 20 | 3 997 s |
| Après | 13 sur 20 | 12 sur 20 | 3 049 s |

Les niveaux finis avant et après le sont environ 2 fois plus vite. Trois changements :

- **Détours plus directs.** Aller chercher des bombes prenait plus de la moitié du temps. Viser plus droit vers le rayon trouve un chemin souvent dix fois plus tôt.
- **Petites explorations.** 96 explorations de 2 à 64 parties par étape, au lieu de 24 explorations de 80 parties.
- **Touches tenues de 2 à 16 frames, un choix sur deux.** Avec 6 frames au moins, comme pour les routes, le niveau 9 n'était plus jamais trouvé. Il l'est maintenant avec une graine sur deux, et avant il l'était toujours.

Les premières routes sont un peu plus longues qu'avant, car la recherche s'arrête plus tôt. Les niveaux 12, 15, 16, 17, 18 et 20 résistent toujours en 120 s.

Essayé sans gain net : borner la taille des détours, ou les faire seulement après un échec.

### Faire un ordre

Cette recherche n'a pas d'explorations : elle change des touches au hasard, avec une stratégie écrite pour chaque ordre. Rien n'a été gardé :

| Idée | Résultat |
|---|---|
| Partager les sauvegardes de parties au lieu de les copier | Aucun gain |
| 64 recherches par tour au lieu de 16 | 19 à 72 % de calcul en plus par seconde, mais l'ordre 82.2 sort avec 1 graine sur 4 au lieu de 3, à calcul égal |
| Recherches plus courtes ou plus longues | Trop peu d'essais pour conclure |
| Garder 16 recherches en cours sans attendre la plus longue | Simulé : 1,3 fois plus de calcul, trop peu pour le code en plus |

Une de ces mesures a quand même trouvé l'ordre 82.2 en 746 frames au lieu de 1027, avec 64 recherches par tour et la graine 2. C'est un coup de chance, pas une preuve pour ce réglage.

Le hasard domine : d'une graine à l'autre, le même ordre sort en 37 s, en 450 s ou jamais. Pour mesurer un petit gain, il faudrait des dizaines de graines.

### Faire un ordre sans stratégie écrite pour lui

Essai d'une recherche générale, `any_order.rs`, qui remplace les stratégies. Elle reçoit la liste des morts et les règles du jeu. Elle trouve les trous, les murs et les bombes elle-même, à partir de la carte. Elle change des touches au hasard, puis garde les meilleurs débuts. Si un début a presque marché, elle revient 40 à 240 frames en arrière et refait la suite.

Le test : les quatre ordres connus, sans leur stratégie, avec des graines neuves.

| Ordre | Temps par essai | Retrouvé | Meilleure route | Record |
|---|---|---:|---:|---:|
| 15.11.1 | 12 min, 4 cœurs | 2 sur 2 | 635 | 632 |
| 82.2 | 10 min, 1 cœur | 2 sur 4 | 1080 | 744 |
| 54.6 | 10 min, 1 cœur | 2 sur 4 | 900 | 794 |
| 54.12.1G.8 | 20 min, 4 cœurs | 0 sur 1 | 8 morts sur 18 | 1905 |

Les stratégies restent plus sûres, à calcul égal : 3 graines sur 4 pour le 82.2, et 4 sur 4 pour le 54.6. Le vrai jeu confirme la meilleure route de chacun des trois ordres retrouvés.

Ces règles ont été mises au point sur ces quatre ordres. Le tableau ne dit donc pas ce qu'elles valent sur un autre : voir plus bas.

Essayé sans gain net :

| Idée | Résultat |
|---|---|
| Ne rien attendre de ce qui est sous la plateforme la plus basse | 54.12.1G.8 : 8 et 4 morts sur 18, avec deux graines |
| Jeter les parties où l'ordre se casse tout seul en 25 frames | 54.12.1G.8 : 4 et 8 morts sur 18. 82.2 : 1 graine sur 4. 54.6 : 2 sur 4 |

#### Des ordres jamais étudiés

Le vrai test : sept autres ordres de la contrée, que le jeu rapide sait jouer et pour lesquels rien n'a été réglé. Deux graines par ordre, 10 minutes par essai, sur un seul cœur. Chaque entrée vient du vrai jeu, et chaque route trouvée y a été rejouée depuis le menu.

| Ordre | Trouvé dans le jeu rapide | Confirmé par le vrai jeu | Meilleure route confirmée |
|---|---:|---:|---:|
| 2.3 | 2 sur 2 | 2 | 500 |
| 2.6 | 2 sur 2 | 1 | 707 |
| 23.3 | 2 sur 2 | 1 | 784 |
| 54.5 | 2 sur 2 | 2 | 1023 |
| 0.0.0.0.3 | 1 sur 2 | 1 | 1400 |
| 15.11.0 | 0 sur 2 | | |
| 86.0 | 0 sur 2 | | |

Cinq ordres nouveaux sont donc faits sans qu'une stratégie ait été écrite. Leurs routes sont dans `research/new-orders/`, au format de celles de `tas/`.

Le 15.11.0 et le 86.0 sont sortis 2 fois sur 2 dans le jeu rapide depuis une entrée approximative. Ils sont donc faisables pour cette recherche, mais pas encore depuis leur vraie entrée.

Deux routes sont refusées par le vrai jeu : une du 2.6, où Igor ne prend pas le cristal, et une du 23.3, où l'ordre se casse à la frame 642. Le jeu rapide se trompe donc encore sur un détail de ces niveaux.

Les sept autres ordres de la contrée ne sont pas essayés. Quatre ont de l'obscurité et trois un autre script, que le jeu rapide ne connaît pas encore.

## Ce qu'il faut en retenir

1. Aucune piste seule ne donne 100 fois.
2. Les petits objectifs sans route fonctionnent, mais ne valent pas leur complexité tant que rien ne s'en sert.
3. Pour finir un niveau difficile, les idées de la recherche de routes marchent aussi : presque deux fois plus de niveaux finis dans le même temps.
4. Une recherche générale fait des ordres nouveaux sans stratégie : cinq sur sept, confirmés par le vrai jeu.
5. Le SIMD ne vaut le coup que si la recherche n'a plus de meilleure idée à essayer.
6. L'ordre appris et le GPU sont à laisser de côté. Pour reprendre l'ordre appris, il faut d'abord l'entraîner sur des parties que l'estimation actuelle rejette.
