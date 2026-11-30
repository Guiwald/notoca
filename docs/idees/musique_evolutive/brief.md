# Brief : une musique qui monte, du silence à l'explosion (à la manière de *Tetris Effect*)

Ce brief est donné tel quel à chaque chercheur. Les chercheurs travaillent chacun de leur côté ; un juge les
départagera.

## Le jeu

Notoca, jeu de logique « une pièce par ligne, colonne et région, jamais collées » (grilles de 5×5 à 14×14,
solution unique, trouvable sans deviner). Lire `docs/idees/roguelike/brief.md` (« Le jeu tel qu'il est »,
« Pour qui », « Contraintes »), puis :

- `docs/idees/progression_musiques/verdict.md` : la courbe des déblocages et les musiques d'ambiance à
  gagner, avec les réponses du propriétaire au §10 ;
- `src/ambiance.rs` et `docs/idees/progression_musiques/notes_etape4_gemini.md` : le moteur d'ambiance déjà
  écrit (pur, sans macroquad) : une banque de sons synthétisés par univers (moins de 30 s), un séquenceur
  appelé à chaque image, des voix, la courtoisie après une pose, l'effacement à la victoire, la version du
  soir du Pré. Il n'est pas encore branché dans le jeu ;
- `src/sfx.rs` : tous les sons du jeu sont synthétisés par le code au chargement (WAV en mémoire, joués par
  macroquad) : la note de chaque pose (la ligne de la pièce donne sa hauteur, gamme pentatonique), la mélodie
  de victoire (une note par pièce, colonne par colonne) ;
- `src/play.rs` : une partie (poses, croix, erreurs, indices, Brouillon, victoire, Chrono, défi du jour).

Le propriétaire a écouté les cinq ambiances (Pré jour et soir, Atelier, Flotte, Jardin) : il les aime.

## Ce que le propriétaire demande (30/11/2026)

Ses mots, tels quels :

> « Un type d'ambiance de jeu que j'adore au niveau son, musique, c'est *Tetris Effect*. Deep dive pour voir
> comment c'est fait. Notamment qu'au début d'une partie, c'est tout calme, paisible, sans presque pas de son
> ou musique, et plus ça va, plus ça… explose 🙂 mais progressivement. J'adore ! »

Il aime aussi le silence : pas de musique par défaut ; les ambiances sont des cadeaux qu'on allume.

## La question

1. **Comment *Tetris Effect* fait-il** (Tetsuya Mizuguchi, Enhance, Resonair, Hydelic) : la montée
   progressive dans un niveau et d'un niveau à l'autre, les couches qui s'ajoutent, ce qui les déclenche
   (lignes, niveau, temps, la « Zone »), les sons d'action calés sur le tempo, la synesthésie son et image,
   la fin d'un niveau. Avec des sources : entretiens, conférences, analyses, et ce qu'on peut vérifier en
   jouant ou en regardant des parties.
2. **Les précédents et la théorie** : *Rez*, *Lumines*, *Child of Eden*, *Thumper*, *Sayonara Wild Hearts*,
   *Journey*, *Mini Metro*, *Proteus*, *Ape Out*, *Hi-Fi Rush*, *Sound Shapes*, *Electroplankton*…; la musique
   adaptative (couches verticales, enchaînements horizontaux, quantification des sons d'action sur la mesure,
   un paramètre d'intensité), et ce qui fait qu'une montée enchante au lieu de fatiguer.
3. **Pour Notoca** : qu'est-ce qui ferait monter la musique dans une grille de logique, sans chronomètre qui
   presse ? La part des pièces posées, les déductions, les lignes ou régions closes, le temps, l'élan (poses
   rapprochées), la taille et la difficulté de la grille ? Comment partir du presque-silence et finir sur une
   « explosion » à la victoire (qui existe déjà : la mélodie de la grille) ? Les notes de pose calées sur le
   tempo, ou libres ? Ce qui change entre une grille de 5×5 (une minute) et un Lucifer de 14×14 (une heure) ;
   entre le Chrono (une course) et le défi du jour. Le lien avec les ambiances d'univers déjà faites, leurs
   voix, la version du soir.

## Contraintes

- **Zéro fuite** : la musique ne doit jamais renseigner sur la solution. Elle peut suivre ce que le joueur
  a fait (ses pièces justes, ses croix), jamais ce qui reste à trouver, ni réagir différemment à une pose
  juste et à une pose fausse au-delà de ce que le jeu montre déjà (une pose fausse est refusée, avec une
  erreur). Penser au futur mode « Papier », où une pièce fausse mais conforme aux règles reste posée : la
  musique ne doit pas la trahir.
- **Rien qui presse ni qui culpabilise** : un jeu de logique, joué en famille ; pas de musique qui stresse un
  débutant ; les scores avec croix automatiques (🪄) restent à part.
- **Silence par défaut**, un seul interrupteur « Ambiance » ; respect du volume des effets et de la mélodie ;
  Animations réduites : rien qui clignote au rythme.
- **Tout par le code** : aucun fichier audio ; synthèse au chargement ou à la demande ; au plus environ 30 s
  de sons décodés par ambiance (sur Android, chaque seconde décodée coûte environ 350 Ko) ; macroquad 0.4
  (jouer un son, son volume, pas de traitement en temps réel) ; web (wasm) et Android ; un seul développeur.
- **Les six langues** : le moins de texte possible.

## Ce qu'on attend

Un document en français, d'environ 3 000 à 4 500 mots :

1. **Comment fait *Tetris Effect***, avec sources, et ce qui est vérifié ou supposé.
2. **Les précédents** et ce qu'on en retient (ce qui enchante, ce qui fatigue).
3. **La proposition pour Notoca** : le paramètre d'intensité (ce qui le fait monter, sa courbe selon la
   taille de la grille et le mode), les couches et leur ordre d'entrée, le tempo et la quantification des
   poses, la victoire, les erreurs et les indices, la reprise d'une partie, le lien avec les ambiances et les
   voix déjà prévues, la version du soir.
4. **Ce que cela demande à `ambiance.rs`, `sfx.rs` et `play.rs`** : mémoire, calcul, temps de chargement,
   et comment le tester (dont une audition hors jeu en WAV, comme l'étape 0).
5. **Un plan** en étapes, avec coûts (S/M/L), et ce qu'il ne faut pas faire.
6. **Questions** pour le propriétaire (cinq au plus).

Être honnête : ce qui est vérifié, ce qui est supposé, ce qui serait une mauvaise idée.
