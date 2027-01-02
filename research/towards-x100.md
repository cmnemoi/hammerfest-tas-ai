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

La branche `recherche/objectifs-sans-route` cherche des objectifs composables : atteindre une case, geler des ennemis, ouvrir un portail, sortir. Ce prototype a été mesuré et corrigé, puis retiré : ces objectifs sont trop petits. Aucune recherche de speedrun, d'ordre ou de niveau difficile ne s'en sert. Le code corrigé est dans le commit `ba7a6ac`.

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

## Ce qu'il faut en retenir

1. Aucune piste seule ne donne 100 fois.
2. Les petits objectifs sans route fonctionnent, mais ne valent pas leur complexité tant que rien ne s'en sert.
3. Le SIMD ne vaut le coup que si la recherche n'a plus de meilleure idée à essayer.
4. L'ordre appris et le GPU sont à laisser de côté. Pour reprendre l'ordre appris, il faut d'abord l'entraîner sur des parties que l'estimation actuelle rejette.
