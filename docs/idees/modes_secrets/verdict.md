# Verdict du juge : les modes secrets

Ce document tranche entre les propositions A et B sur `modes_secrets/brief.md`. Les décisions de la v1
(`docs/idees/verdict.md`, cité « v1 §… ») et les règles du Calendrier vivant (`docs/idees/oeufs_de_paques.md`)
ne se rediscutent pas. Deux précisions du propriétaire comptent : des modes secrets « si on joue d'une
certaine façon » ; les cartes postales (une région qui dessine une forme) sont en cours au générateur.

Conventions : **[vérifié]** lu à la source ou dans le code ; **[mesuré]** compté par moi, avec un programme
hors du dépôt qui lit le moteur ; **[supposé]** jugement sans essai ; **[mien]** idée que j'ajoute. Code lu au
commit `86b2ae9` (30/11/2026) ; la version publiée est `v1.0.0`.

---

## 1. La réponse courte

Trois secrets d'abord, trois vraies façons de jouer, sans avantage, montrés seulement à la fin d'une grille
ou sur l'accueil. **La Gamme** : gagner à la main une grille d'au moins 8×8, sans erreur, en posant les
hérissons de haut en bas ; chaque ligne ayant sa note, le geste joue une gamme qui monte, et il ouvre le
timbre **Carillon**. **Sans croix** : gagner à la main une grille d'au moins 9×9 sans une seule croix de
réflexion ; il ouvre **le Papier**, des pièces non vérifiées dans la réserve libre, avec un tableau à part.
Le Papier, accepté pour les gardiens de la Traversée « plus tard », est ainsi avancé, et les deux partagent
le même code. **La grille du logo** : la 4×4 de l'accueil se joue, et la gagner fait sauter les lettres.
Avant tout, un socle de détection pur, livré **muet** deux semaines. Ensuite la Rafale, la Descente et une
Rigueur corrigée (lot 2), puis le Monde rond après un essai au générateur (lot 3). J'écarte ce qui n'est pas
une façon de jouer (symétrie de la grille, hasard de l'horloge), ce qui donne un avantage, ce qui lit le
Brouillon, et les gestes qui n'ouvrent rien d'utile. Je suis surtout A, qui mesure et signale ce qu'il n'a pas
lu. B apporte le mode non vérifié et son précédent, la croix « en attente » qui détecte une partie sans
croix, la clé de la Vitrine et un déclencheur sur le logo pour le Monde rond.

---

## 2. Vérification

### 2.1 Les sources

Dix-neuf liens, d'abord ceux qui portent une décision. Trois pages de Wikipédia n'ont été lues que sur
leurs 100 000 premiers caractères : « non trouvé » ne veut pas dire « faux ».

| Source | Prop. | Ce qu'on lui prête | Verdict |
|---|---|---|---|
| TetrisWiki, *Tetris* (Game Boy) | A | Bas + Start : vitesse + 10, aucun gain de score, cœur dans le nom du record | Exact |
| Hard Drop, même jeu | B | cœur affiché près du niveau, dix crans de plus | Partiel : le cœur près du niveau non trouvé |
| Wiki Celeste, Golden Strawberry | A | sans mourir ; teinte dorée au menu ; l'ailée sans dash | Exact |
| Wiki Celeste, Strawberries | B | l'ailée dorée dès une sauvegarde neuve | Non trouvé (la page traite des fraises rouges) |
| Wiki Celeste, Variant Mode, Cheat Mode | B | ouvert tard, ou par un code au Prologue | Exact |
| Wikipédia, *Wordle* | A, B | mode difficile ; l'astérisque (B) | Règle exacte ; astérisque non trouvé |
| Nerdschalk | A | « 3/6* » au partage | Exact |
| NetHack Wiki, Conduct | A | suivies d'office, `#conduct`, sans récompense | Exact |
| TetrisWiki, Secret Grade | A | un « > » de trous, puis perdre | Exact |
| Wikipédia, *Mario's Super Picross* | B | Wario : sans vérification ; outil d'hypothèse ; Ultra, EX | Partiel : sans pénalité ni avertissement ; le reste non trouvé |
| Picross Wiki, *Mario no Super Picross* | B | « ? Start / ? End » ; Ultra puis EX | Exact |
| Picross Wiki, *Picross S* | B | badge « No Assist » | Exact |
| GDC Vault 1029384 | B | conférence de 2023 sur les secrets de *Tunic* | Exacte ; la Sainte Croix non trouvée |
| Zelda Wiki, Second Quest | B | nommer sa partie ZELDA | **Inaccessible** (403), absent de Wikipédia : non vérifié |
| Wikipédia, *The Witness* | A, B | fin alternative par un puzzle du début ; l'épiphanie (A) ; le soleil sur un cadre (B) | A presque exact (un puzzle d'environnement, pas un panneau) ; le soleil non trouvé |
| minesweepergame.com, xyzzy | A | pixel blanc sur case sûre, noir sur mine | Exact |
| Wiki Minecraft, Easter eggs | A | Dinnerbone, jeb_, « Minceraft » à 0,01 % | Exact |
| Thinky Games, *Animal Well* | B | trois couches, puis une quatrième | **Lien mort** (404, article déplacé) ; trois couches confirmées par un extrait |
| Wikipédia, *Fez* | A, B | force brute en une semaine ; Ars « décevante » (A) ; lunettes 3D (B) | Force brute exacte ; Ars dit « anticlimactique » ; lunettes non trouvées |

**Conséquences.** Aucune décision ne repose sur une source fausse. L'astérisque de Wordle, précédent du
« ✦ » de B, tient par la source de A ; le mode Wario, précédent du Papier, par le Picross Wiki. Le « tous
vérifiés » de B est trop fort : trois attributions manquent dans la seule page citée (le cœur, l'astérisque,
le soleil), quatre dans celle que j'ai lue parmi plusieurs, ZELDA reste invérifiable et un lien est mort. A
dit ce qu'il n'a pas lu.

### 2.2 Les affirmations sur le moteur

Mesures sur les grilles **à une pièce** : 467 des 530 grilles embarquées, 1 365 des 1 470 défis. Les grilles
« Deux par ligne » ne sont pas mesurées, et les déclencheurs les excluent.

| Affirmation | Prop. | Ce que j'ai vu ou mesuré | Verdict |
|---|---|---|---|
| `PlaceLog` : (case, marque) des pièces justes, ordre de pose finale, sans instants ni croix ; il survit à la reprise | A, B | `daily.rs`, `Play::persist` | Exact |
| La reprise perd l'ordre des croix, `history` et le Brouillon | A, B | `Resume` garde l'ensemble des croix, pas leur ordre | Exact |
| `placed_at` lit `self.t`, qui avance en pause et au Rideau | B | `elapsed` n'avance qu'en jeu | Exact : un rythme lirait `elapsed` |
| Un toucher barre, le second pose : « zéro croix » littéral impossible | A, B | `Board::tap` | Exact |
| Couper le Brouillon efface ses pions ; Brouillon allumé, aucun toucher ne pose de vraie pièce | — | `play.rs` | **[mien]** : « recopier son Brouillon » se fait de mémoire |
| Une note par ligne, la plus grave en haut ; mélodie de fin colonne par colonne | A, B | `sfx.rs`, `finish` | Exact |
| L'ordre du solveur ne balaie jamais | A | 0 sur 467 et 0 sur 1 365, lignes ou colonnes, dans les deux sens, même en ordonnant librement les pièces d'un même pas ; préfixe moyen : 0,3 pièce | Exact [mesuré] |
| Le solveur barre après sa première pièce | A | 467/467 et 1 365/1 365 | Exact [mesuré] |
| Chaque pièce du solveur est la dernière case libre d'une contrainte d'après ses marques | A | aucune exception sur 15 027 pièces ; 0,012 µs par test | Exact [mesuré] |
| Le logo n'a pas de solution ; une case le répare (unique, score 14) | A | 0 solution dans `v1.0.0` ; corrigé au commit `165d048` : la solution dessinée, score 14 | Exact ; à épingler par un test |
| Solution symétrique : 11,1 % (A), 11,2 % « à 180° » (B) | A, B | 151/1 365 toutes symétries (59 à 180°) ; 164/1 470 à 180° avec les dimanches « Deux par ligne », **tous** symétriques | Exacts, sur deux dénominateurs |
| Deux coins opposés : 2,8 % (A), 2,6 % (B) | A, B | 38 défis | Exact |
| Tore : 10, 36, 322, 2 832, 27 954 placements (5×5 à 9×9) | A, B | recompté | Exact |
| Anti-alfil : 10, 32, 164, 1 290, 10 404 | B | exact seul ; ajouté aux Piquants longs : 0 jusqu'en 8×8, 2 en 9×9 | Vide cumulé |
| Tore : « seul `Geom::nbr` change » | B | `human.rs` ne lit que `nbr`, mais `exact.rs` doit relier la dernière ligne à la première et `gen::place_row` code le voisinage en dur | Incomplet ; A cite `place_row` |
| `secret:*` passe par `owned`, la cérémonie et le code de secours | A, B | `next_ceremony` ne présente que ce que `collection::parse` reconnaît ; le code encode toute la sauvegarde | Exact, en ajoutant `secret:` à `parse` |

### 2.3 Un constat hors du sujet

En 8×8, « Deux par ligne » n'admet que **deux placements** sans contact, tous deux symétriques [mesuré] :
les 105 dimanches pairs du défi n'ont que deux solutions distinctes. Qui le remarque résout ces grilles par
le motif, sans déduire. La leçon d'E2 et le gardien « Deux par ligne » 8×8 de la Traversée sont touchés. Cela
mérite une décision à part (en 9×9, on compte 664 placements). Ici, une conséquence : un secret fondé sur la
symétrie se déclencherait un dimanche sur deux.

---

## 3. Les notes

De 0 à 3 par critère ; la faisabilité porte le coût ; le risque est inversé (3 = peu de risque). Sur 21.

| Idée | Origine | Plaisir | Rodés | Débutant | Appr. | Faisab. | Cohér. | Risque | Total | Décision |
|---|---|---|---|---|---|---|---|---|---|---|
| La Gamme | A ; signature aussi chez B | 2 | 2 | 2 | 1 | 3 (S) | 3 | 2 | 15 | lot 1 |
| Sans croix, qui ouvre le Papier | A ; détection et mode aussi chez B | 3 | 3 | 1 | 2 | 2 (M) | 2 | 2 | 15 | lot 1 |
| La grille du logo | A | 2 | 1 | 3 | 0 | 3 (S) | 3 | 3 | 15 | lot 1 |
| La Rafale | A ; signature aussi chez B | 2 | 2 | 1 | 2 | 3 (S) | 3 | 2 | 15 | lot 2 |
| La Rigueur, refus sans erreur | A | 1 | 1 | 2 | 3 | 3 (S) | 1 | 2 | 13 | non telle quelle |
| La Rigueur, refus compté comme erreur | A corrigé | 1 | 1 | 2 | 3 | 3 (S) | 3 | 2 | 15 | lot 2, sur demande |
| La Descente | A | 1 | 2 | 2 | 1 | 3 (S) | 3 | 2 | 14 | lot 2 |
| Le Monde rond | A, B | 3 | 3 | 1 | 2 | 1 (L) | 2 | 2 | 14 | lot 3, après essai |
| Encre indélébile | B | 2 | 2 | 1 | 1 | 3 (S) | 3 | 2 | 14 | en réserve |
| Funambule ; Une seule flamme | A ; B | 2 | 2 | 0 | 1 | 3 (S) | 2 | 2 | 12 | non |
| ✦ dans le message du défi | B | 2 | 2 | 1 | 0 | 3 (S) | 1 | 2 | 11 | question |
| Sculpteur ; Cascade | B | 1 | 2 | 0 | 2 | 3 (S) | 2 | 1 | 11 | non |
| L'Encre ; Sans filet par le Brouillon | A ; B | 2 | 2 | 0 | 1 | 2 (S-M) | 0 | 1 | 8 | mode repris, déclencheur non |
| Miroir ; moments du chrono | A | 2 | 1 | 2 | 0 | 3 (S) | 1 | 1 | 10 | non |
| L'Envers ; Miroir du jour ; ACOTON | A ; B | 1 | 0 | 1 | 0 | 3 (S) | 1 | 2 | 8 | non |
| Salle d'étude 🪄 | B | 1 | 0 | 2 | 2 | 3 (S) | 1 | 1 | 10 | non |
| Mains nues | B | 2 | 2 | 0 | 0 | 3 (S) | 0 | 1 | 8 | non |
| Gravure | B | 1 | 0 | 2 | 0 | 3 (S) | 0 | 2 | 8 | non comme secret |
| Encre fantôme ; Coup d'œil ; Métronome | B | 1 | 2 | 0 | 0 | 2 (S-M) | 1 | 1 | 7 | non |
| Piquants en croix ; Girouette | B | 1 | 1 | 0 | 0 | 1 (M) | 0 | 1 | 4 | non |

**Ce que vaut l'accord.** L'ordre des lignes, la partie sans croix et le logo sont des exemples du brief :
leur reprise pèse peu. Le vrai signal est ce que le brief ne suggérait pas et que les deux ont trouvé seuls :
`PlaceLog` garde moins que ce qu'on croyait ; le piège du double toucher ; un mode aux pièces non vérifiées ; le
lien entre l'ordre de pose et la mélodie ; rien de visible avant le premier secret ; un module de détection
pur ; rien qui compte fait avec 🪄. **Quand ils s'opposent, je suis A** : B donne des avantages (Mains nues),
lit le Brouillon, change le message partagé dès le premier lot, fait des secrets de deux fonctions prévues pour
tous (la Course, le code de grille) et sous-estime le coût de son mode sans vérification.

---

## 4. Les secrets retenus

### 4.0 Règles communes

- **À la main** : rien ne compte avec les croix automatiques (`auto_used`), ni au tutoriel, ni au Chrono.
- **Une pièce par ligne** : les grilles « Deux par ligne » ne déclenchent rien (§2.3).
- **Jamais pendant une grille** : la révélation se fait sur l'écran de fin (sur l'accueil pour le logo).
  Aucun effet nouveau pendant une grille : ni le « frisson » de B, ni la ligne qui reparaît de A.
- **Aucun avantage** : un habillage, ou un mode plus dur avec son tableau à part.
- **Zéro fuite** : aucun détecteur ne lit la solution avant la victoire, ni le Brouillon.
- **La reprise** : l'état des détecteurs (quelques octets) va dans `Resume` ; absent d'une vieille sauvegarde,
  la grille ne déclenche rien.

### 4.1 La Gamme

- **Déclencheur** : victoire sur une grille à une pièce d'au moins 8×8, Piquants longs compris, sans croix
  automatiques, sans erreur ni indice. Les pièces du `PlaceLog` final sont dans l'ordre des lignes 0 à N − 1.
- **Par hasard** :
  - dans l'ordre du solveur : 0 sur 342 grilles embarquées d'au moins 8×8, 0 sur 735 défis [mesuré] ;
  - dans un ordre tiré au hasard : 1/N!, soit 0,0025 % en 8×8 [calcul] ;
  - le vrai risque est une **habitude** : résoudre de tête, puis taper dans l'ordre de lecture. Elle ne se
    mesure pas hors ligne, d'où le mode ombre (§6). Si elle paraît, le plancher passe à 9×9.
- **Ce qui s'ouvre** : le timbre **Carillon**, cinquième jeu de 15 notes, pour tous les univers. Idée de B en
  plus : sur l'écran de fin, toucher une pièce joue sa note. C'est un son, pas l'univers « Boîte à musique »
  rejeté (v1 §11).
- **Comment il se montre** : l'indice existe déjà, c'est la note de chaque ligne ; trois poses dans l'ordre
  sonnent comme un début de gamme. La cérémonie rejoue le geste, ligne par ligne : un joueur sans le son
  comprend aussi.
- **Partage** : « pose les hérissons de haut en bas sur une grande grille ».
- **Moteur et sauvegarde** : rien au moteur ; `secret:gamme` et sa date dans la sauvegarde ; un réglage de
  timbre et une banque de notes de plus (S).

### 4.2 Sans croix, qui ouvre le Papier

- **Déclencheur** : victoire sur une grille à une pièce d'au moins 9×9, sans croix automatiques, erreur,
  indice ni Brouillon ; aucun glissé qui change une case, ni Annuler ni Refaire ; chaque croix est suivie, au
  geste suivant, d'une pose sur la même case (la croix « en attente » de B).
- **Le nom** : « Sans brindille » (A) prête à confusion, la Traversée appelant « Brindilles » les croix
  automatiques.
- **Par hasard** : le solveur barre toujours avant de poser, donc 0 [mesuré]. Chez un humain, c'est l'habitude
  probable de la joueuse la plus rapide [supposé], et c'est voulu : le déclencheur choisit ceux pour qui le mode est fait, et un
  débutant ne l'atteindra pas. Le mode ombre dira qui, et sur quelles tailles.
- **Ce qui s'ouvre : le Papier** (le mode Wario, le « Sans filet » de B).
  - Une pièce fausse mais conforme aux règles visibles reste posée ; une pièce qui en touche une autre reste
    refusée avec le fil rouge (règle visible, pas une fuite).
  - La victoire vient quand les pièces forment la solution.
  - Une impasse se signale par les seules marques du joueur (`human::broken`, qui ne lit que pièces et croix).
  - L'indice retire d'abord une pièce fausse, et il compte.
  - Il se joue dans la réserve libre **Facile, Moyen et Difficile**, avec un tableau de temps 📜 ; patine et
    insignes « grilles gagnées » comptent comme dans la réserve.
- **Pourquoi pas plus grand** : sur les grilles embarquées, une pièce fausse se voit avec un p90 de 23 pas
  pondérés en Difficile, 53 en Expert, 95 en Lucifer (verdict de la Traversée). Sur les profils de gardiens,
  le p90 vaut au plus 13, et la casse se voit toujours avant le Quadruplet (`essai_generateur.md` §5).
- **Comment il se montre** : la cérémonie rejoue une pose sans croix ; un pictogramme 📜 apparaît sur l'écran
  de la réserve.
- **Partage** : « fais une grande grille sans une seule croix, et le jeu t'ôte son filet ».
- **Moteur et sauvegarde** : `Board::paper`, l'affichage de l'impasse, l'indice qui retire, le tableau 📜 et
  une grille en cours à part. C'est l'étape 6 du plan de la Traversée, faite une fois pour les deux (M).
- **Si le propriétaire préfère attendre** (question 1) : Sans croix reste muet, compté par le mode ombre, et
  la Rigueur corrigée (§4.4, S) devient le mode du lot 1.

### 4.3 La grille du logo

- **Déclencheur** : toucher la 4×4 de l'accueil. L'animation s'arrête, la grille se vide, on y joue comme
  ailleurs ; une pièce fausse tremble, sans compteur. Quatre pièces gagnent.
- **Par hasard** : fréquent chez un enfant curieux, sans conséquence : c'est un jouet.
- **Honnêteté** : l'animation montre la solution en boucle. Ce n'est pas un défi, c'est le moment *Baba Is
  You* : le mobilier du jeu se révèle jouable.
- **Ce qui s'ouvre** : les lettres de NOTOCA sautent sur un accord ; la carte entre dans la Vitrine.
- **[mien], non mesuré** : elle pourrait aussi ouvrir les **cartes postales des lettres** N, O, T, C, A, déjà
  dessinées dans `cartes.rs` : les lettres du nom deviendraient des grilles. Cela dépend de l'essai des cartes
  postales (question 2).
- **Comment il se montre** : sur l'accueil, tout de suite ; c'est la seule cérémonie hors de l'écran de fin.
- **Partage** : « touche la petite grille au-dessus du nom ».
- **Moteur et sauvegarde** : la grille est juste depuis `165d048` ; un test `logo_unique` doit l'épingler.
  L'icône des « dates à fêter », posée sur cette grille, ne doit cacher aucune case. `secret:logo` (S).

### 4.4 Plus tard

- **La Rafale** (lot 2, S) : victoire à la main d'au moins 7×7, sans erreur ; après la première pièce, aucune
  croix sauf celle qui précède chaque pose. Le solveur la manque toujours [mesuré]. Elle ouvre l'effet de
  victoire « Feu de joie » et partage le détecteur de Sans croix.
- **La Descente** (lot 2, S) : de bas en haut ; la mélodie de victoire rejouée dans l'ordre de tes poses.
  Seulement si la Gamme plaît. La Marée (colonnes) fait doublon.
- **La Rigueur** (lot 2, S, si la famille veut un mode de discipline). Le déclencheur de A reste : chaque
  pièce était la dernière case libre d'une contrainte d'après tes marques. Mais chez A, une pose non forcée
  est refusée **sans erreur** : qui devine ne paie plus ses erreurs, c'est un avantage. Correction **[mien]**,
  non essayée : le refus doit compter
  une erreur, que la pose soit juste ou non : le mode devient strictement plus dur, garde les tableaux
  ordinaires, et ne fuit rien. Le chemin du solveur est toujours admissible [mesuré]. Son public joue déjà
  ainsi : d'où le lot 2.
- **Le Monde rond** (lot 3, L). Déclencheur repris de B : pousser le N de NOTOCA hors du bord gauche jusqu'à
  ce qu'il revienne par la droite. Il demande un essai au générateur (7×7 à 9×9), le masque d'exclusion à
  bords reliés, la dernière ligne reliée à la première dans `exact.rs` et `gen::place_row`, des fantômes de
  bord et une leçon muette.

### 4.5 La présentation commune

- **Cérémonie** : celle de la v1 §4.9 (1,5 s au plus, un toucher l'écourte, « Essayer » et « ✓ »), plus un son
  propre (`Sfx::Secret` : un accord, puis un déclic de serrure, idée commune) et le rejeu du geste par la main
  fantôme du tutoriel (A). Un secret passe avec les déblocages, avant les fêtes et les moments rares. En Mode
  vitesse, le déclic et la carte ; en Animations réduites, une image fixe.
- **Vitrine** : six onglets depuis l'Almanach, pas de septième. Une **petite clé dorée** dans un coin (B),
  absente avant le premier secret (A et B), ouvre le tiroir des seuls secrets trouvés : date, rejeu,
  interrupteur ou lien. Ni total, ni case vide, ni silhouette.
- **Indice** : aucun en lot 1, au-delà de ce qui existe (les notes, le logo animé). Le « rêve du hérisson »
  de A ne vient que si personne ne trouve rien en un mois (question 4). Les rébus de B annonceraient les
  secrets restants : écartés.
- **Partage** : un secret se dit, il ne s'envoie pas. Le message du défi ne change pas (question 5).

---

## 5. Ce qui est écarté, et pourquoi

| Idées | Raison |
|---|---|
| Miroir, deux coins, chiffres égaux, π, 11:11 (A) | Hasard de grille ou d'horloge, pas une façon de jouer. Le Miroir tomberait chaque dimanche pair, et une symétrie dite en famille aide beaucoup. « Miroir » est aussi une variante prévue (v1 §10). |
| Mains nues (B) | Un toucher par pièce au lieu de deux : un gain de temps, donc un avantage. |
| Sans filet par le Brouillon (B), l'Encre (A) | B compare le Brouillon à la solution, contre la liste « zéro fuite ». Les deux font reposer de mémoire. Le mode reste, sous le nom de Papier ; le coût S de B ignore la queue mesurée. |
| Cascade, Sculpteur (B) | La première impose un ordre sans raisonnement nouveau ; dans le second, une croix sur une case de la solution bloque la fin sans dire où. |
| ACOTON, l'Envers, le Miroir du jour (A, B) | Une grille retournée est la même grille. Un défi retourné pour un seul joueur brouillerait la conversation. |
| Encre fantôme, Coup d'œil, Métronome, Girouette (B) | La mémoire, le rythme ou le vertige remplacent la déduction ; l'or, déclencheur d'Encre fantôme, tomberait presque chaque jour pour l'experte [supposé]. |
| Accordéon (A) ; Enluminure, Vitrail, Voile crépusculaire (B) | Petits habillages sans enjeu ; le geste du logo sert au Monde rond ; jouer tard le soir n'est pas une façon de jouer. |
| Piquants en croix (B) | Vide jusqu'en 8×8 avec les Piquants longs ; pas de variante sans essai (v1 §7.1). |
| Gravure (B) | Un réglage n'est pas une façon de jouer, et la lisibilité ne se cache pas. |
| Course, Atelier de graines (B) | Déjà prévus pour tous (v1 §10). |
| Salle d'étude 🪄 (B), Funambule (A), Une seule flamme (B) | Doublons des indices, de l'Épreuve, de la Traversée, des flammes de Lucifer. |
| ✦ au message, frissons, rébus (B) | Format épinglé ; un effet pendant la grille ; ce qui reste se dévoile. |

---

## 6. Le plan

**Règle de travail.** `play.rs`, `save.rs`, `main.rs` et `i18n.rs` n'ont qu'un rédacteur (`plan_v1.md`), et
d'autres chantiers y écrivent en ce moment : `src/secrets.rs` (bibliothèque) peut se faire à part, les
branchements attendent leur tour.

| Étape | Contenu | Coût | Vérifie | Continuer si… / s'arrêter si… |
|---|---|---|---|---|
| 0. Socle | `secrets.rs`, pur : détecteurs mis à jour à chaque toucher, glissé, Annuler, Refaire et Brouillon ; `found(…)` à la victoire ; `Resume.trace` (`#[nserde(default)]`) ; branchements dans `play.rs`. Rien ne s'affiche. | S-M | Tests : l'ordre du solveur sur 467 + 1 365 grilles ne déclenche rien ; une reprise donne le même verdict ; 🪄, tutoriel et Chrono ne comptent pas ; la sauvegarde de la v0.1.1 se relit | Tous verts ; s'arrêter si une ancienne sauvegarde se lit mal |
| 1. Mode ombre | `SaveData.ombre` compte en silence, par secret et par taille, deux semaines. Sans serveur : on lit les compteurs dans le code de secours que chacun envoie une fois. | S | Les habitudes, que la simulation ignore | Gamme et Rafale : au plus un déclenchement par joueur en deux semaines, sinon plancher 9×9 puis 10×10. Sans croix : garder. |
| 2. Logo | Test `logo_unique` ; mode jouable dans `title_logo` | S | Le geste ne vole aucun toucher aux lettres ni aux boutons | Personne ne lance autre chose en touchant le logo |
| 3. Présentation | `Sfx::Secret`, `secret:` dans `collection::parse`, cérémonie et rejeu, clé de la Vitrine, Carillon et pièces qui sonnent | S-M | La liste « zéro fuite » ; aucune cérémonie de secret hors de `finish(true)` et de l'accueil ; pas de clé avant le premier secret | Tous verts |
| 4. Allumer la Gamme et le logo | Une version | S | Une vraie découverte | En un mois, quelqu'un en trouve un, seul ou de bouche à oreille ; sinon, le rêve du hérisson avant tout autre secret |
| 5. Papier, et Sans croix allumé | `Board::paper`, impasse par les marques, indice qui retire, tableau 📜, réserve de Facile à Difficile ; même code pour la Traversée | M | Dur sans être cruel | Sur ses dix premières grilles, la joueuse rapide ne se perd pas plus d'une fois sur quatre (abandon ou indice de retrait). Sinon filtrer la réserve sur la queue (≤ 13 pas), puis retirer Difficile. |
| 6. Lot 2 | Rafale, Descente, Rigueur corrigée si demandée, rêve si besoin | S chacun | — | Seulement si l'étape 4 a montré que la famille trouve |
| 7. Lot 3 | Essai au générateur du tore (7×7 à 9×9), puis le Monde rond | essai S, mode L | Assez de grilles uniques où les bords comptent | 60 grilles par profil en moins d'une heure sur 10 fils, comme la Traversée ; sinon s'arrêter |

**À ne pas faire** : un compteur « x/y » ; un secret daté ; un effet pendant une grille ; un détecteur qui lit
le Brouillon ou la solution avant la victoire ; changer le message du défi sans décision du propriétaire.

---

## 7. Questions au propriétaire

1. **Le Papier avancé** : l'ouvrir dès maintenant comme secret, dans la réserve de Facile à Difficile avec
   son tableau à part, avant les gardiens de la Traversée qui en reprendront le code ?
2. **Les cartes postales des lettres** N, O, T, C, A : réservées à qui a gagné la grille du logo, ou pour tous
   dans l'Almanach, comme prévu ?
3. **Le mode ombre** : deux semaines de détecteurs muets, et chacun envoie une fois son code de secours, qui
   porte les compteurs ?
4. **L'indice** : aucun au départ ; puis, si personne ne trouve en un mois, le rêve du hérisson (le
   pictogramme d'un secret pas encore trouvé, une fois par semaine au plus). Acceptable, ou jamais d'indice ?
5. **Une marque au message du défi** pour un mode secret plus dur (l'astérisque de Wordle) : jamais, ou à
   étudier avec la Rigueur, en changeant exprès le format épinglé ?

## 8. Ce qui est fait (v1.2.0)

- **Étape 0, le socle** : `src/secrets.rs` (la Gamme, Sans croix), la trace dans `Resume`, les branchements
  dans `play.rs` ; tests : le solveur humain ne déclenche rien sur les grilles embarquées d'au moins 8×8.
- **Étape 1, le mode ombre** : `SaveData.ombre` compte en silence, par secret et par taille. Rien ne
  s'affiche ; on le lit dans le code de secours.
- **Étape 2, le logo** : la grille se joue ; test `logo_unique`.
- **Étape 3, en partie** : `Sfx::Secret`, les lettres qui sautent, la clé dorée et le tiroir de la Vitrine.
  Pas encore : le Carillon, les pièces qui sonnent, la cérémonie de l'écran de fin.
- **Attend les réponses du §7** : allumer la Gamme et Sans croix ; le Papier.

