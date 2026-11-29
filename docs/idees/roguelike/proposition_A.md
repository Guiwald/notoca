# La Traversée : une direction rogue-lite pour Notoca

**En bref.** Oui, mais une partie seulement de la formule convient. **La Traversée** (nom provisoire) est une
partie de 12 grilles en trois étapes, sur une petite carte à embranchements. Une seule ressource s'use, les
**braises** : une erreur en coûte 3, un indice 1. Chaque étape finit par un **gardien** annoncé d'avance, dont
la règle ou l'outil changent. D'une partie à l'autre ne persistent que des **crans** de difficulté (des
handicaps) et le **savoir**, suivi par le Carnet. La partie apprend par l'entrelacement, par de courtes
**études** tirées du solveur et par le rappel espacé. Je rejette les reliques et les synergies : dans un jeu à
solution unique, tout pouvoir révèle la solution ou rend la grille triviale.

Conventions : **[lu]** page lue ; **[résumé]** connue par des résumés ou des extraits ; **[non lu]** page
inaccessible. « Mesuré » renvoie à l'essai du §3.4 ; « supposé » désigne mon jugement.

---

## 1. Précédents

### 1.1 Ce qui marche quand le cœur est une déduction

- **L'information complète avant le choix.** Dans *Into the Breach*, on sait toujours où les ennemis vont
  frapper. L'échec ne porte que sur le réseau électrique des villes : une seule mesure de ce qui est grave. Les
  cartes sont dessinées à la main pour éviter les situations sans parade
  ([Game Developer](https://www.gamedeveloper.com/design/reimagining-failure-in-strategy-game-design-in-i-into-the-breach-i-), [lu]).
  **Leçon** : une seule jauge d'échec, et tout ce qui compte est visible avant de s'engager.
- **La ressource, c'est l'acte de jouer.** Pour le créateur de *Desktop Dungeons*, « explorer le donjon est
  devenu en soi une ressource » ([RPG Codex](https://rpgcodex.net/article.php?id=6620), [lu]). **Leçon** :
  la ressource de la Traversée doit naître de la déduction elle-même (erreurs, indices), pas d'une monnaie à
  côté.
- **Le hasard, mais avec un plan** : c'est le mélange que cherche Terry Cavanagh pour *Dicey Dungeons*
  ([Game Developer](https://gamedeveloper.com/design/witch-craft-how-i-dicey-dungeons-i-balances-chance-and-predictability), [lu]).
- **Une échelle de handicaps.** L'Ascension de *Slay the Spire* : 20 niveaux cumulatifs, chacun ouvert en
  battant le boss de l'acte 3 au niveau précédent, tous plus durs, sans aucun bonus
  ([wiki.gg](https://slaythespire.wiki.gg/wiki/Ascension), [lu]). La carte a ses contraintes : un repos avant
  le boss, ni élite ni repos avant l'étage 6, des types différents à chaque fourche
  ([guide](https://kosgames.com/slay-the-spire-map-generation-guide-26769/), [lu], communautaire ; le wiki
  compte 17 étages par acte, pas 15).
- **Le boss qui change une règle.** Chez *Balatro*, chaque mise se termine par une « Boss Blind » à effet
  propre. *The Needle* n'autorise qu'une main, *The Psychic* oblige à jouer 5 cartes. On peut sauter les deux
  premières « blinds » contre un bonus ; on gagne à la mise 8
  ([wiki](https://balatrowiki.org/w/Blinds_and_Antes), [lu]).
- **La graine partagée.** Le générateur de *Hexcells Infinite* tire chaque grille d'une graine à 8 chiffres
  « facile à partager » ([GamingOnLinux](https://www.gamingonlinux.com/2014/09/ambient-puzzler-hexcells-infinite-available-on-linux-today/page=1/), [lu]).
  Dans *Balatro*, une partie à graine ne débloque rien, d'après des joueurs
  ([forum Steam](https://steamcommunity.com/app/2379780/discussions/0/4356744224517616201), [lu], fil de
  joueurs, sans réponse du studio).
- **Des énigmes en série, avec un budget d'erreurs.** La *Puzzle Streak* de Lichess durcit ses problèmes ; une
  erreur y met fin, un saut est permis ([Lichess](https://lichess.org/streak), [lu]). Chaque coup d'une solution
  y est le seul bon, et les problèmes sont notés en Glicko-2 et étiquetés par thème
  ([base](https://database.lichess.org/#puzzles), [lu]), pour s'entraîner thème par thème
  ([thèmes](https://lichess.org/training/themes), [lu]). **Leçon** : la formule marche avec des énigmes à
  solution unique, et les thèmes sont l'équivalent du Carnet.
- **La variété par les règles, pas par la chance.** *14 Minesweeper Variants* génère ses grilles, change les
  règles du démineur et promet que « chaque niveau se finit par la logique » ; l'indice montre où regarder ([Steam](https://store.steampowered.com/app/1865060/14_Minesweeper_Variants/), [lu]).
  *Tametsi* tient la même promesse avec 100 grilles faites main ([Steam](https://store.steampowered.com/app/709920/Tametsi/), [lu]).
- **Le vrai gain persistant est le savoir.** Pour Brendon Bigley, *Good Sudoku* est un rogue-like : chaque
  partie ajoute au stock de stratégies, et l'indice montre la prochaine étape logique en nommant la technique
  ([Medium](https://medium.com/from-the-aether/good-sudoku-is-a-roguelike-11dcc2e92baa), [lu]).

### 1.2 Ce qui grince

- **La devinette revient.** Le mode « Classic » de *DemonCrawl* reste un démineur où la chance pèse ; les
  objets facilitent le jeu, et leur tirage frustre le critique
  ([Indie Hell Zone](https://indiehellzone.com/2022/08/02/demoncrawl/), [lu]).
- **Le chrono pousse à deviner.** Dans *CiniCross* (picross rogue-lite), le dépassement du compte à rebours
  draine la vie. La critique avoue remplir des cases « au feeling » sous la pression, et un objet qui remplit la
  grille à sa place lui gâche le plaisir. Son boss préféré interdit les croix : il lui a montré combien elle
  s'en sert
  ([Thinky Games](https://thinkygames.com/features/i-thought-i-was-good-at-nonograms-but-then-i-got-humbled-by-cinicross/), [lu]).
- **Rationner l'outil de pensée.** *Run of the Nine* (sudoku) reprend la carte de *Slay the Spire*, avec
  autels maudits et boss à cinq modificateurs ; les annotations y sont comptées, et la page ne promet pas de
  solution unique ([Steam](https://store.steampowered.com/app/4858470), [lu]). Pour Notoca, ce serait une
  erreur : « les croix servent à penser » (verdict, §8.2).

**Non étudiés** : *Peglin*, *Cobalt Core*, *Backpack Hero*, *SpaceChem* ; la page de *Luck be a Landlord* est
trop mince.

**Trois règles en sortent.** (a) Le hasard agit **avant** le choix, jamais pendant la déduction. (b) La
progression est faite de **difficulté choisie** et de **savoir**, jamais de puissance. (c) L'outil de pensée
(croix, Brouillon) n'est **jamais** une ressource.

---

## 2. Apprendre en jouant

- **Pratique délibérée.** La définition de 1993 compte quatre critères : un enseignant prescrit l'exercice, le
  but est clair, la rétroaction immédiate, et l'on répète en corrigeant
  ([Ericsson et Harwell](https://frontiersin.org/article/10.3389/fpsyg.2019.02396/full), [lu]). **Pour
  Notoca** : le solveur joue l'enseignant, il sait quelle technique chaque grille exige.
- **Entrelacement et espacement.** Une semaine plus tard, des élèves réussissent bien mieux après une pratique
  mélangée que groupée, et espacée que massée
  ([Rohrer et Taylor 2007, résumé](https://digitalcommons.usf.edu/psy_facpub/1767/), [lu]). Ce sont des
  « difficultés désirables » : la performance à l'entraînement ne reflète pas toujours l'apprentissage durable
  ([Bjork Lab](https://bjorklab.psych.ucla.edu/research/), [lu] ; chapitre de 2011, [non lu]). **Pour
  Notoca** : la campagne est **groupée** (une technique par chapitre) ; la Traversée peut mélanger et espacer.
- **Les écoles d'échecs et le taux de réussite.** La méthode des Steps a des cahiers « Mix » sans thème
  indiqué, plus proches d'une vraie partie ; un entraîneur y vise 60 à 80 % de réussite
  ([blog Lichess](https://lichess.org/@/NoelStuder/blog/the-chess-step-method-explained/QCCUDwgt), [lu], avis
  d'entraîneur). Wilson et al. (2019) trouvent un optimum vers 85 % pour des apprenants artificiels sur des
  tâches à deux choix, et refusent d'en tirer une règle pour l'école
  ([Neuroscience News](https://neurosciencenews.com/learning-optimized-15171/), [lu], presse). D'où une
  simple fourchette : réussir la plupart des grilles, en manquer quelques-unes.
- **Mesurer simplement.** Elo traite chaque réponse comme un match entre l'élève et l'exercice : simple et
  robuste ([Pelánek 2016, résumé](https://muni.cz/en/research/publications/1376317), [lu]). Duolingo est parti
  du système de Leitner (demi-vie doublée après une bonne réponse, divisée par deux après une erreur) avant un
  modèle appris ([Duolingo](https://blog.duolingo.com/how-we-learn-how-you-learn/), [lu] ; Settles et Meeder,
  [non lu]). **Pour Notoca** : pour 11 cartes, des boîtes de Leitner suffisent.
- **Exemples travaillés, puis estompage.** Étudier des exemples résolus aide au début. On y intègre ensuite peu
  à peu la résolution, jusqu'à l'autonomie ([Renkl et Atkinson, résumé](https://asu.elsevierpure.com/en/publications/structuring-the-transition-from-example-study-to-problem-solving--2), [lu]).
  L'**effet de renversement** (Kalyuga et al. 2003, [résumé]) dit qu'une aide utile au débutant peut nuire à
  l'expert. L'étayage doit donc rester **facultatif** et s'effacer.
- **Une rétroaction sur la tâche.** Dans la méta-analyse de Kluger et DeNisi, 607 effets donnent un effet moyen
  positif (d = 0,41), mais plus d'un tiers des interventions **dégradent** la performance. L'efficacité baisse
  quand l'attention passe de la tâche à soi
  ([HUJI, résumé](https://cris.huji.ac.il/en/publications/the-effects-of-feedback-interventions-on-performance-a-historical/), [lu]).
  Hattie et Timperley 2007 : [non lu] au-delà du début du résumé. **Pour Notoca** : on montre la déduction,
  jamais une note du joueur.
- **Les jeux qui enseignent sans mots.** *The Witness* n'écrit aucune règle ; il groupe des panneaux pour en
  enseigner une, et pour Blow, expliquer trop tôt « tue l'épiphanie »
  ([Wikipédia](https://en.wikipedia.org/wiki/The_Witness_(2016_video_game)), [lu]). *Opus Magnum* situe chaque
  solution sur trois histogrammes, contre le monde et les amis, ce qui pousse à optimiser
  ([Engadget](https://www.engadget.com/2018-07-09-opus-magnum-zachtronics-irl.html), [lu]). Le créateur de
  *Baba Is You* part d'une solution « amusante » et remonte vers le niveau
  ([Wikipédia](https://en.wikipedia.org/wiki/Baba_Is_You), [lu]).

**Ce qui s'applique** : des techniques mélangées et espacées ; une réussite élevée mais pas parfaite ; des
exemples à moitié résolus qui s'estompent ; une rétroaction qui montre le pas ; peu de mots.

---

## 3. Ce que « rogue-like » veut dire pour Notoca

### 3.1 Les briques, jugées

| Brique | Plaisir durable | Joueurs rodés | Débutant | Apprentissage | Faisabilité | Verdict |
|---|---|---|---|---|---|---|
| Étapes et gardiens | fort | fort | moyen | moyen | S | **oui** |
| Carte, récompenses **visibles** | fort | fort | fort | fort : on choisit ce qu'on travaille | S | **oui** |
| Braises (erreur −3, indice −1) | moyen | fort | moyen | fort : l'indice coûte moins que deviner | S | **oui** |
| Temps qui fait perdre | faible | moyen | faible | négatif : pousse à deviner | S | **non** (c'est le Chrono) |
| Gardiens en variante | fort | fort | moyen | fort | S, profils prouvés | **oui** |
| Outils retirés | moyen | fort | faible | moyen | S, existe en Lucifer | **oui**, crans hauts |
| Mode **Papier** | fort | fort | non | fort : l'hypothèse | M | **oui**, crans hauts |
| Études | moyen | faible | fort | fort | M | **oui** |
| Reliques, synergies | — | — | — | négatif | M | **non**, sauf la Boussole |
| Monnaie, boutique | — | — | — | — | — | **non** (verdict §11) |
| Brouillard, régions cachées | — | — | — | — | L | **non** : force à deviner |
| Puissance permanente | — | — | — | négatif | — | **non** |
| Crans (handicaps) | fort | fort | moyen | moyen | S | **oui** |

**Risques principaux.** Étapes : la durée. Carte : un choix sans enjeu si une case domine. Braises : la
devinette quand l'indice manque. Gardiens : une variante mal reçue. Papier : la frustration. Études : la
confusion avec des croix. Crans : une échelle trop longue pour la joueuse forte.

### 3.2 Les modificateurs, et qui les vérifie

| Pictogramme | Effet | Vérification | Statut |
|---|---|---|---|
| ×2 | Deux par ligne, 8×8, Paire au plus | profil « dimanche pair » : 90 000 grilles/min | prouvé |
| porc-épic | Piquants longs, 9×9, Paire au plus | profil « dimanche impair » : 45 000/min | prouvé |
| cible | 9×9, Triplet exigé, score de 100 à 120 | profil « Épreuve » : 550/min | prouvé |
| tour | 11×11, Triplet au plus | profil « Chrono palier 11 » : 785/min | prouvé |
| nœud | 11×11, Impasse exigée | profil « Porte » : 74/min, à générer d'avance | prouvé |
| croix, ou croix barrée | croix automatiques données ou interdites, case par case (§4.6) | aucune ; le réglage existe | existe |
| ampoule barrée | sans indice | aucune ; existe en Lucifer et en Chrono | existe |
| feuille et crayon | **Papier** : les pièces ne sont pas vérifiées | aucun changement des solveurs ; voir §3.4 | nouveau, M |
| carte du Carnet | « technique T exigée au moins deux fois » | filtre sur `Grade.uses` dans le générateur | à vérifier (rendement) |
| Phares, Miroir, Monde rond | variantes de la proposition B | nouvelles contraintes dans les **deux** solveurs | plus tard |

Les limites du verdict tiennent : Piquants longs dès 9×9, Deux par ligne en 8×8 en version douce, **pas de
cumul**.

**Mode Papier.** Le jeu garde une pièce fausse qui respecte les règles visibles, au lieu de la refuser. Par
unicité, N pièces qui respectent les règles forment la solution : la victoire se vérifie toujours. L'erreur se
voit quand une contrainte n'a plus de place, et le jeu le signale d'après les seules marques visibles
(`human::broken` sur l'état du joueur) : une règle, pas une fuite. L'oracle du §6.2 disparaît. **Aucune braise
n'est en jeu** : faire payer l'impasse taxerait les croix écrites. L'enjeu est la récompense, si aucune pièce
n'a été retirée ; les hypothèses se posent au Brouillon.

### 3.3 Les rencontres

Chaque case porte sa récompense, **visible avant le choix** (« sans erreur » s'entend pour chacune).

- **Grille** : le pictogramme dit la taille et la technique la plus haute permise.
- **Ardue** : elle exige la technique haute du cran. +2 braises.
- **Repos** : une grille facile, la respiration du verdict (§8.1). +3 braises.
- **Étude** : une grille avancée par le solveur jusqu'au pas qui exige la technique T ; elle finit à la pièce
  suivante. +1 braise.
- **Pacte** : la case suivante se joue sous un handicap affiché (Papier ou sans indice).
  +2 braises : le joueur fort achète de la marge par un risque qu'il maîtrise.
- **« ? »** : une Grille sans pictogramme de technique, comme les cahiers « Mix ».
- **Gardien** : annoncé dès l'entrée dans l'étape, avec un modificateur du §3.2.

**Aucun tirage après coup** : « une récompense parmi trois au hasard » est la boucle que le brief exclut.
**Une seule relique**, la Boussole : une fois, le premier temps de l'indice (le pictogramme seul), gratuit. Un
bouclier qui pardonne subventionne la devinette, une pièce offerte révèle la solution, un objet qui remplit rend
la grille triviale.

**Les études et le verdict §11**, qui rejette les « cases scellées » (des croix d'avance « qu'on confond avec
les croix »). L'étude n'est pas une variante mais un exemple travaillé : ses marques sont les déductions du
solveur. Pas de croix dessinées : les cases exclues sont **voilées** (le voile du §9.7, figé), les pièces
données **gravées**, et rien ne s'efface au toucher. À valider (§6).

### 3.4 Ce que j'ai mesuré

**Méthode.** Un petit programme Rust à part, qui lit le moteur sans le modifier, sur les 530 grilles
**embarquées** (campagnes et réserve libre), sur **un fil** d'ordinateur. Limites : ces grilles sont triées,
pas tirées au hasard, et les pas sont ceux du solveur, pas d'un humain.

**Coût du solveur.** Une résolution complète prend de 0,02 ms (7×7) à 0,34 ms (11×11) en moyenne, 1,65 ms en
Deux par ligne 10×10. Même cent fois plus lente sur téléphone, **une étude se tire sur l'appareil** en moins de
0,2 s.

**Études.** Les techniques avancées servent tôt : avant leur premier emploi, il reste en médiane 10 à 11 pièces
à poser. « Finir la grille » serait presque une grille entière ; l'étude s'arrête donc à **la pièce suivante**.

| Technique T | Grilles où T apparaît | Exercice « jusqu'à la pièce suivante » sans rien au-dessus de T | Pas pondérés (médiane / p90) |
|---|---|---|---|
| Confinement | 504 (95 %) | 15 %, soit environ 76 | 3 / 6 |
| Étouffement | 498 (94 %) | 37 %, soit environ 183 | 9 / 17 |
| Paire | 325 (61 %) | 63 % d'entre elles, soit environ 204 | 4 / 17 |
| Triplet | 146 (28 %) | 61 %, soit environ 89 | 6 / 15 |
| Quadruplet | 92 (17 %) | 51 %, soit environ 47 | 5 / 14 |
| Impasse | 161 (30 %) | toutes, puisque c'est la technique la plus haute | 7 / 17 |

Les pas pondérés excluent Voisines et Complète (poids nul). Le programme vérifie chaque fois que l'état de
départ est vrai et qu'aucune technique plus simple que T n'avance. Avec les 8 symétries, cela fait des centaines
d'études par technique, avant même les réserves du mode. Les rendements les plus faibles sont ceux des crans du
débutant (Confinement, Étouffement) : à confirmer sur des réserves à son niveau. Les formats des boîtes 2 et 3
(§4.5) **n'ont pas été mesurés**.

**Papier.** 1 590 fois, une pièce fausse qui respecte les règles visibles, posée au hasard dans la première
moitié de la résolution, puis propagée par le solveur. La casse devient visible après une médiane de 2 à 3 pas
pondérés (p90 : 10 à 16). Il suffit des techniques 1 à 3 pour la voir dans 57 à 65 % des cas, de l'Étouffement
dans environ 90 % ; de la Paire au Quadruplet dans 7,5 %, une Impasse dans 2,5 %. Sans Impasse, 2,8 % restent invisibles.
Ces chiffres supposent que **toutes** les croix déductibles sont écrites ; un joueur qui en écrit moins voit
l'erreur plus tard. **Lecture (supposée)** : l'erreur se découvre vite et se comprend, c'est dur sans être cruel.
Le mode convient aux gardiens des crans hauts, pas au débutant.

**Devinette.** Erreur 3 braises, indice 1 : sur une contrainte à deux candidates, deviner coûte en moyenne 1,5
braise, plus qu'un indice. C'est **calculé, pas joué** : un indice ne donne pas toujours la pièce en un pas.

---

## 4. Proposition : la Traversée

### 4.1 Le principe

**Trois étapes** de trois rangs à choisir plus un gardien, soit **12 grilles** : de 30 à 60 minutes pour un
joueur rodé (supposé). La partie s'interrompt à tout moment, sauvegardée après chaque geste.

**Les braises** s'affichent en flammes de trois, comme les vies de Lucifer.

- Départ : 4 flammes (12 braises) aux crans 1 à 5, 3 aux crans 6 à 11, 2 au cran 12.
- Pièce refusée : une flamme (−3). Indice entier, en trois temps : une braise (−1). Le Papier ne coûte rien.
- Gains : ceux de la carte (§3.3), sans dépasser le départ. À zéro, la partie s'arrête.
- Avec indices, on n'est jamais bloqué : tant qu'il reste une braise, l'indice reste possible. **Sans indice**
  (cran 12, Pacte « sans indice »), la seule sortie est la devinette, qui coûte une flamme si elle échoue. C'est
  le pari de Lucifer, assumé aux crans hauts seulement.

**La carte** suit des contraintes à la *Slay the Spire* : jamais d'Ardue au premier rang, toujours un Repos au
dernier, des types différents à chaque fourche, au plus un Pacte par étape.

### 4.2 Une partie type, au cran 5

- **Étape I.** Rang 1 : une Grille 8×8 (Paire au plus) ou une Étude de Paire. Le joueur prend l'Étude : la
  grille s'ouvre avec ses cases exclues déjà voilées, il trouve la Paire, pose la pièce qui suit (+1). Rang 2 :
  une Ardue 9×9 ou une case « ? ». Rang 3 : un Repos 7×7 (+3) ou un Pacte « sans indice » (+2).
  **Gardien I** : Deux par ligne 8×8, Paire au plus, précédé au premier passage de la leçon muette du verdict.
- **Étape II.** Grilles 8×8 et 9×9. **Gardien II** : Piquants longs 9×9, Paire au plus.
- **Étape III.** Grilles 9×9. **Gardien III** : 9×9, Triplet exigé, score de 100 à 120.
- **Fin.** Victoire : le cran 6 s'ouvre. Victoire ou défaite, la carte parcourue entre au **Carnet de route**.

Après chaque grille **gagnée**, le jeu rejoue en 3 s son **nœud** : le pas le plus dur du solveur, sa zone et
son pictogramme ; un toucher ouvre la carte du Carnet. Après une grille **perdue**, rien : une partie à graine
peut se rejouer, et le verdict refuse de montrer le nœud d'une grille qui reviendra (§11). La technique passe
seulement en révision.

### 4.3 Les douze crans

Chaque cran ajoute **une** chose, comme l'Ascension, dans les profils prouvés (§3.2) ou à vérifier (§5).

| Cran | Ajout |
|---|---|
| 1 | Grilles de 6×6 à 7×7, Étouffement au plus. 4 flammes, indice à une braise |
| 2 | La Paire entre en jeu, en 8×8 |
| 3 | Gardien I : Deux par ligne 8×8, Paire au plus |
| 4 | Gardien II : Piquants longs 9×9, Paire au plus |
| 5 | Le Triplet aux Ardues ; Gardien III : profil de l'Épreuve |
| 6 | 3 flammes |
| 7 | Grilles 10×10 ; Gardien III en 11×11, Triplet au plus |
| 8 | Plus de Brindilles (§4.6) |
| 9 | Les cases « ? » remplacent les pictogrammes de technique |
| 10 | Gardien III : 11×11, Impasse exigée (profil de la Porte) |
| 11 | Gardiens en Papier |
| 12 | 2 flammes, aucun indice |

**Deux clés par cran**, comme les univers du verdict : gagner le cran précédent, **ou** la campagne (Moyen
fini ouvre le cran 4, Difficile ou l'Épreuve le cran 7, l'accès à Lucifer le cran 10). La joueuse forte n'a pas
à remonter l'échelle. Le cran 12 approche Lucifer, mais sur douze grilles : c'est l'endurance qui s'ajoute.

**Première rencontre.** À la création d'une partie personnelle, une technique dont la carte du Carnet est
fermée est placée d'abord en Étude, avec la phrase de l'indice offerte : la zone proximale, réglée par le
solveur.

### 4.4 Ce qui se gagne, se perd, reste

- **Se gagne** : des braises et le droit d'aller plus loin, dans la partie seulement.
- **Se perd** : la partie, jamais plus ; on rejoue tout de suite.
- **Reste** : les crans ouverts, les boîtes de révision du Carnet (§4.5), et le **Carnet de route** (une page par
  partie : la carte et le chemin, le cran, l'issue, une case par grille, comme le Livre des aurores). Les
  grilles gagnées nourrissent la patine, que le verdict compte « tous modes confondus ».
- **Ne bouge pas** : les étoiles du Sentier, les 12 insignes, les 11 cartes et la règle du tampon. Toute
  extension est une question (§6), pas une proposition.

### 4.5 Comment le mode apprend, et à qui

- **Rappel espacé, compté en parties.** Chaque carte du Carnet a une boîte de Leitner (1 à 4). Elle monte
  quand une grille qui exige la technique est gagnée sans indice, ou son étude réussie sans erreur ; elle
  retombe en boîte 1 quand un indice l'emploie. Elle redevient due après 1, 2, 4 ou 8 **parties**, pas après
  des jours : rien ne récompense le fait de jouer tel jour. Une case qui exerce une technique due porte un petit
  pictogramme du Carnet.
- **Étayage qui s'efface.** Boîte 1 : l'étude part juste avant le pas difficile ; boîte 2 : cinq pas pondérés
  plus tôt ; boîte 3 : grille entière ; boîte 4 : la technique ne paraît plus qu'en case « ? ». Les études
  restent **facultatives** : l'expert les contourne, contre l'effet de renversement.
- **Une chose à la fois.** Le test avec une débutante l'a montré : le tutoriel muet ne suffit pas à faire
  comprendre une règle. Une case n'apporte donc jamais plus d'**une** nouveauté (technique, règle de variante ou
  outil). Sa première rencontre est une étude où cette nouveauté est la seule chose à trouver : zone et
  pictogramme montrés dès l'ouverture, croix automatiques données pour ôter le reste. Pour une variante, l'étude
  part d'un état où le seul pas possible vient de la règle neuve, par exemple une exclusion par saut de
  cavalier (format **non mesuré**).
- **Entrelacement** : une étape mêle toutes les techniques du cran, au contraire des chapitres.
- **Rétroaction** : le nœud montre le pas, jamais un jugement.
- **Hypothèse** : le Papier oblige à faire soi-même l'Impasse et à revenir en arrière ; le Brouillon reste
  permis.

**À qui.** Aux **débutants**, crans 1 à 4 : études, repos, indices bon marché, une technique à la fois. À la
**famille rodée**, crans 5 à 9 : reconnaître sans étiquette, gérer ses braises, aborder les variantes. À la
**joueuse forte**, crans 10 à 12 : se passer de l'oracle, tenir l'Impasse, se mesurer aux autres sur la même
graine.

### 4.6 Les croix automatiques : deux façons de jouer, jamais mêlées

Le test l'a montré : une joueuse débutante vit les croix automatiques comme un « mode triche ». Les scores faits
avec et sans elles ne doivent donc jamais se mélanger. Dans la Traversée, le réglage du joueur ne s'applique pas.

- **Chaque case dit elle-même** si les croix automatiques y sont **données** ou **interdites**, par un pictogramme.
  La carte l'affiche avant le choix, et le code le fixe : deux joueurs d'une même graine jouent dans les mêmes conditions.
- **Par défaut, elles sont interdites.** Elles sont données aux Repos et aux études de première rencontre : on
  n'y regarde qu'une chose.
- **Les Brindilles**, outil à usage limité (une fois par étape), donnent les croix automatiques pour une grille.
  On renonce alors à la récompense de la case, et la case porte 🪄 dans le message et au Carnet de route.
- Une partie où l'on s'en est servi est rangée **à part** (« avec 🪄 »), comme les records séparés du Chrono
  (verdict §6.2).

### 4.7 Le partage

On envoie un **code** et un message, par la même feuille de partage que le défi du jour :

```
Notoca ⛰ 7·K3F9Q2
✅ III · 🔥🔥▫ · ❌ 1 · 💡 2
🟩🟩🟦🟩 🟩🟧🟩🟩 🟩🟩🟩🟩
```

Ligne 1 : cran et code. Ligne 2 : issue, flammes restantes, erreurs, indices. Puis une case par grille dans
l'ordre du chemin : 🟩 propre, 🟧 erreur, 🟦 indice, ⬛ arrêt. Une partie rejouée porte ↺. Ni position ni
couleur, comme au défi du jour ; une case jouée avec les Brindilles porte 🪄.

- **Le code fixe** la version des réserves, le cran, la graine, et la technique et la profondeur de chaque
  étude. Il fixe donc la carte, les récompenses, les croix automatiques de chaque case, chaque grille (rang
  dans la réserve et symétrie) et chaque étude : toute la famille joue la même partie.
- **L'adaptation** n'agit qu'**à la création** d'une partie personnelle, d'après le Carnet du créateur
  (études parmi les cartes dues, premières rencontres, profondeur par boîte).
- **Peut différer** : l'univers, les marques « à revoir » (simple affichage), le chemin, l'usage des
  Brindilles (🪄).
- **Déterminisme** : réserves **épinglées et qui ne font que s'allonger**, comme la liste du défi du jour ; le
  code porte leur version (une version inconnue affiche « mise à jour ») ; une partie en cours **stocke ses
  grilles**, et une mise à jour ne la casse jamais.

### 4.8 L'intégration

- Une tuile sur l'accueil (un cairn), ouverte après le chapitre F2 (supposé).
- Le **Chrono** garde la vitesse, **Lucifer** la grille extrême, le **défi du jour** le rendez-vous. La
  Traversée prend ce que nul ne couvre : l'endurance, le choix, la révision mélangée.
- Les **univers** s'appliquent tels quels ; seuls le cairn et les pictogrammes de case sont à dessiner.
- Le **Carnet** devient le pivot du mode sans changer de règle : seules les boîtes de révision s'ajoutent.

---

## 5. Un plan pour y aller

| Étape | Contenu | Coût |
|---|---|---|
| 0. Essai au générateur | Prolonger l'exemple d'essai du dépôt : un profil par cran et par type de case, le filtre « T exigée deux fois », les études par technique. Environ 720 grilles, de l'ordre de 125 Ko (d'après la liste du défi : 254 Ko pour 1 470). | S |
| 1. **Prototype jouable minimal** | Une étape (trois rangs et un gardien), cran 5 figé, braises, carte, croix automatiques fixées par case, sauvegarde et reprise ; ni études, ni Papier, ni partage. Deux semaines en famille. | M |
| 2. Études | Instantané sur la suite des pas du solveur ; marques voilées et verrouillées ; fin à la pièce suivante ; estompage. | M |
| 3. Papier | Pièce non vérifiée ; impasse visible ; l'indice retire d'abord une pièce fausse (petite extension de l'indice « croix fautive ») ; liste « zéro fuite ». | M |
| 4. Crans, code, message | Les deux clés, la version des réserves, la partie stockée. | M |
| 5. Révision du Carnet | Boîtes de Leitner, marques sur la carte, choix des études. | S |
| 6. Le nœud | Rejeu du pas le plus dur après une victoire. | S |

Ensemble : **L** pour un développeur seul. Rien n'étend les solveurs ni le générateur : les études et le Papier
touchent la partie (`game.rs`) et l'indice, les crans la sauvegarde.

**À vérifier avec le prototype** : la famille veut-elle des parties de 30 à 60 minutes ? Le chemin compte-t-il
vraiment ? Le prix 3/1 rend-il la devinette moins rentable que l'indice en jeu réel ? Le pictogramme de
technique gâche-t-il la découverte ? L'étude voilée se lit-elle ? Le Papier paraît-il juste ?

**À ne surtout pas faire** : un chrono qui fait perdre ; une information cachée qui force à deviner ; un objet
qui pose, révèle ou pardonne ; une monnaie ; un tirage de récompense après coup ; une puissance qui grandit
d'une partie à l'autre ; rationner les croix ; une adaptation invisible qui change une partie partagée ;
cumuler les variantes sans essai au générateur ; faire de la Traversée le seul chemin vers les tampons.

---

## 6. Questions ouvertes pour le propriétaire

1. **La durée** : douze grilles, ou aussi une Traversée courte d'une étape ?
2. **Le Carnet** : les grilles de la Traversée comptent-elles pour le tampon ? Je dirais oui, sauf les études
   et les grilles jouées avec les Brindilles.
3. **Les insignes** : on n'y touche pas, ou le cran 12 en mérite-t-il un treizième ?
4. **Le Sentier** : aucune étoile ne vient de la Traversée, d'accord ?
5. **Le Papier** : accepte-t-on de déroger à « une pièce fausse est refusée », aux crans hauts ?
6. **Les études** : voilées et figées, se distinguent-elles assez des « cases scellées » du §11 ?
7. **Les crans** : les ouvrir aussi par la campagne ?
8. **Une graine de la semaine**, sans récompense ?
9. **L'ouverture** : après F2, ou après tout Facile ? Et le format « étude d'une seule nouveauté » doit-il
   aussi servir au tutoriel ?
10. **Le nom** : Traversée, ou un autre ?
11. **L'envie** : la joueuse forte en veut-elle, ou Lucifer et le Chrono lui suffisent-ils ?

---

## Sources non lues ou lues en partie

Toutes les autres sources sont liées dans le texte et marquées [lu]. Celles-ci ne soutiennent rien seules :

- Bjork et Bjork 2011, chapitre en PDF : https://bjorklab.psych.ucla.edu/wp-content/uploads/sites/13/2016/04/EBjork_RBjork_2011.pdf [non lu, illisible pour mes outils]
- Wilson et al. 2019 : https://www.nature.com/articles/s41467-019-12552-4 [non lu ; lu le résumé de presse]
- Settles et Meeder 2016 : https://aclanthology.org/P16-1174/ [non lu ; lu le blog de Duolingo]
- Kalyuga et al. 2003 : https://ro.uow.edu.au/edupapers/136 [non lu, accès refusé ; connu par résumés]
- Hattie et Timperley 2007 : https://findanexpert.unimelb.edu.au/scholarlywork/334554-the-power-of-feedback [résumé tronqué]
- Rohrer et Taylor, Pelánek, Renkl et Atkinson, Kluger et DeNisi : résumés lus, articles non lus.
