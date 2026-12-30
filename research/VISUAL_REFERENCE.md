# Référence visuelle de phase 0

Recherche comparative du 30 décembre 2026 pour les interfaces navigateur et terminal. Les IDs de fichiers ci-dessous renvoient à `refs/visual-references/`, ignoré par Git. Ces images servent à examiner la lisibilité et le rythme. Les graphismes, personnages, plans et sons du prototype seront originaux.

## Corpus inspecté

| Source | Captures locales | Ce qu'elles permettent de vérifier |
|---|---|---|
| [Microsoft Store](https://apps.microsoft.com/detail/9wzdncrfhw9g?hl=en-US&gl=US) | `store-01.jpg` à `store-09.jpg` | Labyrinthe, progression visuelle, bonus, boutique, carte, obstacles, dégâts et HUD. Captures promotionnelles de 1366 × 768. |
| [Partie du premier étage](https://www.youtube.com/watch?v=7yPc7oaAWY4) | `gameplay-level1-offset-{20,55,90}s.png` | Déplacements, découverte et collecte pendant une partie. Les noms sont relatifs à l'extrait qui débute à 00:10 dans la source. |
| [Gameplay sans commentaire](https://www.youtube.com/watch?v=QFBkUcecXJI) | `gameplay-hd-offset-{36,133,246}s.png` | L'extrait débute à 00:15. Cette partie confirme les panneaux contextuels, les groupes d'alertes et le ciblage près de la sortie. |
| [Guide illustré Windows 8](https://www.trueachievements.com/game/Microsoft-Treasure-Hunt/walkthrough) | `guide-level-2-mine.png` | Entrée de mine dorée annotée, momie dans une galerie, amulette et HUD. |
| [Capture du tutoriel de 2014](https://img.ibxk.com.br/2014/05/28/28133425166312.jpg) | `tutorial-2014.jpg` | Araignée bleue, porte orange, clef, flèche, pioche et sortie verte. |
| [Guide de l'étage 86](https://www.blogordie.com/microsoft-treasure-huntlevel-86-walk-through/) | `guide-level-86.png` | Détail en gros plan de la terre, de la pierre, des gemmes, de la dynamite et des marques de danger. |
| [Guide de stratégie](https://www.blogordie.com/microsoft-treasure-huntintroduction-and-general-strategies/) | `guide-level-275.png` | Écran de bilan, utile pour distinguer progression de partie et statistiques à long terme. |

Les sources ont été recoupées avec Exa et la recherche web. Les URL des images promotionnelles proviennent des ressources de la fiche Store ouverte avec `browser-proxy`.

## Palette, formes et proportions observées

- La grille est orthogonale. Dans `store-09.jpg`, une case occupe environ 63 px de côté sur une image de 1366 × 768. Le HUD inférieur mesure environ une case de haut. Le ruban publicitaire en haut des captures Store appartient à la promotion. Dans le gameplay, la caméra coulisse horizontalement lorsque le personnage progresse.
- La terre couverte est faite de carrés ocre fissurés avec des bords foncés et une tranche visible par endroits (`store-01.jpg`, `store-09.jpg`). Le sol découvert est bleu charbon et peu contrasté. Les chiffres ambrés, centrés, contrastent fortement sur ce sol et deviennent des repères de navigation.
- Des assises de maçonnerie gris bleuté marquent les murs. Les blocs isolés ont une masse arrondie et des facettes claires. La terre, le mur et le bloc se distinguent déjà en niveaux de gris grâce à leur valeur et à leur silhouette.
- Ordres de grandeur visuels en sRGB, estimés sur les captures JPEG. Terre ombrée à éclairée autour de `#4B3320` à `#9C7748`, sol autour de `#22282B`, pierre autour de `#58626C`, chiffres et or autour de `#F8A52D`, rouge d'alerte autour de `#AE291F`. Le parchemin de la boutique est crème et le panneau se détache d'une grille assombrie.
- L'aventurier tient dans environ une case, avec la tête et le couvre-chef accentués. L'or brille en jaune, les gemmes se repèrent par leur regroupement de couleurs et le coffre par son volume fermé. Le HUD regroupe cœurs et bouclier, clefs et armes, trois réserves d'outils, étage et or. Les quantités restent visibles pendant le défilement.
- La sortie ordinaire visible dans `store-02.jpg` et `store-09.jpg` s'enfonce dans la pierre sous un éclairage vert jaune. L'ouverture de l'escalier bonus est jaune or dans `guide-level-2-mine.png`. Sa fonction est décrite par le [catalogue historique](https://minesweepergame.com/database/games.php?id=9). `store-03.jpg` montre surtout l'intérieur du bonus, sa grille clairsemée, son compteur et ses groupes de gemmes.

## Actions et feedback

| Cas | Observation ou corroboration |
|---|---|
| Déplacement et découverte | Le premier gameplay montre la silhouette avancer dans le chemin et la caméra suivre. Des groupes de cases perdent leur couverture et les chiffres apparaissent en bordure, ce qui élargit l'espace à lire. |
| Marque et piège | Le danger signalé est un disque rouge bordé de clair avec un point d'exclamation. Des pointes physiques apparaissent sur du sol ouvert. `store-09.jpg` montre des débris et un cœur fendu au-dessus de l'impact. |
| Outils | La pioche ouvre la terre et les blocs, la dynamite traite une zone et abolit des obstacles, et la carte signale les pièges dans une zone délimitée. `store-06.jpg` laisse lire le quadrillage de la carte au-dessus du terrain. Les flèches sont des charges et la machette dure jusqu'au changement d'étage, d'après le [guide des objets](https://www.trueachievements.com/game/Microsoft-Treasure-Hunt-Win-10/walkthrough). |
| Monstres | `store-07.jpg` place les silhouettes sur le trajet et à l'échelle de la case. Le tutoriel de 2014 montre une araignée bleue à pattes fines. La capture de l'étage 2 montre une momie claire. Le [guide de la version Windows](https://www.trueachievements.com/a285271/why-did-it-have-to-be-bats-achievement) atteste aussi les serpents et chauves-souris. |
| Boutique | Dans `store-05.jpg`, le marchand momifié surplombe des cartes d'achat alignées sur parchemin. Illustration, prix et action sont groupés. Consommables et améliorations ont des espaces distincts. |
| Transition et cadence | Le premier étage sert d'apprentissage visuel. Le guide de stratégie décrit les boutiques récurrentes, les étages riches avant les haltes et le détour chronométré d'où l'on revient au labyrinthe. Les captures montrent la transition d'un couloir étroit à des salles et embranchements, à densité et ressources variables. |
| Son | Les extraits locaux sont vidéo seule. La séparation des réglages effets et ambiance est documentée par [PCGamingWiki](https://www.pcgamingwiki.com/wiki/Microsoft_Treasure_Hunt). Les correspondances sonores ci-dessous sont des cibles de conception, avec des sons originaux. |

## Grille de comparaison pour les futurs rendus

| Épreuve | Critère de réussite |
|---|---|
| Grille en cours de partie | Capturer le même état en navigateur et terminal. Terre fermée, sol ouvert, mur, bloc, marque et piège déclenché sont tous identifiables en niveaux de gris. Les chiffres gardent un contraste d'au moins 4,5:1 avec leur fond. |
| Personnage et navigation | Le personnage, le curseur et la destination sont distinguables simultanément. Sur écran étroit, le déplacement peut faire défiler la carte et les jauges restent visibles. Le parcours et la collecte fonctionnent au clavier. |
| Dangers et outils | Chaque action possède une trace visible, même en mode sans animation et sans son. Tester la marque, le piège déclenché, la perte d'un cœur, la zone ciblée avant usage et la quantité après usage. |
| Butin et progression | Une collecte relie case et compteur. La sortie, la branche bonus et le retour se distinguent par leur forme et leur libellé, y compris sans couleur. Vérifier la lisibilité du compte à rebours et du solde boutique. |
| Économie et rythme | Observer une séquence comprenant choix de route, dépense d'outil, achat, bonus, retour et validation d'étage. La boutique indique prix, stock et effet avant achat. |
| Mouvement et son | Comparer au ralenti le déplacement, la découverte en groupe et la mise à jour des compteurs. Prévoir des événements distincts pour creusement, collecte, danger et transition, avec volume d'ambiance réglable indépendamment. |
