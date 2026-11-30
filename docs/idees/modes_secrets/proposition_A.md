# Des modes secrets dans Notoca : recherche

Réponse au brief `docs/idees/modes_secrets/brief.md`. Conventions reprises des verdicts précédents :

- **[vérifié]** : lu à la source ou dans le code ;
- **[mesuré]** : compté par un programme sur les grilles embarquées ;
- **[supposé]** : jugement ou calcul sans essai.

## En bref

Notoca peut avoir des modes secrets sans trahir ses règles, à trois conditions :

1. **Ne détecter que des façons de jouer voulues**, jamais des habitudes. Les mesures montrent qu'un joueur
   qui pose dans l'ordre du solveur ne déclenche jamais un balayage de lignes. Une vérification en famille
   doit pourtant précéder toute mise en service.
2. **Ne rien annoncer avant la victoire** qui dépende de la solution.
3. **Récompenser par ce qui ressemble au geste.** Poser de haut en bas joue déjà une gamme : le secret
   s'entend pendant qu'on le fait.

Premier lot proposé :

- **la Gamme** ;
- **la Rigueur**, un « mode difficile » à la Wordle ;
- **la grille du logo**, qu'il faut d'abord corriger, car elle n'a aucune solution ;
- **le Miroir**, qui ne se montre qu'après la victoire.

Avant tout cela vient un socle de détection, livré d'abord **en mode ombre** : il compte sans rien
déclencher pendant deux ou trois semaines de jeu en famille.

---

## 1. Précédents

### 1.1 Les codes : un geste qui ne sert à rien d'autre

- **Le code Konami.** Kazuhisa Hashimoto le crée en portant *Gradius* sur NES, parce qu'il trouve le jeu
  trop dur à tester. La suite ↑↑↓↓←→←→BA donne d'un coup toutes les améliorations. On a oublié de le retirer,
  puis on l'a gardé de peur d'introduire des bogues. Il s'est répandu par *Contra* (« les 30 vies ») [vérifié,
  Wikipédia].
  - **Leçon :** un code se transmet de bouche à oreille parce qu'il tient en une ligne.
  - **Contre-leçon :** c'est une triche. Dans un jeu de déduction, il irait du côté 🪄.
- **Tetris sur Game Boy.** Tenir Bas en appuyant sur Start à l'écran titre ouvre les « niveaux cœur » :
  c'est la vitesse du niveau + 10, sans aucun gain de score, et un cœur est permis dans le nom du record
  [vérifié, TetrisWiki].
  - C'est le modèle le plus proche de ce que veut Notoca : **plus dur, sans avantage, avec une marque
    visible**.
- **La seconde quête de *Zelda*.** Elle s'ouvre après la fin du jeu : les lieux et les secrets changent,
  les donjons sont différents, les ennemis plus forts [vérifié, Wikipédia]. Le raccourci (nommer sa partie « ZELDA ») est cité
  partout, mais je n'ai pu lire aucune page qui le décrit [non vérifié].
- ***Minecraft*.** Un nom écrit sur une étiquette change l'apparence d'une créature, jamais son comportement :
  « Dinnerbone » ou « Grumm » la retourne, « jeb_ » rend un mouton arc-en-ciel. Le titre « Minceraft » a
  0,01 % de chances de paraître [vérifié, wiki Minecraft]. Ce sont des secrets de cour de récréation :
  un mot, un effet visible, rien à gagner.

### 1.2 Les conduites : une contrainte qu'on s'impose, comptée en silence

- **NetHack.** Les « conduites » (végétarien, pacifiste, illettré…) sont des limites choisies par le joueur.
  Le jeu les suit **automatiquement**, on les consulte avec `#conduct` et la fin de partie les affiche
  [vérifié, NetHack Wiki]. La page ne décrit aucune récompense : l'honneur suffit.
- ***Celeste*.**
  - La fraise dorée exige de finir un chapitre sans mourir. Elle ne donne qu'une teinte dorée au menu
    [vérifié, wiki Celeste].
  - La **fraise dorée ailée** exige de finir un niveau **sans dash**. C'est exactement « jouer d'une
    certaine façon ».
- **Wordle, mode difficile.** Les lettres révélées doivent servir dans les essais suivants [vérifié,
  Wikipédia]. Le résultat partagé porte un astérisque, « 3/6\* » [vérifié, Nerdschalk ; la page officielle
  du *New York Times* n'a pas pu être lue].
- **Le « Secret Grade » de *Tetris The Grand Master*.** On construit un « > » en laissant exprès des trous,
  puis on perd. Le jeu reconnaît la figure et donne un grade caché [vérifié, TetrisWiki]. C'est un dessin
  fait **avec** le jeu, dans un jeu de réflexion : le plus proche parent d'un « Escalier » dans Notoca.
- ***GoldenEye 007*.** Refaire un niveau sous un temps cible ouvre des options de triche [vérifié,
  Wikipédia]. Ici, la maîtrise ouvre un avantage. Notoca fait l'inverse.

### 1.3 Le savoir comme clé

- ***Outer Wilds*.** Rien ne revient d'une boucle à l'autre, sauf le journal du vaisseau. Apprendre est la
  seule rétroaction [vérifié, Wikipédia].
- ***Tunic*.**
  - Le manuel est éparpillé dans le monde, en écriture inventée. L'auteur visait du « contenu pour personne »
    [vérifié, Wikipédia].
  - La « Sainte Croix » est la croix directionnelle. Des chemins dessinés sur les portes se rejouent comme
    codes : haut, gauche, haut, droite, bas, droite envoie des étincelles vers une fée cachée [vérifié,
    Gamepur].
  - **Leçon :** le code est écrit dans la langue du jeu.
- ***The Witness*.**
  - Des puzzles d'environnement n'apparaissent que du bon point de vue.
  - La « vraie fin » se cache dans un des tout premiers panneaux.
  - Blow refuse d'expliquer tout de suite une idée nouvelle, car cela « tue l'épiphanie » [vérifié,
    Wikipédia].
- ***Baba Is You*.** Tard dans le jeu, le nom `LEVEL` fait de la carte elle-même un niveau [vérifié,
  Wikipédia]. Le mobilier du jeu devient jouable : c'est l'idée de la grille du logo (§3).
- ***Fez* et *Animal Well*.**
  - *Fez* : le monolithe noir a été percé par la communauté en une semaine, **par force brute**. *Ars
    Technica* a jugé la fin « décevante » [vérifié, Wikipédia].
  - *Animal Well* : une énigme demande de réunir les solutions partielles d'au moins cinquante joueurs. Des
    énigmes prévues pour des années sont tombées en un mois [vérifié, Wikipédia].
  - **Leçon :** une famille n'est pas un serveur Discord.

### 1.4 Le contre-exemple : le secret qui fuit

Dans le *Démineur* de Windows, taper `XYZZY` puis Maj+Entrée fait du pixel en haut à gauche un détecteur :
blanc au-dessus d'une case sûre, noir au-dessus d'une mine [vérifié, minesweepergame.com]. C'est un secret
célèbre d'un jeu de déduction, et c'est une **fuite de la solution**. Notoca doit garder la règle
inverse : aucun secret ne dit rien de la solution avant la victoire.

### 1.5 Ce qui plaît, ce qui frustre

| Plaît | Frustre |
|---|---|
| Le secret parle la langue du jeu (codes de *Tunic*, figure de *TGM*) | Une condition sans lien avec le jeu |
| Une marque visible sans avantage (cœur de *Tetris*, astérisque, teinte dorée) | Un avantage, qui dévalue les records |
| Une phrase qu'on se transmet (Konami, Dinnerbone) | Une énigme qui exige une foule (*Fez*, *Animal Well*) |
| Comprendre après coup ce qu'on a fait (*The Witness*) | Une récompense tombée sans savoir pourquoi |
| Le jeu compte en silence (*NetHack*) | Un compteur « 3/12 » qui fait une corvée |

Je n'ai trouvé **aucune source fiable** sur un picross ou un sudoku dont un mode caché s'ouvre selon la
façon de jouer. Je ne cite donc aucun exemple de ce genre.

---

## 2. Détecter « une certaine façon de jouer »

### 2.1 Ce que le jeu enregistre vraiment

Le brief dit que `PlaceLog` garde « l'ordre et l'instant de chaque pose et de chaque croix ». Le code dit
moins que cela [vérifié].

| Donnée | Où | Contenu | Gardée à la reprise ? |
|---|---|---|---|
| `PlaceLog` | `daily.rs` | (case, marque) de chaque pièce **juste**, dans l'ordre de **pose finale**. Marque : indice, erreur ou rien depuis la pièce précédente. Une pièce annulée puis reposée passe à la fin. | Oui (`Resume.log`) |
| `placed_at` | `play.rs` | l'instant de pose de chaque case | **Non**, en mémoire seulement |
| `history` | `play.rs` | (pièces, croix) après chaque geste, **sans instant** (sert au rejeu accéléré) | **Non** |
| `Board` | `game.rs` | erreurs, indices, cases refusées, croix, croix automatiques, `auto_used` | Oui |
| Brouillon | `play.rs` | les pions fantômes ; couper le Brouillon les efface | Non |
| Heure | `platform`, `calendrier.rs` | jour, minute et seconde locales | — |

**Trois conséquences :**

- Aucune croix ni aucun instant ne survit à une reprise.
- Toute signature de rythme, ou de croix, demande soit un journal étendu, soit des **détecteurs
  incrémentaux** dont l'état est sauvé dans `Resume`. Je recommande les détecteurs : quelques octets,
  robustes à la reprise et à l'annulation.
- **Chaque pièce passe par une croix** : un toucher barre, un second pose. « Une grille sans aucune croix »
  n'existe donc pas telle quelle. Il faut une définition exacte, que je donne au §3 (« Sans brindille »).

### 2.2 Les familles de signatures

| Famille | Exemples | Lisible avec |
|---|---|---|
| Ordre de pose | lignes de haut en bas, colonnes, coins d'abord, sauts de cavalier | `PlaceLog`, déjà sauvé |
| Marques | sans croix de réflexion, chaque pièce forcée par ses propres croix | détecteur à chaque geste |
| Rythme | poses à intervalles réguliers, toutes les pièces en rafale à la fin | détecteur (instants) |
| Temps | chrono affiché 1:11, 3:14 ; victoire à 11:11 | fin de partie, heure locale |
| Gestes hors grille | logo, Rideau, accueil, Konami | écran concerné |
| Propriétés de la grille | solution symétrique, deux coins opposés | la solution, **après** la victoire seulement |

La dernière ligne n'est pas une façon de jouer : c'est du hasard de grille. Une solution symétrique est un
indice énorme, donc tout signe avant la victoire serait une fuite.

### 2.3 Mesures

**Méthode.** J'ai écrit un petit programme Rust, hors du dépôt, qui lit le moteur comme bibliothèque, sans
le modifier. Il porte sur :

- les **530 grilles embarquées** : 230 de campagne et 300 de réserve libre ;
- les **1 470 grilles du défi du jour**.

Le « joueur-solveur » pose chaque pièce dès que le solveur humain la déduit.

**Limite :** ce joueur n'a pas d'habitudes. Un vrai joueur peut résoudre de tête une 5×5, puis la taper
dans l'ordre de lecture. Les pièces sont vérifiées, donc **n'importe quel ordre reste toujours possible** :
il suffit de résoudre d'abord avec des croix ou au Brouillon. Les mesures donnent un plancher du hasard,
pas le vrai risque.

| Signature | Résultat | Lecture |
|---|---|---|
| Balayage : lignes ↓ ou ↑, colonnes → ou ← | **0 grille sur 530**, 0 sur 1 470 dans l'ordre du solveur. Il pose en moyenne 0,3 pièce dans l'ordre des lignes avant de s'en écarter [mesuré]. | Jamais par hasard pour un joueur « logique » |
| Balayage, ordre au hasard | 4/n! : 3,3 % en 5×5, 0,56 % en 6×6, 0,08 % en 7×7, 0,01 % en 8×8 [calcul] | **Plancher de taille : 8×8** |
| Chaîne de sauts de cavalier entre poses successives | possible sur 2,8 % des grilles : 11,8 % des Facile, **0 %** de Moyen à Lucifer, 0,1 % du défi ; 0 % en Piquants longs [mesuré] | Injuste : dépend de la grille, à écarter |
| Rafale (aucune croix après la première pièce) | Le solveur pose des croix après sa première pièce sur **530 grilles sur 530** [mesuré] | Jamais par hasard pour un joueur « logique » |
| Un coin dans la solution | 40,5 % ; deux coins opposés 2,4 % (défi : 2,8 %) ; première pièce du solveur dans un coin : 13 % [mesuré] | « Coins d'abord » est injouable une fois sur deux |
| Solution symétrique (demi-tour, quart de tour, diagonales) | 5,8 % des 530 (20 % des Facile, 0 à 5 % au-delà) ; **11,1 % du défi**, soit un jour sur neuf environ [mesuré] | Un « jour miroir », après la victoire |
| Chrono palindrome (1:21, 12:21) | 7 à 10 % des victoires [supposé : temps log-normal, σ = 0,4, médiane de 0,5 à 2 fois le temps cible] | Bien trop fréquent |
| Chiffres tous égaux (1:11, 2:22… 11:11) | 0,8 à 1,2 % [supposé, même modèle] | Un moment rare, pas un mode |
| 3:14 pile | 0,2 % [supposé] | Une ou deux fois par an et par joueur |

**À côté : le logo n'a pas de solution [mesuré].**

- La petite grille 4×4 dessinée sur l'accueil (`title_logo`) pose deux pièces dans une région et aucune
  dans le bloc central. C'est la même grille dans la version publiée (dernier commit) et dans la copie de
  travail.
- En 4×4, il n'existe que deux placements valides, et aucun ne touche le carré central de 2×2.
- Une case changée suffit : celle de la ligne 4, colonne 3, passée à la région centrale. La grille devient
  alors unique, avec la solution déjà dessinée, et le solveur humain la résout avec un score de 14.

**Monde rond (tore) [mesuré].** Le tore est une variante que le verdict de la v1 garde pour plus tard.
J'ai compté les placements d'une pièce par ligne et par colonne, sans contact, bords reliés :

| Taille | 5×5 | 6×6 | 7×7 | 8×8 | 9×9 | 10×10 | 11×11 |
|---|---|---|---|---|---|---|---|
| Tore | 10 | 36 | 322 | 2 832 | 27 954 | 299 260 | 3 474 482 |
| Plan (contrôle) | 14 | 90 | 646 | 5 242 | 47 622 | 479 306 | 5 296 790 |

Les chiffres du plan retrouvent ceux du verdict. Le tore a donc de la place dès 5×5, contrairement aux
Piquants longs. Reste à prouver qu'il donne assez de grilles **uniques**.

### 2.4 Comment les tester

1. **Détecteurs purs.** Un module de bibliothèque `secrets.rs`, nourri d'événements (croix, pose, refus,
   glissé, annulation, Brouillon). Chaque signature a ses tests positifs et négatifs :
   - une inversion casse la Gamme ;
   - une 7×7 ne compte pas ;
   - une reprise en milieu de grille donne le même verdict ;
   - « annuler puis reposer » suit l'ordre final, comme `PlaceLog`.
2. **Non-régression sur les grilles embarquées.** Un test rejoue l'ordre du solveur sur les 530 grilles et
   affirme qu'aucune signature d'ordre ne se déclenche. C'est la mesure ci-dessus, épinglée comme la liste
   du défi.
3. **Mode ombre.** On livre les détecteurs **muets** pendant deux ou trois semaines.
   - La sauvegarde compte combien de fois chacun se serait déclenché, et sur quelles tailles.
   - Un écran de développeur caché montre ces compteurs.
   - On n'allume ensuite que les signatures que personne n'a déclenchées sans le vouloir.
   - C'est la seule façon de voir les habitudes, que la simulation ignore.
4. **Zéro fuite.**
   - Un test affirme que les secrets liés à la solution ne passent dans la file des cérémonies que depuis
     `finish(won = true)`.
   - Un autre affirme qu'un refus de la Rigueur est identique sur une case juste et sur une case fausse.

---

## 3. Catalogue

Toutes les idées respectent ces règles :

- rien à manquer : tout revient ;
- aucun avantage de jeu ;
- des pictogrammes, pas de mots ;
- la révélation se fait sur l'écran de fin, jamais pendant une grille.

Je propose aussi qu'une signature de jeu ne compte que **faite à la main**, sans 🪄. C'est une règle unique
et simple.

### 3.1 Façons de poser

| # | Idée | Déclencheur | Ce qui s'ouvre | Effet sur le jeu | Coût | Risque |
|---|---|---|---|---|---|---|
| 1 | **La Gamme** | Gagner une grille ≥ 8×8 à une pièce, sans erreur, avec les pièces posées ligne par ligne de haut en bas (ordre final du `PlaceLog`) | Le timbre « Carillon » pour les notes de pose, dans tous les univers. C'est un timbre seulement, pas l'univers « Boîte à musique » rejeté par la v1 (§11). | aucun | S | L'habitude de lecture sur petites grilles, d'où le plancher 8×8 |
| 2 | **La Descente** | La même chose de bas en haut | La mélodie de victoire rejouée dans l'ordre de **tes** poses | aucun | S | Faible |
| 3 | **La Marée** | Colonne par colonne, de gauche à droite | L'onde de victoire suit l'ordre de pose | aucun | S | Un doublon possible de 1 : à ne faire que si la famille aime la Gamme |
| 4 | **La Rafale** | Barrer d'abord tout ce qu'il faut ; puis poser les N pièces à la suite, sans aucune autre croix entre elles que celle qui précède chaque pièce sur sa case ; sans erreur, grille ≥ 7×7 | L'effet de victoire « Feu de joie » : les pièces s'allument en chaîne | aucun | S | Faible : dans l'ordre du solveur, des croix suivent la première pièce sur les 530 grilles [mesuré] |
| 5 | **L'Encre** | Couper le Brouillon alors qu'il porte N pions (une hypothèse complète), puis poser ces N cases sans erreur | L'effet « Encre » : les pions deviennent pièces d'un coup de pinceau | aucun | S | Fuite à surveiller : la détection ne lit que des poses vérifiées, jamais l'exactitude des pions |

**Pourquoi la Gamme d'abord.** Chaque ligne a sa note, prise dans une pentatonique de 15 notes, la ligne 1
la plus grave [vérifié, `sfx.rs`]. Poser de haut en bas joue donc une **gamme qui monte**. Trois lignes
posées dans l'ordre sonnent déjà comme un début de gamme : le secret s'annonce lui-même à l'oreille.

### 3.2 Conduites (contraintes qu'on s'impose)

| # | Idée | Déclencheur | Ce qui s'ouvre | Effet sur le jeu | Coût | Risque |
|---|---|---|---|---|---|---|
| 6 | **La Rigueur** | Grille ≥ 8×8 sans erreur, où chaque pièce était la **dernière case libre** de sa ligne, de sa colonne ou de sa région d'après tes marques : croix, cases refusées, exclusions de tes pièces (`Board::implied`) | Un réglage « Rigueur », le mode difficile de Wordle à la façon de Notoca : une pose non forcée par tes marques est refusée **sans erreur**, de la même façon qu'elle soit juste ou non | plus dur | S à M | Un joueur soigneux la déclenche par habitude. Tant mieux : l'option lui ressemble. |
| 7 | **Sans brindille** | Grille ≥ 9×9, croix automatiques coupées, 0 erreur, 0 indice, **aucune croix de réflexion** : chaque croix devient pièce au geste suivant sur la même case, aucun glissé | Le mode **Papier** en réserve libre : les pièces ne sont plus vérifiées, et une impasse est signalée par les seules marques (`human::broken`) | plus dur, tableau à part 📜 | M | La longue queue mesurée par le verdict de la Traversée (p90 de 53 pas pondérés en Expert). Limiter le Papier aux profils Facile et Moyen, ou filtrer les grilles. |
| 8 | **Le Funambule** | 10 grilles de réserve d'affilée, sans erreur ni indice | Une série en réserve où une erreur arrête la série (`sudden_death` existe) ; record = longueur de la série | plus dur | S | Proche de l'Épreuve ; la pression |

Le Papier existe déjà en idée pour les gardiens de la Traversée, accepté « plus tard ». Une seule option de
`Board` servirait aux deux.

### 3.3 Gestes hors grille

| # | Idée | Déclencheur | Ce qui s'ouvre | Effet sur le jeu | Coût | Risque |
|---|---|---|---|---|---|---|
| 9 | **La grille du logo** | Toucher la 4×4 de l'accueil : son animation s'arrête et elle se joue en deux touchers par case | Une mini-victoire : les lettres de NOTOCA sautent | aucun | S | Corriger d'abord une case (§2.3). Précédent : *Baba Is You* |
| 10 | **L'Accordéon** | Pousser toutes les lettres du logo contre un bord : elles ne se touchent toujours pas | Un accord d'accordéon | aucun | S | Aucun |
| 11 | **L'Envers** | Sur un défi **rattrapé** et déjà gagné, tirer le Rideau vers le bas au lieu de le toucher | La même grille dans une des 8 symétries (`daily::symmetry`), sans étoiles ni message | neutre | S | Ne jamais toucher au défi du jour ni au message partagé, tous deux épinglés |
| 12 | **Le Monde rond** | En glissant des croix, sortir du bord et continuer : la ligne reparaît un instant de l'autre côté, sans rien poser. Trois fois. | La variante tore en réserve, de 7×7 à 9×9 | règle nouvelle, vérifiable : seul le masque d'exclusion change | L | Glisser au-delà du bord est aussi une habitude, et la ligne qui reparaît est un effet pendant la grille, ce que l'idée 22 refuse : à n'allumer qu'après le mode ombre, effet discret. Un essai au générateur d'abord ; le verdict la juge peu lisible en 11×11. |
| 13 | Konami (web), sept touchers sur le diorama, NOTACO | — | Déjà au lot 3 des œufs de Pâques | — | — | Ne pas les refaire ici |

### 3.4 Moments (hasard assumé), à l'Almanach

| # | Idée | Déclencheur | Ce qu'on voit | Coût | Risque |
|---|---|---|---|---|---|
| 14 | **Le Miroir** | Solution symétrique (11 % du défi) | **Après la victoire seulement** : un reflet trace l'axe. Le jour entre à l'Almanach, mais **seulement pour ce joueur et seulement s'il a gagné cette grille** (l'archive garde tous les défis jouables). | S | Divulgâcher en famille : dire « c'est un miroir » aide beaucoup |
| 15 | **Les Deux coins** | Deux coins opposés dans la solution (2,8 % du défi) | Les deux pièces se saluent en diagonale ; même règle d'Almanach que le Miroir | S | Faible |
| 16 | **Chiffres égaux** | Chrono final à 1:11, 2:22… 11:11 (≈ 1 %) | Les chiffres dansent 1 s | S | Hasard pur, et c'est voulu |
| 17 | **π** | 3:14 pile (≈ 0,2 %) | L'onde trace un cercle, comme le 14/3 | S | Faible |
| 18 | **L'heure jumelle** | Victoire à 11:11 ou 22:22, heure locale | Une étoile filante | S | Suit l'interrupteur « Calendrier vivant » |

### 3.5 À écarter

| # | Idée | Pourquoi |
|---|---|---|
| 19 | Chaîne de sauts de cavalier | Possible sur 2,8 % des grilles, aucune au-delà de Facile ; interdite en Piquants longs [mesuré] |
| 20 | « Coins d'abord » | 40 % des solutions ont un coin : impossible une fois sur deux [mesuré] |
| 21 | Chrono palindrome comme déclencheur | 7 à 10 % des victoires [supposé] |
| 22 | Attendre 60 s sans toucher (les hérissons s'endorment) | La joueuse rapide réfléchit souvent ainsi sur une grille dure ; et le décor bougerait pendant la grille (règle 3 des œufs) |
| 23 | Dire si le Brouillon est juste | C'est une fuite : le xyzzy de Notoca |
| 24 | Annoncer avant la victoire une propriété de la grille (« jour miroir ») | Fuite : une symétrie divise l'espace de recherche |
| 25 | Grilles 12×12 secrètes | Impossible : les masques sont des `u128`, soit 121 cases au plus [vérifié] |
| 26 | Mode « zen » ouvert par la lenteur | Condescendant pour un débutant |
| 27 | Énigme collective à la *Fez* ou à la *Animal Well* | Une famille n'est pas une foule ; la force brute déçoit |
| 28 | Un secret qui aide (indices en plus) | Il irait du côté 🪄 : sans intérêt comme secret |

Restent aussi rejetés par le verdict de la v1 : diagonales, récifs, haies, girouettes, soleils et lunes, le
cumul des variantes, les Piquants longs sous 9×9.

---

## 4. La façon de les montrer

### 4.1 L'indice discret

Trois indices, sans liste ni compteur :

1. **L'indice qui s'entend.** La Gamme s'annonce d'elle-même (§3.1). Le Monde rond aussi : la ligne de croix
   qui reparaît de l'autre côté est une réponse du jeu à un geste, à la façon de *Tunic*.
2. **Le rêve du hérisson.** Une fois par semaine au plus, un hérisson assoupi sur l'accueil rêve, dans une
   bulle, le pictogramme d'un secret **pas encore trouvé** : un escalier de points, une plume, un rideau
   retourné. Une seule bulle à la fois, jamais une liste ; elle suit l'interrupteur « Calendrier vivant ».
   L'hibernation du lot 2 des œufs n'endort le hérisson que du 1/11 à l'équinoxe de printemps : lié à elle,
   l'indice manquerait cinq mois par an. Il faut donc un petit somme possible toute l'année.
3. **Le secret tient en une phrase** : « pose les hérissons de haut en bas sur une grande grille ». C'est
   ce qui a porté Konami et Dinnerbone.

### 4.2 La cérémonie

On reprend celle des déblocages (verdict v1 §4.9) :

- sur l'écran de fin ;
- 1,5 s au plus, un toucher l'écourte ;
- une seule par écran ;
- deux boutons, « Essayer » et « ✓ ».

S'y ajoutent deux choses :

- **Un son propre** : l'accord de trois notes, puis un déclic de serrure. On reconnaît « un secret » sans
  qu'un mot le dise.
- **Le rejeu du geste.** La main fantôme du tutoriel refait la signature sur une mini-grille : par exemple,
  les pièces reparaissent ligne par ligne sur la gamme. Le joueur **comprend ce qu'il a fait**. Sans cela,
  le secret est une récompense tombée du ciel et ne se transmet pas.

En Mode vitesse, il ne reste que le déclic et la carte. En Animations réduites, une image fixe.

### 4.3 La place dans la Vitrine et l'Almanach

- **Vitrine, onglet 🗝.**
  - Il **n'existe pas** avant le premier secret trouvé : l'existence même des secrets est la première
    découverte.
  - Il ne montre que les secrets trouvés, dans l'ordre de découverte, chacun avec sa date (comme la patine)
    et le rejeu de son geste.
  - Pas de case vide, pas de total, pas de silhouette des secrets restants. Les silhouettes de l'Almanach
    servent aux fêtes, pas aux secrets.
- **Les modes ouverts** (Rigueur, Papier, Funambule, Monde rond) apparaissent comme réglages ou entrées de
  la réserve libre, avec leur pictogramme.
- **Almanach** : les moments (§3.4) s'inscrivent à leur jour, avec « revoir », mais seulement sur les grilles
  que ce joueur a déjà gagnées. L'Almanach montre aussi les jours qu'on n'a pas joués, et l'archive les
  laisse jouer : un « miroir » affiché sur un défi pas encore résolu serait une fuite.
- **Stockage** : des identifiants `secret:gamme`, `secret:rigueur`… dans `owned`. Le code de secours les
  emporte déjà.

### 4.4 Le partage en famille

- Le secret se dit, il ne s'envoie pas : **aucun changement du message partagé du défi**, épinglé par un
  test.
- La carte de la Vitrine, avec son rejeu, sert à **montrer** le geste à un proche, téléphone en main.
- Le Miroir est le seul moment commun à toute la famille le même jour. Il faut en prévenir les joueurs :
  le dire avant qu'un proche ait joué lui gâche la grille.

---

## 5. Premier lot et plan d'implémentation

### 5.1 Le premier lot

| Étape | Contenu | Coût |
|---|---|---|
| 0. Socle et mode ombre | `secrets.rs` (bibliothèque, pur, testé) ; état sauvé dans `Resume` ; compteurs d'ombre ; branchements dans `play.rs`. On livre muet, deux ou trois semaines de jeu en famille. | S à M |
| 1. La Gamme | Lit l'ordre final du `PlaceLog`, sans rien enregistrer de plus ; le timbre « Carillon » | S |
| 2. La Rigueur | `Board::forced(i)` ; le réglage ; le refus sans erreur et sans indice sur la case | S à M |
| 3. La grille du logo | Corriger une case ; le mode jouable de `title_logo` | S |
| 4. Le Miroir | Les symétries de la solution ; l'effet de fin ; le jour noté à l'Almanach | S |
| 5. Vitrine 🗝 et cérémonie | Onglet caché, cartes avec rejeu, son de serrure | S à M |

**Pourquoi ce lot :**

- Il contient un **vrai mode** (la Rigueur), un **habillage** (la Gamme), une **surprise** (le logo) et un
  **moment partagé** (le Miroir).
- Il n'étend ni le générateur ni le solveur.

**Lot 2** :

- Sans brindille et le Papier, en commun avec la Traversée (M) ;
- la Rafale, l'Encre, la Descente, l'Envers, le Funambule et les moments du chrono (S chacun).

**Lot 3** : le Monde rond (L), seulement après un essai au générateur qui donne assez de grilles uniques
de 7×7 à 9×9.

### 5.2 Ce qu'il faut ajouter au moteur

**`src/secrets.rs`** (nouveau, bibliothèque) :

- `enum Secret` ;
- `struct Signes` : quelques booléens et compteurs, mis à jour par `on_cross`, `on_place`, `on_wrong`,
  `on_paint`, `on_undo` et `on_draft_off` ; mise à plat en octets pour la sauvegarde ;
- `fn found(signes, level, issue) -> Vec<Secret>` ;
- `fn symmetries(solution, n) -> u8`, qui reprend la table de `daily::symmetry`.

**`game.rs`** :

- `Board::forced(i)` : vrai si une ligne, une colonne ou une région contenant `i` n'a plus que `i` de
  libre. « Libre » se calcule hors pièces, hors croix (sauf `i`), hors cases refusées et hors `implied()`.
  En Deux par ligne, il reste autant de cases libres que de pièces manquantes.
- `Board::rigueur` : une pose non forcée rend `Tap::Nothing` et un petit refus visuel, le même quel que
  soit `solution`.
- Lot 2 : `Board::paper`, qui garde une pièce fausse légale.

**`play.rs`** :

- appeler les détecteurs dans `handle_tap`, le glissé, Annuler, Refaire et le Brouillon ;
- dans `finish(won)`, appeler `secrets::found`, puis `save.give("secret:…")` et la file des cérémonies.

**`save.rs`** :

- `Resume.signes: Vec<u8>`. Absent dans une vieille sauvegarde, il vaut « inconnu » : aucun secret sur
  cette grille, ce qui est le choix prudent.
- `SaveData.ombre: Vec<(String, u32)>`, et le numéro de version du format.

**`collection.rs`** : les identifiants `secret:*`, l'onglet 🗝 et le rejeu du geste.

**`main.rs`** : le mode jouable de la grille du logo. Région corrigée : ligne 4 = `[3, 3, 2, 1]`.

**`i18n.rs`** : aucun mot nouveau visé.

**Lot 3** :

- `puzzle::exclusion` reçoit un drapeau tore ; toutes les techniques lisent ce seul masque [vérifié] ;
- `gen::place_row` relie la dernière ligne à la première ;
- le dessin ajoute des fantômes de bord.

### 5.3 Tests

- `secrets::tests` : Gamme juste, une inversion, 7×7 refusée, reprise en milieu de grille, annuler puis
  reposer, signature faite en 🪄 qui ne compte pas.
- `secrets::tests::solveur_muet` : l'ordre du solveur sur les 530 grilles ne déclenche ni Gamme, ni
  Descente, ni Marée, ni Rafale.
- `game::tests::rigueur_sans_fuite` : sur une même position, deux cases non forcées, l'une juste et
  l'autre fausse, donnent le même résultat. Et `forced` vaut vrai sur chaque pièce posée par le solveur.
- `logo_unique` : la grille corrigée a une seule solution, celle qui est dessinée.
- `miroir_apres_victoire` : aucune cérémonie de propriété de grille hors de `finish(true)`, et l'Almanach
  ne marque une grille que si ce joueur l'a gagnée.
- La liste « zéro fuite » de la v1 s'allonge de trois lignes :
  - aucun secret lié à la solution avant la victoire, ni dans l'Almanach pour un défi pas encore gagné ;
  - aucun secret ne lit l'exactitude du Brouillon ;
  - le message du défi est inchangé.

---

## 6. Questions ouvertes

1. **L'onglet 🗝** n'apparaît qu'après le premier secret. D'accord, ou faut-il une place discrète dès le
   début ?
2. **La Rigueur et le défi du jour.** Faut-il une marque dans le message partagé, comme l'astérisque de
   Wordle ? Le format est épinglé par un test : c'est un changement de format, à décider. Ses temps vont-ils
   avec les records ordinaires (même grille, plus de contraintes) ou à part ?
3. **Le Papier en secret** (Sans brindille) avant les gardiens de la Traversée, ou seulement après ?
4. **Le rêve du hérisson** comme indice discret : acceptable, ou aucun indice du tout ?
5. **La grille du logo** est aujourd'hui impossible : deux pièces dans une région, aucune dans le carré
   central. La corriger (une case), la rendre jouable, ou garder une « grille impossible » assumée ?
6. **Le Miroir** : accepter le risque de divulgâcher en famille, ou le réserver à la campagne et à la
   réserve ?
7. **À la main seulement** : une signature faite avec les croix automatiques ne compte pas. D'accord ?
8. **Le Monde rond** vaut-il un essai au générateur pour en faire un secret ?

---

## Sources

Lues :

- Code Konami : https://en.wikipedia.org/wiki/Konami_Code
- *Tetris* (Game Boy), niveaux cœur : https://tetris.wiki/Tetris_(Game_Boy)
- *The Legend of Zelda*, seconde quête : https://en.wikipedia.org/wiki/The_Legend_of_Zelda_(video_game)
- *Celeste*, fraise dorée et fraise dorée ailée : https://celeste.ink/wiki/Golden_Strawberry
- *Minecraft*, Dinnerbone, jeb_, Minceraft : https://minecraft.wiki/w/Easter_eggs
- *NetHack*, conduites : https://nethackwiki.com/wiki/Conduct
- *TGM*, Secret Grade : https://tetris.wiki/Secret_Grade
- Wordle, mode difficile : https://en.wikipedia.org/wiki/Wordle
- Wordle, astérisque :
  https://nerdschalk.com/how-to-enable-hard-mode-in-wordle-to-increase-difficulty-how-does-it-work
- *GoldenEye 007* : https://en.wikipedia.org/wiki/GoldenEye_007_(1997_video_game)
- *Outer Wilds* : https://en.wikipedia.org/wiki/Outer_Wilds
- *Tunic* : https://en.wikipedia.org/wiki/Tunic_(video_game)
- *Tunic*, la Sainte Croix : https://gamepur.com/guides/what-is-the-holy-cross-for-in-tunic
- *The Witness* : https://en.wikipedia.org/wiki/The_Witness_(2016_video_game)
- *Baba Is You* : https://en.wikipedia.org/wiki/Baba_Is_You
- *Fez* : https://en.wikipedia.org/wiki/Fez_(video_game)
- *Animal Well* : https://en.wikipedia.org/wiki/Animal_Well
- *Démineur*, xyzzy : https://minesweepergame.com/history/xyzzy.php

Non lues :

- La page officielle de Wordle (*New York Times*) : inaccessible.
- Les pages de Zelda Wiki, de Zelda Fandom et de Giant Bomb sur le nom « ZELDA » : erreurs 403, 402 et 404.
  Le raccourci reste non vérifié.
- La page de The Cutting Room Floor sur le *Démineur* : erreur 526. Elle est remplacée par
  minesweepergame.com.

J'ai aussi lu la page Wikipédia de *Braid*, mais elle ne soutient aucune affirmation de ce document : je ne
la cite pas.
