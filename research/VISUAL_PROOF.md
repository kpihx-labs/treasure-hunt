# Preuve visuelle du prototype navigateur

Captures produites dans Chromium 161 avec Playwright. Le scénario de preuve passe par les commandes du jeu et se termine sur une victoire. Le terminal a également été lancé dans un pseudo-terminal avec la graine 42, puis vérifié par déplacement, sauvegarde et reprise via un export au format navigateur.

La première capture utilise le preset livré **Classic expedition**, graine **42**. Les captures suivantes sur ordinateur utilisent une carte de preuve déterministe chargée comme un JSON ordinaire, avec la graine **18446744073709551614**. Deux étages courts placent les éléments comparés sur un trajet reproductible. La capture tactile revient au preset livré. Les captures Microsoft citées ci-dessous sont référencées dans [l’étude visuelle](VISUAL_REFERENCE.md).

| Capture Chromium | Étape observée | Comparaison avec Microsoft Treasure Hunt |
|---|---|---|
| [01 · Départ du preset](../work/proofs/01-bundled-start.png) | Le joueur, un coffre, des rochers et la maçonnerie sont visibles au départ. Le HUD indique trois cœurs, 18 pièces et les réserves. | `store-01.jpg` et le premier gameplay présentent aussi une lecture chaud/froid entre couverture et sol. Notre couverture fissurée et les assises de pierre ont leurs propres formes. Le brouillard masque la galerie hors de portée de l’explorateur. [Fiche Microsoft](https://apps.microsoft.com/detail/9wzdncrfhw9g?hl=en-US&gl=US) · [Gameplay du premier étage](https://www.youtube.com/watch?v=7yPc7oaAWY4) |
| [02 · Pioche ciblée et marque](../work/proofs/02-pick-target-and-flag.png) | Après un déplacement à la souris, la case marquée reste visible sous le rocher ciblé. Le contour clair et l’aplat d’aire se distinguent du sol. | `store-06.jpg` rend visible la zone d’action de la carte. Notre surlignage est partagé par les outils ciblés et respecte le rayon et la forme prévus dans le JSON. [Fiche Microsoft](https://apps.microsoft.com/detail/9wzdncrfhw9g?hl=en-US&gl=US) |
| [03 · Dynamite](../work/proofs/03-blast.png) et [04 · Piège déclenché](../work/proofs/04-sprung-trap.png) | La pioche est passée de 2 à 1, la dynamite de 1 à 0. Le souffle laisse des débris ambrés. En marchant ensuite sur les pointes, l’aventurier perd un cœur. Les pointes, le compteur de cœurs et le message persistent lorsque les particules disparaissent. | `store-09.jpg` associe des débris et un cœur fendu au dégât. Notre grille conserve les pointes déclenchées et le HUD latéral garde les ressources visibles. [Fiche Microsoft](https://apps.microsoft.com/detail/9wzdncrfhw9g?hl=en-US&gl=US) |
| [05 · Boutique de la Momie](../work/proofs/05-mummy-shop.png) | L’arrivée à la sortie ouvre la boutique. La momie, le solde, les effets, les prix et les stocks sont visibles. Un achat de pioche à 12 pièces est vérifié après cette capture. | `store-05.jpg` détache le marchand et ses provisions sur un parchemin, devant la carte assombrie. Notre portrait est un médaillon de marchand aux étoffes vertes, avec une grille de cartes adaptée à la largeur. [Fiche Microsoft](https://apps.microsoft.com/detail/9wzdncrfhw9g?hl=en-US&gl=US) |
| [06 · Descente au deuxième étage](../work/proofs/06-next-floor.png) et [08 · Victoire](../work/proofs/08-expedition-complete.png) | La nouvelle carte s’ouvre avec les deux cœurs restants, l’or et la pioche achetée. La seconde sortie donne `Won` et deux étages terminés. | `store-02.jpg` et `store-09.jpg` signalent la descente par une alcôve verdâtre. Notre escalier vert dessine quatre marches et un chevron. Le titre de la galerie et le compteur d’étages changent ensemble. [Fiche Microsoft](https://apps.microsoft.com/detail/9wzdncrfhw9g?hl=en-US&gl=US) |
| [07 · Customizer Live](../work/proofs/07-live-customizer.png) | Le brouillard est désactivé au deuxième étage. Le script désactive aussi le chronomètre, vérifie l’export JSON et la graine complète, puis reprend à la même coordonnée avant de terminer. | Le Customizer est propre au prototype. Le gameplay de référence montre des panneaux contextuels qui laissent la carte en arrière-plan. Le panneau de règles suit cette disposition. [Gameplay HD](https://www.youtube.com/watch?v=QFBkUcecXJI) |
| [09 · Marque au doigt](../work/proofs/09-touch-flag.png) | Chromium émule un Pixel 7. Le test active `Flag mode`, touche une case, vérifie la marque et contrôle la largeur de la page. | Le guide de stratégie décrit un mode tablette dédié dans le jeu de référence. Notre mode est accessible directement sous la carte et reste actif entre deux pressions. [Guide de stratégie](https://www.blogordie.com/microsoft-treasure-huntintroduction-and-general-strategies/) |

Les indices ambrés du thème principal utilisent `#FFD16A` sur un sol de base `#20282C`, soit environ **10,4:1** pour ces deux valeurs. Le relief de la terre, les joints de la pierre, le contour du rocher et les pointes gardent des silhouettes distinctes en niveaux de gris. Les écarts les plus visibles avec les références sont l’échelle de 48 pixels par case dans le thème principal, le HUD latéral sur grand écran et la caméra bidirectionnelle.

Le test tactile est une émulation. La preuve couvre les sons déclenchés et l’état du bouton de sourdine par l’interface, sans mesure acoustique. La capture du bonus chronométré et de son retour reste à faire.

## Reproduire les captures

Dans un terminal, exécuter `make serve`. Dans un autre, depuis le dépôt, utiliser un Chromium installé par Playwright.

```sh
npm install --prefix /tmp/treasure-hunt-proof playwright
/tmp/treasure-hunt-proof/node_modules/.bin/playwright install chromium
PLAYWRIGHT_MODULE=/tmp/treasure-hunt-proof/node_modules/playwright node scripts/prove-browser.cjs
```

Le script accepte aussi `CHROMIUM` pour indiquer un exécutable existant et `PROOF_URL` pour changer l’adresse du serveur. Il écrit les PNG dans `work/proofs/`. Seules les captures du prototype sont incluses dans ce répertoire.
