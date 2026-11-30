# Verdict du juge : la direction rogue-like

Ce document tranche entre les propositions A et B sur le brief `roguelike/brief.md`, retours du propriétaire
compris. Les décisions de la v1 (`docs/idees/verdict.md`, cité « v1 §… ») ne se rediscutent pas : le mode s'y
ajoute. Conventions : **[vérifié]** lu à la source ou mesuré par moi ; **[supposé]** jugement ou calcul sans
essai ; **[mien]** idée ou nombre que j'ajoute, non mesuré.

---

## 1. La réponse courte

Oui, mais seulement la part de la formule qui ne touche pas à la grille. Le mode retenu est **la Traversée**,
nom que les deux chercheurs ont trouvé chacun de son côté. Une partie compte **9 grilles** en trois étapes ;
chaque étape offre deux rangs, à deux cases au choix, puis un **gardien** annoncé dès l'entrée, qui change une
règle ou un outil dans un profil prouvé au générateur (ou à mesurer d'abord, pour les deux premiers crans). Une seule réserve s'use, les **braises** : une
pièce refusée en coûte 3, un indice 1, et la **Boussole** montre une fois par étape le seul pictogramme de la
technique. Chaque case dit d'avance si les **croix automatiques** y sont imposées (Repos, Études) ou
interdites (tout le reste). Le joueur peut les demander une fois par étape, mais la partie est alors marquée
🪄 et rangée à part. D'une partie à l'autre ne restent que dix **crans** de difficulté, des **boîtes de
révision** pour le Carnet et un **Carnet de route**. Le mode apprend par des **études** tirées du solveur (une
vraie grille arrêtée juste avant le pas à trouver), par le mélange des techniques et par une révision comptée
en parties. Un **code** fait jouer à toute la famille la même partie, sans adaptation. Premier pas : un essai
au générateur, puis un prototype de 9 grilles à cran fixe, deux semaines en famille.

---

## 2. Vérification

### 2.1 Les sources

Vingt liens contrôlés, d'abord ceux qui portent une décision.

| Source | Prop. | Ce qu'on lui prête | Verdict |
|---|---|---|---|
| wiki *Slay the Spire*, Ascension | A | 20 niveaux cumulatifs, ouverts par le boss de l'acte 3, sans bonus | Exact |
| wiki *Balatro*, Blinds and Antes | A | *The Needle* : une main ; *The Psychic* : 5 cartes ; mises sautables contre un bonus ; victoire à la mise 8 | Exact |
| Lichess, Puzzle Streak | A, B | difficulté croissante, une erreur finit, un saut permis | Exact ; et pas d'horloge |
| Thinky Games, *CiniCross* | A | le temps dépassé draine la vie ; cases « au feeling » ; l'objet qui remplit gâche ; le boss sans croix | Exact ; le lien entre « feeling » et pression est une lecture de A |
| Steam, *Run of the Nine* | A | carte, autels maudits, 5 modificateurs, annotations comptées, pas d'unicité promise | Exact |
| Kluger et DeNisi, résumé | A | 607 effets, d = 0,41, plus d'un tiers nuisent, moins efficaces quand l'attention va vers soi | Exact |
| RPG Codex ; GamingOnLinux | A | *Desktop Dungeons* : « l'exploration devient une ressource » ; *Hexcells Infinite* : une graine à 8 chiffres à partager | Exact |
| Lichess, méthode des Steps | A | cahiers « Mix » sans indication ; 60 à 80 % de réussite | Exact (avis d'entraîneur) |
| Medium, *Good Sudoku* | A | l'indice montre le pas suivant en nommant la technique | Partiel : le nom n'est pas confirmé |
| Game Developer, *Into the Breach* | A | attaques connues d'avance, cartes faites main, l'échec ne porte que sur le réseau | Exact, sauf « que » : un pilote perdu compte aussi |
| Game Developer, Burgun | B | hasard d'entrée contre hasard de sortie | Exact |
| GDC Vault 1026065, *Into the Breach* | B | *Grid Defense*, seul pourcentage, aurait divisé | **Faux lien** (une conférence sur l'audio) ; rien de ce que j'ai lu ne soutient l'affirmation |
| GDC Vault 1026048, *Slay the Spire* | B | équilibrage par les mesures | **Faux lien** (une conférence sur les effets visuels) |
| Lomas et al. 2013 | B | l'engagement culmine à un défi ajusté | **Contraire**, d'après le résumé lu sur un dépôt universitaire (le DOI renvoie une erreur 403) : les versions faciles retiennent le plus longtemps, et les plus engageantes apprennent le moins |
| Steam : *Let's! Revolution!*, *CiniCross* ; IGF 2011 | B | 92 % d'avis positifs ; nonogrammes sous pression du temps ; prix de *Desktop Dungeons* | Exact |
| Steam, *Nonogueram* | B | il « confirme » le constat du micro-genre | Sort en avril 2027 : il ne confirme rien |
| YouTube : Teikari, Noclip | B | isoler un concept dans une micro-grille | **Invérifiables** (page vide, vidéo introuvable) |

**Conséquences.** B perd sa lecture de Lomas et la « leçon *Grid Defense* » ; celle d'*Into the Breach* tient
par la source de A (tout montrer avant le choix). A est le plus fiable : ses liens disent ce qu'il leur prête,
et il signale ce qu'il n'a pas lu.

### 2.2 Les affirmations sur le moteur

Méthode : un programme Rust hors du dépôt, qui lit le moteur, sur les 530 grilles embarquées, sur un fil.

| Affirmation | Prop. | Ma mesure | Verdict |
|---|---|---|---|
| Résolution complète : 0,02 ms (7×7) à 0,34 ms (11×11), 1,65 ms en Deux par ligne 10×10 | A | 0,028, 0,340 et 2,05 ms en moyenne ; au pire 25,6 ms (×2 10×10), 9,7 ms (Piquants longs 11×11) | Confirmé en moyenne ; au pire 1 à 2,5 s sur un téléphone cent fois plus lent : préparer l'étude pendant l'écran de carte |
| Techniques présentes et rendement des études | A | identiques à l'unité (504, 498, 325, 146, 92, 161 ; études 76, 183, 204, 89, 47, 161) ; 9 à 11 pièces restent avant le premier emploi | Confirmé |
| Papier : casse visible en 2 à 3 pas pondérés (p90 10 à 16), par les techniques 1 à 3 dans 57 à 65 % des cas, par Impasse dans 2,5 % | A | 57,7 % et 2,0 %, médiane 3 ; mais p90 de 41 en tout, 23 en Difficile, 53 en Expert, 95 en Lucifer ; le p90 de A ne se retrouve que sur Facile et Moyen (10 et 16 pas bruts) | **Partiel** : longue queue sur les grandes grilles, là où A veut le Papier |
| `human::broken` juge l'état du joueur | A | ne lit que pièces et croix | Confirmé, zéro fuite |
| Filtre « technique exigée deux fois » | A | `Grade::uses_of` existe ; deux emplois : Paire 196, Triplet 33, Quadruplet 17 | Faisable ; Triplet double rare |
| Liste du défi : 254 Ko pour 1 470 grilles | A | 173 octets par grille | Confirmé ; les 50 à 75 octets de B supposent un format qui n'existe pas |
| Micro-études 5×5 et 6×6, dont Piquants longs | B | 3 000 grilles par taille : Triplet 0 et 0,9 %, Quadruplet 0 ; pas de Piquants longs sous 7×7 ni de Deux par ligne sous 8×8 | **Faux** au-delà de la Paire |
| L'indice ne doit jamais corriger une croix | B | `Board::hint` rend d'abord la croix fautive, comme le veut la v1 §8.1 | **Contraire à la v1** |
| Voisinage et contraintes abstraits ? (question 5 de B) | B | un seul masque d'exclusion par case ; trois genres de contraintes, appariés en dur dans `sets` | Réglé par le code, inutile de le demander |

---

## 3. Les notes

De 0 à 3 par critère ; la faisabilité porte le coût ; le risque est inversé (3 = peu de risque). Sur 21.

| Idée | Origine | Plaisir | Rodés | Débutant | Appr. | Faisab. | Cohér. | Risque | Total | Décision |
|---|---|---|---|---|---|---|---|---|---|---|
| Étapes et gardien annoncé | A, B | 3 | 3 | 2 | 2 | 3 (S) | 3 | 2 | 18 | oui |
| Carte à deux choix, récompense visible | A, B | 3 | 3 | 2 | 3 | 3 (S) | 3 | 2 | 19 | oui |
| Une seule réserve, les braises | A | 2 | 3 | 2 | 3 | 3 (S) | 3 | 2 | 18 | oui |
| Cœurs, Boussoles, Éclats et outils | B | 2 | 2 | 1 | 2 | 2 (M) | 1 | 1 | 11 | non |
| Indice au pictogramme seul | A, B | 2 | 2 | 3 | 3 | 3 (S) | 3 | 3 | 19 | oui |
| Croix automatiques fixées par case, Brindilles 🪄 | A | 2 | 2 | 3 | 2 | 3 (S) | 3 | 2 | 17 | oui |
| Gardiens en variantes prouvées | A, B | 3 | 3 | 1 | 3 | 3 (S) | 3 | 2 | 18 | oui |
| Études tirées du solveur, avec miroir | A (+ B) | 2 | 1 | 3 | 3 | 2 (M) | 2 | 2 | 15 | oui |
| Atelier en micro-grille 5×5 ou 6×6 | B | 1 | 0 | 3 | 2 | 1 (M) | 1 | 1 | 9 | non, sauf petites études (§4.6) |
| Crans à deux clés | A | 3 | 3 | 2 | 2 | 3 (S) | 3 | 2 | 18 | oui, dix |
| Révision en parties (A) plutôt qu'en jours (B) | A | 2 | 2 | 2 | 3 | 3 (S) | 3 | 3 | 18 | oui |
| Mode Papier | A | 2 | 3 | 0 | 3 | 2 (M) | 2 | 1 | 13 | plus tard, filtré |
| Contrat d'allure, Éclats | B | 2 | 3 | 0 | 0 | 3 (S) | 1 | 1 | 10 | non |
| Double Brouillon, Loupe de portée, Compteur | B | 1 | 1 | 2 | 1 | 2 (M) | 0 | 1 | 8 | non |
| Variantes nouvelles (tore, diagonales, coins libres, pierres) | B | 2 | 2 | 1 | 2 | 1 (M-L) | 0 | 1 | 9 | non |
| Code partagé, adaptation coupée | A, B | 3 | 3 | 2 | 1 | 2 (M) | 3 | 3 | 17 | oui |
| Nœud rejoué après une victoire | A | 2 | 1 | 2 | 3 | 3 (S) | 3 | 3 | 17 | oui |
| Revoir la grille après une défaite | B | 2 | 1 | 3 | 3 | 3 (S) | 2 | 2 | 16 | oui, avec ↺ |

**Ce que vaut l'accord.** Carte, ressource, boss et graine sont les exemples du brief : l'accord y pèse peu.
Le signal fort est ce que le brief ne suggérait pas : aucune défaite au chrono, des handicaps sans bonus, un
indice réduit au pictogramme, l'adaptation coupée sur un code, l'exemple travaillé qui s'efface. Quand ils
s'opposent, je suis A : il répond aux retours du propriétaire, mesure et reste dans la v1. B ignore les croix
automatiques vécues comme une triche (« Voie escarpée = sans croix auto » en fait le cas normal), reprend
trois idées rejetées par la v1 et des tailles que le moteur refuse.

---

## 4. Le mode retenu : la Traversée

### 4.1 Le principe

- **Forme** : trois étapes de deux rangs (une case parmi deux), puis un gardien : **9 grilles**. A en voulait
  12, B 7 ; 9 est **[mien]**. Par le temps cible du moteur, une partie au cran 5 (8×8 et 9×9, scores 60 à 120)
  dure environ 15 min au rythme de l'or, 25 au rythme de la 3e étoile, 38 à une fois et demie le temps cible ;
  un débutant au cran 1, au double du temps cible, environ 25 min. Soit **15 à 40 min** **[supposé :
  calcul]**.
- **Braises**, en flammes de trois comme les vies de Lucifer (A) : 4 flammes aux crans 1 à 4, 3 aux crans 5 à
  9, 2 au cran 10. Une pièce refusée coûte une flamme, un indice entier (ses trois temps) une braise. À zéro,
  la partie s'arrête. Deviner entre deux cases coûte en moyenne 1,5 braise, plus qu'un indice (calcul de A) :
  le joueur bloqué a intérêt à l'indice, qui lui apprend quelque chose.
- **La Boussole** : une fois par étape, gratuite, le pictogramme de la technique du prochain pas, sans zone ni
  phrase (relique unique chez A, niveau 1 chez B) : un effort de rappel pour le débutant.
- **Aucune défaite au temps**. **Interruption** : sauvegarde après chaque geste ; une partie en cours garde
  ses grilles.

### 4.2 Les cases

Récompenses affichées **avant le choix**, sans tirage après coup, plafonnées à la réserve de départ.

| Case | Contenu | Croix automatiques | Récompense (finie sans erreur) |
|---|---|---|---|
| Grille | taille et technique la plus haute, en pictogrammes | interdites | aucune |
| Ardue | exige la technique haute du cran | interdites | +2 |
| Repos | grille facile, la respiration de la v1 §8.1 | imposées | +3 |
| Étude | une technique (§4.6) | imposées | +1 |
| Pacte | une Grille sous un handicap affiché : sans indice, ou erreurs à double prix (l'« Écho » de B) | interdites | +2 |
| « ? » | Grille sans pictogramme de technique | interdites | aucune |
| Gardien | un modificateur prouvé (§4.3) | interdites | le passage |

Carte (A) : pas d'Ardue au premier rang, un Repos au moins avant le dernier gardien, deux types différents
par fourche, un Pacte par étape au plus.

### 4.3 Les dix crans

Chaque cran durcit la partie sans rien donner, comme l'Ascension, une ou deux choses à la fois ; j'ai resserré
les douze crans de A **[mien]**. Les débits viennent de l'essai de la v1 (`plan_v1.md`) ; ⚗ marque un profil
à mesurer.

| Cran | Ajout |
|---|---|
| 1 | 6×6 à 7×7, jusqu'à l'Étouffement ; gardiens « carte du Carnet » (Confinement, puis Étouffement exigé deux fois) ⚗ |
| 2 | La Paire, en 8×8 ; gardien III : Paire exigée deux fois ⚗ |
| 3 | Gardien I : Deux par ligne 8×8, Paire au plus (90 000 grilles par minute) |
| 4 | Gardien II : Piquants longs 9×9, Paire au plus (45 000 par minute) |
| 5 | 3 flammes ; Triplet aux Ardues ; gardien III : profil de l'Épreuve (550 par minute) |
| 6 | Grilles 10×10 ; toutes les Grilles deviennent « ? » |
| 7 | Plus de Brindilles ; gardien III : 11×11, Triplet au plus (785 par minute) |
| 8 | Gardien III : 11×11, Impasse exigée (profil de la Porte, 74 par minute, généré d'avance) |
| 9 | Gardiens sans indice (en Papier si l'étape 6 du plan le valide) |
| 10 | 2 flammes, ni indice ni Boussole |

La v1 tient : Piquants longs dès 9×9, Deux par ligne 8×8 en version douce, **pas de cumul**. **Deux clés par
cran** (A) : le cran précédent, ou la campagne (Moyen fini : cran 4 ; trois chapitres de Difficile ou
l'Épreuve : cran 6 ; l'accès à Lucifer : cran 8). La joueuse rapide n'a pas à gravir l'échelle.

### 4.4 Une partie type, au cran 5

- **Ouverture** : la carte, les gardiens en silhouette (×2, porc-épic, cible).
- **Étape I** : une Grille 8×8, ou une Étude de la Paire (carte due) : le joueur prend l'Étude. Puis une Ardue 9×9,
  finie avec un indice (−1), plutôt qu'un Repos. **Gardien I**, Deux par ligne 8×8, précédé la première fois
  de la leçon muette de la v1 §7.1.
- **Étape II** : un Pacte (une 9×9 sans indice possible) plutôt qu'une Grille ; il le finit sans erreur (+2).
  Puis une case « ? ». **Gardien II**, Piquants longs 9×9 : une erreur de cavalier, −3.
- **Étape III** : un Repos contre une Étude du Triplet, puis une Grille 9×9. **Gardien III** : 9×9, Triplet
  exigé.
- **Fin** : la victoire ouvre le cran 6 ; la partie entre au Carnet de route (carte, chemin, une case par
  grille), comme au Livre des aurores.

Après une grille gagnée, le jeu peut rejouer en 3 s son **nœud** (A), le pas le plus dur ; un toucher ouvre sa
carte du Carnet. Après une défaite, on peut **revoir la grille** (B) : la finir hors partie, avec les indices
habituels, sans rien qui compte. La v1 §11 refuse le nœud après une défaite, car la tentative suivante porte
sur la même grille ; ici, une partie personnelle tire d'autres grilles, et un code rejoué porte **↺**.

**Ce qui se gagne, se perd et reste.** Se gagnent, dans la partie seulement, des braises et le droit d'aller
plus loin. Se perd la partie, rien d'autre : on rejoue tout de suite. Restent les crans ouverts, les boîtes de
révision, le Carnet de route, et ce que les grilles gagnées apportent ailleurs (§4.8).

### 4.5 Les événements avec et sans croix automatiques

Le retour du propriétaire : elles sont vécues comme une triche, et les scores avec et sans elles ne se
mélangent jamais. Dans la Traversée, **le réglage du joueur ne s'applique pas**. Trois cas :

1. **Imposées par la case** : Repos, Étude, première rencontre d'une règle. On y regarde une seule chose ;
   les croix automatiques ôtent le travail de copiste (Voisines, Complète). La carte l'affiche avant le
   choix ; la condition est la même pour tous sur un code et ne marque pas la partie.
2. **Interdites par la case** : Grille, Ardue, Pacte, « ? », gardiens, les événements de défi.
3. **Choisies par le joueur** : les **Brindilles** (A), une fois par étape, aux crans 1 à 6. Elles donnent les
   croix automatiques pour une grille. On renonce alors à sa récompense, la case porte 🪄, et **la partie
   entière** est rangée à part, avec ses propres records.

**Quels chemins les acceptent [mien].** Une victoire 🪄 ouvre les crans 2 à 4 : c'est le chemin
d'apprentissage. Le cran 5 et les suivants ne s'ouvrent que par une victoire sans 🪄, ou par la campagne :
c'est le chemin de maîtrise. Chaque cran garde deux records, avec et sans.

### 4.6 Comment il apprend, et à qui

- **Une nouveauté à la fois** (retour du test : un élément par étape, une phrase courte permise). Une case
  n'apporte jamais plus d'une nouveauté, et sa première rencontre est une Étude où elle est la seule chose à
  trouver (A).
- **L'Étude** (A, mesurée) : une grille de la réserve, avancée par le solveur jusqu'au pas qui exige la
  technique. Les cases exclues sont **voilées** (le voile de la v1 §9.7, figé), les pièces **gravées** ; rien
  ne s'efface. Pictogramme et phrase sont montrés ; l'étude finit à la pièce suivante. **[mien, d'après le
  « miroir » de B]** : un second exercice suit, la même technique sur une autre grille, sans zone ni phrase.
  C'est l'étayage qui s'efface dans la case même. Une étude n'est pas une grille gagnée : ni patine, ni
  insigne, ni tampon. Sinon on cultiverait des demi-grilles. **Ce que B apporte ici** : pour le Confinement
  et l'Étouffement, où le rendement des grilles embarquées est le plus faible (15 et 37 %), les études du
  débutant peuvent partir de petites grilles 5×5 et 6×6, au format de A. Ces techniques y paraissent dans 90
  et 72 % des grilles tirées au hasard ; le rendement exact reste à mesurer.
- **L'estompage par boîtes de Leitner** (A) : boîte 1, l'étude part juste avant le pas ; boîte 2, cinq pas
  pondérés plus tôt (non mesuré) ; boîte 3, une grille entière marquée du Carnet ; boîte 4, la technique ne
  paraît plus qu'en « ? ». Une carte monte après une grille qui l'exige gagnée sans indice, et retombe quand
  un indice l'emploie. Elle redevient due après 1, 2, 4 ou 8 **parties** : B comptait en jours, ce qui crée
  une attente. C'est une approximation de l'espacement étudié, qui respecte le brief.
- **Entrelacement, rétroaction, hypothèse** : une étape mêle les techniques du cran, au contraire des
  chapitres ; le nœud montre la déduction, jamais une note du joueur (Kluger et DeNisi) ; le Brouillon reste
  permis partout, jamais vérifié (v1 §9.10).
- **Taux de réussite** : pas de cible chiffrée (les 85 % de Wilson valent pour des tâches à deux choix, les 60
  à 80 % des Steps sont un avis, et Lomas avertit). On vise la plupart des grilles gagnées, une partie perdue
  de temps en temps, et l'on recalibre sur les données locales.
- **À qui** : au **débutant**, les crans 1 à 4 (Études, Repos, Brindilles). À la **famille rodée**, les crans
  5 à 8 (reconnaître sans étiquette, gérer ses braises, les variantes). À la **joueuse rapide**, les crans 8 à
  10 (sans indice, l'Impasse, un même code au temps total).

### 4.7 Le partage en famille

Un code et un message, par la feuille de partage du défi. Le format est celui de A, plus le temps de B :

```
Notoca ⛰ 5·K3F9Q2
✅ III · 🔥🔥▫ · ❌ 1 · 💡 2 · ⏱ 31:04
🟩🟦🟩 🟩🟩🟧 🟩🟩🟩
```

- Ligne 1 : cran et code. Ligne 2 : étape atteinte, flammes restantes, erreurs, indices, temps. Ligne 3 : une
  case par grille, par étape : 🟩 propre, 🟧 erreur, 🟦 indice, ⬛ arrêt, 🪄 Brindilles ; ↺ pour une partie
  rejouée. Ni position, ni couleur de région, ni lien.
- **Le code** (version des réserves, cran, graine) fixe la carte, les récompenses, la condition des croix
  automatiques, chaque grille (rang et symétrie) et chaque étude.
- **L'adaptation** (études dues, premières rencontres, profondeur) n'agit qu'à la création d'une partie
  personnelle, jamais sur un code : les deux le veulent.
- **Déterminisme** : réserves épinglées, qui ne font que s'allonger, sous un test d'empreinte comme celui du
  défi.

### 4.8 L'intégration

- **Accueil** : une tuile (un cairn), ouverte après le chapitre F2 **[supposé]**.
- **Modes** : le Chrono garde la vitesse, Lucifer l'extrême, le défi le rendez-vous ; la Traversée prend
  l'endurance, le choix et la révision mélangée.
- **Carnet** : le pivot du mode, sans changer de règle. Les grilles entières comptent pour le tampon comme
  ailleurs, les études jamais ; seules les boîtes de révision s'ajoutent.
- **Sentier** : aucune étoile (les deux propositions).
- **Patine et insignes** : les grilles gagnées comptent « tous modes confondus » (v1 §4.4, §4.6), donc pour
  les Hérissons. Aucun insigne nouveau sans réponse à la question 4.
- **Univers** : tels quels ; à dessiner : le cairn et les pictogrammes de case.

---

## 5. Ce qui est écarté

| Idée | Origine | Raison |
|---|---|---|
| Chrono qui fait perdre ; reliques, synergies, monnaie, brouillard | rejetés par les deux | Ils poussent à deviner, révèlent ou trivialisent ; la v1 §4 exclut la monnaie |
| Cœurs, Boussoles à charges, Éclats et outils | B | Quatre compteurs ; une seule jauge suffit (*Into the Breach*) |
| Éclats d'allure | B | Une monnaie de temps : le joueur rapide s'achète des indices |
| Double Brouillon qui détecte la contradiction | B | Il vérifie le Brouillon et propage les pions fantômes, ce que la v1 §9.10 interdit ; il fait l'Impasse à la place du joueur |
| Loupe de portée à l'appui maintenu | B | L'appui long est la loupe des grandes grilles (v1 §9.8 et §11) ; les cases de cavalier s'allument déjà |
| Compteur de cases libres | B | Il compte à la place du joueur et encombre chaque contrainte |
| Atelier en 5×5 et 6×6 pour toutes les techniques | B | Mesuré : presque jamais de Triplet (0,9 % en 6×6), aucun Quadruplet ni variante ; gardé pour les techniques 4 et 5 |
| Pierres, Grandes diagonales, Coins libres, tore | B | Rejetés par la v1 §11, ou renvoyés à plus tard (§7.1) ; les Coins libres autorisent le contact, comme les Haies |
| Voie escarpée en 8×8 Piquants longs | B | La v1 §7.1 exclut 7×7 et 8×8 |
| Indice qui ne corrige jamais une croix | B | Contraire à la v1 §8.1 : la croix fautive est un indice prévu, pas une fuite |
| Douze crans et douze grilles | A | Trop long pour une soirée ; ramené à dix et neuf, à vérifier au prototype |
| Papier aux crans hauts, tel quel | A | La queue mesurée (p90 de 53 pas pondérés en Expert, 95 en Lucifer) rendrait l'erreur cruelle |
| Voyage entre univers, Traversée de la semaine | B | Plus tard : le code suffit pour jouer ensemble |

---

## 6. Le plan

Rien ne touche aux solveurs ; le générateur ne reçoit que des filtres de profil ; études et Papier touchent la
partie (`game.rs`) et l'indice. Ensemble : **L**. Les critères n'utilisent que ce que le jeu enregistre en
local (temps, erreurs, indices), plus un journal des choix.

| Étape | Contenu | Coût | Vérifie | Continuer si… / s'arrêter si… |
|---|---|---|---|---|
| 0. Essai au générateur | Un exemple comme `trial.rs` : un profil par cran et par type de case, dont « exigée deux fois » en 6×6 à 9×9 ; rendement des études ; queue du Papier ; poids des réserves | S | Assez de grilles, et leur poids | Chaque profil donne 60 grilles (480 avec les 8 symétries) en moins d'une heure sur 10 fils ; environ 25 profils, soit 1 500 grilles et 260 Ko à 173 octets. Sinon relâcher le score, puis passer de « deux fois » à « une fois » ; jamais toucher aux règles |
| 1. Prototype minimal | 9 grilles aux crans 2 et 5 figés ; braises, Boussole, deux choix par rang ; Grille, Ardue, Repos, Pacte, gardiens ; croix fixées par case ; reprise ; journal local. Ni études, ni crans, ni code | M | Plaisir, durée, choix, devinette | En deux semaines : 3 joueurs sur 4 lancent d'eux-mêmes une troisième partie ; durée médiane sous 45 min ; pas plus d'erreurs par grille qu'en campagne au même profil ; chaque branche d'une fourche prise une fois sur quatre au moins. Si personne ne revient : arrêter, ne garder que les études pour le Carnet |
| 2. Études | Instantané du solveur, voile, miroir ; étude préparée pendant la carte | M | Qu'une étude se lit et apprend | La joueuse débutante pose la pièce suivante sans indice dans 2 études sur 3 et ne prend pas le voile pour des croix ; sinon, ne donner que des pièces |
| 3. Crans, code, message | Dix crans, deux clés, version des réserves, Carnet de route, séparation 🪄 | M | Le déterminisme web et Android | Un test d'empreinte donne les mêmes 9 grilles et le même message partout ; la famille s'échange 3 codes en deux semaines |
| 4. Révision | Boîtes de Leitner, marques sur la carte | S | Que les techniques dues reviennent | Le journal montre des boîtes qui montent et retombent ; sinon revoir les seuils |
| 5. Nœud, revoir la grille | Rejeu du pas le plus dur ; reprise hors partie | S | Que la rétroaction est regardée | La garder si on la regarde, sinon la couper par défaut |
| 6. Papier (facultatif) | Pièce non vérifiée, impasse signalée par les seules marques, indice qui retire d'abord une pièce fausse ; filtre **[mien]** : ne garder que les grilles où toute pièce fausse permise casse vite, seuil fixé par l'étape 0 | M | Dur sans être cruel | Seulement si la joueuse rapide veut des gardiens plus durs ; s'arrêter si l'on se perd dans plus d'un gardien Papier sur quatre |

**À ne pas faire**, en plus du §5 : rationner les croix ou le Brouillon ; cumuler des variantes sans essai ;
faire de la Traversée le seul chemin vers les tampons.

---

## 7. Questions au propriétaire

1. **La durée** : neuf grilles (15 à 40 minutes selon le joueur, par le calcul) conviennent-elles, ou faut-il
   aussi une Traversée courte d'une étape ?
2. **Le Papier** : accepterez-vous, plus tard et pour quelques gardiens, de déroger à « une pièce fausse est
   refusée » ?
3. **Le Carnet et 🪄** : une grille jouée avec les Brindilles compte-t-elle pour le tampon ? La règle devrait
   être la même dans tous les modes.
4. **Les insignes** : rien de nouveau, ou un treizième pour le cran 10 gagné sans 🪄 ?
5. **La joueuse rapide** : le temps total dans le message lui suffit-il, ou veut-elle un record de temps par
   cran, au risque d'un second Chrono ?

## 8. Réponses du propriétaire (30/11/2026)

1. **La durée** : oui, neuf grilles ; et peut-être une **version courte**, « pour quand on attend le bus ».
2. **Le Papier** : d'accord, plus tard, pour quelques gardiens.
3. **Le Carnet et 🪄** : d'accord, une grille faite avec les croix automatiques ne compte jamais pour le tampon,
   dans aucun mode.
4. **Un treizième insigne** pour le cran 10 gagné sans 🪄 : d'accord.
5. **La joueuse rapide** : d'accord, le temps total dans le message ; pas de record par cran.
