# Premiers essais sur les routes enregistrées

Les [23 expériences](routes-x100.md) partent du commit 628203a. Les calculs ci-dessous utilisent la route incluse dans cette révision. Aucun nouveau temps de jeu validé. Le poste de calcul dispose de Python 3.12, sans Cargo, Ruffle, jeu, pytest ni Ruff. Aucun chiffre ci-dessous ne mesure le débit réel.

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

Rust garde son chemin habituel par défaut. La variante construit les checkpoints à la demande et invalide le suffixe même à temps égal. Tester sur une machine avec la chaîne Rust du projet.

```sh
cd fast-game
cargo test
cargo test --features checkpoints
cargo clippy --all-targets --features checkpoints -- -D warnings
cargo fmt --check
level=../hammerfest-tas/games/hammerfest-deluxe/src/levels/adventure/level013.lvl
grep '^level 13 ' bench/entrances.txt > ../build/entrances-13.txt
test -s ../build/entrances-13.txt || exit 1
cargo build --release --bin find_routes
time target/release/find_routes "$level" 1 24 < ../build/entrances-13.txt > ../build/reference.txt
cargo build --release --bin find_routes --features checkpoints
time target/release/find_routes "$level" 1 24 < ../build/entrances-13.txt > ../build/checkpoints.txt
diff -u ../build/reference.txt ../build/checkpoints.txt
```

Le test différentiel utilise trois graines sur un niveau vide et compare les routes et les dés après chaque budget de 1 à 100 essais. Il reste à l'exécuter, répéter les mesures en alternant les variantes et comparer la mémoire maximale. Reconstruire sans option avant d'isoler une autre expérience.
