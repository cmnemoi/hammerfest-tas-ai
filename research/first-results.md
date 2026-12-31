# Premiers essais sur les routes enregistrées

Les [23 expériences](routes-x100.md) partent du commit 628203a. Les calculs ci-dessous utilisent la route incluse dans cette révision. Aucun nouveau temps de jeu validé. Les comptes de frames des deux premières sections ont été faits sans lancer le jeu ; seule la dernière section mesure des durées.

## Entrées du niveau suivant

```sh
python tas/route_pair.py 12 --dry-run
python tas/route_pair.py 16 --dry-run
```

On conserve le préfixe jusqu'à 40 frames de la fin puis on remplace la fin par une action tenue jusqu'à 20 frames après la sortie prévue. Treize actions, dont US et UD, plus la suite originale prolongée. On déduplique les inputs avant simulation.

| Premier niveau | Fins | Sans partage | Préfixe partagé | Ratio du premier passage |
|---|---:|---:|---:|---:|
| 12 | 483 | 156 975 | 29 245 | 5,37 |
| 16 | 481 | 177 489 | 29 169 | 6,08 |

Ces nombres comptent les frames demandées pour détecter les sorties, sans les sondes de transition, le second niveau, les communications ou la vérification finale. Une fin qui sort est rejouée depuis le checkpoint avec les touches relâchées dès la sortie. Les entrées au même descriptif sont regroupées et les colonnes d'Igor alternées. La graine de départ reste inchangée. Une entrée distincte peut ne donner aucune solution. Le classement n'est pas une preuve d'optimalité.

Sur une installation complète, depuis la racine avec l'environnement mise et les sous-modules préparés par mise run setup, lancer les commandes suivantes.

```sh
cargo build --manifest-path fast-game/Cargo.toml --release --bin find_routes
python tas/route_pair.py 12 --limit 1 > build/control-12.jsonl
python tas/route_pair.py 12 > build/pair-12.jsonl
python tas/route_pair.py 16 > build/pair-16.jsonl
```

Le contrôle limite la recherche à l'entrée d'origine, tout en exécutant la même génération de fins. Le budget de recherche total augmente avec le nombre d'entrées. Cette comparaison sert à détecter une opportunité, pas à attribuer un gain à budget égal. Le premier tour teste jusqu'à 50 entrées dont l'originale. Les cinq meilleures paires confirmées passent à trois rounds. Les refus figurent avec une durée nulle au sens JSON (null). Les références avec transitions valent 794 et 795 frames. Le programme conserve le meilleur temps, rejoue le préfixe complet et écrit seulement une amélioration dans build/pair-12-13.json ou build/pair-16-17.json. Il ne valide ni la suite ni le film libTAS. Vérifier la compatibilité des touches, les règles de la catégorie et le temps jusqu'au 19 avant toute adoption.

## Validation des sorties

Pour une route acceptée de F frames et W frames de transition, Chain demandait F + 120 + F + W frames. La branche demande F + 120 + W en conservant la sortie. Pour un succès par niveau de 10 à 19, cela fait 6 864 contre 4 362 frames. Le nombre de commandes et le temps réel restent à mesurer. Les tests de transition vérifient les sauvegardes, la friction de sortie, les dés d'entrée et les refus. La détection conserve la limite historique de 119 frames d'attente, la 120e devant montrer les ennemis.

## Reprise des mutations

```sh
python research/prefixes.py
python -m unittest discover -s research
PYTHONPATH=tas:simulator python -m unittest tas/test_transition.py tas/test_route_pair.py
```

Pour chaque route fixe, on énumère position, longueur de 1 à 12, suppression, insertion, répétition et remplacement par chacun des 14 choix. Chaque famille pèse un quart. L'ordre des touches est normalisé. Les nombres sont les longueurs moyennes de préfixe évitées, additionnées pour une mutation par niveau.

| Intervalle | 1 | 8 | 16 | 32 | 64 |
|---|---:|---:|---:|---:|---:|
| Frames évitables sur 2 502 | 1 420,24 | 1 390,26 | 1 355,18 | 1 285,50 | 1 153,74 |

Un pas de 16 récupère environ 95 % du potentiel de la sauvegarde à chaque frame avec environ seize fois moins d'états sur une longue trajectoire. Le calcul suppose les sauvegardes disponibles. Il ignore les reconstructions, la mort anticipée, les holds finaux, les changements de route acceptés et le coût mémoire. Il ne prédit donc pas une accélération de 54 %.

Rust reprend désormais chaque mutation au dernier checkpoint, tous les 16 frames, construit à la demande. Le suffixe est invalidé même à temps égal. L'option Cargo de l'essai a disparu.

Mesures du 31 décembre 2026 sur 4 cœurs, `find_routes NIVEAU 1 24`, première entrée du bench pour chaque niveau, trois répétitions alternées, médianes. Les durées couvrent toute la recherche, exploration comprise.

| Niveau | Sans checkpoints | Avec | Temps CPU sans | Avec |
|---|---:|---:|---:|---:|
| 12 | 21,56 s | 15,05 s | 77,5 s | 50,9 s |
| 13 | 16,56 s | 12,98 s | 62,2 s | 47,6 s |
| 16 | 24,94 s | 18,17 s | 90,6 s | 65,4 s |
| 17 | 15,33 s | 10,97 s | 55,3 s | 38,2 s |

La recherche demande 22 à 30 % de temps en moins, soit ×1,3 à ×1,4. Les 24 routes sont identiques octet par octet sur ces quatre niveaux, et sur la deuxième entrée des niveaux 10, 14 et 19. La mémoire maximale ne change pas (76 à 88 Mo). Le test différentiel de polish.rs compare les routes et les dés à une version sans checkpoints, pour trois graines et chaque budget de 1 à 100 essais.

## Profil et essai négatif sur les éclats

Profil de `find_routes` au niveau 13, avec checkpoints (`perf`, horloge CPU, 23 393 échantillons, temps propre).

| Poste | Part |
|---|---:|
| `Game::play` | 39,5 % |
| `particle::catch_up` (éclats de glace) | 26,1 % |
| Puissances des frottements | 7,6 % |
| Copies mémoire, toutes causes | 5,8 % |
| Allocations | environ 5 % |
| `Taste::frames_to_go` | 2,4 % |

L'historique des inputs par parents (expérience 1) ne peut donc gagner que quelques pour cent. Il passe après le reste.

Un éclat n'agit sur la partie que par le nombre d'éclats, quand l'écran en compte plus de 16. Trois façons de moins les suivre ont été essayées au niveau 13, contre 12,5 à 13,3 s pour le code actuel. La première donne les mêmes routes sur sept niveaux, les deux autres sur le niveau 13.

| Variante | Durée |
|---|---:|
| Calculer une fois la disparition de chaque éclat, partagée entre les copies | 16,2 s |
| N'avancer les éclats que lorsque l'écran est plein | 18,1 s |
| La même, avec une avance commune aux 14 suites au-delà de 8 éclats | 16,4 s |

Aucune n'est gardée. Le code actuel avance les éclats une fois avant les 14 suites, et ce partage vaut plus que les frames évitées. Les deux dernières durées viennent d'une seule exécution, mais l'écart dépasse largement la variation observée entre répétitions.

## Coût du vrai jeu

Mesures faites pendant qu'une autre recherche occupait la machine. Les écarts sont nets, mais les valeurs sont à refaire au calme.

Une entrée du niveau 13, un round de `find_routes`, puis la confirmation dans le vrai jeu. Même route de 273 frames et mêmes dés à l'arrivée avant et après.

| | Avant | Après |
|---|---:|---:|
| Recherche Rust | 15,4 s | 17,9 s |
| Vrai jeu | 46,0 s | 2,5 s |
| Total | 61,4 s | 20,4 s |

La recherche Rust n'a pas changé entre les deux colonnes : son écart vient de la charge de la machine. Quatre changements réduisent le coût du vrai jeu.

- Une route part en un seul ordre. Avant, chaque changement de touches copiait le jeu entier (125 Mo), toutes les 5 à 6 frames en moyenne.
- mimalloc remplace l'allocateur du système, qui prenait environ 30 % du temps. Une frame demande 10 à 30 % de temps en moins selon les répétitions.
- La recherche lit 14 valeurs par frame au lieu de 74.
- `Chain` s'arrête dès que le nombre de routes voulu fonctionne, au lieu d'en jouer toujours 12. Une route moins rapide dont la transition serait plus courte n'est donc plus vue. Sur la route actuelle, toutes les transitions à partir du niveau 10 durent 66 frames.

Le profil `dist` de Ruffle (LTO) demande 6 minutes de compilation pour un gain non établi : 458 à 739 ms pour 300 frames, contre 492 à 573 ms sans lui. Il n'est pas gardé.

## Temps pour atteindre une cible

`tas/time_to_target.py` divise le budget d'une recherche par la part des recherches qui atteignent la cible. La cible de chaque entrée est la médiane d'une série de référence. Les idées qui réduisent le nombre de simulations se comparent ainsi à celles qui accélèrent chaque simulation.

## Recherche guidée par les plans TOML : refusée

Le code est dans l'historique, commit 64e7d07, annulé juste après. Une part des explorations ajoutait à son estimation les frames que le plan prévoit encore, plus la marche jusqu'à la zone de l'étape suivante. Une étape faite autrement pouvait être sautée.

Bench de 0,5 s par recherche, 30 entrées, contre la recherche actuelle. Le hasard est la probabilité d'un tel écart sans effet réel.

| Variante | Graines | Changement médian | Hasard | Remarque |
|---|---|---:|---:|---|
| 30 % des explorations suivent le plan | 1 à 4 | 0 | 23 % | |
| 60 % | 1 à 4 | 0 | 59 % | |
| 100 % | 1 à 4 | +34 frames | 0,5 % | aucune route au niveau 13, contre 6 sur 12 |
| 100 %, étapes seules, sans la marche | 1 à 4 | 0 | 100 % | |
| 100 %, étapes seules, poids divisé par 4 | 1 à 4 | 0 | 69 % | 9 et 12 succès sur 12 aux niveaux 13 et 17, contre 6 et 9 |
| 100 %, marche seule, poids faible | 1 à 4 | +15,5 frames | 10 % | |
| 100 %, étapes et marche, poids faibles | 1 à 4 | +5 frames | 32 % | |
| Étapes seules, poids divisé par 4 | 5 à 12 | 0 | 61 % | 11 et 22 succès sur 24, contre 14 et 24 : l'avantage n'est pas confirmé |

Ce qui nuit est l'attraction vers les zones : Igor marche vers la suite du plan au lieu d'attaquer. Une explication possible est que les plans supposent un déroulement précis, alors que les ennemis dépendent des dés et de l'entrée. Les routes actuelles font d'ailleurs autrement environ la moitié des étapes, et battent leur plan aux niveaux 11, 12, 15, 16, 18 et 19.

Limites : le bench garde 5 parties par exploration au lieu de 200, et ses entrées ne sont pas celles de la route. Les proportions 30/50/20 avec des variantes de plan n'ont pas été essayées. Les étapes franchies pourraient encore servir de critère de diversité pour MAP-Elites, sans influencer le classement.

## MAP-Elites et Go-Explore : un filet de sécurité, pas des routes plus courtes

Diagnostic d'abord, sur 24 recherches de 0,5 s par niveau. Les recherches échouent parce que toute l'exploration meurt dans la même impasse, pas parce que le temps manque. Au niveau 16, 149 explorations sur 176 parties de l'entrée finissent ainsi.

**Archive (Go-Explore).** Pour chaque situation, on garde le chemin le plus court : ennemis restants, ennemis valides, bombes en vol, type de bombe et zone d'Igor de 4 × 5 cases. Une exploration peut repartir de là. Bench de 2 s par recherche sur les niveaux 12, 13, 16, 17 et 19.

| Variante | Graines | Changement médian | Hasard | Niveaux 12 et 16 : recherches avec une route |
|---|---|---:|---:|---:|
| Recherche actuelle | 1 à 4 | | | 17 sur 24 |
| Archive pour 50 % des explorations | 1 à 4 | -12,5 frames | 24 % | 22 sur 24 |
| Archive pour 80 % | 1 à 4 | +7 frames | 36 % | 22 sur 24 |
| Recherche actuelle | 5 à 12 | | | 33 sur 48 |
| Archive pour 50 % | 5 à 12 | +2 frames | 71 % | 41 sur 48 |
| Archive pour 50 %, seulement sans route connue | 5 à 12 | 0 | 100 % | **44 sur 48** |

Le gain sur les routes, vu sur les premières graines, n'est pas confirmé. La baisse des échecs l'est (test exact de Fisher, 0,5 % de hasard pour la dernière ligne). En 0,5 s par recherche, sur les dix niveaux, l'archive n'a pas d'effet mesurable : une recherche ne lance alors qu'une dizaine d'explorations.

La dernière variante est activée. Elle ne change rien dès que le premier tour trouve une route : `find_routes` rend les mêmes routes octet par octet aux niveaux 13 et 17, pour un temps équivalent. Elle ne peut donc rien gagner sur la route actuelle. Elle servira aux niveaux où le premier tour échoue, à condition de demander au moins deux tours.

**Variété dans une exploration (MAP-Elites).** Une situation ne garde qu'un quart environ des parties. Refusée sur les graines 1 à 4 : +3,5 frames pour la moitié des explorations et +12 pour toutes (59 % et 29 % de hasard), avec les niveaux 16 et 17 plus lents. Refusée aussi avec 200 parties, voir plus bas.

## Paires de niveaux : premiers gains

`route_pair.py` a tourné en entier sur les paires 12–13 et 16–17. Les durées comptent les transitions. Chaque meilleure paire a été rejouée depuis le menu dans le vrai jeu, avec le préfixe de la route actuelle. Les routes et les mesures brutes sont dans `research/pairs/`.

| Paire | Entrées distinctes | Essayées | Route actuelle | Entrée d'origine, un round | Meilleure paire | Gain |
|---|---:|---:|---:|---:|---:|---:|
| 12–13 | 15 | 15 | 675 | 678 | 660 (273 + 255) | 15 |
| 16–17 | 54 | 50 | 762 | 761 | 707 (350 + 225) | 55 |

Dans les deux cas, le premier niveau dure autant qu'avant. Tout le gain vient du second, abordé par une autre entrée. Sur la paire 16–17, 5 essais sur 55 n'ont donné aucune route valable. La comparaison n'est pas à budget égal : la recherche a essayé 15 et 50 entrées au lieu d'une.

Aucune des deux n'est dans `tas/route.json`. Chacune change l'entrée du niveau suivant, donc la suite est à rechercher : 18 et 19 après la paire 16–17, 14 à 19 après la paire 12–13. Les deux gains ne s'additionnent pas tels quels.

## Le petit bench juge-t-il comme la vraie recherche ?

`bench_search` accepte maintenant le nombre de parties gardées par exploration. Quatre idées déjà jugées avec 5 parties ont été rejugées avec 200 parties et 20 s par recherche, sur les niveaux 12, 13, 16, 17 et 19, graines 1 à 3.

| Idée | Changement médian | Hasard | Remarque |
|---|---:|---:|---|
| Sans anticipation | +25 frames | 1,6 % | une seule route sur 9 recherches au niveau 16 |
| Plan suivi de près | +4 frames | 88 % | 6 routes sur 9 au niveau 16 |
| Variété | -2 frames | 2 % | acceptée à ce stade |
| Étapes du plan seules, poids divisé par 4 | -2 frames | 65 % | |

La variété a été reprise sur les dix niveaux avec les graines 4 à 7, soit 60 recherches de chaque côté : 0 frame et 100 % de hasard. Elle est donc refusée. Le 2 % venait sans doute de la chance, puisque quatre idées étaient testées à la fois.

Au bout du compte, les quatre verdicts sont les mêmes qu'avec 5 parties. Le petit bench reste donc le premier filtre. Il exagère toutefois les pertes : suivre le plan de près coûtait 34 frames avec 5 parties.

Deux règles pour la suite :

- une idée acceptée doit l'être aussi sur des graines neuves ;
- la médiane d'un niveau bouge beaucoup d'une série de graines à l'autre (360 puis 576 frames au niveau 16, sans rien changer). Seules les recherches lancées avec les mêmes graines se comparent.

## Actions selon l'état : ne plus essayer les touches inutiles

La recherche essaie 14 combinaisons de touches à chaque choix. Mesure sur 147 000 essais : 45 % donnent la même partie qu'une autre combinaison, à l'état des touches près (53 % en l'air, 30 % au sol). Ils coûtent leur simulation et prennent la place de parties différentes.

Un essai est maintenant sauté quand il ne peut rien changer :

- `S` ou `D` restés enfoncés depuis le choix précédent ;
- `D` sans bombe à portée qui puisse être relancée ;
- `S` sans bombe à relancer ni nouvelle bombe à poser ;
- toute touche tant qu'Igor est au-dessus de l'écran ;
- `U` en l'air, comme avant.

Les essais sautés ont été simulés quand même pour contrôle : 98 368 sur 98 368 donnent la même partie. Il reste moins de 2 % de doublons.

| Bench | Graines | Changement médian | Hasard | Remarque |
|---|---|---:|---:|---|
| 5 parties, 0,5 s | 1 à 4 | -12 frames | 0,5 % | |
| 5 parties, 0,5 s | 5 à 12 | -17 frames | moins de 0,1 % | niveaux 12, 13 et 16 : 47 routes sur 72 recherches, contre 29 |
| 200 parties, 20 s | 8 à 11 | -3 frames | 3,6 % | niveau 12 moins bon de 22 frames en médiane |

Avec 200 parties, le temps pour atteindre la route médiane ne change pas de façon mesurable, mais cette mesure est grossière : elle avance par recherches de 20 s.

Coût d'un tour de `find_routes`, une entrée par niveau : 131 s de calcul contre 172 s aux niveaux 12, 13, 16 et 17, soit 24 % de moins. Les routes d'un seul tour sont tantôt meilleures, tantôt moins bonnes, ce qu'une seule graine ne permet pas de juger.

Après la fusion avec les niveaux 20 à 39 et leurs nouveaux ennemis, le même contrôle porte sur 191 809 essais sautés aux niveaux 10 à 39 : tous donnent la même partie. Sur ces 30 niveaux, avec 5 parties, 2 s par recherche et les graines 1 à 4, le changement médian est de -23 frames (moins de 0,1 % de hasard).

## Choix qui durent jusqu'à un événement : refusés

Une touche est tenue jusqu'à ce que quelque chose change, au lieu de 3 à 8 frames fixes : Igor quitte le sol ou s'y pose, une bombe arrive à portée ou s'en éloigne, il change de bombes, il peut de nouveau obéir, ou un ennemi change d'état. Comme les durées varient, les parties sont comparées par fenêtre de temps, avec les frames déjà jouées dans leur estimation.

Bench de 2 s par recherche avec 5 parties, une entrée pour chacun des niveaux 10 à 39, graines 1 à 4.

| Variante | Changement médian | Hasard | Recherches sans route, sur 120 |
|---|---:|---:|---:|
| Recherche actuelle | | | 6 |
| Nouvelle boucle, sans événement | 0 | 67 % | 4 |
| Au moins 3 frames, au plus la durée actuelle | +2 | 65 % | 3 |
| Au moins 3 frames, au plus 2 fois la durée actuelle | -2 | 52 % | 4, dont toutes celles du niveau 16 |
| Au moins 3 frames, au plus 3 fois | +0,5 | 93 % | 1 |
| Comme la troisième, en s'arrêtant aussi pour un événement des 3 premières frames | -1 | 52 % | 3 |
| La même, au moins 2 frames | -1 | 65 % | 2 |
| La même, au moins 3 frames, pour la moitié des explorations | 0 | 93 % | 1 |

Aucune variante ne change les routes de façon mesurable. Le nombre d'échecs baisse un peu, mais il est trop faible au départ pour conclure. Le code n'est pas gardé. Aucun essai avec 200 parties n'a été fait.

## `Game` sans allocations : 27 à 37 % de calcul en moins, mêmes routes

Mesure à effort fixe : une exploration de 40 parties, 4 fois, avec la même graine. Les deux versions jouent à tour de rôle sur le même cœur, et chaque temps est comparé à ceux de la référence juste avant et juste après. Sans cette précaution, la même version varie de 20 % d'un moment à l'autre sur cette machine.

| Changement | Temps | Remarque |
|---|---:|---|
| mimalloc, touches partagées entre les parties, tri des places au lieu des parties, foresight repris au dernier point de reprise quand Igor meurt | -16 % | mesurés ensemble, au niveau 26 |
| Distance calculée seulement si les deux axes sont assez proches | -3 % | au niveau 26 |
| Chute des éclats calculée une fois pour toutes les parties qui la partagent | -10 % | au niveau 26 |
| **Total, niveaux 13, 37 et 45** | **-27 %, -28 %, -37 %** | |

Seul le nombre d'éclats change la partie, et seulement quand l'écran déborde. Entre 94 et 98 % de leurs mouvements étaient calculés plusieurs fois.

Les routes de `find_routes` sont identiques à l'octet près aux niveaux 13, 17, 22, 26, 31, 37, 45 et 55. Réduire la taille d'un ennemi (ses habitudes en référence) ne change pas le temps : pas gardé.

Ces chiffres ne concernent que l'exploration. Pour la commande `find_routes` entière, polissage compris, le gain est plus petit : 182 s de calcul contre 232 s pour `main`, soit 21 % de moins, en un passage sur les niveaux 13, 17, 26, 37, 45, 52, 55 et 59.

Après la fusion avec les règles de Tuberculoz, des touches au hasard donnent les mêmes images que `main` : 2,5 millions d'images sur 103 niveaux, dont 600 000 contre Tuberculoz. La mort de Tuberculoz n'est jamais arrivée pendant ce contrôle, mais `find_routes` le bat avec les mêmes trois routes de 2 255 frames dans les deux versions. Contre lui, le gain n'est que de 4 % (203 s de calcul contre 211 s, en un passage).

## Trouver la case d'une position : 19 % de calcul en moins

Le profil par ligne montre que 28 % du temps passait à convertir une position en case, jusqu'à 8 fois par pas. Même mesure que ci-dessus, au niveau 26, routes identiques dans tous les cas.

| Essai | Temps | Décision |
|---|---:|---|
| `f64::floor` au lieu d'un arrondi à la main | -9 à -11 % | gardé |
| Cases calculées une fois par pas | -8 % | gardé |
| **Les deux ensemble** | **-19 %** | |
| Multiplication vérifiée au lieu de la division | +7 % | refusé |
| Conversion sans contrôle, en code `unsafe` | -5 % | refusé : trop peu pour du code `unsafe` |
| Trois divisions regroupées | +1 % | refusé : le compilateur n'en fait pas une seule instruction |
| Une seule division pour compter les pas | aucun gain | refusé |

La recherche n'occupe que 3,4 à 3,8 cœurs sur 4. Donner à chaque cœur la tâche suivante dès qu'il est libre ne change pas la durée (+0,4 % sur 4 niveaux) : pas gardé.

Durée réelle de `find_routes` sur 4 cœurs, niveaux 13, 26, 37, 45, 55 et 59, en un passage : 36,5 s contre 55,5 s pour `main` avant ces travaux, soit 34 % de moins, avec les mêmes routes. Cette mesure a été faite avec la file commune, qui n'y change rien.

## Foresight partagé et adaptatif : refusé

Le foresight joue environ 60 % des frames de l'exploration. Dans plus de 75 % des cas, Igor est en l'air pendant qu'une bombe brûle.

Bench de 0,5 s par recherche avec 5 parties, une entrée pour chacun des niveaux 10 à 59, graines 1 à 4.

| Variante | Changement médian | Hasard | Recherches sans route, sur 200 | Niveaux perdus |
|---|---:|---:|---:|---|
| Recherche actuelle | | | 28 | |
| Témoin, mêmes réglages | 0 | 4,7 % | 29 | |
| En l'air, arrêt dès que les bombes ont explosé | +24 | 0,1 % | 38 | 53 |
| En l'air, arrêt 15 frames après | +19 | 0,1 % | 36 | 53 |
| 45 frames au lieu de 57 | +5,5 | 22 % | 38 | 16, 53 |
| Tous les 3 choix au lieu de 2 | +4 | 32 % | 32 | 53 |
| 1,5 partie examinée par partie gardée, au lieu de 2 | 0 | 88 % | 36 | 21, 53, 58 |

Le témoin a 4,7 % de hasard sans aucune différence de code : un résultat juste sous le seuil de 5 % doit donc être confirmé. Des futurs arrêtés à des moments différents se comparent sans doute mal entre eux, ce qui expliquerait les deux pires variantes ; ce n'est pas vérifié.

### Parties jumelles

Avec 40 parties, 7 à 28 % des parties gardées sont exactement dans le même état qu'une autre, atteint par d'autres touches. N'en garder qu'une ne perd aucune possibilité, mais ne rend pas les routes plus courtes :

| Bench | Changement médian | Hasard | Recherches sans route |
|---|---:|---:|---:|
| 5 parties, 0,5 s, niveaux 10 à 59, graines 1 à 4 | 0 | 71 % | 25 sur 200, contre 28 |
| 200 parties, 20 s, niveaux 10 à 19, graines 1 et 2 | 0 | 89 % | 0 sur 60, contre 0 |

Le code n'est pas gardé.

## Plusieurs entrées par niveau : mieux sur les niveaux longs

La chaîne peut finir un niveau autrement pour entrer dans le suivant à d'autres endroits, puis chercher depuis chaque entrée (`--other-entrances`). Totaux en frames, transitions comprises, en un seul passage sur 4 cœurs :

| Entrées × tours | Niveaux 20 à 29 | Durée | Niveaux 60 à 67 | Durée | Niveaux 60 à 69 | Durée |
|---|---:|---:|---:|---:|---:|---:|
| 10 × 1 | 2 992 | 952 s | 3 268 | 2 057 s | 4 008 | 2 488 s |
| 1 × 45 | 2 995 | 633 s | 3 366 | 1 092 s | 4 173 | 1 311 s |
| 4 × 14 | 3 025 | 932 s | **3 158** | 1 499 s | **3 925** | 1 860 s |
| 1 × 68 (20 à 29) ou 1 × 85 (60 à 69) | 2 994 | 734 s | 3 271 | 1 849 s | arrêté | |

La route de `main` fait 3 171 frames sur les niveaux 20 à 29, et 4 470 sur les niveaux 60 à 69 : tous les essais terminés font mieux.

- **Niveaux longs :** 4 entrées gagnent 113 frames sur une seule entrée cherchée plus longtemps, en moins de temps.
- **Niveaux courts :** 4 entrées perdent 31 frames, en plus de temps.
- **10 entrées :** un seul tour ne suffit pas à rentabiliser le polissage, refait pour chaque entrée.

C'est un seul passage par réglage : ces écarts ne sont pas séparés du hasard.

### Une balle qui frôle Igor

L'essai 1 × 85 s'est arrêté au niveau 68 : le vrai jeu a refusé les 12 routes essayées. Dans les deux qui ont été rejouées image par image, Igor meurt à la frame 151, très probablement touché par la balle d'une fraise. Le jeu rapide la fait passer à 0,1 pixel de lui, car il lui donnait alors une taille fixe, alors que dans le vrai jeu elle change avec son image. Les 12 routes se ressemblaient trop pour qu'une seule échappe à l'erreur.

La règle est corrigée depuis : `tas/measure_igor.py` mesure Igor dans le vrai jeu, et `fast-game/src/igor/look.rs` rejoue ses animations. Sur 100 parties au hasard, 19 images sur 36 745 n'ont pas encore la bonne taille : une chute recommencée au niveau 85 et un coup de pied dans une bombe au niveau 33. La cause de ces deux cas n'est pas connue.
