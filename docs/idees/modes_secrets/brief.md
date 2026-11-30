# Brief : des modes secrets dans Notoca

Ce brief est donné tel quel à chaque chercheur. Les chercheurs travaillent chacun de leur côté ; un juge les
départagera.

## Le jeu

Notoca est un jeu de logique original du genre « une pièce par ligne, colonne et région » (le genre du *Star
Battle* à une étoile). Règles, modes, progression et contraintes : lire `docs/idees/roguelike/brief.md`
(sections « Le jeu tel qu'il est », « Pour qui », « Contraintes ») et `docs/idees/verdict.md` (les décisions de
la v1). Depuis : le tutoriel enseigne une règle par écran ; les croix automatiques sont un « mode triche » dont
les scores restent à part (🪄) ; un « Calendrier vivant » décore certains jours de l'année
(`docs/idees/oeufs_de_paques.md`) ; le logo a des lettres qui refusent de se toucher.

Ce que le jeu enregistre d'une partie : l'ordre et l'instant de chaque pose et de chaque croix (`PlaceLog`,
`src/daily.rs`), les erreurs, les indices, le temps, le Brouillon, l'usage des croix automatiques, l'heure
locale, l'univers et les cosmétiques équipés.

## La demande du propriétaire

« Des modes secrets, si on joue d'une certaine façon. Deep dive sur le sujet pour voir comment on pourrait
implémenter ça. »

Autrement dit : des façons de jouer **cachées**, qu'on découvre en jouant d'une manière particulière (un geste,
une suite de coups, une contrainte qu'on s'impose, un moment), et qui ouvrent un mode, une variante, un
habillage ou une surprise.

## Contraintes

- **La logique reste reine** : chaque grille garde une solution unique, trouvable sans deviner. Un mode secret
  qui change les règles doit rester vérifiable par le solveur et le générateur (`src/gen.rs`, `src/human.rs`).
- **Rien à manquer, rien de culpabilisant** : pas de date limite, pas de « 3/12 secrets », pas d'avantage de
  jeu. Une fois découvert, un secret reste accessible (Vitrine ou Almanach), sans dévoiler ceux qui restent.
- **Sans texte ou presque** (six langues) ; découvrable par une famille, avec un indice discret possible.
- **Zéro fuite** : rien ne doit révéler la solution d'une grille.
- **Un seul développeur** : Rust et macroquad, dessin vectoriel par le code, sons synthétisés. Donner le coût
  (S, M, L) et ce que chaque idée demande au moteur.
- Les scores à la main et les scores 🪄 ne se mélangent jamais ; un mode secret qui aide va du côté 🪄.

## Ce qu'on attend

Un document en français, d'environ 3 000 à 5 000 mots :

1. **Précédents**, avec sources : codes et modes cachés (Konami, *Tetris*, la seconde quête de *Zelda*, *Celeste*
   et sa fraise dorée, *Baba Is You*, *Fez*, *Tunic*, *Animal Well*, *The Witness*, *Outer Wilds*, picross et
   sudoku à secrets, Wordle « mode difficile »…). Ce qui fait le plaisir de la découverte, ce qui frustre.
2. **Détecter « une certaine façon de jouer »** : quelles signatures sont possibles avec ce que le jeu
   enregistre (ordre des poses, rythme, croix ou pas, coins d'abord, une grille sans aucune croix, poses dans
   l'ordre des lignes, symétries, temps exact, gestes sur le logo ou l'accueil…), lesquelles risquent de se
   déclencher par hasard, et comment les tester.
3. **Un catalogue** de 15 à 30 idées concrètes : déclencheur, ce qui s'ouvre, effet sur le jeu, coût, risque.
4. **La façon de les montrer** : l'indice discret, la cérémonie de découverte, la place dans la Vitrine ou
   l'Almanach, le partage en famille (un secret qu'on se transmet).
5. **Un premier lot** recommandé et un plan d'implémentation (modules, tests, ce qu'il faut ajouter au moteur).
6. **Questions ouvertes** pour le propriétaire.

Être honnête : ce qui est vérifié, ce qui est supposé, ce qui serait une mauvaise idée.
