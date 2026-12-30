# Configuration de phase 0

`schema.json` définit le contrat v1 partagé par les futures interfaces. La commande suivante valide les documents JSON avec le schéma embarqué puis contrôle leurs références et leur cohérence. Le moteur jouable de cette phase utilise encore les options historiques du terminal.

```sh
cargo run --locked -- --validate-config config/presets/*.json
```

| Preset | Configuration |
|---|---|
| `adventure-classic.json` | Exploration à cœurs, outils, bonus chronométré à retour, boutique intercalée et descente vers un étage plus dense. |
| `minesweeper-pure.json` | Grille de 16 × 16, 40 pièges, première zone sûre, chording, chronomètre et victoire en révélant toutes les cases sûres. |
| `hardcore-abyss.json` | Deux étages à durée limitée, visibilité courte, dégâts mortels et réserves initiales réduites. |
| `sandbox-custom.json` | Atelier à graine fixe, invulnérabilité, outils illimités, objectif libre, disposition partiellement fixe et boucle par la boutique. |

## Règles et portée

Tous les champs de `rules` sont explicites. Le tableau décrit leur effet attendu quand le moteur lira le contrat.

| Champ | Effet attendu |
|---|---|
| `win_condition` | Objectif par défaut des étages. Choisir `reach_exit`, `reveal_safe`, `defeat_all_monsters`, `collect_currency` avec seuil, `survive` avec nombre de tours, ou `disabled`. |
| `hearts_enabled`, `instant_death`, `god_mode` | `god_mode` ignore les dégâts. Sinon, un bouclier peut absorber l'impact, puis `instant_death` rend tout impact positif restant fatal. À défaut, `hearts_enabled` permet de déduire les dégâts des cœurs. |
| `traps_enabled`, `monsters_enabled`, `boulders_enabled`, `walls_enabled` | Contrôlent l'apparition et les effets des familles correspondantes, y compris les placements fixes. Les obstacles de catégorie `other` ont leur propre champ `enabled`. |
| `fog_of_war` | Active la limite de visibilité de l'aventurier. La terre reste un état de tuile distinct, à découvrir. |
| `tools_enabled`, `infinite_tools` | Le premier contrôle l'usage des outils et les effets associés à leur inventaire. Le second permet l'usage d'un outil activé indépendamment du solde de charges. |
| `shop_enabled`, `bonus_levels_enabled` | Une boutique désactivée suit immédiatement sa transition `complete`. Une branche bonus désactivée omet son entrée et conserve le chemin normal. |
| `timer_enabled` | Gère le chronomètre et les limites de temps. Avec une limite d'étage à `null`, le chronomètre compte le temps écoulé sans échéance. |
| `adventurer_movement_required` | Exige un parcours de l'aventurier pour interagir avec la grille. Désactivé, le joueur agit directement sur les cases. |
| `chording_enabled` | Autorise l'ouverture groupée des voisins d'un indice satisfait. `tuning` configure séparément les marqueurs et la découverte en cascade. |
| `safe_first_click`, `no_guess_mode` | Le premier préserve un carré initial de rayon configurable. Le second demande au générateur un plateau démontrable par déduction dans la limite d'essais indiquée. La validation de phase 0 contrôle la configuration. La génération et la preuve de résolution relèvent du futur moteur. |

Chaque entrée des catalogues de jeu et chaque offre de boutique possède aussi son propre `enabled`. Les données désactivées sont validées pour permettre leur réactivation. Les effets sont ordonnés et typés. Ils permettent par exemple de composer un butin qui donne de la monnaie et des charges, ou une amélioration qui modifie une capacité. Les tags d'un outil filtrent les entités occupant la cible. Une case sans entité reste une cible valide pour un outil ciblant une case. Une charge par usage de zéro rend l'outil réutilisable dès sa possession.

## Plateaux, progression et présentation

- `progression.start` nomme le point d'entrée. Chaque étage choisit son thème, son plateau et ses effectifs. Les coordonnées commencent à zéro. Un point de départ fixe est requis pour combiner une zone sûre et des pièges à coordonnées fixes. Les pièges aléatoires sont placés hors de la zone sûre.
- `win_condition: null` au niveau de l'étage hérite de l'objectif global. `complete` enchaîne à la satisfaction de l'objectif. En l'absence de transition `complete`, sa satisfaction termine un étage normal. `exit` permet un passage à la sortie indépendamment de l'objectif. Si la sortie est elle-même l'objectif, `exit` prévaut lorsqu'elle est présente. `bonus` crée un détour optionnel. Un bonus qui se termine avec une destination à `null` revient à son point d'entrée. Les transitions explicites `timeout` ont priorité sur `tuning.timer_expiry`. Un retour sans entrée mémorisée termine la partie en échec.
- Les métadonnées graphiques décrivent palettes, glyphes, ressources relatives, durées et événements audio. Les visuels absents de la table d'un thème utilisent sa tuile `fallback`. Les presets fournissent des glyphes et des couleurs. Les sprites, polices et sons restent optionnels. Les chemins de ressources désignent des fichiers du futur paquet de thème et leur syntaxe est validée localement.
- Le schéma refuse les champs inconnus, les types erronés et les versions autres que 1. Le validateur Rust refuse aussi les clés dupliquées, les références cassées, les coordonnées hors limites, les collisions de placement et les étages inaccessibles. Il vérifie la place disponible pour les objets et les zones sûres, sans lancer la génération. `$schema` est une indication optionnelle pour l'éditeur et les presets l'utilisent pour retrouver le schéma dans le dépôt.
