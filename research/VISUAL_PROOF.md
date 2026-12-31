# Preuves QA et comparaison visuelle

Chromium **161.0.8219.4**, fenêtres de **1440 × 940 CSS** à densité 2 pour les captures bureau (**2880 × 1880 px**). Le départ utilise le preset livré et la graine 42. Les parcours préparés passent par l’import JSON du Customizer Live et le moteur WebAssembly.

## Comparaison côte à côte

Les images Microsoft sont chargées depuis les sources publiques. Les captures Treasure Hunt proviennent du dépôt. Les deux colonnes montrent des parties et des configurations différentes.

| Microsoft Treasure Hunt | Treasure Hunt | Comparaison |
|---|---|---|
| ![Galerie de la fiche Microsoft Store](https://store-images.s-microsoft.com/image/apps.47995.9007199266247079.5833da30-318a-4f91-a70d-ebe754bce21a.404aff0e-6eee-43be-9c03-c23828b606ee) | ![Halo et cible clavier](../work/proofs/10-circular-lamp-and-keyboard-target.png) | Microsoft conserve le terrain visible autour de la petite lampe portée. Ici, un cercle ambré s’atténue vers la roche froide. Le rayon du moteur et l’occlusion derrière les murs déterminent les éléments visibles. Le panneau latéral garde les ressources à l’écran. |
| ![Carte de repérage de la fiche Microsoft Store](https://store-images.s-microsoft.com/image/apps.44273.9007199266247079.5833da30-318a-4f91-a70d-ebe754bce21a.e7deb1be-0378-494a-b749-cd15e9eb0192) | ![Pioche ciblée et marque de danger](../work/proofs/02-pick-target-and-flag.png) | Microsoft dessine le quadrillage de la carte. Le prototype distingue le point visé et l’aire de l’outil. La capture montre une pioche visant un rocher à côté d’une marque de danger. |
| ![Danger et sortie de la fiche Microsoft Store](https://store-images.s-microsoft.com/image/apps.46280.9007199266247079.5833da30-318a-4f91-a70d-ebe754bce21a.66dedc35-12aa-4748-b000-052a383e75f5) | ![Pointes déclenchées dans le halo](../work/proofs/04-sprung-trap.png) | Microsoft montre un cœur fendu et des débris au moment de l’impact. Ici, les pointes déclenchées, le nombre de cœurs et le message restent visibles après l’effet. |
| ![Boutique de la fiche Microsoft Store](https://store-images.s-microsoft.com/image/apps.48003.9007199266247079.5833da30-318a-4f91-a70d-ebe754bce21a.a9f82e50-9f60-462a-b208-232b94938991) | ![Boutique de la Momie](../work/proofs/05-mummy-shop.png) | Le parchemin sert de fond aux deux boutiques. Le prototype regroupe le portrait en médaillon, le solde et des cartes qui affichent leurs prix, effets et stocks. |
| ![Sortie de la fiche Microsoft Store](https://store-images.s-microsoft.com/image/apps.15057.9007199266247079.5833da30-318a-4f91-a70d-ebe754bce21a.7623890d-235c-4210-a4d4-8f017fd01951) | ![Escaliers et créatures](../work/proofs/12-stairways-and-creatures.png) | La sortie de la référence s’enfonce dans la pierre sous un éclairage vert. Les volées de marches du prototype distinguent le détour doré de la sortie verte. |
| Pas d’écran équivalent dans les références examinées. | ![Customizer Live après modification](../work/proofs/07-live-customizer.png) | La partie rejoue son historique après désactivation du brouillard. Le scénario vérifie aussi la désactivation du chronomètre, le retour au même emplacement et l’export JSON. |

La [fiche Microsoft Store](https://apps.microsoft.com/detail/9wzdncrfhw9g?hl=en-US&gl=US), le [gameplay HD à 00:36](https://www.youtube.com/watch?v=QFBkUcecXJI&t=36s), le [passage sur la dynamite](https://www.youtube.com/watch?v=QFBkUcecXJI&t=133s) et le [premier étage](https://www.youtube.com/watch?v=7yPc7oaAWY4) documentent la lumière portée, la texture des sols, les dégâts et le rythme des actions. Les extraits locaux examinés étaient vidéo seule. La provenance et les autres observations figurent dans [l’étude visuelle](VISUAL_REFERENCE.md).

## Parcours Chromium

- Comparer le [départ livré](../work/proofs/01-bundled-start.png), le [cercle et la cible clavier](../work/proofs/10-circular-lamp-and-keyboard-target.png) et la [nouvelle orientation après un pas au nord](../work/proofs/11-north-facing-and-new-target.png). Le test vérifie aussi la différence de luminance et de température entre deux zones du canvas.
- Poser une marque, utiliser la pioche puis la dynamite, et vérifier leurs réserves. La [preuve d’utilisation](../work/proofs/03-blast.png) affiche le retour d’action et la dynamite à 0/8.
- Déclencher des pointes, acheter une pioche à 12 pièces, puis [descendre à l’étage suivant](../work/proofs/06-next-floor.png). Vérifier [la victoire](../work/proofs/08-expedition-complete.png), le replay des changements de règles, l’export avec la graine sur 64 bits et [le marquage tactile émulé](../work/proofs/09-touch-flag.png).

Avec Playwright et son Chromium disponibles, démarrer le serveur dans un terminal et lancer la preuve dans un autre.

```sh
make serve PORT=8127
PROOF_URL=http://127.0.0.1:8127/ node scripts/prove-browser.cjs
```

## Capture et test PTY

Les captures [Mines classique](../work/proofs/tui-classic.cast) et [Expédition](../work/proofs/tui-expedition.cast) sont des flux asciicast v2 de 100 × 26, lisibles avec `asciinema play`. Le test, intégré à `make check`, exécute les deux modes via leurs points d’entrée habituels. Il vérifie 1,25 seconde sans octet au repos, des actions encadrées par `CSI ?2026h` et `CSI ?2026l`, la mise à jour isolée du chronomètre classique, le redimensionnement et la restauration du terminal. Il rejette toute séquence `CSI 2J` dans le flux. Les replays restent à taille fixe.

```sh
cargo build --release --locked
python3 scripts/prove-tui.py --proof-dir work/proofs
```
