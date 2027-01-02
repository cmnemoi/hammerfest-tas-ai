# Recherche de routes pour Hammerfest

Point de départ du 31 décembre 2026, commit `628203a`. Catégorie any% no wrong warp, no RNG. Conserver les options et la graine du jeu de tas/route.json. Les graines de recherche peuvent varier. Vérifier la conformité de toute manipulation des tirages avec les règles avant de retenir un record.

## Objectifs et protocole

Trois questions indépendantes guident les expériences.

- Combien de frames Rust par seconde à travail identique ? Viser ×10 à ×100.
- Combien de secondes pour atteindre une route de qualité donnée, validation comprise ? Viser ×100. Un débit multiplié par 5 et un besoin de simulation divisé par 20 donneraient ×100 si les gains se cumulent et si les autres coûts sont négligeables.
- Combien de frames jusqu'à la sortie réelle ? Explorer une réduction de 10 à 30 %. Diviser le temps de jeu par 100 supposerait une découverte majeure compatible avec la catégorie.

Ces ordres de grandeur sont des hypothèses. Mesurer séparément Rust, Ruffle et la chaîne entière. Garder les mêmes entrées, machine, cœurs, options de compilation et budgets. Archiver révision, commandes, graines, inputs gagnants, échecs et mesures brutes. Distinguer recherche chronométrée et recherche à effort fixe. Comparer les temps médian et p90 jusqu'à la cible, le taux de réussite au plafond de temps, les frames jouées, états distincts, allocations, forks, temps CPU et mural et refus de Ruffle. Signaler les seuils non atteints, sans exclure silencieusement les échecs. Réserver des entrées pour la confirmation.

Premier témoin depuis fast-game, en plus de mise run check, check-python et check-fast-game depuis la racine.

```sh
cargo run --release --bin bench_search -- jumps_from_the_ground,foresight 0.5 1 4 < bench/entrances.txt > before.txt
# Répéter après chaque changement avec les mêmes arguments vers after.txt
python ../tas/compare_searches.py before.txt after.txt
```

Le bench existant mesure la qualité à temps fixé. Ajouter une horloge au premier succès pour les cibles ci-dessous. Pour chaque optimisation exacte, comparer les états frame par frame et les résultats déterministes. Pour les heuristiques, comparer des distributions à budget égal. Rejouer tout candidat dans Ruffle depuis le début puis dans libTAS avant de remplacer la route de référence. Une amélioration locale peut invalider tous les niveaux suivants.

## Référence en frames jouables

| Niveau | Humain | TAS | Plan TOML | Seuil de bench |
|---|---:|---:|---:|---:|
| 10 | 204 | 127 | 127 | 130 |
| 11 | 345 | 226 | 210 | |
| 12 | 369 | 305 | 286 | 305 |
| 13 | 358 | 357 | 234 | 350 |
| 14 | 295 | 192 | 194 | |
| 15 | 350 | 224 | 202 | |
| 16 | 479 | 349 | 366 | 350 |
| 17 | 393 | 314 | 262 | 315 |
| 18 | 329 | 209 | 198 | |
| 19 | 485 | 199 | 246 | 210 |

Le TAS prend 2 502 frames contre 3 607, hors transitions. Les dix attentes de 66 frames ajoutent 660 frames. À 40 fps, atteindre les cibles restantes sans régression ferait gagner 243 frames, dont 175 sur les niveaux 13 et 17. Ces cibles ne sont pas des bornes prouvées.

## Première expérience de routage

Rejouer le préfixe connu jusqu'au 12. Inclure la sortie actuelle (entrée du 13 à x ≈ 191,07). Générer des variantes de fin du 12 et autoriser jusqu'à 20 frames de retard. Garder jusqu'à 50 entrées diversifiées par position, orientation et dés. Compter les doublons et les refus. Donner à chacune une recherche courte du 13 puis approfondir les meilleures sommes. Comparer au témoin à budget égal et aux 662 frames jouables de référence, en comptant aussi les transitions réelles. Enregistrer séparément les candidats jusqu'au 13. Rechercher ensuite la suite jusqu'au 19 et vérifier le gain global. Répliquer sur 16–17.

## Réduire le coût de simulation

1. **Historique des inputs.** Remplacer la copie du préfixe dans exploration.rs par des indices de parents, touches et durées. N'allouer que les survivants et reconstruire la route à la sortie. Mesurer les copies évitées et la mémoire de l'arène.
2. **État compact.** Mesurer les tailles et capacités de Game et ses collections. Tester des buffers réutilisés, puis ArrayVec si les maxima sont démontrés. Isoler les données immuables. Surveiller cache et débordements.
3. **Polishing incrémental.** Repartir du checkpoint précédant la première différence. Invalider le suffixe après acceptation, y compris à durée égale. Tester insertion, suppression, maintien final et mort. Réutiliser une fin seulement si état complet et inputs restants coïncident. Viser environ deux fois moins de frames pour des mutations uniformes.
4. **Actions équivalentes.** Mesurer les doublons d'états complets après chaque choix. Anticiper les équivalences prouvées pour saut, poses et coups. Vérifier les touches relâchées et les changements pendant les 3 à 8 frames.
5. **Évolution commune.** Compter les trajectoires ennemies distinctes parmi 200 états. Partager uniquement les évolutions dont les dépendances coïncident, y compris interactions, particules, secousses, horloge et dés.
6. **Prédiction adaptative.** Comparer les 57 frames actuelles à des horizons cumulés de 8, 24 et 57 sur 400, 200 et 80 candidats. Réutiliser les étapes précédentes. Budget maximal de 9 040 contre 22 800 frames dans cet exemple. Tester séparément l'arrêt sur événement et la mutualisation.
7. **Sélection partielle.** Comparer tri d'indices, tas borné et partition partielle. Respecter les quotas de ressemblance, élargir si nécessaire et stabiliser les égalités.
8. **Ruffle.** Éviter la seconde lecture des routes acceptées en conservant la sortie puis en sondant la transition. Explorer une commande native par route, avec sauvegarde juste avant l'apparition des ennemis et retour minimal. Comparer aux 432 séquences des niveaux 10–19. Tester les transitions variables et libérer les processus inutilisés.
9. **SIMD.** Regrouper les mondes du même niveau par type d'entité. Tester la physique f64 par lots de quatre ou huit. Mesurer les divergences et préserver les arrondis Flash.
10. **GPU.** Après un témoin CPU par lots, tester jusqu'à 65 536 mutations indépendantes issues des mêmes checkpoints. Inclure transferts, FP64 et divergence. Comparer à un CPU avec la même politique d'acceptation.

## Réduire le nombre de simulations nécessaires

11. **Décisions par événement.** Générer des actions pour rejoindre une plateforme, poser ou lancer une bombe, intercepter un bloc, prendre un téléporteur et tomber vers la sortie. Résoudre chaque action localement et garder de la recherche libre.
12. **Plans TOML.** Essayer 30 % de recherche libre, 50 % guidée et 20 % de variantes. Récompenser les jalons sans les imposer. Au 13, tester les échéances 59, 118, 134, 194 et 234 du plan. Les niveaux 14, 16 et 19 battent déjà leur cible.
13. **MAP-Elites.** Archiver les meilleures arrivées par comportement (plateforme, ennemis gelés ou condamnés, direction des blocs, emplacement et délai des bombes). Comparer couverture et durée aux trois survivants par ressemblance.
14. **Go-Explore.** Restaurer des états prometteurs sous-explorés, même issus de routes perdantes. Repartir avant la mort après un combo inédit. Borner la mémoire et mesurer les nouvelles découvertes.
15. **Sensibilité.** Supprimer ou décaler chaque input et relier pose, gel, collision, élimination et sortie. Concentrer les mutations sur les événements qui retardent réellement la sortie.
16. **Heuristique apprise.** Enregistrer états, meilleurs suffixes connus, succès sous budget et combos. Tester un petit modèle de valeur ou proposer quatre actions par imitation avec exploration libre. Séparer entraînement et évaluation par entrée. Inclure le coût d'inférence et vérifier chaque solution dans le moteur.

## Réduire le temps de jeu

17. **Horizon glissant.** Comparer deux puis trois niveaux à la sélection actuelle. Préserver des sorties plus lentes avant la troncature Rust et Python. Classer au temps cumulé avec diversité des entrées et estimation du niveau suivant.
18. **Tirages.** À graine initiale fixe, comparer avant et après suppression des bombes inutiles. Journaliser les consommations de tirages et distinguer les états physiquement proches qui produisent des suites différentes.
19. **Chute anticipée.** Estimer le maximum entre la dernière mort plus une frame et l'arrivée d'Igor au seuil. Chercher le premier instant où les bombes et blocs finissent seuls le combat. Vérifier séparément les sorties fermées.
20. **Résolution inverse.** Partir d'une collision souhaitée, calculer les fenêtres de trajectoire, explosion, pose et arrivée. Tester des contraintes discrètes sur la cerise du 13, puis vérifier en simulation avant.
21. **Catalogue de techniques.** Optimiser séparément vitesse de chute, déplacement en dix frames, hauteur, combos, délai de pose, portée des blocs, téléportation et position avant dernière mort. Examiner les états Unknown dans Ruffle et garder les séquences reproductibles.
22. **Touches absentes.** Tester US, saut avec bas, appuis simultanés et relâchements d'une frame. Vérifier dans le jeu réel et dans l'export libTAS avant de les inclure dans les choix.
23. **Transitions.** Tester les inputs maintenus, l'orientation, la position, les effets persistants et la première frame jouable. Vérifier si les 66 frames observées sont compressibles sans changer de catégorie.

## Ordre et décisions

Profiler d'abord. Tester les checkpoints, l'historique et la validation Ruffle par petits lots indépendants. Lancer en parallèle de ces mesures l'expérience 12–13. Comparer ensuite les plans, les actions disponibles et les archives. Passer à l'état compact, aux prédictions et au partage si le profil le justifie. Explorer les techniques et la politique apprise avant d'investir dans SIMD ou GPU. Conserver les résultats négatifs avec leurs budgets. Ne cumuler les changements gagnants qu'après comparaison individuelle puis mesure de bout en bout.

## Priorités par effort et potentiel

Règle retenue : faire d'abord ce qui accélère la recherche, avec un effort faible et un potentiel élevé, avant de chercher de meilleures routes. SIMD, GPU et heuristique apprise restent des essais à part, sur une autre branche.

| Ordre | Expérience | Effort | Potentiel estimé | État au 31 décembre 2026 |
|---:|---|---|---|---|
| 1 | Profiler les allocations et `Game::play` | Faible | Indispensable | Fait |
| 2 | Checkpoints dans `polish` | Faible | Élevé | Fait : 22 à 30 % de temps en moins |
| 3 | Historique des inputs par parents | Faible | Élevé | Fait avec l'expérience 9 |
| 4 | Protocole Ruffle par route entière | Moyen | Très élevé | Fait, avec trois autres gains côté Ruffle : ×18 sur la validation |
| 5 | Optimisation conjointe des niveaux 12 et 13 | Moyen | Très élevé | Intégré à la chaîne pour tous les niveaux (`--other-entrances`). 4 entrées gagnent 113 frames sur les niveaux 60 à 67, et en perdent 31 sur 20 à 29. Toute la route a ensuite été cherchée ainsi : elle gagne 3463 frames, de 40273 à 36810. Chercher encore les niveaux 92 à 103, avec 40 arrivées regardées vite avant chaque niveau, gagne 440 frames de plus : 36370 |
| 6 | Recherche guidée par les TOML | Moyen | Très élevé | Refusé par le bench : aucun gain, et le niveau 13 perdu en suivant le plan de près |
| 7 | Actions dépendantes de l'état | Moyen | Élevé | Touches inutiles sautées : gardé, 24 % de calcul en moins et de meilleures routes au bench. Choix jusqu'à un événement : refusés |
| 8 | MAP-Elites / Go-Explore | Moyen | Très élevé | Archive gardée contre les échecs, sans gain sur les routes ; variété refusée |
| 9 | État `Game` sans allocations | Moyen | Élevé | Fait, avec la recherche des cases : `find_routes` dure 34 % de moins, routes identiques |
| 10 | Foresight partagé et adaptatif | Élevé | Très élevé | Refusé par le bench : regarder moins loin ou moins souvent donne de moins bonnes routes, et retirer les parties jumelles ne change rien |
| 11 | Catalogue automatique de tricks | Élevé | Imprévisible | À faire |
| 12 | Heuristique apprise | Élevé | Très élevé | Essayée sur 27 000 états : pas mieux que l'estimation actuelle |
| 13 | SIMD | Élevé | Moyen à élevé | À part |
| 14 | GPU | Très élevé | Potentiellement énorme | À part |
| 15 | Petites explorations de tailles mélangées, par lignées | Moyen | Élevé | Fait : 4 fois moins de calcul pour une recherche courte, 1,4 fois pour une longue |
| 16 | Mémoire exacte des mouvements des ennemis | Élevé | Élevé | Refusée : 1,2 fois plus vite seulement |
| 17 | Mot CRISTAL, avec la dernière lettre au niveau 96 | Moyen | Élevé | Fait : le niveau 96 passe de 817 à 442 frames. Dans des recherches courtes, les six premières lettres coûtent environ 230 frames en tout. Avec la nouvelle recherche de tous les niveaux et les raccourcis, la route gagne 566 frames : 35685 |
