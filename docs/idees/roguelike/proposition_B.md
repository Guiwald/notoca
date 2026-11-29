# Étude de faisabilité et de conception : une direction « rogue-like » et apprenante pour *Notoca*

> **Note méthodologique sur le statut des affirmations.** Ce document distingue explicitement ce qui est **vérifié** (faits issus de la littérature en sciences de l'apprentissage, d'analyses de jeux publiés ou des spécifications du brief), ce qui est **supposé / à valider** (estimations d'ingénierie, hypothèses ludiques ou pédagogiques exigeant un prototype ou un banc d'essai) et ce qui relève de la **mauvaise idée** (mécaniques incompatibles avec la déduction exacte ou les contraintes du projet).

## Synthèse directrice

**Oui, *Notoca* peut accueillir une direction rogue-like — mais seulement en renonçant à la moitié de ce que le genre évoque habituellement.** Dans un jeu de déduction à solution unique, le cœur du plaisir est la certitude acquise par raisonnement. Importer sans filtre la recette des roguelikes à « builds cassés » (reliques qui trivialisent le défi, hasard de sortie, inflation de puissance permanente) détruirait le jeu au lieu de l'enrichir.

En revanche, trois piliers du roguelike s'accordent remarquablement avec *Notoca* et se renforcent mutuellement avec les sciences de l'apprentissage :
1. **Le hasard d'entrée pur** (*input randomness*) à l'échelle de l'expédition (carte, choix de chemins, profils de grilles, contraintes géométriques), couplé à **zéro hasard** à l'intérieur de chaque grille.
2. **La tension transversale entre grilles** : une réserve partagée d'erreurs tolérées et d'outils cognitifs *sans fuite* (aveugles à la solution), qui transforme une suite de 7 grilles en un arc dramatique lisible et stratégique.
3. **La convergence entre structure de « run » et apprentissage efficace** : embranchements auto-dosés dans la zone proximale de développement, entrelacement naturel des techniques, répétition espacée des faiblesses repérées par le solveur humain, et micro-ateliers sans texte inspirés de *The Witness* — avec une règle stricte d'**effacement de l'étayage** pour ne jamais ennuyer une joueuse déjà experte et rapide.

---

## 1. Précédents : ce qui marche et ce qui échoue dans les roguelikes de réflexion

Les jeux qui croisent structure rogue-like (parties bornées, embranchements, génération procédurale, enjeux de survie) et réflexion logique ne forment pas un bloc homogène. Pour savoir ce qui est transférable à *Notoca*, il faut les répartir selon **le rôle qu'y joue le hasard** et **la nature de la vérité** (problème d'optimisation probabiliste vs déduction exacte).

La distinction théorique clé, formalisée notamment par Keith Burgun ([*Randomness and Game Design*, Game Developer](https://www.gamedeveloper.com/design/randomness-and-game-design)), oppose le **hasard d'entrée** (*input randomness*, qui survient *avant* la décision du joueur et définit le problème à résoudre) au **hasard de sortie** (*output randomness*, qui survient *après* la décision et peut punir un choix optimal). Cette frontière sépare presque exactement les précédents pertinents pour *Notoca* de ceux qui constituent des pièges.

### 1.1. Deckbuilders et manipulateurs de variance : l'école de l'information visible

* **[Slay the Spire](https://store.steampowered.com/app/646570/Slay_the_Spire/)** (Mega Crit) reste la référence structurelle : carte à embranchements lisible à l'avance, boss d'acte annoncé dès le départ pour orienter les choix, et intentions ennemies transparentes. Comme l'a détaillé son co-créateur Anthony Giovannetti à la GDC 2019 ([GDC Vault](https://www.gdcvault.com/play/1026048/Slay-the-Spire-Metrics-Driven)), la variance de pioche est compensée par la lisibilité totale de la menace immédiate et la maîtrise du deck (épuration, rétention, potions d'urgence). **Ce qui se transfère à *Notoca* :** la carte en nœuds, l'annonce anticipée du boss final, et surtout le système d'**Ascensions** (difficulté horizontale opt-in qui renouvelle le défi sans jamais donner de puissance permanente). **Ce qui échoue :** la construction d'un moteur combinatoire exponentiel — dans *Notoca*, la grille n'est pas un sac de points de vie à vider.
* **[Dicey Dungeons](https://store.steampowered.com/app/861540/Dicey_Dungeons/)** (Terry Cavanagh) et **[Cobalt Core](https://store.steampowered.com/app/2179850/Cobalt_Core/)** (Rocket Rat Games) confirment la fécondité du hasard d'entrée : dans le premier, les dés tirés en début de tour deviennent un petit puzzle d'allocation et de transformation mathématique ; dans le second, une ligne tactique à une dimension ajoute une contrainte spatiale déterministe (esquive, alignement des canons) par-dessus la pioche.
* **[Backpack Hero](https://store.steampowered.com/app/1970580/Backpack_Hero/)** (Jaspel) fait de l'inventaire lui-même un puzzle spatial d'adjacence. L'idée qu'un outil ou un modificateur ait une *géométrie* plutôt que des statistiques chiffrées résonne directement avec un jeu de grille, même si la gestion d'inventaire lourde serait hors sujet ici.

### 1.2. Machines à synergies et escalade mathématique : le faux ami

* **[Balatro](https://store.steampowered.com/app/2379780/Balatro/)** (LocalThunk), **[Luck be a Landlord](https://store.steampowered.com/app/1404850/Luck_be_a_Landlord/)** (TrampolineTales) et **[Peglin](https://store.steampowered.com/app/1296610/Peglin/)** (Red Nexus Games) incarnent un modèle très populaire : détourner un support probabiliste ou physique (poker, machine à sous, pachinko) en moteur d'accumulation où l'on « tord » les probabilités jusqu'à produire des combos explosifs.
* **Diagnostic pour *Notoca* (mauvaise piste à éviter) :** dans ces jeux, l'euphorie vient de *casser* l'arithmétique de base grâce à des synergies d'objets et d'encaisser la variance par la loi des grands nombres. Or une grille de *Notoca* est **binaire et exacte** : on ne peut pas « sur-résoudre » une grille à 150 % avec un multiplicateur ×4. Tout objet qui « casse » les règles de déduction en révélant ou posant des pièces court-circuite l'unique source de plaisir du jeu.

### 1.3. Roguelikes tactiques déterministes : les vrais cousins

* **[Into the Breach](https://store.steampowered.com/app/590380/Into_the_Breach/)** (Subset Games) est probablement la leçon la plus utile pour *Notoca*. Dans son post-mortem GDC 2019 ([GDC Vault](https://www.gdcvault.com/play/1026065/Into-the-Breach-Design)), Matthew Davis explique comment la suppression des pourcentages de touche et l'affichage complet des attaques ennemies transforment chaque tour de combat en **puzzle logique déterministe à information parfaite**. Point instructif vérifié dans les retours joueurs et évoqué par Davis : l'une des rares mécaniques aléatoires résiduelles (*Grid Defense*, chance en pourcentage qu'un bâtiment résiste à un coup) est précisément celle qui a le plus divisé, car elle brisait le contrat de pure équité logique.
* **[Desktop Dungeons](https://store.steampowered.com/app/226620/Desktop_Dungeons/)** (QCF Design — Rodain Joubert, Danny Day, Marc Luck, lauréat *Excellence in Design* à l'IGF 2011) compresse une run en un puzzle déterministe de 10 minutes où chaque combat est calculable à l'avance et où l'exploration de cases sert de ressource finie de soin. Il prouve qu'un roguelike peut être entièrement analytique, mais il montre aussi un écueil : sa méta-progression de royaume (débloquer des bâtiments/préparations qui renforcent les runs suivantes) crée une pente de puissance qui serait néfaste dans *Notoca*.
* *868-HACK* (Michael Brough), *Hoplite* et *Shogun Showdown* démontrent enfin qu'une **boîte à outils minimaliste** sur une petite grille produit une profondeur durable bien supérieure à des centaines d'objets, à condition que chaque choix de ressource implique un compromis clair (« provoquer son propre risque »).

### 1.4. Démineurs, Picross et Sudoku roguelike vs déduction pure

C'est sur ce terrain voisin — les grilles à information chiffrée ou contrainte — que les succès et les échecs sont les plus parlants :

* **[DemonCrawl](https://store.steampowered.com/app/1141220/DemonCrawl/)** (Therefore Games) transpose le Démineur en roguelite à plus de 500 objets, maîtrises, points de vie et malédictions (*Omens*). **Ce qui marche :** convertir une mort instantanée en ressource de vie (PV/armure) et structurer des quêtes multi-plateaux avec haltes. **Ce qui échoue pour un puriste de la logique (vérifié dans les critiques joueurs sur Steam) :** le jeu n'élimine pas les situations de 50/50 aveugles et s'en remet aux objets pour « tricher avec la mort » ; combiné à un lourd grind de jetons de déblocage, le jeu bascule du côté du chaos RPG plutôt que de la déduction propre.
* **[Let's! Revolution!](https://store.steampowered.com/app/2111090/Lets_Revolution/)** (BUCK Games, 2023) et **[Dragonsweeper](https://danielben.itch.io/dragonsweeper)** (Daniel Benmergui) proposent une hybridation beaucoup plus fine : les indices de type Démineur s'articulent à une économie de parcours, de santé et de choix tactiques. Le premier est très bien reçu (~92 % d'avis positifs sur Steam), mais ses critiques soulignent justement une rejouabilité plus courte et quelques classes jugées trop soumises au hasard de génération.
* **Les tentatives récentes en Picross et Sudoku roguelike** — comme **[CiniCross](https://store.steampowered.com/app/3933120/CiniCross/)** (combats sous forme de nonogrammes avec forte pression de chronomètre), **[Nonogueram](https://store.steampowered.com/app/4537770/Nonogueram/)** (nonogrammes procéduraux, carte et boss altérant le plateau), **[SudoCrawler](https://store.steampowered.com/app/4582490/SudoCrawler__Sudoku__Roguelike/)** et **[Dungeon-Doku](https://store.steampowered.com/app/4236110/DungeonDoku/)** — confirment un constat récurrent dans ce micro-genre encore jeune : greffer un donjon, des PV ou un chrono punitif sur un puzzle exact **tend soit à stresser la réflexion** (le joueur clique vite au lieu de raisonner), **soit à rendre la couche RPG décorative** (des objets qui n'interagissent pas vraiment avec les déductions).
* **À l'opposé, la référence en déduction pure** : **[Hexcells](https://store.steampowered.com/app/265890/Hexcells/)** (Matthew Brown), **[Tametsi](https://store.steampowered.com/app/709920/Tametsi/)** (Stas Shostak) et **[14 Minesweeper Variants](https://store.steampowered.com/app/1865060/14_Minesweeper_Variants/)** montrent comment préserver l'intégrité logique. Les deux premiers bannissent strictement la devinette et fournissent des outils de marquage pour décharger la mémoire de travail (*Tametsi*). Le troisième illustre une voie majeure pour *Notoca* : **renouveler la difficulté horizontalement par mutation d'axiomes** (de nouvelles règles mathématiques strictement vérifiées par solveur) plutôt que par simple grossissement de la grille.

### Synthèse des précédents pour *Notoca*

| Famille de précédents | Ce qui fonctionne avec une déduction exacte | Ce qui échoue ou contredit le brief |
| :--- | :--- | :--- |
| *Slay the Spire*, *Dicey Dungeons*, *Cobalt Core* | Carte à embranchements, boss annoncé à l'avance, hasard d'entrée pur, Ascensions opt-in sans gain de puissance. | Deckbuilding à combos exponentiels, centaines de cartes à lire (incompatible 6 langues / sans texte). |
| *Balatro*, *Luck be a Landlord*, *Peglin* | Plaisir des paliers clairs et de la prise de risque volontaire entre manches. | « Casser les maths » par synergies d'objets, hasard de sortie, boucles de dopamine aléatoire. |
| *Into the Breach*, *Desktop Dungeons*, *868-HACK* | Information transparente, déterminisme local à 100 %, petite boîte à outils très lisible, compromis risque/ressource. | Méta-progression qui rend les runs ultérieures plus faciles (*Desktop Dungeons*). |
| *DemonCrawl*, *CiniCross*, *Let's! Revolution!*, *Dragonsweeper* | Réserve d'erreurs partagée sur plusieurs plateaux, haltes de respiration, tension d'une expédition. | 50/50 non résolus, grind de déblocage, chrono-guillotine qui punit la réflexion lente. |
| *Hexcells*, *Tametsi*, *14 Minesweeper Variants* | Zéro devinette garantie par solveur, outils de brouillon/marquage, variété par **variantes de règles**. | Linéarité pure sans arc de partie ni choix de trajectoire. |

---

## 2. Apprendre en jouant : sciences de l'apprentissage et jeux-écoles

Le brief pose une double exigence rare : le mode doit être ludique pour une experte rapide **et** authentiquement formateur pour un débutant (et pour faire franchir des paliers aux joueurs intermédiaires), sans jamais ressembler à un manuel ni à un examen. La recherche en sciences cognitives offre des principes robustes — et quelques mises en garde majeures — directement applicables à un jeu de déduction.

### 2.1. Ce que dit la recherche (principes vérifiés)

1. **Pratique délibérée (Ericsson, Krampe & Tesch-Römer, 1993 — [DOI](https://doi.org/10.1037/0033-295X.100.3.363)).** Jouer beaucoup ne suffit pas à progresser si l'on reste dans ses automatismes : l'expertise exige un effort ciblé sur des sous-compétences mal maîtrisées, accompagné d'une rétroaction informative immédiate et de l'occasion de réessayer. Dans *Notoca*, enchaîner 100 grilles faciles améliore la vitesse de balayage visuel, mais n'apprend ni l'*Étouffement*, ni la *Paire*, ni l'*Impasse*.
2. **Zone proximale de développement (Vygotsky, 1978) et difficulté optimale.** Un problème trop simple n'apprend rien ; trop ardu, il bloque et décourage. Les travaux de Lomas, Patel, Forlizzi & Koedinger (2013 — [DOI](https://doi.org/10.1145/2470654.2470668)) sur un jeu éducatif à grande échelle confirment que l'engagement maximal coïncide avec un défi ajusté où l'échec existe sans dominer. En apprentissage perceptif et décisionnel, Wilson, Shenhav, Straccia & Cohen (2019 — [DOI](https://doi.org/10.1038/s41467-019-12552-4)) ont montré mathématiquement une « règle des 85 % » (taux d'erreur autour de ~15 %) comme optimum de vitesse d'apprentissage dans de nombreuses tâches binaires — un ordre de grandeur utile, même si sa transposition directe à des grilles complexes multi-étapes reste **une approximation à calibrer empiriquement**.
3. **Difficultés désirables (Bjork, 1994 ; Bjork & Bjork, 2020 — [DOI](https://doi.org/10.1016/j.jarmac.2020.09.003)).** Les conditions qui ralentissent légèrement la performance immédiate produisent souvent un apprentissage plus profond et plus durable. Deux d'entre elles sont décisives pour un jeu de logique :
   * **L'entrelacement (*interleaving*)** : Rohrer & Taylor (2007 — [DOI](https://doi.org/10.1007/s11251-007-9015-8)) puis Rohrer, Dedrick & Stershic (2015 — [DOI](https://doi.org/10.1037/edu0000001)) ont démontré en mathématiques que mélanger différents types de problèmes améliore massivement les performances différées par rapport à la pratique en blocs. Pourquoi ? Parce que la pratique en bloc (« 10 grilles de *Confinement* d'affilée ») dispense le cerveau de la tâche la plus difficile en conditions réelles : **reconnaître quelle technique s'applique**. C'est précisément ce qu'une run variée fait naturellement.
   * **La répétition espacée et l'effet test (*retrieval practice*)** : la méta-analyse de Cepeda et al. (2006 — [DOI](https://doi.org/10.1037/0033-2909.132.3.354)) établit la supériorité robuste de la pratique distribuée dans le temps, et Roediger & Karpicke (2006 — [DOI](https://doi.org/10.1111/j.1467-9280.2006.01693.x)) montrent que l'effort de récupération active ancre bien mieux qu'une relecture passive. Revenir sur une technique comme le *Triplet* quelques jours plus tard, sans annonce explicite de son nom, vaut bien mieux que trois répétitions immédiates.
4. **Exemples travaillés, étayage qui s'efface et effet de renversement d'expertise.**
   * Pour un novice, résoudre un problème complexe d'emblée surcharge la mémoire de travail : Renkl & Atkinson (2003 — [DOI](https://doi.org/10.1207/S15326985EP3801_3)) et Atkinson, Renkl & Merrill (2003 — [DOI](https://doi.org/10.1037/0022-0663.95.4.774)) montrent que la transition la plus efficace part d'un **exemple travaillé** (*worked example*) puis **efface progressivement les étapes guidées** (*fading*).
   * Mais Kalyuga, Ayres, Chandler & Sweller (2003 — [DOI](https://doi.org/10.1207/s15326985ep3801_4)) ont identifié l'**effet de renversement d'expertise** (*expertise reversal effect*) : les aides qui profitent aux débutants deviennent redondantes, voire **néfastes**, chez les experts ! C'est un résultat capital pour *Notoca* : **le mode ne doit jamais imposer d'étayage à la joueuse experte**, tout en le rendant immédiatement accessible et valorisé pour le débutant.
5. **Rétroaction formative (Hattie & Timperley, 2007 — [DOI](https://doi.org/10.3102/003465430298487) ; Shute, 2008 — [DOI](https://doi.org/10.3102/0034654307313795)).** Dire « Faux » (rétroaction de vérification) apprend peu ; expliquer *quelle relation a été manquée* et *quoi chercher la prochaine fois* (rétroaction de processus) change durablement la compétence. Shute souligne en outre qu'une rétroaction trop intrusive *pendant* une tâche complexe brise la recherche autonome : mieux vaut un indice minimal gradué pendant la grille, et une rétroaction explicative complète *après* l'erreur ou en fin de partie.
6. **Garde-fou sur la motivation intrinsèque (Deci, Koestner & Ryan, 1999 — [DOI](https://doi.org/10.1037/0033-2909.125.6.627)).** Cette méta-analyse de référence montre que les récompenses tangibles attendues et contingentes à l'engagement sapent la motivation intrinsèque. Cela justifie scientifiquement la contrainte du brief (« sans manipulation ») : la récompense première doit rester la maîtrise ressentie, pas une monnaie ni un appât quotidien.

### 2.2. Ce que montrent les jeux et plateformes de référence

* ***The Witness* et *Baba Is You* : enseigner sans texte par design soustractif.** Dans le documentaire Noclip sur *The Witness* ([YouTube](https://www.youtube.com/watch?v=fYX5mY_Vpjs)) comme dans la conférence GDC 2020 d'Arvi Teikari sur *Baba Is You* ([YouTube](https://www.youtube.com/watch?v=Xh0l0g52T6w)), la même méthode prévaut : isoler un concept neuf dans une **micro-grille quasi impossible à rater**, sans phrase d'explication, pour provoquer l'eurêka, puis décliner immédiatement une variation qui vérifie la compréhension, et enfin combiner avec les règles antérieures. *Transposition directe à Notoca :* une micro-grille 5×5 ou 6×6 pré-entamée où une seule déduction (*Confinement*, *Étouffement*, *Piquants longs*) saute aux yeux enseigne infiniment mieux que six traductions d'un paragraphe théorique.
* ***SpaceChem* et *Opus Magnum* (Zachtronics) : étayage ouvert et rétroaction par comparaison douce.** Dans ses conférences GDC 2013 ([SpaceChem](http://www.gdcvault.com/play/1017983/Ahead-of-the-Curve-The)) et GDC 2019 ([Open-Ended Puzzle Design](https://gdcvault.com/play/1026027/Open-Ended-Puzzle-Design-at-Zachtronics)), Zach Barth montre l'intérêt de laisser le joueur observer ses erreurs dans un bac à sable clair, puis d'afficher après victoire des **histogrammes de performance** non punitifs : on a *gagné* quoi qu'il arrive, mais l'experte voit immédiatement la marge de progression possible. C'est exactement la bonne philosophie pour le temps cible dans *Notoca* : un repère d'allure gratifiant, jamais un couperet.
* **Les écoles d'échecs (*The Woodpecker Method*, Lichess) : reconnaissance de motifs et entraînement ciblé.** La méthode *Woodpecker* d'Axel Smith et Hans Tikkanen ([Quality Chess](https://www.qualitychess.co.uk), 2018) repose sur la consolidation de motifs tactiques récurrents pour libérer la mémoire de travail au profit du calcul profond. Sur [Lichess](https://lichess.org/training/dashboard), les puzzles sont étiquetés par **thèmes tactiques** et calibrés par Glicko-2 ; le tableau de bord révèle les thèmes faibles (ex. clouage vs fourchette), tandis que [Puzzle Streak](https://lichess.org/streak) propose une escalade progressive sans chrono où la première erreur met fin à la série — **un ancêtre direct et très sain d'un mode run pour *Notoca***.
* **Duolingo : le meilleur et le pire à séparer.**
  * *À retenir :* la modélisation de la mémoire par **Half-Life Regression** (Settles & Meeder, 2016, ACL — [ACL Anthology](https://aclanthology.org/P16-1174/)) et son système adaptatif **Birdbrain** ([Duolingo Blog](https://blog.duolingo.com/learning-how-to-help-you-learn-introducing-birdbrain/)), qui estiment pour chaque notion la probabilité de réussite afin de servir des exercices ni trop faciles ni impossibles. On peut en adapter une version ultra-légère et 100 % locale (quelques nombres par technique du Carnet) sans serveur ni apprentissage automatique lourd.
  * *À rejeter absolument :* les cœurs qui se rechargent au temps réel, les séries punitives anxiogènes, les ligues compétitives et les notifications culpabilisantes — autant de leviers extrinsèques contraires au brief et à la motivation intrinsèque.

### 2.3. Conséquences concrètes pour des grilles de déduction

Pour *Notoca*, « apprendre en jouant » recouvre en fait **trois compétences distinctes**, qui n'appellent pas le même support :
1. **Reconnaître les motifs déductifs** (*Confinement*, *Étouffement*, *Paire*, *Triplet*, *Quadruplet*) : s'acquiert par micro-exemples isolés (Atelier silencieux), puis par **entrelacement** dans la run avec des **indices de niveau 1** qui ne donnent *que le pictogramme de la technique* (laissant au joueur l'effort de récupération active).
2. **Raisonner par hypothèse et contradiction** (*Impasse*) : s'acquiert en externalisant la mémoire de travail dans un **Brouillon structuré** (deux branches colorées, signalement purement syntaxique d'une contradiction locale).
3. **S'organiser et changer de point de vue** (scanner les petites régions d'abord, passer d'une lecture par région à une lecture par bande de lignes/colonnes, basculer sur *Piquants longs* ou *Deux par ligne*) : s'acquiert par la variété contrôlée des chemins et par la **rétrospective post-grille** sur l'étape où l'on a bloqué ou fauté.

---

## 3. Ce que veut dire « rogue-like » pour *Notoca* : évaluation brique par brique

Avant d'évaluer chaque brique, posons une **règle d'architecture non négociable** qui découle directement des contraintes du brief :

> **Règle de séparation d'oracle (« Zéro fuite par construction »).** Aucun outil, relique, compteur ou effet visuel de la run n'a accès à la grille-solution — à l'exception stricte du validateur d'erreur (déjà présent en v1) et de l'action explicite d'indice invoquant le solveur humain.
> *Subtilité technique critique :* lorsque l'indice du solveur humain est invoqué pendant une partie, il doit calculer la prochaine déduction **uniquement à partir des règles et des pièces déjà posées** (garanties justes), *sans jamais lire les croix manuelles du joueur pour les corriger*. Sinon, le fait qu'un indice ignore ou contredise une croix manuelle révélerait indirectement que cette case contient une pièce.

Voici maintenant l'évaluation honnête de chacune des neuf briques rogue-like envisageables, jugée sur six critères : **plaisir durable**, **tenue pour joueurs rodés**, **accueil d'un débutant**, **valeur d'apprentissage**, **faisabilité (solo dev, Rust/macroquad, générateur/solveur)** et **risques**.

### Tableau récapitulatif des briques

| Brique | Verdict | Plaisir durable | Joueurs rodés | Débutant | Apprentissage | Coût dev / moteur | Risque principal |
| :--- | :---: | :---: | :---: | :---: | :---: | :---: | :--- |
| **1. Suite de grilles enchaînées (run)** | **Oui** | Élevé | Élevé | Élevé | Élevé | **S** (catalogue pré-généré) | Fatigue sur une run trop longue (> 8 grilles). |
| **2. Carte à embranchements** | **Oui (sobre)** | Élevé | Élevé | Bon | Élevé | **M** (UI vectorielle + sélecteur) | Choix cosmétiques si les chemins manquent d'enjeu réel. |
| **3. Ressources transversales** | **Oui (Erreurs + Indices)** | Élevé | Élevé | Bon | Moyen à élevé | **S** | Chrono fatal ferait doublon avec *Chrono* et punirait la réflexion. |
| **4. Modificateurs de règles** | **Oui (sélectif)** | Très élevé | Très élevé | Moyen (si dosé) | Élevé | **S** (existants) à **M** (nouveaux) | Surcharge cognitive ou combinaisons insolubles/lentes à générer. |
| **5. Outils à usage limité** | **Oui (Zéro-Oracle)** | Bon | Moyen à bon | Très élevé | Très élevé | **S–M** | Fuite involontaire ou béquille qui casse le jeu. |
| **6. Rencontres spéciales** | **Oui (Haltes & Ateliers)** | Bon | Bon (si évitables) | Très élevé | Très élevé | **M** | Casser le rythme ou nécessiter du texte en 6 langues. |
| **7. « Boss » final** | **Oui (annoncé)** | Élevé | Très élevé | Bon (adapté) | Élevé | **S–M** | Frustration si pic de difficulté brutal sans préparation. |
| **8. Fin de partie (défaite)** | **Oui (propre + analyse)** | Élevé | Élevé | Bon (si douce) | Très élevé | **S** | Découragement si aucune leçon tirée de l'échec. |
| **9. Méta-progression** | **Horizontale uniquement** | Élevé | Très élevé | Bon | Moyen | **S** | **Power creep** qui ruine la pureté logique et le partage. |

### Analyse détaillée et vérification solveur / générateur

#### 1. Structure d'une partie (run)
* **Principe :** 6 à 8 grilles enchaînées en 3 actes (15 à 25 minutes au total, interruptible à tout instant avec sauvegarde complète de l'état de la grille et du Brouillon).
* **Évaluation :** Contrairement à la Campagne (grilles isolées) et au Chrono (sprint pur), une suite courte crée un **arc de tension et d'échauffement cognitif** : les premières grilles calibrent l'œil, le milieu varie les contraintes, le final concentre la maîtrise. Pour un débutant, 7 grilles plus petites (5×5 à 8×8) restent digestes ; pour l'experte, 7 grilles montantes jusqu'à 10×10/11×11 offrent un vrai morceau de bravoure.
* **Générateur / solveur :** **Supposé / estimation d'ingénierie** — comme les grilles difficiles ne peuvent être générées à la volée sur mobile/WASM (0,5 à 5/min estimés en 11×11 à deux Impasses d'après les mesures du brief), la run doit piocher dans un **catalogue pré-généré embarqué**, indexé par `(taille, variante, technique_max, technique_vedette, bande_de_score)`. Un encodage binaire compact (régions sur 4 bits/case = 13 à 61 octets + solution en 3 à 12 octets + métadonnées solveur sur 4 octets) représente ~50 à 75 octets par grille non compressée, soit **environ 150 à 250 Ko pour 3 000 grilles** (~60 à 100 Ko compressés). C'est dérisoire dans un binaire Rust/WASM ou un APK Android, mais **à vérifier sur le format exact du moteur**.

#### 2. Carte et choix de chemin
* **Principe :** Un graphe minimaliste à 2 ou 3 colonnes sur 7 rangées (façon *Slay the Spire*, mais bien plus compact : 12 à 15 nœuds visibles sur un écran de téléphone en portrait sans défilement pénible). Chaque nœud affiche **uniquement des pictogrammes** : taille (`8×8`), variante (cavalier, `×2`, etc.), picto de défi (*Voie escarpée* = sans croix auto ou technique avancée), ou halte (*Refuge*, *Atelier*).
* **Évaluation :** C'est le meilleur médiateur entre débutant et experte : à chaque embranchement, le joueur arbitre entre sécurité (préserver ses cœurs), apprentissage (passer par un *Atelier*), et ambition (prendre une *Voie escarpée* pour recharger un outil ou viser un sceau de maîtrise). En plus, le choix explicite renforce le sentiment d'agentivité sans introduire le moindre hasard de sortie.
* **Faisabilité :** **M** en macroquad (graphe vectoriel simple, 100 % procédural, zéro image, zéro texte).

#### 3. Ressources qui s'usent
* **Erreurs tolérées (Cœurs, ex. 3 pour toute la run) — OUI.** C'est la ressource reine. Elle remplace les « PV » des roguelikes sans artifice RPG : chaque pose imprudente a un poids durable sur toute la traversée, ce qui guérit le réflexe de « tâtonnement au clic ». Un joueur rigoureux ne perd jamais un cœur par malchance.
* **Charges d'indice gradué (Boussoles, ex. 2 au départ) — OUI.** Utiliser une Boussole coûte 1 charge pour connaître *seulement la technique* applicable (niveau 1), et une 2ᵉ charge sur le même état pour surligner la zone (niveau 2). Cela rend l'aide précieuse, rare et formatrice.
* **Chronomètre fatal — NON (mauvaise idée).** Le mode *Chrono* existe déjà. Imposer une défaite au temps dans le mode rogue-like empêcherait la pause mentale nécessaire aux techniques de poids 10–25 (*Triplet*, *Quadruplet*, *Impasse*) et exclurait le débutant.
* **Chronomètre comme *contrat d'allure* (bonus optionnel) — OUI.** Réussir une grille sans erreur sous le temps cible déjà calculé par le solveur (`10 + 0,6 × cases + 1,4 × score`) confère un **Éclat d'allure** (2 Éclats = +1 Boussole ou marqueur doré sur le résumé final). La joueuse très rapide y trouve un jeu dans le jeu exaltant ; le débutant l'ignore sans pénalité.

#### 4. Modificateurs de règles (le cœur du renouvellement)
Séparons trois familles par niveau de coût et de sûreté logique :

* **Famille A — Modificateurs déjà dans le moteur (coût solveur : 0, coût catalogue : S) :**
  1. *Piquants longs* (exclusion en saut de cavalier).
  2. *Deux par ligne* (2 pièces par ligne, colonne, région).
  3. *Sans croix automatiques* (déjà dans Lucifer : la logique est identique, mais la vigilance visuelle monte d'un cran ; zéro impact générateur).
  4. *Écho d'erreur* (sur un nœud escarpé, une erreur coûte 2 cœurs au lieu de 1, récompensé par un outil ou un soin — zéro impact solveur).
* **Famille B — Nouvelles variantes géométriques 100 % vérifiables (coût solveur/générateur : S à M) :**
  1. **Cases scellées (Pierres)** : 2 à 5 cases grises interdites au départ. *Vérification :* trivialement supportée par le solveur humain actuel (cases pré-éliminées) ; le générateur filtre ensuite sur unicité et score humain. Utile pour créer des reliefs asymétriques et forcer des *Confinements* surprenants.
  2. **Grille entamée (Étude / Repères)** : 1 à 3 pièces déjà posées dès l'ouverture. *Vérification :* triviale — on retire leurs cases incompatibles, puis le solveur humain vérifie unicité et score restant. **Enjeu énorme :** permet de proposer en *Atelier* ou en *Relais rapide* une grille 8×8 ou 9×9 qui démarre *directement* au moment d'un *Étouffement* ou d'une *Paire*, sans 25 secondes de remplissage mécanique.
  3. **Bord torique (Grille bouclée)** : le bord haut touche le bas, la gauche touche la droite pour la règle de non-adjacence. *Pictogramme :* flèches discrètes qui rebouclent les arêtes. *Vérification :* la table d'adjacence passe en arithmétique modulo $N$ ; toutes les 9 techniques du solveur humain restent valables sans changer leur logique ! *À vérifier au banc d'essai :* taux de grilles uniques et répartition des scores sur 7×7 à 10×10.
  4. **Grandes diagonales (X)** : exactement une pièce sur chacune des deux grandes diagonales. *Pictogramme :* filigrane discret sur les deux diagonales. *Vérification :* ajoute 2 « groupes » de contrainte au solveur (si le solveur abstrait déjà les ensembles ligne/colonne/région, coût **S** ; sinon **M**).
  5. **Voisinage orthogonal uniquement (Coins libres)** : deux pièces peuvent se toucher en diagonale, pas par un côté. *Vérification :* simple changement de table d'adjacence (4 voisines au lieu de 8, coût **S**), mais **à vérifier** : moins contraint que la règle standard, donc risque de nécessiter des régions plus découpées ou de générer plus lentement à score égal.
* **Famille C — Modificateurs à rejeter (mauvaises idées) :**
  * *Indices menteurs*, *régions cachées sous brouillard*, *pièces invisibles*, *inversion aléatoire en cours de grille* : cassent l'unicité ou la lisibilité globale, impossibles à expliquer sans texte en 6 langues, ou exigent de réécrire entièrement le solveur.

#### 5. Outils à usage limité (ou reliques passives *Zéro-Oracle*)
Limités à **2 emplacements actifs maximum** pour éviter la surcharge cognitive et l'inflation textuelle. Exemples concrets garantis **zéro fuite** :
* **Double Brouillon (outil roi d'apprentissage)** : étend le Brouillon existant avec 2 couleurs de pions fantômes + un surlignage *purement syntaxique* si une hypothèse vide entièrement une ligne, colonne ou région (sans jamais consulter la solution). Permet d'apprivoiser concrètement l'*Impasse* et les chaînes de déduction.
* **Loupe de portée** : maintenir une case affiche en surimpression légère toutes les cases qu'elle éliminerait (utile pour visualiser *Piquants longs* ou *Bord torique* sans erreur de comptage). S'auto-efface chez l'experte, qui n'a pas besoin de la prendre.
* **Compteur de cases libres** : affiche un discret chiffre de cases non barrées par région/ligne/colonne, calculé *strictement* sur les marques du joueur (si le joueur pose une fausse croix, le compteur suit naïvement sa croix → zéro fuite). Aide à repérer *Dernières cases*, *Confinement* et *Paires*.
* **Boussole muette** : une fois par grille, révèle gratuitement le seul pictogramme de la technique la plus simple disponible (niveau 1), jamais la case.
* **Aiguillage (usage unique)** : sur la carte, remplace un nœud non encore ouvert par une grille alternative de même palier (déterministe pour une graine donnée).

#### 6. Rencontres spéciales (hors grilles standards)
Deux types seulement suffisent — riches, immédiatement lisibles par une icône, sans dialogue :
* **Le Refuge (icône feu / banc / mouillage selon l'univers)** : choix binaire entre *restaurer 1 cœur* (plafonné au max) OU *recharger 1 Boussole / choisir 1 outil parmi 2*.
* **L'Atelier silencieux (icône carnet / équerre)** : une **micro-étude** 5×5 ou 6×6 pré-entamée centrée sur *une* technique (choisie parmi les techniques fragiles du joueur en run libre, ou fixée par la graine en run familiale — notamment la mécanique du Boss à venir !). Aucun cœur n'y est perdu en cas d'erreur ; réussir la micro-étude puis son exercice-miroir immédiat octroie 1 Boussole ou 1 Cœur.

#### 7. Le « Boss » (Le Seuil)
Un « boss » de déduction ne peut pas avoir de barre de vie. Sa dramaturgie vient de **l'annonce anticipée** et de **la densité logique combinée** :
* **Annoncé dès l'étape 1** au sommet de la carte par 2 pictogrammes (ex. `10×10` + *Piquants longs*, ou `9×9` + *Sans croix auto* + *Bord torique*, ou *Relais* : deux grilles 7×7 enchaînées sans pause de soin).
* **Valeur stratégique :** sachant que le Boss est en *Piquants longs*, le joueur débutant peut choisir un *Atelier* ou une grille *Piquants longs* plus petite en Acte II et équiper la *Loupe de portée* ; l'experte prépare un sans-erreur pour arriver avec ses cœurs pleins.
* **Vérification :** exactement identique aux autres grilles (pré-générée, solution unique, score humain dans la bande haute de l'Échelon).

#### 8. Fin de partie
* **Défaite (0 cœur restant)** : met fin à la Traversée sans drame, et ouvre immédiatement une **Rétrospective logique** (voir section 4) avec la possibilité de revoir — et résoudre pour le plaisir, hors run — la grille fatale à partir du coup juste avant la dernière erreur.
* **Repli / Pause** : quitter l'application en plein milieu sauvegarde l'état exact (grille, croix, Brouillon, chrono en pause). On ne perd jamais une run parce qu'on a rangé son téléphone.

#### 9. Progression d'une partie à l'autre (méta-progression)
* **Mauvaise idée absolue :** débloquer des bonus permanents (+1 cœur à vie, +1 indice au départ, réduction du score des grilles). Cela rend le jeu trivial à terme, détruit la valeur des victoires et fausse les comparaisons familiales sur une même graine.
* **Bonne solution (progression horizontale pure) :**
  1. **Échelons de Traversée (0 à 5)**, inspirés des Ascensions de *Slay the Spire* : réussir un échelon ouvre le suivant (plus exigeant en techniques, tailles, variantes et rareté des cœurs), librement sélectionnable à tout moment.
  2. **Enrichissement du Carnet de déductions** et de la **patine des univers** existants.
  3. **Sceaux d'archives** (collection purement mémorielle et cosmétique, sans texte : quels types de Boss ont été vaincus à quel Échelon).

---

## 4. Proposition de mode cohérente : *La Traversée*

### 4.1. Nom provisoire et identité

**Nom provisoire : *La Traversée*.**
Pourquoi ce nom ? Il fait écho au *Sentier* déjà présent dans *Notoca*, s'inscrit naturellement dans les quatre univers sans vocabulaire de donjon guerrier (traverser *Le Pré*, les établis de *L'Atelier*, l'archipel de *La Flotte*, les allées du *Jardin*), et se traduit proprement en un seul mot dans les six langues du jeu (*Crossing* / *Traversata* / *Travesía* / *Travessia* / *Trasnú*).

### 4.2. Architecture et déroulé d'une partie type

Une Traversée comporte **7 étapes** réparties en 3 actes (durée cible : **12 à 20 minutes** pour la joueuse experte, **20 à 35 minutes** en Échelon 0 pour le débutant, fractionnable à volonté).

```text
                [ 7. LE SEUIL (Boss) ]   ← Annoncé dès le départ (ex. 10×10 + Piquants longs)
                     /          \
         [ 6a. Voie claire ]  [ 6b. Voie escarpée ]   ← Acte III (haute logique)
               |      \        /      |
         [ 5a. Grille ]      [ 5b. Variante ]
                     \        /
             [ H2. Halte : Refuge / Atelier ]
                     /        \
         [ 4a. Grille ]      [ 4b. Escarpée ]         ← Acte II (entrelacement + variantes)
               |      \        /      |
         [ 3a. Classique ]   [ 3b. Variante ]
                     \        /
             [ H1. Halte : Refuge / Atelier ]
                     /        \
         [ 2a. Grille ]      [ 2b. Étude rapide ]     ← Acte I (échauffement)
                     \        /
                 [ 1. DÉPART ]                        ← Grille d'entrée accessible
```

*(Les deux Haltes H1 et H2 ne comptent pas dans les 7 grilles principales — sauf si le joueur choisit l'Atelier, qui propose une micro-étude de 30 à 60 secondes sans risque de cœur.)*

**Déroulé concret d'une partie (exemple à l'Échelon 2, 3 cœurs ♥♥♥, 2 Boussoles 🧭🧭) :**
1. **Lecture de la carte (10 s).** En haut trône le Seuil : `10×10` avec le pictogramme *Piquants longs* ♞. Le joueur voit tout l'arbre des choix possibles et repère déjà qu'une *Voie variante* ♞ existe en Acte II.
2. **Étape 1 — Départ (`7×7`, score bas-moyen, *Confinement*).** Mise en jambe fluide. Finie sans erreur sous le temps cible → `+1 Éclat d'allure ⚡`.
3. **Étape 2 — Premier choix.** Le joueur choisit `2b` (*Étude entamée* `8×8` axée sur *Étouffement*, un peu plus serrée) plutôt que `2a` (`7×7` classique). Il perd 1 cœur sur une étourderie (`♥♥♡`), mais finit la grille.
4. **Halte I.** Choix entre le **Refuge** (récupérer le cœur perdu → `♥♥♥`) ou l'**Atelier silencieux** (micro-étude sur *Piquants longs* → octroie l'outil *Loupe de portée*). Un débutant prendra souvent l'Atelier pour se préparer au Boss ; l'experte prendra le Refuge ou un outil de *Boussole muette*.
5. **Acte II (Étapes 3 et 4 — `8×8` et `9×9`).** C'est le cœur de l'**entrelacement** : une grille classique exigeant une *Paire*, suivie au choix d'une *Voie claire* (`9×9` normale) ou d'une *Voie escarpée* (`8×8` *Piquants longs*, *Sans croix auto* → récompense : +1 Boussole 🧭 et un Sceau d'audace).
6. **Halte II.** Dernière préparation avant le final : récupérer 1 cœur, échanger/prendre un 2ᵉ outil (ex. *Double Brouillon* si l'Acte III comporte des *Impasses*), ou faire un *Atelier* préparant la technique signature du Seuil.
7. **Acte III (Étapes 5 et 6 — `9×9` à `10×10`).** Montée en exigence (*Triplet*, *Quadruplet* ou *Deux par ligne* selon l'Échelon). À l'étape 5, le joueur bloque : il dépense 1 Boussole 🧭 (niveau 1). Seul le pictogramme **Triplet** apparaît à l'écran. Ce seul indice suffit à réorienter son regard vers les colonnes : il trouve lui-même la déduction sans avoir révélé la zone !
8. **Étape 7 — Le Seuil (Boss : `10×10` *Piquants longs*).** Tous les fils de la Traversée convergent. Victoire avec `♥♥♡` : la carte s'illumine, le résumé partageable apparaît, et l'Échelon 3 se déverrouille.

### 4.3. Ce qui se gagne, ce qui se perd, ce qui reste

* **Dans la partie (éphémère) :**
  * *Se gagne :* cœurs restaurés (jusqu'au plafond de l'Échelon), charges de Boussole, jusqu'à 2 outils Zéro-Oracle, Éclats d'allure (2 Éclats = +1 Boussole).
  * *Se perd :* cœurs (1 par pièce fausse, 2 sur un nœud *Écho d'erreur*), charges de Boussole, et la Traversée entière si les cœurs tombent à zéro.
* **D'une partie à l'autre (persistant, zéro power creep) :**
  * Déblocage horizontal des **Échelons 0 → 5**.
  * Progression dans le **Carnet de déductions** (toute grille de Traversée résolue sans Boussole compte pour les 3 grilles du tampon « maîtrisée »).
  * Mise à jour silencieuse du **profil local de maîtrise** (pour nourrir l'adaptation des futures Traversées personnelles).
  * Progression de la **patine** de l'univers traversé (et d'un éventuel *Voyage entre univers*, où chaque Acte adopte un des 4 univers débloqués).
  * **Archives de Traversées** (historique compact des graines réussies, meilleurs temps/erreurs par Échelon, types de Seuils vaincus).

### 4.4. Comment le mode apprend — et à qui

Le système répond aux deux profils extrêmes du brief sans compromis boiteux, en respectant l'**effet de renversement d'expertise** (Kalyuga et al., 2003) :

| Dimension | Pour le développeur (débutant) — Échelons 0–1 | Pour la joueuse experte et rapide — Échelons 3–5 |
| :--- | :--- | :--- |
| **Calibration des grilles** | 5×5 à 8×8 ; techniques jusqu'à *Étouffement* / *Paire* ; 4 cœurs, 3 Boussoles. | 8×8 à 11×11 ; *Triplet*, *Quadruplet*, *Impasse*, variantes combinées ; 2–3 cœurs, 0–2 Boussoles. |
| **Étayage actif** | *Atelier silencieux* fréquent (micro-étude guidée en 3 étapes visuelles sans texte + exercice-miroir immédiat). Outils *Loupe de portée* et *Compteur*. | Aucun tutoriel imposé : elle contourne les Ateliers par les *Voies escarpées* (plus rentables et plus stimulantes). |
| **Usage des indices** | Boussole graduée : d'abord le *nom visuel* de la technique (récupération active), puis la zone si besoin. | Joue pour le *sans-Boussole* et les **Éclats d'allure** (battre le temps cible sans erreur). |
| **Ciblage adaptatif (hors graine partagée)** | Un compteur local par technique (type Leitner / demi-vie simplifiée : succès autonomes, recours Boussole, ancienneté) glisse ~35 % de grilles sollicitant les 1–2 techniques fragiles, **entrelacées** avec des techniques acquises. | Détecte les angles morts fins (ex. *Deux par ligne* + *Quadruplet*, ou lenteur relative sur *Impasse*) pour proposer des *Voies escarpées* vraiment stimulantes plutôt que de la routine. |
| **Rétrospective post-partie** | En cas d'erreur ou de défaite, bouton « Revoir le tournant » : rejoue l'état exact juste avant l'erreur, laisse le solveur illustrer la déduction manquée en 1 pas visuel, puis permet de finir la grille hors-run. | Affiche une mini-frise des 7 grilles (temps vs temps cible + technique la plus haute rencontrée, façon histogramme Zachtronics) pour repérer où la vitesse a décroché. |

**Point d'honnêteté pédagogique :** la modélisation locale par demi-vie simplifiée (inspirée de Settles & Meeder, 2016) est **une adaptation supposée efficace** pour 11 compétences discrètes ; avec seulement 4 joueurs dans la famille, il est inutile et trompeur de parler « d'IA ». Une formule déterministe transparente (score de fraîcheur par technique décroissant avec les jours et les recours aux indices, pondérant le tirage du catalogue) suffit largement et reste facile à déboguer.

### 4.5. Partage familial sans serveur

Deux modes de partage, 100 % hors ligne :
1. **Code de graine court** (ex. `T2-9K4MP`), généré pour chaque Traversée et saisissable par les autres membres de la famille. Il encode : *version du catalogue* (sur quelques bits, pour ne pas casser les graines lors d'une mise à jour), *Échelon* (`0–5`), et *graine PRNG* (24 à 30 bits). Sur une graine partagée, l'adaptation au profil individuel est **automatiquement coupée** afin que toute la famille joue exactement la même carte, les mêmes grilles et le même Seuil.
2. **Traversée de la semaine** : graine dérivée de l'année et du numéro de semaine ISO (exactement sur le principe déterministe du Défi du jour, sans serveur ni date-piège manipulatrice : on peut la lancer n'importe quel jour de la semaine, ou même rejouer une ancienne graine).

**Résumé texte partageable (sans dépendance linguistique, zéro spoiler) :**
```text
Notoca · T2-9K4MP
①⚡─②●─⛺─③●─④♞⚡─🛠─⑤●─⑥⚡─★♞
⏱ 14:28 · ♥♥♡ · 🧭1 · ⚡3/7
```
*(Symboles : `⚡` sous temps cible sans erreur, `●` réussie, `✕` chute ici, `♞`/`×2`/`◌` variante jouée, `⛺` Refuge, `🛠` Atelier, `★` Seuil vaincu. Les six langues partagent exactement le même format.)*

### 4.6. Intégration aux modes et à la progression existants (sans rien dévaluer)

* **Campagne & Sentier :** *La Traversée* ne délivre pas d'étoiles de Campagne ; le Sentier reste le cœur de la collection par niveau. En revanche, on peut ouvrir *La Traversée* (Échelon 0) dès 5 à 10 étoiles de Campagne afin que le développeur débutant y accède tôt sans noyer le premier lancement.
* **Défi du jour :** reste le rendez-vous bref (1 grille, 1–3 min). *La Traversée* occupe le créneau de la « vraie session » (15–25 min) et du défi du week-end.
* **Chrono :** reste le terrain pur de la vitesse et du Fantôme. *La Traversée* est son pendant **tactique et endurant** (justesse + variété de règles).
* **Carnet de déductions :** grande synergie — le Carnet devient enfin *actif* ! Les tampons « maîtrisée » y progressent via la Traversée, et le Carnet peut afficher un discret indicateur sur les techniques récemment consolidées en Atelier.
* **Brouillon :** revalorisé grâce au *Double Brouillon* en Traversée (et si l'outil s'avère plébiscité en playtest, le Brouillon à deux couleurs pourra même devenir une option générale de confort en Campagne).
* **Insignes sans mots & 4 univers :** ajout possible de 3 insignes dédiés (ex. Traversée sans erreur, Traversée sans Boussole, Seuil d'Échelon 5) et d'une option « Voyage entre univers » qui change d'habillage entre Actes I, II et III en alimentant la patine de chaque univers.

---

## 5. Plan pour y aller : étapes, vérifications préalables, coûts et anti-patterns

Dans le contexte d'un **développeur unique** (Rust + macroquad, dessin vectoriel, sons synthétisés, 6 langues, hors ligne), le danger n° 1 est de construire toute l'interface de carte et d'outils *avant* d'avoir vérifié deux choses : la qualité réelle du catalogue de grilles et le plaisir brut d'enchaîner des grilles à cœurs partagés.

### 5.1. Ce qu'il faut vérifier avant de s'engager

Avant d'écrire l'interface finale, **5 hypothèses critiques** doivent être testées en quelques jours :
1. **Banc d'essai du catalogue pré-généré (générateur desktop).** Peut-on générer en temps raisonnable (ex. quelques heures de calcul hors ligne sur 10 fils) un réservoir équilibré couvrant chaque case de la matrice `(taille × variante × technique_vedette × bande_de_score)` ? En particulier : quelle est la vitesse réelle pour les *grilles entamées* (Atelier), le *Bord torique*, et les combinaisons *Deux par ligne* + techniques avancées ?
2. **Encombrement binaire et temps de chargement WASM/Android.** Vérifier qu'un catalogue de 2 000 à 3 000 grilles sérialisées tient sous ~150 Ko compressés et se décode en < 50 ms sur mobile/navigateur.
3. **Justesse du temps cible sur les variantes.** La formule existante (`10 + 0,6 × cases + 1,4 × score`) est-elle bien calibrée sur *Piquants longs* et *Deux par ligne* ? À mesurer sur 10 grilles par la joueuse experte et par le développeur (hypothèse probable : *Deux par ligne* demande un léger coefficient correcteur car il y a $2N$ pièces à poser).
4. **Sensation réelle des « 3 cœurs sur 7 grilles ».** Sur un prototype nu, est-ce que la pression d'erreur partagée change agréablement la manière de jouer, ou crée-t-elle une frustration excessive lors d'un « misclick » tactile sur téléphone ? *(Remède simple à tester : confirmation douce ou protection anti-double-tap accidentel, sans jamais révéler la solution.)*
5. **Lisibilité sans texte des pictogrammes.** Montrer les icônes de carte, de variantes et de Boussole niveau 1 aux trois adultes de la famille *sans aucune explication orale* pour vérifier qu'ils les comprennent en < 10 secondes.

### 5.2. Feuille de route par étapes et coûts (S / M / L)

*(Échelle pour un développeur solo sur un projet personnel déjà mature en v1 : **S** = 1 à 3 jours ; **M** = 4 à 10 jours ; **L** = 2 à 3 semaines.)*

| Étape | Contenu concret | Extension solveur / générateur | Coût |
| :--- | :--- | :--- | :---: |
| **0. Banc d'essai générateur & catalogue** | Script Rust hors ligne générant un premier lot (~500 grilles indexées par profil : tailles 5–10, variantes existantes + test *Pierres* / *Grilles entamées* / *Bord torique*). Mesure des temps de génération et de la taille binaire. | **Générateur :** étiquetage de la *technique vedette* (technique la plus haute ou la plus fréquente au-delà de poids 1) + export binaire compact. **Solveur :** aucune refonte requise pour démarrer (ajout optionnel de cases scellées/entamées = S). | **S** |
| **1. Prototype jouable minimal (« Couloir nu »)** | Une Traversée linéaire de 7 grilles tirées par graine déterministe, 3 cœurs partagés, 2 Boussoles (niveau 1 = picto technique, niveau 2 = zone existante), sauvegarde/reprise à tout moment, écran de fin simple. **Aucun outil, aucune carte, aucun Atelier encore.** Playtest immédiat en famille ! | Aucune. Réutilise 100 % du rendu de grille, du solveur d'indices (en veillant au strict respect Zéro-Oracle sur les croix manuelles) et des 4 univers. | **S–M** |
| **2. Carte à embranchements, Échelons & Outils Zéro-Oracle** | Graphe vectoriel 7 rangées en macroquad, Seuil annoncé dès le départ, Refuge, Échelons 0 à 5, Contrat d'allure (Éclats), et 4 outils Zéro-Oracle (*Double Brouillon*, *Loupe de portée*, *Compteur*, *Boussole muette*). Ajout éventuel d'une nouvelle variante validée à l'Étape 0 (ex. *Bord torique* ou *Pierres*). | **Solveur :** détection de contradiction locale dans le Brouillon (vérification purement syntaxique sur l'état fantôme, coût S) ; si *Bord torique* retenu, table d'adjacence modulo $N$ (coût S) + génération du lot dédié. | **L** |
| **3. Couche apprenante : Atelier silencieux, profil local & Rétrospective** | Micro-études 5×5/6×6 pré-entamées pour l'Atelier (avec démonstration animée en 3 temps sans texte + exercice-miroir), profil local léger des 11 cartes du Carnet (entrelacement + espacement en run libre), bouton « Revoir le tournant » en fin de partie. | **Générateur :** filtre dédié aux micro-études (1 étape cible isolée de la technique voulue, score minimal hors cette étape). **Solveur :** relecture d'un état sauvegardé juste avant erreur pour animer la prochaine déduction humaine (déjà presque prêt via le moteur d'indices !). | **M–L** |
| **4. Partage familial, catalogue final & finitions** | Encodage/décodage de graine courte (`T2-9K4MP`), Traversée de la semaine, résumé copiable sans texte, génération du catalogue complet (2 500–4 000 grilles), 3 insignes sans mots, sons synthétisés dédiés, traduction des rares libellés dans les 6 langues. | Génération batch finale sur desktop (10 fils) + tests automatisés d'unicité et de déterminisme de graine sur toutes les plateformes (Android + WASM). | **M** |

**Estimation globale réaliste :** un ensemble très solide de l'Étape 0 à l'Étape 4 représente environ **4 à 7 semaines de travail solo** à temps plein équivalent (donc plusieurs mois en projet personnel du soir/week-end), avec un **point d'arrêt rentable dès la fin de l'Étape 2** (le mode est déjà complet et très fun sans la couche Atelier) et un **point de validation go/no-go dès la fin de l'Étape 1** (après seulement 1 à 2 semaines !).

### 5.3. Ce qu'il ne faut surtout pas faire (7 anti-patterns)

1. **Ne jamais laisser un outil ou l'UI consulter la solution** (hors refus d'erreur et indice explicite). Même un discret « halo vert quand la région est bonne » ou un indice qui corrige une croix manuelle brise le contrat de déduction pure.
2. **Ne jamais introduire de méta-progression de puissance.** Garder les cœurs, les outils et les règles strictement symétriques d'une run à l'autre à Échelon égal ; la seule chose qui grandit entre les runs, c'est le joueur.
3. **Ne jamais mettre de défaite au chronomètre dans ce mode.** Cela cannibaliserait le mode *Chrono* et découragerait précisément l'apprentissage des techniques profondes (*Triplet*, *Quadruplet*, *Impasse*).
4. **Ne jamais imposer de tutoriels ou d'Ateliers obligatoires à la joueuse experte.** En vertu de l'effet de renversement d'expertise, tout étayage doit être opt-in ou contournable par la carte.
5. **Ne jamais accumuler des dizaines d'objets à effets textuels.** Quatre à six outils très lisibles par pictogramme valent mieux que quarante reliques qui exigeraient 240 traductions et de la lecture entre deux grilles.
6. **Ne jamais compter sur la génération à la volée sur téléphone/WASM pour des grilles difficiles.** Pré-générer et indexer sur desktop, puis piocher déterministiquement par graine.
7. **Ne jamais créer de pression calendaire ou de rareté artificielle.** Si une « Traversée de la semaine » existe pour rassembler la famille, elle doit rester rejouable et partageable librement sans série brisée ni sanction d'absence.

---

## 6. Questions ouvertes pour le propriétaire

Avant de figer les détails de l'Étape 0 et du prototype minimal, sept arbitrages reviennent au créateur du jeu :

1. **Durée idéale d'une Traversée :** la famille préfère-t-elle un format **serré de 5 grilles** (~10 min, une pause-café) ou **ample de 7 grilles** (~15–25 min, un vrai arc en 3 actes) ? *(On peut aussi proposer un format Court/Long, mais un seul format bien calibré facilite grandement le partage de graines.)*
2. **Erreurs tactiles vs erreurs logiques :** sur écran tactile, la famille fait-elle parfois des « faux clics » (poser une pièce au lieu d'une croix) ? Si oui, dans un mode où une erreur coûte 1 cœur sur 7 grilles, faut-il un réglage optionnel anti-glissade (ex. délai minuscule ou bouton dédié croix/pièce), ou le geste actuel suffit-il déjà en mode Lucifer ?
3. **Nouvelles variantes géométriques :** souhaitez-vous que *La Traversée* reste strictement sur les **2 variantes déjà dans le moteur** (*Deux par ligne*, *Piquants longs*) + modificateurs de conditions (*Sans croix auto*, *Pierres*, *Grilles entamées*), ou avez-vous envie d'ajouter **1 nouvelle variante signature** (comme *Bord torique* ou *Grandes diagonales*) au prix d'une petite extension du solveur et du Carnet ?
4. **Place de l'*Impasse* dans la pédagogie :** dans votre vision de *Notoca*, l'*Impasse* (raisonnement par contradiction) est-elle une technique noble que le mode doit activement enseigner (via le *Double Brouillon*), ou un recours d'expert réservé aux Échelons 4–5 ?
5. **Architecture interne du solveur humain :** les règles de lignes, colonnes et régions sont-elles déjà abstraites sous forme de « groupes » génériques (ce qui rend *Grandes diagonales* peu coûteux), et la table de voisinage est-elle paramétrable (ce qui rend *Bord torique* ou *Coins libres* quasi gratuits) ?
6. **Budget de poids de l'application (surtout en WASM) :** quel surcoût maximal acceptez-vous pour le catalogue embarqué de grilles pré-générées (par exemple 150 Ko, 500 Ko, ou 1 Mo) ? Cela borne directement la variété d'un catalogue sans doublon sur plusieurs années de jeu familial.
7. **Comparaison familiale sur graine partagée :** quand la famille joue la même graine (`T2-9K4MP`), préférez-vous que tout le monde joue au **même Échelon** imposé par le code (comparaison strictement équitable), ou qu'un joueur débutant puisse importer la même graine à un Échelon inférieur pour partager quand même l'ambiance de la semaine ?

---

## Références citées

### Jeux, conférences et articles de game design
* Burgun, K. (2014). *Randomness and Game Design*. Game Developer. https://www.gamedeveloper.com/design/randomness-and-game-design
* Davis, M. (2019). *Into the Breach Design Postmortem*. GDC Vault. https://www.gdcvault.com/play/1026065/Into-the-Breach-Design
* Giovannetti, A. (2019). *'Slay the Spire': Metrics Driven Design and Balance*. GDC Vault. https://www.gdcvault.com/play/1026048/Slay-the-Spire-Metrics-Driven
* Barth, Z. (2013). *Ahead of the Curve: The SpaceChem Postmortem*. GDC Vault. http://www.gdcvault.com/play/1017983/Ahead-of-the-Curve-The
* Barth, Z., & Messinger-Michaels, D. (2019). *Open-Ended Puzzle Design at Zachtronics*. GDC Vault. https://gdcvault.com/play/1026027/Open-Ended-Puzzle-Design-at-Zachtronics
* Teikari, A. (2020). *Reading the Rules of 'Baba Is You'*. GDC (YouTube). https://www.youtube.com/watch?v=Xh0l0g52T6w
* Noclip (2017). *The Witness Documentary*. YouTube. https://www.youtube.com/watch?v=fYX5mY_Vpjs
* Jeux référencés : [Slay the Spire](https://store.steampowered.com/app/646570/Slay_the_Spire/), [Balatro](https://store.steampowered.com/app/2379780/Balatro/), [Luck be a Landlord](https://store.steampowered.com/app/1404850/Luck_be_a_Landlord/), [Desktop Dungeons](https://store.steampowered.com/app/226620/Desktop_Dungeons/), [Dicey Dungeons](https://store.steampowered.com/app/861540/Dicey_Dungeons/), [DemonCrawl](https://store.steampowered.com/app/1141220/DemonCrawl/), [Let's! Revolution!](https://store.steampowered.com/app/2111090/Lets_Revolution/), [Dragonsweeper](https://danielben.itch.io/dragonsweeper), [14 Minesweeper Variants](https://store.steampowered.com/app/1865060/14_Minesweeper_Variants/), [Hexcells](https://store.steampowered.com/app/265890/Hexcells/), [Tametsi](https://store.steampowered.com/app/709920/Tametsi/), [Peglin](https://store.steampowered.com/app/1296610/Peglin/), [Cobalt Core](https://store.steampowered.com/app/2179850/Cobalt_Core/), [Backpack Hero](https://store.steampowered.com/app/1970580/Backpack_Hero/), [Into the Breach](https://store.steampowered.com/app/590380/Into_the_Breach/), [CiniCross](https://store.steampowered.com/app/3933120/CiniCross/), [Nonogueram](https://store.steampowered.com/app/4537770/Nonogueram/), [SudoCrawler](https://store.steampowered.com/app/4582490/SudoCrawler__Sudoku__Roguelike/), [Dungeon-Doku](https://store.steampowered.com/app/4236110/DungeonDoku/).

### Sciences de l'apprentissage et systèmes d'entraînement
* Atkinson, R. K., Renkl, A., & Merrill, M. M. (2003). Transitioning from studying examples to solving problems: Effects of self-explanation prompts and fading worked-out steps. *Journal of Educational Psychology*, 95(4), 774–783. https://doi.org/10.1037/0022-0663.95.4.774
* Bjork, R. A., & Bjork, E. L. (2020). Desirable difficulties in theory and practice. *Journal of Applied Research in Memory and Cognition*, 9(4), 475–479. https://doi.org/10.1016/j.jarmac.2020.09.003
* Cepeda, N. J., Pashler, H., Vul, E., Wixted, J. T., & Rohrer, D. (2006). Distributed practice in verbal recall tasks: A review and quantitative synthesis. *Psychological Bulletin*, 132(3), 354–380. https://doi.org/10.1037/0033-2909.132.3.354
* Deci, E. L., Koestner, R., & Ryan, R. M. (1999). A meta-analytic review of experiments examining the effects of extrinsic rewards on intrinsic motivation. *Psychological Bulletin*, 125(6), 627–668. https://doi.org/10.1037/0033-2909.125.6.627
* Duolingo Blog (2020). *Learning how to help you learn: Introducing Birdbrain!* https://blog.duolingo.com/learning-how-to-help-you-learn-introducing-birdbrain/
* Ericsson, K. A., Krampe, R. T., & Tesch-Römer, C. (1993). The role of deliberate practice in the acquisition of expert performance. *Psychological Review*, 100(3), 363–406. https://doi.org/10.1037/0033-295X.100.3.363
* Hattie, J., & Timperley, H. (2007). The power of feedback. *Review of Educational Research*, 77(1), 81–112. https://doi.org/10.3102/003465430298487
* Kalyuga, S., Ayres, P., Chandler, P., & Sweller, J. (2003). The expertise reversal effect. *Educational Psychologist*, 38(1), 23–31. https://doi.org/10.1207/s15326985ep3801_4
* Lichess : [Puzzle Dashboard](https://lichess.org/training/dashboard), [Puzzle Streak](https://lichess.org/streak), [Puzzle Storm](https://lichess.org/storm).
* Lomas, D., Patel, K., Forlizzi, J., & Koedinger, K. R. (2013). Optimizing challenge in an educational game using large-scale design experiments. *Proceedings of CHI '13*, 89–98. https://doi.org/10.1145/2470654.2470668
* Renkl, A., & Atkinson, R. K. (2003). Structuring the transition from example study to problem solving in cognitive skill acquisition: A cognitive load perspective. *Educational Psychologist*, 38(1), 15–22. https://doi.org/10.1207/S15326985EP3801_3
* Roediger, H. L., & Karpicke, J. D. (2006). Test-enhanced learning: Taking memory tests improves long-term retention. *Psychological Science*, 17(3), 249–255. https://doi.org/10.1111/j.1467-9280.2006.01693.x
* Rohrer, D., & Taylor, K. (2007). The shuffling of mathematics problems improves learning. *Instructional Science*, 35(6), 481–498. https://doi.org/10.1007/s11251-007-9015-8
* Rohrer, D., Dedrick, R. F., & Stershic, S. (2015). Interleaved practice improves mathematics learning. *Journal of Educational Psychology*, 107(3), 900–908. https://doi.org/10.1037/edu0000001
* Settles, B., & Meeder, B. (2016). A Trainable Spaced Repetition Model for Language Learning. *Proceedings of ACL 2016*, 1848–1858. https://aclanthology.org/P16-1174/
* Shute, V. J. (2008). Focus on formative feedback. *Review of Educational Research*, 78(1), 153–189. https://doi.org/10.3102/0034654307313795
* Smith, A., & Tikkanen, H. (2018). *The Woodpecker Method*. Quality Chess. https://www.qualitychess.co.uk
* Wilson, R. C., Shenhav, A., Straccia, M., & Cohen, J. D. (2019). The Eighty Five Percent Rule for optimal learning. *Nature Communications*, 10, 4646. https://doi.org/10.1038/s41467-019-12552-4
