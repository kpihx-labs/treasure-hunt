# Configuration et moteur aventure

`schema.json` définit le contrat v1 partagé par les futures interfaces. La commande suivante valide les documents JSON avec le schéma embarqué puis contrôle leurs références et leur cohérence. Le navigateur et la commande terminal `--adventure` chargent ces documents via le même moteur Rust.

```sh
cargo run --locked -- --validate-config config/presets/*.json
```

| Preset | Configuration |
|---|---|
| `adventure-classic.json` | Exploration à cœurs, outils, bonus chronométré à retour, boutique périodique et descente vers un étage plus dense. |
| `minesweeper-pure.json` | Grille de 16 × 16, 40 pièges, première zone sûre, chording, chronomètre et victoire en révélant toutes les cases sûres. |
| `hardcore-abyss.json` | Deux étages à durée limitée, visibilité courte, dégâts mortels et réserves initiales réduites. |
| `sandbox-custom.json` | Atelier à graine fixe, invulnérabilité, outils illimités, objectif libre, disposition partiellement fixe et boucle par la boutique. |

## Règles et portée

Les presets renseignent tous les drapeaux. Les protections facultatives sont désactivées si leurs drapeaux sont absents. Le tableau décrit leur effet dans le moteur.

| Champ | Effet attendu |
|---|---|
| `win_condition` | Objectif par défaut des étages. Choisir `reach_exit`, `reveal_safe`, `defeat_all_monsters`, `collect_currency` avec seuil, `survive` avec nombre de tours, ou `disabled`. |
| `hearts_enabled`, `instant_death`, `god_mode` | `god_mode` ignore les dégâts. Sinon, un bouclier peut absorber l'impact, puis `instant_death` rend tout impact positif restant fatal. À défaut, `hearts_enabled` permet de déduire les dégâts des cœurs. |
| `shields_enabled`, `rebirth_enabled` | Contrôlent les boucliers et l’Amulette de renaissance, y compris les effets de butin et les offres de boutique. |
| `traps_enabled`, `monsters_enabled`, `boulders_enabled`, `walls_enabled` | Contrôlent l'apparition et les effets des familles correspondantes, y compris les placements fixes. Les obstacles de catégorie `other` ont leur propre champ `enabled`. |
| `fog_of_war` | Active la limite de visibilité de l'aventurier. La terre reste un état de tuile distinct, à découvrir. |
| `tools_enabled`, `infinite_tools` | Le premier contrôle l'usage des outils et les effets associés à leur inventaire. Le second permet l'usage d'un outil activé indépendamment du solde de charges. |
| `shop_enabled`, `bonus_levels_enabled` | Une boutique désactivée suit immédiatement sa transition `complete`. Une branche bonus désactivée omet son entrée et conserve le chemin normal. |
| `timer_enabled` | Gère le chronomètre et les limites de temps. Avec une limite d'étage à `null`, le chronomètre compte le temps écoulé sans échéance. |
| `adventurer_movement_required` | Exige un parcours de l'aventurier pour interagir avec la grille. Désactivé, le joueur agit directement sur les cases. |
| `chording_enabled` | Autorise l'ouverture groupée des voisins d'un indice satisfait. `tuning` configure séparément les marqueurs et la découverte en cascade. |
| `safe_first_click`, `no_guess_mode` | Le premier préserve un carré initial de rayon configurable. Le second exige une preuve par déductions locales sur les indices, dans la limite d'essais configurée. |

Chaque entrée des catalogues de jeu et chaque offre de boutique possède aussi son propre `enabled`. Les données désactivées sont validées pour permettre leur réactivation. Les effets sont ordonnés et typés. Ils permettent par exemple de composer un butin qui donne de la monnaie et des charges, ou une amélioration qui modifie une capacité. Les tags d'un outil filtrent les entités occupant la cible. Une case sans entité reste une cible valide pour un outil ciblant une case. Une charge par usage de zéro rend l'outil réutilisable dès sa possession.

## Plateaux, progression et présentation

- `progression.start` nomme le point d'entrée. Chaque étage choisit son thème, son plateau et ses effectifs. Les coordonnées commencent à zéro. En mouvement physique, la case de départ est déjà ouverte et centre la zone sûre. Un départ fixe est requis si le plan contient des pièges fixes et active la zone sûre. En clic libre, le premier clic détermine la zone sûre. Les pièges fixes qui l'occupent sont déplacés à l'extérieur en conservant leurs effectifs. Un outil de terrain attend ce premier clic.
- `win_condition: null` au niveau de l'étage hérite de l'objectif global. `complete` enchaîne à la satisfaction de l'objectif. En l'absence de transition `complete`, sa satisfaction termine un étage normal. `exit` permet un passage à la sortie indépendamment de l'objectif. Si la sortie est elle-même l'objectif, `exit` prévaut lorsqu'elle est présente. `bonus` crée un détour optionnel. Un bonus qui se termine avec une destination à `null` revient à son point d'entrée. Les transitions explicites `timeout` ont priorité sur `tuning.timer_expiry`. Un retour sans entrée mémorisée termine la partie en échec.
- Les métadonnées graphiques décrivent palettes, glyphes, ressources relatives, durées et événements audio. Les visuels absents de la table d'un thème utilisent sa tuile `fallback`. Les presets fournissent des glyphes et des couleurs. Les sprites, polices et sons restent optionnels. Le navigateur résout les chemins de sprites et de sons relativement à la page. Pour un thème personnalisé, placer les ressources avec la distribution statique en conservant les chemins du JSON.
- Le schéma refuse les champs inconnus, les types erronés et les versions autres que 1. Le validateur Rust refuse aussi les clés dupliquées, les références cassées, les coordonnées hors limites, les collisions de placement et les étages inaccessibles. Il vérifie la place disponible pour les objets et les zones sûres, sans lancer la génération. `$schema` est une indication optionnelle pour l'éditeur et les presets l'utilisent pour retrouver le schéma dans le dépôt.

## Économie et progression

- `progression.shop_interval` accepte `{"every": 2, "shop": "depot"}` pour ouvrir une boutique toutes les deux sorties réussies, avant d'entrer dans l'étage normal suivant. Les étapes `kind: "shop"` restent disponibles pour un placement explicite. Le stock et les paliers de prix repartent à zéro à chaque visite.
- Une charge de bouclier absorbe un point de dégâts. L'effet `grant_rebirth` équipe une amulette à usage unique et fixe les cœurs rendus lors du prochain impact fatal. Une nouvelle amulette remplace celle équipée. L'expiration d'un chronomètre suit sa propre politique.
- Un objectif `collect_currency` compte les gains de l'étage, même si le joueur arrive avec de la monnaie. Un bonus conserve son butin au retour. Le plateau, les outils locaux et le chronomètre de l'étage principal reprennent au point d'entrée.
- La capacité d'un outil et les améliorations de cœurs persistent pendant l'expédition. Un achat qui donne des charges locales ou un multiplicateur local prend effet au prochain étage. Les multiplicateurs locaux priment sur le multiplicateur d'expédition.
- Le mode `no_guess_mode` vérifie la déduction des pièges indiqués par les indices. Un plateau qui dépasse son budget d'essais renvoie une erreur de génération. Le moteur réserve des trajets vers les escaliers lors du placement aléatoire des bloqueurs. Les plans fixes peuvent exiger un outil pour ouvrir un passage.

## API du moteur

`Configuration::from_json` valide le document. `start(Some(seed))` ouvre une expédition et `start(None)` utilise `tuning.default_seed` lorsque le preset le fournit. La bibliothèque se vérifie pour le navigateur avec `cargo check --lib --target wasm32-unknown-unknown`.

- `Run::view` expose la grille visible, l'étage, le thème, les offres et l'inventaire. `Run::apply` reçoit des actions explicites et renvoie des événements. En déplacement physique, `Explore` se déplace d'une case selon `move_neighbors`. En clic libre, `Explore` cible n'importe quelle case ouverte à l'interaction. Les indicateurs et le clavier relèvent des interfaces.
- L'interface fournit le temps via `Action::AdvanceTime` en millisecondes. Les boutiques suspendent le jeu et le retour d'un bonus restaure le temps restant du parent. Les millisecondes excédentaires d'une action qui atteint une échéance ne se répercutent pas sur l'étage suivant.
- `Run::save_json` enregistre les actions validées et `Configuration::restore` reconstruit l'état. Les sauvegardes et classements lient l'empreinte BLAKE3 des octets exacts du document JSON à la graine complète, encodée en chaîne décimale. Un plateau avec `board.seed` réutilise sa génération pour un même premier clic. Les autres plateaux utilisent la graine de l'expédition, l'identifiant de l'étage et son numéro de visite.
- `Rankings` conserve les victoires selon la limite et les critères de `tuning.ranking`. Sans ce champ, aucun résultat ne rejoint le classement. Les presets aventure départagent d’abord par monnaie, tandis que le preset démineur départage par durée. L'adaptateur natif `scores::adventure::Store` enregistre la progression et les scores sous le répertoire de données de la plateforme. Une interface navigateur peut utiliser directement les documents JSON de sauvegarde et de classement.

### Lantern and full map

Set `rules.lantern_fog_enabled` to `false` for a full map with terrain, clues,
traps and loot visible after the first exploration generates the floor. The
setting defaults to `true`, which uses the existing `rules.fog_of_war`
setting and circular `tuning.sight_radius`. For larger floors than
`tuning.max_full_reveal_cells` (default 1200, range 1–40000), the game uses
the ordinary map view. The setting affects display and leaves exploration,
tool reach, scoring and progression rules intact.

Edit **Lantern fog** and **Full map cell limit** in the browser's Live
Customizer, or press **V** in the adventure TUI to toggle the view for the
current session. The TUI scrolls if the map exceeds the terminal dimensions.
