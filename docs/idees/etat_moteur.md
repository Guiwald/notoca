# État du moteur (ce qui est déjà construit)

Rust + macroquad, portrait (repère virtuel 720 × 1280), web (WebAssembly) et Android (APK).

## Moteur

- Grilles de 5×5 à 11×11 (masques de 128 bits), `k` pièces par ligne, colonne et région (`k = 1` ; `k = 2`
  prévu par le moteur pour la variante).
- **Solveur exact** : énumère les solutions, vérifie l'unicité.
- **Solveur humain** : 9 techniques, de la plus simple à la plus fine, toujours la plus simple qui avance :
  1. *Voisines* : une pièce exclut ses 8 voisines.
  2. *Complète* : une ligne, colonne ou région qui a sa pièce exclut ses autres cases.
  3. *Dernières cases* : autant de cases libres que de pièces à poser.
  4. *Confinement* : les cases libres d'une contrainte tiennent dans une autre.
  5. *Étouffement* : une pièce sur cette case ne laisserait plus de place à une contrainte.
  6. *Paire* : deux contraintes tiennent dans deux autres.
  7. *Triplet* : trois dans trois.
  8. *Quadruplet* : quatre ou plus.
  9. *Impasse* : supposer une pièce (ou une croix) mène à une contradiction par les techniques précédentes.
  Score de difficulté : somme des poids des pas (0, 0, 1, 2, 3, 6, 10, 15, 25).
- **Générateur** : solution au hasard, régions qui poussent autour, retouches jusqu'à l'unicité, puis
  durcissement facultatif. Mesure sur grilles au hasard : dès 8×8, beaucoup demandent des paires ou des
  triplets ; 5 à 15 % demandent une impasse.
- **Indices** : le prochain pas du solveur humain, avec la zone surlignée et une phrase par technique ; ou la
  croix fautive à retirer.

## Campagnes générées

- **Facile** (50) : 5×5 → 7×7, techniques jusqu'à l'étouffement, scores 5 → 50.
- **Moyen** (50) : 7×7 → 9×9, jusqu'à la paire, scores 20 → 90.
- **Difficile** (50) : 8×8 → 10×10, paires et triplets exigés, scores 45 → 140.
- **Expert** (50) : 10×10 et 11×11, triplets exigés, impasses permises.
- **Lucifer** (30) : 11×11, au moins 2 impasses exigées (plus au fil des niveaux).
- Courbe en dents de scie : tous les 5 niveaux un pic, puis une respiration.
- Temps cible (3e étoile) : 10 s + 0,6 s × cases + 1,4 s × score.

## Partie

- Toucher : case vide → croix ; croix → pièce (vérifiée). Glisser depuis une case vide pose des croix ; depuis
  une croix, les efface. Pièce fausse : refusée, case barrée en rouge, une erreur.
- Annuler illimité, recommencer, pause. Croix automatiques en réglage.
- Fin : 3 étoiles (finie ; sans erreur ; sous le temps cible), record de temps, confettis.
- Lucifer : 3 vies, aucun indice, pas de croix automatiques.

## Univers déjà dessinés (provisoires, couleurs à fixer)

- **Atelier** (géométrique) : pièces en gemmes hexagonales facettées, fond clair à formes pâles.
- **Le Pré** (hérissons) : hérisson de profil (piquants en éventail, museau, œil qui cligne, respire), fond de
  collines, nuages et fleurs.
- **Flotte** (vaisseaux) : petite fusée qui flotte avec flamme animée, ciel étoilé, planète annelée, étoile
  filante.
- Communs : relief des régions, coins arrondis, éclair de la région à la pose, vague des pièces à la victoire,
  confettis, sons de pose sur une gamme pentatonique (timbre par univers).

## Variante à deux pièces

Le générateur sait déjà faire des grilles à 2 pièces par ligne, colonne et région (8×8 à 10×10), à
solution unique, résolues par le solveur humain.

## Pas encore construit

Déblocages, défi du jour (la mécanique de date existe), Chrono, tutoriel sans texte, traductions (français
et anglais seulement), icône.
