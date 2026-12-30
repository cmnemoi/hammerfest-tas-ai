# Règles et techniques, niveaux 10 à 19

Références : `fichier:ligne` dans le code source original du jeu (`class/hammer`). « Mesuré » = lu dans Ruffle avec le vrai jeu.

## Temps
- 1 s de jeu = 32 cycles (Data.mt:17). Mesuré : `Timer.tmod` = 0,801, donc 1 image = 0,8 cycle et 40 images = 1 s. Images = cycles x 1,25.
- La vidéo du record tourne à environ 39 images de jeu par seconde. À jeu égal, un TAS à 40 i/s gagne donc déjà ~2,5 %.
- **Les planches sont en retard sur leur étiquette** : l'image montre l'instant étiquette + 0,17 s (vérifié sur 11, 14 et 18 par comparaison avec la vidéo). Les fiches utilisent les instants corrigés.
- **Entre deux niveaux, l'incompressible est 2,80 s, pas 1,5 s** (mesuré, 10 -> 11) : 67 images entre la sortie et le niveau vivant (17 d'analyse de carte, MAX_ITERATION Data.mt:194 ; 50 de défilement, ViewManager.mt:241-255), puis 45 images de chute depuis y=-200 (GameMode.mt:759). Les touches sont ignorées tant que `cy < 0` (Player.mt:1375-1387).
- Les ennemis marchent déjà pendant ces 45 images.
- Igor entre à la **colonne où il est sorti** du niveau précédent (GameMode.mt:755-759). Le `@` des cartes n'est que le point de réapparition. Exception : arrivée par warp (niveau 10), x = 70, bouclier 6,5 s (GameMode.mt:676-690).

## Igor
- Vitesse : 4,3 x 1,6 (Cauchemar + Tornade, Player.mt:165-172) = 6,88 px/cycle, soit 5,5 px/image, 11 cases/s, au sol comme en l'air.
- Saut -18,7 (Data.mt:304) : hauteur 67 px (3,3 cases), 0,78 s au total. Chute libre maximale ~11 cases/s (fallFactor 1,1, Player.mt:86).
- Poser une bombe en l'air relance Igor à dy = -7 (Player.mt:889-899) : +14 px, retour à la même hauteur en 0,35 s. Sert à planer, franchir un trou, retarder sa sortie. Refusé si 2 bombes sont déjà en vol (mesuré : maxBombs = 2).
- **Une bombe classique ne propulse PAS Igor.** Le code ne le pousse qu'avec « Explosifs instables » (PlayerBomb.mt:118-131), mesuré inactif. La seule poussée vient de la bombe rouge (Red.mt:76-111) ou du petit saut de pose. Cela contredit la consigne reçue.
- Sortie : franchir y = 550 (Data.mt:264, Player.mt:1128-1145) au moins 1 image après la dernière mort. À la même image, Igor meurt (mesuré).
- **Frame de sortie = max(dernière mort + 1, arrivée d'Igor).** Rien d'autre ne compte.

## Bombes
| Type | Mèche | Images | Effet |
|---|---|---|---|
| classique | 45 | 57 (1,42 s) | gèle 5 s, puissance 30 (Classic.mt:9-50) |
| bleue | 45 | 57 | assomme et fait traverser le sol sous l'ennemi (Blue.mt:44-51) |
| verte | 200 | 250 | explose au contact d'un ennemi, ou en touchant le sol après un coup ou une pose en l'air (PlayerBomb.mt:41-59, Green.mt:13) |
| rouge | 38 | 48 | gèle, forte poussée vers le haut (Red.mt:11-56) |
| noire | 100 | 125 | tue (Black.mt:8-49) |

- Rayon 60 px = 3 cases (Bomb.mt:23), **à travers les murs et les sols**. Bombe posée au sol : n'atteint pas les ennemis plus d'une case plus bas (GameMode.mt:1336-1346).
- Poussée : dx = cos(angle) x 30 x (1 - distance/60) ; petit saut de 5 si l'ennemi est au sol (Physics.mt:98-121). Près et à côté = fort. Juste au-dessus = presque rien.
- Pose en l'air : la bombe part à 3,5 px/cycle dans le sens du regard et monte un peu (Player.mt:862-990). Elle avance d'environ 50 px puis tombe à ~10 cases/s. **Lâchée à l'arrivée, elle descend jusqu'à ~14 cases avant d'exploser.**
- Coup au sol (portée 20 px) : ~60 px. En l'air : portée 30 px. Bas : -18 vers le haut (Player.mt:1025-1058).

## Tuer
- Bloc gelé : touche à vitesse >= 4 = mort, 2 à 4 = assommé (Bad.mt:186-203). Un ennemi tué traverse tous les sols et tombe vite (killHit Physics.mt:127-138, facteur 1,75).
- Le bloc glisse très loin : frottement 0,97 par cycle et rebond sur les murs sans perte (Walker.mt:80-85, 239-245). Calcul : bombe à 20 px -> mortel sur ~380 px ; à 10 px -> ~500 px ; à 40 px -> ~125 px. **Un seul bloc balaie une rangée entière et rebondit.**
- Durée de chute debout jusqu'à y = 550, en secondes (calcul) :

| Rangée | 3 | 5 | 8 | 11 | 13 | 16 | 19 | 21 | 23 |
|---|---|---|---|---|---|---|---|---|---|
| tué | 1,23 | 1,12 | 1,00 | 0,88 | 0,78 | 0,65 | 0,50 | 0,42 | 0,30 |
| gelé | 1,35 | 1,27 | 1,15 | 1,00 | 0,93 | 0,80 | 0,65 | 0,55 | 0,45 |
| Igor | 2,33 | 2,12 | 1,88 | 1,60 | 1,43 | 1,15 | 0,88 | 0,70 | 0,50 |

## Ennemis
Vitesse 2 x (1 + 0,7 x colère) ; en Cauchemar la colère vaut au moins 1 (GameMode.mt:2436-2445) : 3,4 px/cycle = 5,4 cases/s. Un dégel ajoute 1 de colère (Bad.mt:473-481). Contact mortel à 20 px ou moins, seulement s'il est sain (Bad.mt:142-175).

- **Cerise** (Cerise.mt) : marche, demi-tour au bord et au mur. Ne tombe jamais. Seul hasard : son sens de départ (Walker.mt:40).
- **Orange** (Orange.mt:8) : pareil, mais saute toujours les trous de 2 cases. Seul hasard : son sens de départ.
- **Pomme** (Pomme.mt:9-15) : saute les trous, monte les marches de 1, tombe d'un bord (20 %), saute vers le haut (3 % par case), tire (2 % par image quand prête, jamais avant 96 cycles = 3 s de niveau, Shooter.mt:16). Pépin mortel, 5 px/cycle.
- **Banane** (Banane.mt:9-13) : saute vers le haut et le bas (5 % par case, 1 s de préparation immobile), grimpe jusqu'à 3 cases, tombe (5 %).
- À moins de 110 x (colère+1) px d'Igor, pommes et bananes montent ou descendent vers lui 5 fois plus souvent (Jumper.mt:102-118, Bad.mt:592). Igor les attire donc par sa position.

Conséquence : les niveaux 10, 14 et 16 (cerises et oranges) n'ont que 16, 16 et 64 départs possibles, ensuite tout est prévisible. Les autres tirent au sort sans arrêt.

## Principes de plan
1. Lâcher la première bombe dès le contrôle (2,80 s), en l'air, pour qu'elle tombe à côté de la cible pendant sa mèche.
2. Viser un gel qui lance un bloc fort dans une rangée occupée, pas un gel par ennemi.
3. Se jeter dans le vide avant la dernière mort, et doser avec une bombe en l'air.
4. Sortir à la colonne utile au niveau suivant, si cela ne coûte pas plus que le gain.

## Lire les fiches et les JSON
- Temps en secondes depuis la sortie du niveau précédent, à 40 i/s. Cases : x/20, rangée = y/20 - 1 pour des pieds au sol.
- `ennemis_restants` : ennemis pas encore passés sous y = 550. Un ennemi touché compte encore pendant sa chute.
- `type_bombe` : 1 classique, 2 noire, 3 bleue, 4 verte, 5 rouge (Data.mt:336-340).
- « Borne basse » = contrôle + mèche + chute d'un ennemi tué à sa rangée de départ. Une pomme ou une banane peut descendre d'elle-même : la vraie borne peut alors être un peu plus basse. Au 16 c'est une estimation.
- Les cibles sont par niveau, avec la meilleure colonne d'entrée. Elles ne s'additionnent pas toujours : la sortie d'un niveau impose l'entrée du suivant.
- Cibles = meilleur temps calculé + 0,1 à 0,7 s de marge, choisie à la main (sauf 10, confirmé, et 16, raisonné).

## Comment les temps des fiches ont été obtenus
Copie rapide des règles en C++ + recherche aléatoire. Au niveau 10 elle suit Ruffle à quelques pixels près et la solution trouvée y marche. **Ailleurs, son hasard n'est pas celui du jeu et la recherche a choisi la graine** : ces temps sont des preuves de faisabilité géométrique, pas des temps acquis.
